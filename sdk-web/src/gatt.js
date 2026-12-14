/**
 * PERIMETER GATT Payload framing + ATT chunking/reassembly (docs/specs/SPEC-GATT.md §2.2, §6).
 *
 * Wire format:
 *   [0..2]  payload byte length, u16 little-endian (1..=510)
 *   [2..]   UTF-8 JSON (total frame <= 770 bytes)
 */

import {
  GATT_MAX_PAYLOAD_BYTES,
  GATT_RATE_LIMIT_GLOBAL,
  GATT_RATE_LIMIT_MAX_PEERS,
  GATT_RATE_LIMIT_PER_PEER,
  GATT_RATE_LIMIT_WINDOW_SECS,
} from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import { toUint8Array, utf8Bytes, utf8DecodeStrict } from './crypto.js';
import { parseSignal, serializeSignal, validateSignalAt } from './signal.js';
import { parseReceipt, serializeReceipt } from './receipt.js';

/**
 * Frame a JSON string into a GATT payload: 2-byte u16 LE length + UTF-8 JSON.
 * Rejects empty payloads or payloads exceeding `GATT_MAX_PAYLOAD_BYTES` (770 bytes total).
 * @param {string} json
 * @returns {Uint8Array}
 */
export function encodeGattPayload(json) {
  if (typeof json !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'GATT payload must be a JSON string');
  }
  const body = utf8Bytes(json);
  if (body.length === 0) {
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'GATT payload cannot be empty');
  }
  if (body.length + 2 > GATT_MAX_PAYLOAD_BYTES) {
    throw new PerimeterError(
      ERROR_CODES.PAYLOAD_TOO_LARGE,
      `GATT payload too large: ${body.length + 2} bytes (max ${GATT_MAX_PAYLOAD_BYTES})`
    );
  }
  const out = new Uint8Array(body.length + 2);
  out[0] = body.length & 0xff;
  out[1] = (body.length >>> 8) & 0xff;
  out.set(body, 2);
  return out;
}

/**
 * Decode a framed GATT payload back into its UTF-8 JSON string.
 * Enforces exact length match, <= 770-byte ceiling, and fatal UTF-8 decoding.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} input
 * @returns {string}
 */
export function decodeGattPayload(input) {
  const bytes = toUint8Array(input, ERROR_CODES.INVALID_GATT_PAYLOAD);
  if (bytes.length < 2) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_GATT_PAYLOAD,
      'GATT payload too short: expected 2-byte u16 LE length header'
    );
  }
  const declared = bytes[0] | (bytes[1] << 8);
  if (declared === 0) {
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'GATT payload declared length is 0');
  }
  if (declared + 2 > GATT_MAX_PAYLOAD_BYTES) {
    throw new PerimeterError(
      ERROR_CODES.PAYLOAD_TOO_LARGE,
      `GATT declared payload too large: ${declared + 2} bytes (max ${GATT_MAX_PAYLOAD_BYTES})`
    );
  }
  if (bytes.length !== declared + 2) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_GATT_PAYLOAD,
      `GATT payload length mismatch: declared ${declared} bytes, received ${bytes.length - 2}`
    );
  }
  return utf8DecodeStrict(bytes.subarray(2));
}

/**
 * Encode a PERIMETER signal (Signal object or JSON string) into a GATT payload.
 * @param {string | Record<string, unknown>} signal
 * @param {{ compact?: boolean }} [opts]
 * @returns {Uint8Array}
 */
export function encodeGattSignal(signal, opts = {}) {
  const json = typeof signal === 'string' ? signal : serializeSignal(signal, opts);
  return encodeGattPayload(json);
}

/**
 * Decode a GATT payload and strictly validate it as a PERIMETER-1/2 Signal.
 * With `{ now }`, also validate the validity window at `now` with clock
 * tolerance (default normative 120 s, I-17; parity Rust
 * `decode_gatt_signal_at`).
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} bytes
 * @param {{ now?: number, maxSkewSecs?: number }} [opts]
 */
export function decodeGattSignal(bytes, opts) {
  const json = decodeGattPayload(bytes);
  const signal = parseSignal(json);
  if (opts && opts.now !== undefined) {
    validateSignalAt(signal, opts.now, opts);
  }
  return signal;
}

/**
 * Encode a graduated PERIMETER-3 receipt (object or JSON string) into a GATT payload.
 * @param {string | Record<string, unknown>} receipt
 * @param {{ compact?: boolean }} [opts]
 * @returns {Uint8Array}
 */
export function encodeGattReceipt(receipt, opts = {}) {
  const json = typeof receipt === 'string' ? receipt : serializeReceipt(receipt, opts);
  return encodeGattPayload(json);
}

/**
 * Decode a GATT payload and strictly validate it as a graduated PERIMETER-3 receipt.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} bytes
 */
export function decodeGattReceipt(bytes) {
  const json = decodeGattPayload(bytes);
  return parseReceipt(json);
}

/**
 * Split a GATT payload into BLE ATT packets respecting the negotiated ATT_MTU
 * (usable payload per packet = `mtu - 3`; default MTU 23 => 20 bytes per chunk).
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} payload
 * @param {number} [mtu]
 * @returns {Uint8Array[]}
 */
export function chunkAttPayload(payload, mtu = 23) {
  const bytes = toUint8Array(payload, ERROR_CODES.INVALID_GATT_PAYLOAD);
  if (typeof mtu !== 'number' || !Number.isInteger(mtu) || mtu < 4) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_GATT_PAYLOAD,
      'ATT MTU must be an integer >= 4 (BLE minimum is 23)'
    );
  }
  const chunkSize = mtu - 3;
  if (bytes.length === 0) return [];
  const chunks = [];
  for (let off = 0; off < bytes.length; off += chunkSize) {
    chunks.push(bytes.slice(off, Math.min(off + chunkSize, bytes.length)));
  }
  return chunks;
}

/**
 * Reassemble BLE ATT chunks into a single Uint8Array, enforcing a maximum byte limit.
 * @param {Array<Uint8Array | ArrayBuffer | ArrayBufferView | number[]>} chunks
 * @param {number} [maxBytes]
 * @returns {Uint8Array}
 */
export function reassembleAttChunks(chunks, maxBytes = GATT_MAX_PAYLOAD_BYTES) {
  if (!Array.isArray(chunks)) {
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'ATT chunks must be an array');
  }
  if (typeof maxBytes !== 'number' || !Number.isInteger(maxBytes) || maxBytes < 1) {
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'maxBytes must be a positive integer');
  }
  const normalized = [];
  let total = 0;
  for (let i = 0; i < chunks.length; i++) {
    const part = toUint8Array(chunks[i], ERROR_CODES.INVALID_GATT_PAYLOAD);
    total += part.length;
    if (total > maxBytes) {
      throw new PerimeterError(
        ERROR_CODES.PAYLOAD_TOO_LARGE,
        `Reassembled ATT payload exceeds maximum ${maxBytes} bytes`
      );
    }
    normalized.push(part);
  }
  const out = new Uint8Array(total);
  let offset = 0;
  for (const part of normalized) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
}

/**
 * GATT session rate limiter (SPEC-GATT.md §3, issue #15; parity Rust
 * `GattRateLimiter`). Sliding window: at most
 * `GATT_RATE_LIMIT_PER_PEER` (1) session per peer per
 * `GATT_RATE_LIMIT_WINDOW_SECS` (60 s), and at most
 * `GATT_RATE_LIMIT_GLOBAL` (30) session starts per window across all
 * peers — rotating ephemeral_ids cannot bypass the global bound.
 * Peer keys are forgotten when the window passes; no stable identifier
 * is retained beyond it. Refusal is safe: protection comes from the
 * advertisement (blur), not from connecting.
 * @returns {{ tryAcquire: (peerKey: number|string, now: number) => { ok: boolean, retryAfterSecs: number }, trackedPeers: (now: number) => number }}
 */
export function createGattRateLimiter() {
  /** @type {Map<number|string, number[]>} */
  const peers = new Map();
  /** @type {number[]} */
  let globalStarts = [];
  function prune(now) {
    const cutoff = now - GATT_RATE_LIMIT_WINDOW_SECS;
    globalStarts = globalStarts.filter((t) => t > cutoff);
    for (const [key, starts] of peers) {
      const kept = starts.filter((t) => t > cutoff);
      if (kept.length === 0) peers.delete(key);
      else peers.set(key, kept);
    }
  }
  return {
    tryAcquire(peerKey, now) {
      const t = Math.floor(now);
      prune(t);
      const starts = peers.get(peerKey);
      if (starts && starts.length >= GATT_RATE_LIMIT_PER_PEER) {
        return { ok: false, retryAfterSecs: Math.max(1, Math.min(...starts) + GATT_RATE_LIMIT_WINDOW_SECS - t) };
      }
      if (!starts && peers.size >= GATT_RATE_LIMIT_MAX_PEERS) {
        return { ok: false, retryAfterSecs: GATT_RATE_LIMIT_WINDOW_SECS };
      }
      if (globalStarts.length >= GATT_RATE_LIMIT_GLOBAL) {
        return { ok: false, retryAfterSecs: Math.max(1, Math.min(...globalStarts) + GATT_RATE_LIMIT_WINDOW_SECS - t) };
      }
      if (starts) starts.push(t);
      else peers.set(peerKey, [t]);
      globalStarts.push(t);
      return { ok: true, retryAfterSecs: 0 };
    },
    trackedPeers(now) {
      prune(Math.floor(now));
      return peers.size;
    },
  };
}
