/**
 * PERIMETER-2 BLE Advertisement binary codec (10 bytes, fixed layout).
 * Parity with Rust `BleAdvertisement` (`crates/perimeter-core/src/lib.rs`)
 * and `docs/specs/SPEC-V2.md` §2.2.
 *
 * Layout:
 *   [0]    version = 0x02
 *   [1]    flags   : bit0=no-face, bit1=no-voice, bit2=no-identify, bit3=no-retain, bits4..7 MUST be 0
 *   [2..6] expires_at   (u32 little-endian, Unix seconds)
 *   [6..10] ephemeral_id (u32 little-endian, random, rotated every 15 min)
 */

import {
  BLE_ADVERTISEMENT_LEN,
  BLE_ADVERTISEMENT_VERSION,
  EPHEMERAL_ID_ROTATION_SECS,
  MAX_SIGNAL_LIFETIME_SECS,
} from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import { bytesToHex, hkdfSha256, toUint8Array } from './crypto.js';
import { isPlainObject, isUint32, normalizeMaxSkewSecs, normalizeNow, parseSignal } from './signal.js';

/**
 * Generate a cryptographically random 32-bit unsigned ephemeral ID.
 * Uses CSPRNG (`crypto.getRandomValues`) — never `Math.random()`.
 * @returns {number}
 */
export function randomEphemeralId() {
  if (
    typeof globalThis === 'undefined' ||
    !globalThis.crypto ||
    typeof globalThis.crypto.getRandomValues !== 'function'
  ) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'CSPRNG (crypto.getRandomValues) is unavailable for ephemeral_id generation'
    );
  }
  const buf = new Uint32Array(1);
  globalThis.crypto.getRandomValues(buf);
  return buf[0] >>> 0;
}

/**
 * Encode a BLE advertisement object into its exact 10-byte binary frame.
 * @param {{ flags: Record<string, boolean>, expires_at: number, ephemeral_id: number }} adv
 * @returns {Uint8Array}
 */
export function encodeBleAdvertisement(adv) {
  if (!isPlainObject(adv)) {
    throw new PerimeterError(ERROR_CODES.INVALID_BLE_FRAME, 'BLE advertisement must be an object');
  }
  if (!isPlainObject(adv.flags)) {
    throw new PerimeterError(ERROR_CODES.INVALID_FLAG, 'BLE advertisement flags must be an object');
  }
  const expiresAt = adv.expires_at;
  const ephemeralId = adv.ephemeral_id;
  if (!isUint32(expiresAt)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'BLE expires_at must be an unsigned 32-bit integer (0..=4294967295)'
    );
  }
  if (!isUint32(ephemeralId)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'BLE ephemeral_id must be an unsigned 32-bit integer (0..=4294967295)'
    );
  }

  const out = new Uint8Array(BLE_ADVERTISEMENT_LEN);
  out[0] = BLE_ADVERTISEMENT_VERSION;
  out[1] =
    (adv.flags['no-face'] ? 0x01 : 0) |
    (adv.flags['no-voice'] ? 0x02 : 0) |
    (adv.flags['no-identify'] ? 0x04 : 0) |
    (adv.flags['no-retain'] ? 0x08 : 0);

  out[2] = expiresAt & 0xff;
  out[3] = (expiresAt >>> 8) & 0xff;
  out[4] = (expiresAt >>> 16) & 0xff;
  out[5] = (expiresAt >>> 24) & 0xff;

  out[6] = ephemeralId & 0xff;
  out[7] = (ephemeralId >>> 8) & 0xff;
  out[8] = (ephemeralId >>> 16) & 0xff;
  out[9] = (ephemeralId >>> 24) & 0xff;

  return out;
}

/**
 * Decode a strict 10-byte PERIMETER-2 BLE advertisement frame.
 * Rejects wrong length, version != 0x02, or reserved bits 4–7 set.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} input
 */
export function decodeBleAdvertisement(input) {
  const bytes = toUint8Array(input, ERROR_CODES.INVALID_BLE_FRAME);
  if (bytes.length !== BLE_ADVERTISEMENT_LEN) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      `BLE advertisement must be exactly ${BLE_ADVERTISEMENT_LEN} bytes, got ${bytes.length}`
    );
  }
  if (bytes[0] !== BLE_ADVERTISEMENT_VERSION) {
    throw new PerimeterError(
      ERROR_CODES.UNSUPPORTED_VERSION,
      `Unsupported BLE advertisement version: 0x${bytes[0].toString(16).padStart(2, '0')}`
    );
  }
  if ((bytes[1] & 0xf0) !== 0) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      'Invalid BLE advertisement: reserved flag bits (4–7) must be 0'
    );
  }

  const expiresAt =
    ((bytes[2]) | (bytes[3] << 8) | (bytes[4] << 16) | (bytes[5] << 24)) >>> 0;
  const ephemeralId =
    ((bytes[6]) | (bytes[7] << 8) | (bytes[8] << 16) | (bytes[9] << 24)) >>> 0;

  return {
    version: BLE_ADVERTISEMENT_VERSION,
    flags: {
      'no-face': (bytes[1] & 0x01) !== 0,
      'no-voice': (bytes[1] & 0x02) !== 0,
      'no-identify': (bytes[1] & 0x04) !== 0,
      'no-retain': (bytes[1] & 0x08) !== 0,
    },
    expires_at: expiresAt,
    ephemeral_id: ephemeralId,
  };
}

/**
 * Build a BLE advertisement from a parsed PERIMETER signal.
 * Generates a fresh random `ephemeral_id` if omitted.
 * @param {string | Record<string, unknown>} signal
 * @param {number} [ephemeralId]
 */
export function bleFromSignal(signal, ephemeralId) {
  const s = parseSignal(signal);
  if (!isUint32(s.expires_at)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'Signal expires_at exceeds BLE u32 range (year 2106)'
    );
  }
  const id = ephemeralId === undefined ? randomEphemeralId() : ephemeralId;
  if (!isUint32(id)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'ephemeralId must be an unsigned 32-bit integer'
    );
  }
  return {
    version: BLE_ADVERTISEMENT_VERSION,
    flags: { ...s.flags },
    expires_at: s.expires_at,
    ephemeral_id: id,
  };
}

/**
 * Returns `true` if a decoded BLE advertisement is expired at `now`.
 * Exact by default; pass `{ maxSkewSecs }` for a clock tolerance.
 * @param {{ expires_at: number }} adv
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts]
 * @returns {boolean}
 */
export function isBleExpired(adv, now, opts) {
  if (!isPlainObject(adv) || !isUint32(adv.expires_at)) {
    throw new PerimeterError(ERROR_CODES.INVALID_BLE_FRAME, 'Invalid BLE advertisement object');
  }
  const skew = opts === undefined ? 0 : normalizeMaxSkewSecs(opts);
  return normalizeNow(now) > adv.expires_at + skew;
}

/**
 * Decode a BLE advertisement and check it is not expired at `now` with
 * clock tolerance (parity Rust `BleAdvertisement::decode_at`). Default
 * tolerance is the normative 120 s (I-17); throws `EXPIRED` beyond it.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} input
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts]
 */
export function decodeBleAdvertisementAt(input, now, opts) {
  const adv = decodeBleAdvertisement(input);
  validateBleAdvertisementAt(adv, now, opts);
  return adv;
}

/**
 * Validate a decoded advertisement's time window at `now` (parity Rust
 * `BleAdvertisement::validate_at`): not expired, and expiry at most
 * `MAX_SIGNAL_LIFETIME_SECS` in the future. Without the future bound, a
 * forged advertisement expiring in 2106 (u32 max) was accepted and could
 * hold scene blurring indefinitely on a caching sensor (persistent
 * visual DoS, attack pass 2026-12-14). Throws on violation.
 * @param {{ expires_at: number }} adv
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts]
 */
export function validateBleAdvertisementAt(adv, now, opts) {
  if (!isPlainObject(adv) || !isUint32(adv.expires_at)) {
    throw new PerimeterError(ERROR_CODES.INVALID_BLE_FRAME, 'Invalid BLE advertisement object');
  }
  const skew = normalizeMaxSkewSecs(opts);
  const t = normalizeNow(now);
  if (t > adv.expires_at + skew) {
    throw new PerimeterError(ERROR_CODES.EXPIRED, 'BLE advertisement expired');
  }
  if (adv.expires_at > t + MAX_SIGNAL_LIFETIME_SECS + skew) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      `BLE advertisement expires_at too far in the future (max now + ${MAX_SIGNAL_LIFETIME_SECS + skew}s)`
    );
  }
  return adv;
}

/**
 * Rotation window containing `now` (15 minutes, aligned on Unix epoch):
 * subject, ephemeral_id, MAC (via OS) and the presented window key all
 * rotate together at `windowEnd`. A signal issued in the window expires
 * at `windowEnd` so expiry does not correlate two windows.
 * @param {number} [now]
 * @returns {{ epoch: number, windowStart: number, windowEnd: number }}
 */
export function rotationWindow(now) {
  const t = normalizeNow(now);
  const epoch = Math.floor(t / EPHEMERAL_ID_ROTATION_SECS);
  return {
    epoch,
    windowStart: epoch * EPHEMERAL_ID_ROTATION_SECS,
    windowEnd: (epoch + 1) * EPHEMERAL_ID_ROTATION_SECS,
  };
}

function rotationInfo(now, activationNonce) {
  const { epoch } = rotationWindow(now);
  const nonce = activationNonce === undefined ? 0 : activationNonce;
  if (!Number.isSafeInteger(nonce) || nonce < 0) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'activationNonce must be a non-negative safe integer'
    );
  }
  const info = new Uint8Array(16);
  const view = new DataView(info.buffer);
  view.setBigUint64(0, BigInt(epoch), false);
  view.setBigUint64(8, BigInt(nonce), false);
  return info;
}

/**
 * Derive the 128-bit ephemeral `subject` (`ephemeral-<32 hex>`) for the
 * current rotation window from the device seed, byte-for-byte identical to
 * Rust `EphemeralIdRotator::subject_for_time`. The seed never leaves the
 * device; subjects from different windows/nonces are unlinkable.
 * @param {Uint8Array | string} deviceSeed 32 bytes
 * @param {number} [now]
 * @param {number} [activationNonce] bump on activation / flag change
 * @returns {string}
 */
export function deriveEphemeralSubject(deviceSeed, now, activationNonce) {
  const okm = hkdfSha256('PERIMETER-2-SUBJECT', deviceSeed, rotationInfo(now, activationNonce), 16);
  return `ephemeral-${bytesToHex(okm)}`;
}

/**
 * Derive the ephemeral_id for the current rotation window, identical to
 * Rust `EphemeralIdRotator::id_for_time`.
 * @param {Uint8Array | string} deviceSeed 32 bytes
 * @param {number} [now]
 * @param {number} [activationNonce]
 * @returns {number} u32
 */
export function deriveEphemeralId(deviceSeed, now, activationNonce) {
  const okm = hkdfSha256(
    'PERIMETER-2-EPHEMERAL-ID',
    deviceSeed,
    rotationInfo(now, activationNonce),
    4
  );
  return (okm[0] | (okm[1] << 8) | (okm[2] << 16) | (okm[3] << 24)) >>> 0;
}

/**
 * Derive the Ed25519 WINDOW key seed presented to sensors during the
 * current 15-minute window, identical to Rust
 * `EphemeralIdRotator::window_key_for_time`. Destroy it at rotation; the
 * device master seed is never presented. A window signature proves only
 * pseudonym continuity within the window.
 * @param {Uint8Array | string} deviceSeed 32 bytes
 * @param {number} [now]
 * @param {number} [activationNonce]
 * @returns {Uint8Array} 32-byte Ed25519 seed for this window only
 */
export function deriveWindowKeySeed(deviceSeed, now, activationNonce) {
  return hkdfSha256('PERIMETER-3-WINDOW-KEY', deviceSeed, rotationInfo(now, activationNonce), 32);
}
