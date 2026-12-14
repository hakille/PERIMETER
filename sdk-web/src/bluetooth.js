/**
 * PERIMETER Web Bluetooth Adapter & SPEC-GATT.md §3 7-Step Ephemeral Reader.
 *
 * Implements:
 * - Capability detection (`getWebBluetoothCapabilities`)
 * - 7-step ephemeral GATT read (`createBleScanner`):
 *   1. Decode 10-byte BLE advertisement
 *   2. Check expiry & 15-minute ephemeral_id deduplication (no repeated reads)
 *   3. Ephemeral GATT connect (no pairing, 5-second AbortController session timeout)
 *   4. Discover PERIMETER service (...0001) + signal characteristic (...0002)
 *   5. Read & validate GATT signal payload + Ed25519 verification (fail-safe to announcement)
 *   6. Optional read of receipt characteristic (...0003)
 *   7. Guaranteed immediate `disconnect()` in `finally`
 * - `stop()` wipes all in-memory ephemeral IDs and aborts active sessions.
 * - Injectable `transport` for deterministic headless unit tests.
 */

import {
  EPHEMERAL_ID_ROTATION_SECS,
  GATT_SESSION_TIMEOUT_SECS,
  PERIMETER_BLE_SERVICE_UUID,
  PERIMETER_GATT_RECEIPT_CHAR_UUID,
  PERIMETER_GATT_SIGNAL_CHAR_UUID,
} from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import { decodeBleAdvertisement, validateBleAdvertisementAt } from './ble.js';
import { createGattRateLimiter, decodeGattReceipt, decodeGattSignal } from './gatt.js';
import { signalHash, verifySignalEd25519 } from './signal.js';

const SERVICE_UUID_LOWER = PERIMETER_BLE_SERVICE_UUID.toLowerCase();
const SIGNAL_CHAR_UUID_LOWER = PERIMETER_GATT_SIGNAL_CHAR_UUID.toLowerCase();
const RECEIPT_CHAR_UUID_LOWER = PERIMETER_GATT_RECEIPT_CHAR_UUID.toLowerCase();

/**
 * Inspect Web Bluetooth capabilities in the current runtime (browser, Edge, or Node).
 * @param {Navigator | Record<string, unknown>} [nav]
 */
export function getWebBluetoothCapabilities(nav) {
  const n = nav !== undefined ? nav : (typeof globalThis !== 'undefined' ? globalThis.navigator : undefined);
  const bt = n && typeof n === 'object' ? n.bluetooth : undefined;
  return {
    supported: Boolean(bt),
    canRequestDevice: Boolean(bt && typeof bt.requestDevice === 'function'),
    canScan: Boolean(bt && typeof bt.requestLEScan === 'function'),
    canGetAvailability: Boolean(bt && typeof bt.getAvailability === 'function'),
    secureContext: Boolean(typeof globalThis !== 'undefined' && globalThis.isSecureContext),
  };
}

function createAbortError(message) {
  const err = new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, message, { timedOut: true });
  return err;
}

function raceWithAbort(promise, abortSignal, timeoutLabel) {
  if (abortSignal.aborted) {
    return Promise.reject(createAbortError(timeoutLabel));
  }
  return new Promise((resolve, reject) => {
    const onAbort = () => reject(createAbortError(timeoutLabel));
    abortSignal.addEventListener('abort', onAbort, { once: true });
    Promise.resolve(promise).then(
      (val) => {
        abortSignal.removeEventListener('abort', onAbort);
        resolve(val);
      },
      (err) => {
        abortSignal.removeEventListener('abort', onAbort);
        reject(err);
      }
    );
  });
}

function defaultWebBluetoothTransport(nav) {
  const n = nav !== undefined ? nav : (typeof globalThis !== 'undefined' ? globalThis.navigator : undefined);
  return {
    async requestDevice(abortSignal) {
      if (!n || !n.bluetooth || typeof n.bluetooth.requestDevice !== 'function') {
        throw new PerimeterError(
          ERROR_CODES.INVALID_BLE_FRAME,
          'Web Bluetooth navigator.bluetooth.requestDevice is unavailable in this environment'
        );
      }
      return raceWithAbort(
        n.bluetooth.requestDevice({
          filters: [{ services: [SERVICE_UUID_LOWER] }],
          optionalServices: [SERVICE_UUID_LOWER],
        }),
        abortSignal,
        'Web Bluetooth device selection timed out'
      );
    },
    async connect(device, abortSignal) {
      if (!device || !device.gatt || typeof device.gatt.connect !== 'function') {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Bluetooth device has no GATT interface');
      }
      const server = await raceWithAbort(
        device.gatt.connect(),
        abortSignal,
        'GATT connection timed out'
      );
      return {
        async getPrimaryService(uuid) {
          return server.getPrimaryService(uuid.toLowerCase());
        },
        disconnect() {
          if (typeof server.disconnect === 'function') {
            server.disconnect();
          } else if (device.gatt && typeof device.gatt.disconnect === 'function') {
            device.gatt.disconnect();
          }
        },
      };
    },
  };
}

function normalizeReadBytes(val) {
  if (val instanceof Uint8Array) return val;
  if (val instanceof ArrayBuffer) return new Uint8Array(val);
  if (ArrayBuffer.isView(val)) return new Uint8Array(val.buffer, val.byteOffset, val.byteLength);
  if (Array.isArray(val)) return new Uint8Array(val);
  throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Unexpected GATT characteristic read value');
}

/**
 * Create an ephemeral SPEC-GATT.md §3 BLE/GATT scanner & reader.
 * @param {{
 *   timeoutMs?: number,
 *   dedupeWindowMs?: number,
 *   readReceipt?: boolean,
 *   verifySignature?: boolean,
 *   cryptoOpts?: { provider?: object | null, subtle?: SubtleCrypto | null },
 *   transport?: {
 *     requestDevice?: (abortSignal: AbortSignal) => Promise<unknown>,
 *     connect: (device: unknown, abortSignal: AbortSignal) => Promise<{
 *       getPrimaryService: (uuid: string) => Promise<{
 *         getCharacteristic: (uuid: string) => Promise<{ readValue: () => Promise<Uint8Array | ArrayBuffer | DataView> }>
 *       }>,
 *       disconnect: () => void | Promise<void>
 *     }>
 *   },
 *   navigator?: Navigator,
 *   now?: () => number,
 *   onSignal?: (result: Record<string, unknown>) => void
 * }} [opts]
 */
export function createBleScanner(opts = {}) {
  const timeoutMs =
    typeof opts.timeoutMs === 'number' && opts.timeoutMs > 0
      ? opts.timeoutMs
      : GATT_SESSION_TIMEOUT_SECS * 1000;
  const dedupeWindowMs =
    typeof opts.dedupeWindowMs === 'number' && opts.dedupeWindowMs > 0
      ? opts.dedupeWindowMs
      : EPHEMERAL_ID_ROTATION_SECS * 1000;
  const readReceipt = Boolean(opts.readReceipt);
  const verifySignature = opts.verifySignature !== false;
  const cryptoOpts = opts.cryptoOpts || {};
  const transport = opts.transport || defaultWebBluetoothTransport(opts.navigator);
  const clockMs = typeof opts.now === 'function' ? opts.now : () => Date.now();
  const onSignal = typeof opts.onSignal === 'function' ? opts.onSignal : null;

  /** Ephemeral deduplication map: ephemeral_id -> seenAtMs (never persisted, cleared on stop()). */
  const seenEphemerals = new Map();
  /** GATT session rate limiter (1/min/peer + global ceiling, issue #15). */
  const rateLimiter = createGattRateLimiter();
  /** Active AbortControllers for clean cancellation on stop(). */
  const activeControllers = new Set();
  let stopped = false;

  function pruneSeen(nowMs) {
    const cutoff = nowMs - dedupeWindowMs;
    for (const [id, seenAt] of seenEphemerals.entries()) {
      if (seenAt <= cutoff) {
        seenEphemerals.delete(id);
      }
    }
  }

  /**
   * Execute steps 3–7 of SPEC-GATT.md §3: connect, discover, read signal (+ optional receipt),
   * verify Ed25519, and unconditionally disconnect in `finally` within `timeoutMs`.
   */
  async function readGattSession(device, announcement) {
    const controller = new AbortController();
    activeControllers.add(controller);
    let timer = null;
    let timedOut = false;
    let session = null;
    let disconnected = false;

    const armTimer = () => {
      timer = setTimeout(() => {
        timedOut = true;
        controller.abort();
      }, timeoutMs);
    };

    try {
      armTimer();
      session = await raceWithAbort(
        transport.connect(device, controller.signal),
        controller.signal,
        `GATT session exceeded ${timeoutMs}ms timeout`
      );

      let service;
      try {
        service = await raceWithAbort(
          session.getPrimaryService(SERVICE_UUID_LOWER),
          controller.signal,
          'GATT service discovery timed out'
        );
      } catch (err) {
        if (timedOut || controller.signal.aborted) throw err;
        // Step 3 fallback: service absent -> honour announcement only (Golden Rule)
        return {
          source: 'announcement',
          announcement,
          signal: null,
          signalVerified: null,
          receipt: null,
          fallbackReason: 'PERIMETER GATT service absent — honouring BLE announcement only',
          disconnected: true,
          timedOut: false,
        };
      }

      let signalChar;
      try {
        signalChar = await raceWithAbort(
          service.getCharacteristic(SIGNAL_CHAR_UUID_LOWER),
          controller.signal,
          'GATT signal characteristic discovery timed out'
        );
      } catch (err) {
        if (timedOut || controller.signal.aborted) throw err;
        return {
          source: 'announcement',
          announcement,
          signal: null,
          signalVerified: null,
          receipt: null,
          fallbackReason: 'PERIMETER GATT signal characteristic absent — honouring BLE announcement only',
          disconnected: true,
          timedOut: false,
        };
      }

      // Step 4: read signal characteristic
      const rawSignalVal = await raceWithAbort(
        signalChar.readValue(),
        controller.signal,
        'GATT signal read timed out'
      );
      const signal = decodeGattSignal(normalizeReadBytes(rawSignalVal));

      // Announcement ↔ signal binding (attack pass 2026-12-14): the read
      // signal must carry the same flags and expiry as the advertisement
      // that triggered the session, else fall back to the announcement
      // (blur) — bait-and-switch with an empty/exempted signal must not
      // lift scene protection.
      if (announcement) {
        const sameFlags = ['no-face', 'no-voice', 'no-identify', 'no-retain'].every(
          (f) => signal.flags[f] === announcement.flags[f]
        );
        if (!sameFlags || signal.expires_at !== announcement.expires_at) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_GATT_PAYLOAD,
            'GATT signal inconsistent with BLE announcement (flags/expiry) — honouring announcement'
          );
        }
      }

      // Step 5: verify Ed25519 signature if requested & announced
      let signalVerified = null;
      if (verifySignature && signal.sig_alg === 'ed25519') {
        try {
          signalVerified = await verifySignalEd25519(signal, cryptoOpts);
        } catch (err) {
          if (err instanceof PerimeterError && err.code === ERROR_CODES.ED25519_NOT_AVAILABLE) {
            signalVerified = null;
          } else {
            signalVerified = false;
          }
        }
        // Invalid Ed25519 signature: fall back to the announcement
        // (blur), parity with Rust GattSession — never honour the signal.
        if (signalVerified === false) {
          throw new PerimeterError(
            ERROR_CODES.BAD_SIGNATURE,
            'Ed25519 signal signature invalid — honouring announcement'
          );
        }
      }

      // Step 7 (optional, before disconnect): read receipt characteristic (...0003)
      let receipt = null;
      if (readReceipt) {
        try {
          const receiptChar = await raceWithAbort(
            service.getCharacteristic(RECEIPT_CHAR_UUID_LOWER),
            controller.signal,
            'GATT receipt characteristic discovery timed out'
          );
          const rawReceiptVal = await raceWithAbort(
            receiptChar.readValue(),
            controller.signal,
            'GATT receipt read timed out'
          );
          receipt = decodeGattReceipt(normalizeReadBytes(rawReceiptVal));
          // Receipt must be bound to THIS signal and dated in its window.
          if (
            receipt.signal_hash !== signalHash(signal) ||
            receipt.timestamp < signal.issued_at ||
            receipt.timestamp > signal.expires_at
          ) {
            receipt = null;
          }
        } catch (err) {
          if (timedOut || controller.signal.aborted) throw err;
          // Receipt characteristic is optional; failure does not discard the signal.
          receipt = null;
        }
      }

      return {
        source: 'gatt',
        announcement,
        signal,
        signalVerified,
        receipt,
        fallbackReason: null,
        disconnected: true,
        timedOut: false,
      };
    } catch (err) {
      if (announcement) {
        // Golden Rule (SPEC-GATT §3): if GATT fails or times out after seeing an
        // announcement, fall back safely to honouring the announcement flags.
        return {
          source: 'announcement',
          announcement,
          signal: null,
          signalVerified: null,
          receipt: null,
          fallbackReason: err && err.message ? err.message : 'GATT session failed',
          disconnected: true,
          timedOut: timedOut || Boolean(err && err.details && err.details.timedOut),
        };
      }
      throw err;
    } finally {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      activeControllers.delete(controller);
      // Step 6: GUARANTEED immediate disconnect
      if (session && typeof session.disconnect === 'function') {
        try {
          await session.disconnect();
          disconnected = true;
        } catch {
          // Ignore disconnect errors during cleanup
        }
      } else if (device && device.gatt && typeof device.gatt.disconnect === 'function') {
        try {
          device.gatt.disconnect();
          disconnected = true;
        } catch {
          // Ignore disconnect errors during cleanup
        }
      }
      void disconnected;
    }
  }

  /**
   * Process an observed 10-byte BLE advertisement (SPEC-GATT.md §3 steps 1–7).
   * Deduplicates by `ephemeral_id` for 15 minutes and skips expired advertisements.
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} advertisementBytes
   * @param {unknown} [device] Optional BluetoothDevice / mock device for GATT read
   */
  async function handleAdvertisement(advertisementBytes, device) {
    if (stopped) {
      return { ignored: true, reason: 'scanner stopped' };
    }
    const nowMs = clockMs();
    const nowSec = Math.floor(nowMs / 1000);
    pruneSeen(nowMs);

    const announcement = decodeBleAdvertisement(advertisementBytes);
    try {
      // Bounded both ways: expired OR expiry forged far in the future
      // (2106) is ignored — never cached as a permanent blur.
      validateBleAdvertisementAt(announcement, nowSec, { maxSkewSecs: 0 });
    } catch {
      return {
        ignored: true,
        expired: true,
        deduplicated: false,
        announcement,
        signal: null,
        receipt: null,
      };
    }
    // No active flag: nothing to honour, never open a GATT connection.
    if (!Object.values(announcement.flags).some(Boolean)) {
      return {
        ignored: true,
        expired: false,
        deduplicated: false,
        announcement,
        signal: null,
        receipt: null,
      };
    }

    if (seenEphemerals.has(announcement.ephemeral_id)) {
      return {
        ignored: true,
        expired: false,
        deduplicated: true,
        announcement,
        signal: null,
        receipt: null,
      };
    }
    seenEphemerals.set(announcement.ephemeral_id, nowMs);

    let result;
    const rate = rateLimiter.tryAcquire(announcement.ephemeral_id, nowSec);
    if (device && transport && typeof transport.connect === 'function' && rate.ok) {
      result = await readGattSession(device, announcement);
    } else if (device && transport && typeof transport.connect === 'function' && !rate.ok) {
      // Rate-limited: keep honouring the announcement (blur), do not connect.
      result = {
        source: 'announcement',
        announcement,
        signal: null,
        signalVerified: null,
        receipt: null,
        fallbackReason: `GATT rate limit — honouring BLE announcement only (retry in ${rate.retryAfterSecs}s)`,
        disconnected: true,
        timedOut: false,
      };
    } else {
      result = {
        source: 'announcement',
        announcement,
        signal: null,
        signalVerified: null,
        receipt: null,
        fallbackReason: 'No GATT device available — honouring BLE announcement only',
        disconnected: true,
        timedOut: false,
      };
    }

    const finalResult = {
      ignored: false,
      expired: false,
      deduplicated: false,
      ...result,
    };
    if (onSignal) onSignal(finalResult);
    return finalResult;
  }

  /**
   * Interactive Web Bluetooth flow: requests a nearby PERIMETER device and runs
   * the ephemeral GATT read with 5s timeout and guaranteed disconnect.
   */
  async function requestAndRead() {
    if (stopped) {
      throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'BLE scanner has been stopped');
    }
    if (!transport || typeof transport.requestDevice !== 'function') {
      throw new PerimeterError(
        ERROR_CODES.INVALID_BLE_FRAME,
        'BLE transport does not support requestDevice()'
      );
    }
    const selectController = new AbortController();
    activeControllers.add(selectController);
    try {
      const device = await transport.requestDevice(selectController.signal);
      const result = await readGattSession(device, null);
      const finalResult = {
        ignored: false,
        expired: false,
        deduplicated: false,
        ...result,
      };
      if (onSignal) onSignal(finalResult);
      return finalResult;
    } finally {
      activeControllers.delete(selectController);
    }
  }

  /**
   * Stop the scanner: aborts any active GATT sessions and wipes all ephemeral IDs from memory.
   */
  function stop() {
    stopped = true;
    for (const c of activeControllers) {
      c.abort();
    }
    activeControllers.clear();
    seenEphemerals.clear();
  }

  /**
   * Re-enable a stopped scanner (starts with a clean ephemeral map).
   */
  function reset() {
    stop();
    stopped = false;
  }

  function getStats() {
    return {
      seenCount: seenEphemerals.size,
      activeSessions: activeControllers.size,
      stopped,
    };
  }

  return {
    handleAdvertisement,
    requestAndRead,
    pruneSeen: () => pruneSeen(clockMs()),
    stop,
    reset,
    getStats,
  };
}
