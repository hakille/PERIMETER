/**
 * PERIMETER GATT Payload framing + ATT chunking/reassembly (docs/specs/SPEC-GATT.md §2.2, §6).
 *
 * Wire format:
 *   [0..2]  payload byte length, u16 little-endian (1..=510)
 *   [2..]   UTF-8 JSON (total frame <= 512 bytes)
 */

import { GATT_MAX_PAYLOAD_BYTES } from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import { toUint8Array, utf8Bytes, utf8DecodeStrict } from './crypto.js';
import { parseSignal, serializeSignal } from './signal.js';
import { parseReceipt, serializeReceipt } from './receipt.js';

/**
 * Frame a JSON string into a GATT payload: 2-byte u16 LE length + UTF-8 JSON.
 * Rejects empty payloads or payloads exceeding `GATT_MAX_PAYLOAD_BYTES` (512 bytes total).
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
 * Enforces exact length match, <= 512-byte ceiling, and fatal UTF-8 decoding.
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
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} bytes
 */
export function decodeGattSignal(bytes) {
  const json = decodeGattPayload(bytes);
  return parseSignal(json);
}

/**
 * Encode a PERIMETER-2 receipt (ReceiptV2 object or JSON string) into a GATT payload.
 * @param {string | Record<string, unknown>} receipt
 * @param {{ compact?: boolean }} [opts]
 * @returns {Uint8Array}
 */
export function encodeGattReceipt(receipt, opts = {}) {
  const json = typeof receipt === 'string' ? receipt : serializeReceipt(receipt, opts);
  return encodeGattPayload(json);
}

/**
 * Decode a GATT payload and strictly validate it as a PERIMETER-2 ReceiptV2.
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
