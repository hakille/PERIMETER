/**
 * Zero-dependency cryptography primitives for PERIMETER:
 * - Synchronous pure-JS SHA-256 (FIPS 180-4) with proper 64-bit bit-length encoding
 * - Synchronous HMAC-SHA-256 (RFC 2104 / RFC 4231)
 * - Spec-compliant UTF-8 encode/decode (unpaired surrogate -> U+FFFD, fatal decode)
 * - Constant-time comparison
 * - Async WebCrypto Ed25519 (RFC 8410 PKCS#8) with injectable custom provider and
 *   honest ED25519_NOT_AVAILABLE refusal when unavailable (docs/specs/SPEC-V2.md §4.5).
 */

import { ERROR_CODES, PerimeterError } from './errors.js';

const SHA256_K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

/** RFC 8410 PKCS#8 v1 prefix for a 32-byte raw Ed25519 seed (16 bytes). */
const ED25519_PKCS8_PREFIX = new Uint8Array([
  0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
  0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
]);

const HEX_CHARS = '0123456789abcdef';

/**
 * Pure-JS fallback UTF-8 encoder. Replaces unpaired UTF-16 surrogates with
 * U+FFFD (0xEF 0xBF 0xBD) to match WHATWG TextEncoder & Rust UTF-8 semantics.
 * @param {string} text
 * @returns {Uint8Array}
 */
export function utf8BytesFallback(text) {
  if (typeof text !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'utf8Bytes expects a string');
  }
  const out = [];
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (code < 0x80) {
      out.push(code);
    } else if (code < 0x800) {
      out.push(0xc0 | (code >> 6), 0x80 | (code & 0x3f));
    } else if (code >= 0xd800 && code <= 0xdbff) {
      if (i + 1 < text.length) {
        const next = text.charCodeAt(i + 1);
        if (next >= 0xdc00 && next <= 0xdfff) {
          const cp = 0x10000 + ((code - 0xd800) << 10) + (next - 0xdc00);
          out.push(
            0xf0 | (cp >> 18),
            0x80 | ((cp >> 12) & 0x3f),
            0x80 | ((cp >> 6) & 0x3f),
            0x80 | (cp & 0x3f)
          );
          i++;
          continue;
        }
      }
      // Unpaired high surrogate -> U+FFFD
      out.push(0xef, 0xbf, 0xbd);
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      // Unpaired low surrogate -> U+FFFD
      out.push(0xef, 0xbf, 0xbd);
    } else {
      out.push(
        0xe0 | (code >> 12),
        0x80 | ((code >> 6) & 0x3f),
        0x80 | (code & 0x3f)
      );
    }
  }
  return new Uint8Array(out);
}

/**
 * Encode a JS string as UTF-8 bytes.
 * @param {string} text
 * @returns {Uint8Array}
 */
export function utf8Bytes(text) {
  if (typeof text !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'utf8Bytes expects a string');
  }
  if (typeof TextEncoder !== 'undefined') {
    return new TextEncoder().encode(text);
  }
  return utf8BytesFallback(text);
}

/**
 * Strict (fatal) UTF-8 byte decoder. Rejects overlong sequences, UTF-16 surrogates,
 * code points > U+10FFFF, and truncated sequences.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} input
 * @returns {string}
 */
export function utf8DecodeStrict(input) {
  const bytes = toUint8Array(input, ERROR_CODES.INVALID_GATT_PAYLOAD);
  if (typeof TextDecoder !== 'undefined') {
    try {
      return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    } catch {
      throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Invalid UTF-8 byte sequence');
    }
  }
  let out = '';
  let i = 0;
  while (i < bytes.length) {
    const b0 = bytes[i++];
    if (b0 < 0x80) {
      out += String.fromCharCode(b0);
    } else if (b0 >= 0xc2 && b0 <= 0xdf) {
      if (i >= bytes.length) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Truncated 2-byte UTF-8 sequence');
      }
      const b1 = bytes[i++];
      if ((b1 & 0xc0) !== 0x80) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Invalid UTF-8 continuation byte');
      }
      out += String.fromCharCode(((b0 & 0x1f) << 6) | (b1 & 0x3f));
    } else if (b0 >= 0xe0 && b0 <= 0xef) {
      if (i + 1 >= bytes.length) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Truncated 3-byte UTF-8 sequence');
      }
      const b1 = bytes[i++];
      const b2 = bytes[i++];
      if ((b1 & 0xc0) !== 0x80 || (b2 & 0xc0) !== 0x80) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Invalid UTF-8 continuation byte');
      }
      if ((b0 === 0xe0 && b1 < 0xa0) || (b0 === 0xed && b1 >= 0xa0)) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Overlong or surrogate UTF-8 sequence');
      }
      out += String.fromCharCode(((b0 & 0x0f) << 12) | ((b1 & 0x3f) << 6) | (b2 & 0x3f));
    } else if (b0 >= 0xf0 && b0 <= 0xf4) {
      if (i + 2 >= bytes.length) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Truncated 4-byte UTF-8 sequence');
      }
      const b1 = bytes[i++];
      const b2 = bytes[i++];
      const b3 = bytes[i++];
      if ((b1 & 0xc0) !== 0x80 || (b2 & 0xc0) !== 0x80 || (b3 & 0xc0) !== 0x80) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Invalid UTF-8 continuation byte');
      }
      if ((b0 === 0xf0 && b1 < 0x90) || (b0 === 0xf4 && b1 > 0x8f)) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Out-of-range UTF-8 code point');
      }
      const cp = (((b0 & 0x07) << 18) | ((b1 & 0x3f) << 12) | ((b2 & 0x3f) << 6) | (b3 & 0x3f)) - 0x10000;
      out += String.fromCharCode(0xd800 + (cp >> 10), 0xdc00 + (cp & 0x3ff));
    } else {
      throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Invalid UTF-8 leading byte');
    }
  }
  return out;
}

/**
 * Convert bytes/string/buffer into a Uint8Array.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} input
 * @param {string} [errorCode]
 * @returns {Uint8Array}
 */
export function toUint8Array(input, errorCode = ERROR_CODES.INVALID_JSON) {
  if (typeof input === 'string') {
    return utf8Bytes(input);
  }
  if (input instanceof Uint8Array) {
    return input;
  }
  if (input instanceof ArrayBuffer) {
    return new Uint8Array(input);
  }
  if (ArrayBuffer.isView(input)) {
    return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
  }
  if (Array.isArray(input)) {
    const out = new Uint8Array(input.length);
    for (let i = 0; i < input.length; i++) {
      const v = input[i];
      if (typeof v !== 'number' || !Number.isInteger(v) || v < 0 || v > 255) {
        throw new PerimeterError(errorCode, `Invalid byte value at index ${i}`);
      }
      out[i] = v;
    }
    return out;
  }
  throw new PerimeterError(errorCode, 'Expected Uint8Array, ArrayBuffer, byte array, or string');
}

/**
 * Encode bytes as lowercase hex string.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} bytes
 * @returns {string}
 */
export function bytesToHex(bytes) {
  const arr = toUint8Array(bytes);
  let out = '';
  for (let i = 0; i < arr.length; i++) {
    const b = arr[i];
    out += HEX_CHARS[b >>> 4] + HEX_CHARS[b & 0x0f];
  }
  return out;
}

/**
 * Decode strict hex string to Uint8Array.
 * @param {string} hex
 * @param {number} [expectedByteLength]
 * @param {string} [errorCode]
 * @returns {Uint8Array}
 */
export function hexToBytes(hex, expectedByteLength, errorCode = ERROR_CODES.INVALID_KEY) {
  if (typeof hex !== 'string' || hex.length % 2 !== 0 || (hex.length > 0 && !/^[0-9a-fA-F]+$/.test(hex))) {
    throw new PerimeterError(errorCode, 'Invalid hex string');
  }
  const byteLen = hex.length / 2;
  if (expectedByteLength !== undefined && byteLen !== expectedByteLength) {
    throw new PerimeterError(
      errorCode,
      `Expected ${expectedByteLength} bytes (${expectedByteLength * 2} hex chars), got ${byteLen} bytes`
    );
  }
  const out = new Uint8Array(byteLen);
  for (let i = 0; i < byteLen; i++) {
    out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  }
  return out;
}

/**
 * Constant-time equality comparison for strings or byte arrays.
 * @param {string | Uint8Array | ArrayBufferView | number[]} a
 * @param {string | Uint8Array | ArrayBufferView | number[]} b
 * @returns {boolean}
 */
export function constantTimeEqual(a, b) {
  const ba = typeof a === 'string' ? utf8Bytes(a) : toUint8Array(a);
  const bb = typeof b === 'string' ? utf8Bytes(b) : toUint8Array(b);
  const maxLen = Math.max(ba.length, bb.length);
  let diff = ba.length ^ bb.length;
  for (let i = 0; i < maxLen; i++) {
    diff |= (ba[i] ?? 0) ^ (bb[i] ?? 0);
  }
  return diff === 0;
}

function rotr32(x, n) {
  return (x >>> n) | (x << (32 - n));
}

/**
 * Synchronous pure-JS SHA-256 returning a 32-byte Uint8Array.
 * Properly computes the 64-bit big-endian bit length (high 32 bits + low 32 bits).
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} input
 * @returns {Uint8Array}
 */
export function sha256Bytes(input) {
  const msg = toUint8Array(input);
  const byteLen = msg.length;
  // Total padded length: multiple of 64 bytes with 1 byte 0x80 + 8 bytes bit-length
  const totalLen = Math.ceil((byteLen + 9) / 64) * 64;
  const padded = new Uint8Array(totalLen);
  padded.set(msg, 0);
  padded[byteLen] = 0x80;

  // 64-bit big-endian bit length: bitLen = byteLen * 8
  // high 32 bits = floor(byteLen / 2^29) = floor(byteLen / 0x20000000)
  // low 32 bits  = (byteLen << 3) >>> 0
  const bitLenHi = Math.floor(byteLen / 0x20000000) >>> 0;
  const bitLenLo = (byteLen << 3) >>> 0;
  const lenOff = totalLen - 8;
  padded[lenOff] = (bitLenHi >>> 24) & 0xff;
  padded[lenOff + 1] = (bitLenHi >>> 16) & 0xff;
  padded[lenOff + 2] = (bitLenHi >>> 8) & 0xff;
  padded[lenOff + 3] = bitLenHi & 0xff;
  padded[lenOff + 4] = (bitLenLo >>> 24) & 0xff;
  padded[lenOff + 5] = (bitLenLo >>> 16) & 0xff;
  padded[lenOff + 6] = (bitLenLo >>> 8) & 0xff;
  padded[lenOff + 7] = bitLenLo & 0xff;

  let h0 = 0x6a09e667;
  let h1 = 0xbb67ae85;
  let h2 = 0x3c6ef372;
  let h3 = 0xa54ff53a;
  let h4 = 0x510e527f;
  let h5 = 0x9b05688c;
  let h6 = 0x1f83d9ab;
  let h7 = 0x5be0cd19;

  const w = new Uint32Array(64);

  for (let off = 0; off < totalLen; off += 64) {
    for (let i = 0; i < 16; i++) {
      const p = off + i * 4;
      w[i] = ((padded[p] << 24) | (padded[p + 1] << 16) | (padded[p + 2] << 8) | padded[p + 3]) >>> 0;
    }
    for (let i = 16; i < 64; i++) {
      const s0 = rotr32(w[i - 15], 7) ^ rotr32(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr32(w[i - 2], 17) ^ rotr32(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }

    let a = h0;
    let b = h1;
    let c = h2;
    let d = h3;
    let e = h4;
    let f = h5;
    let g = h6;
    let hh = h7;

    for (let i = 0; i < 64; i++) {
      const S1 = rotr32(e, 6) ^ rotr32(e, 11) ^ rotr32(e, 25);
      const ch = (e & f) ^ (~e & g);
      const t1 = (hh + S1 + ch + SHA256_K[i] + w[i]) >>> 0;
      const S0 = rotr32(a, 2) ^ rotr32(a, 13) ^ rotr32(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const t2 = (S0 + maj) >>> 0;

      hh = g;
      g = f;
      f = e;
      e = (d + t1) >>> 0;
      d = c;
      c = b;
      b = a;
      a = (t1 + t2) >>> 0;
    }

    h0 = (h0 + a) >>> 0;
    h1 = (h1 + b) >>> 0;
    h2 = (h2 + c) >>> 0;
    h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0;
    h5 = (h5 + f) >>> 0;
    h6 = (h6 + g) >>> 0;
    h7 = (h7 + hh) >>> 0;
  }

  const out = new Uint8Array(32);
  const state = [h0, h1, h2, h3, h4, h5, h6, h7];
  for (let i = 0; i < 8; i++) {
    const v = state[i];
    out[i * 4] = (v >>> 24) & 0xff;
    out[i * 4 + 1] = (v >>> 16) & 0xff;
    out[i * 4 + 2] = (v >>> 8) & 0xff;
    out[i * 4 + 3] = v & 0xff;
  }
  return out;
}

/**
 * Synchronous pure-JS SHA-256 returning a 64-char lowercase hex string.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} input
 * @returns {string}
 */
export function sha256Hex(input) {
  return bytesToHex(sha256Bytes(input));
}

/**
 * Synchronous pure-JS HMAC-SHA-256 (RFC 2104) returning a 32-byte Uint8Array.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} key
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} message
 * @returns {Uint8Array}
 */
export function hmacSha256Bytes(key, message) {
  const keyBytes = toUint8Array(key);
  const msgBytes = toUint8Array(message);
  const k = new Uint8Array(64);
  if (keyBytes.length > 64) {
    k.set(sha256Bytes(keyBytes), 0);
  } else {
    k.set(keyBytes, 0);
  }

  const inner = new Uint8Array(64 + msgBytes.length);
  const outer = new Uint8Array(64 + 32);
  for (let i = 0; i < 64; i++) {
    inner[i] = k[i] ^ 0x36;
    outer[i] = k[i] ^ 0x5c;
  }
  inner.set(msgBytes, 64);
  outer.set(sha256Bytes(inner), 64);
  return sha256Bytes(outer);
}

/**
 * Synchronous pure-JS HMAC-SHA-256 returning a 64-char lowercase hex string.
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} key
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} message
 * @returns {string}
 */
export function hmacSha256Hex(key, message) {
  return bytesToHex(hmacSha256Bytes(key, message));
}

/**
 * HKDF-SHA-256 (RFC 5869) extract+expand. Parity with Rust `hkdf_sha256`.
 * @param {Uint8Array | string} salt
 * @param {Uint8Array | string} ikm
 * @param {Uint8Array | string} info
 * @param {number} length output bytes (1..=8160)
 * @returns {Uint8Array}
 */
export function hkdfSha256(salt, ikm, info, length) {
  if (!Number.isSafeInteger(length) || length < 1 || length > 8160) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'HKDF length must be in 1..=8160');
  }
  const saltBytes = salt === null || salt === undefined ? new Uint8Array(32) : toUint8Array(salt);
  const prk = hmacSha256Bytes(saltBytes.length === 0 ? new Uint8Array(32) : saltBytes, toUint8Array(ikm));
  const infoBytes = toUint8Array(info);
  const out = new Uint8Array(length);
  let previous = new Uint8Array(0);
  let offset = 0;
  for (let counter = 1; offset < length; counter++) {
    const input = new Uint8Array(previous.length + infoBytes.length + 1);
    input.set(previous, 0);
    input.set(infoBytes, previous.length);
    input[input.length - 1] = counter;
    previous = hmacSha256Bytes(prk, input);
    const take = Math.min(32, length - offset);
    out.set(previous.subarray(0, take), offset);
    offset += take;
  }
  return out;
}

// ---------------------------------------------------------------------------
// Async WebCrypto Ed25519 (with custom provider injection + honest refusal)
// ---------------------------------------------------------------------------

/**
 * Pure-JS base64url decoder (no Node Buffer dependency).
 * @param {string} b64url
 * @returns {Uint8Array}
 */
function base64UrlToBytes(b64url) {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  let str = b64url.replace(/-/g, '+').replace(/_/g, '/');
  while (str.length % 4 !== 0) str += '=';
  const out = [];
  for (let i = 0; i < str.length; i += 4) {
    const c0 = alphabet.indexOf(str[i]);
    const c1 = alphabet.indexOf(str[i + 1]);
    const c2 = str[i + 2] === '=' ? -1 : alphabet.indexOf(str[i + 2]);
    const c3 = str[i + 3] === '=' ? -1 : alphabet.indexOf(str[i + 3]);
    if (c0 < 0 || c1 < 0 || (str[i + 2] !== '=' && c2 < 0) || (str[i + 3] !== '=' && c3 < 0)) {
      throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'Invalid base64url public key encoding');
    }
    const triple = (c0 << 18) | (c1 << 12) | ((c2 < 0 ? 0 : c2) << 6) | (c3 < 0 ? 0 : c3);
    out.push((triple >>> 16) & 0xff);
    if (c2 >= 0) out.push((triple >>> 8) & 0xff);
    if (c3 >= 0) out.push(triple & 0xff);
  }
  return new Uint8Array(out);
}

function normalizeEd25519Seed(secretKey) {
  if (typeof secretKey === 'string') {
    return hexToBytes(secretKey, 32, ERROR_CODES.INVALID_KEY);
  }
  const bytes = toUint8Array(secretKey, ERROR_CODES.INVALID_KEY);
  if (bytes.length !== 32) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      `Ed25519 secret key must be 32 bytes, got ${bytes.length}`
    );
  }
  return bytes;
}

function normalizeEd25519PublicKey(publicKey) {
  if (typeof publicKey === 'string') {
    return hexToBytes(publicKey, 32, ERROR_CODES.INVALID_KEY);
  }
  const bytes = toUint8Array(publicKey, ERROR_CODES.INVALID_KEY);
  if (bytes.length !== 32) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      `Ed25519 public key must be 32 bytes, got ${bytes.length}`
    );
  }
  return bytes;
}

function normalizeEd25519Signature(signature) {
  if (typeof signature === 'string') {
    return hexToBytes(signature, 64, ERROR_CODES.BAD_SIGNATURE);
  }
  const bytes = toUint8Array(signature, ERROR_CODES.BAD_SIGNATURE);
  if (bytes.length !== 64) {
    throw new PerimeterError(
      ERROR_CODES.BAD_SIGNATURE,
      `Ed25519 signature must be 64 bytes, got ${bytes.length}`
    );
  }
  return bytes;
}

function wrapEd25519Pkcs8(seedBytes) {
  const pkcs8 = new Uint8Array(48);
  pkcs8.set(ED25519_PKCS8_PREFIX, 0);
  pkcs8.set(seedBytes, 16);
  return pkcs8;
}

function getSubtle(opts) {
  if (opts && opts.subtle !== undefined) {
    return opts.subtle;
  }
  return typeof globalThis !== 'undefined' && globalThis.crypto ? globalThis.crypto.subtle : null;
}

let cachedWebCryptoEd25519Support = null;

/**
 * Probes whether Ed25519 is available via a custom provider or WebCrypto SubtleCrypto.
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean>}
 */
export async function isEd25519Supported(opts = {}) {
  if (opts && opts.provider !== undefined) {
    return Boolean(
      opts.provider &&
      typeof opts.provider.derivePublicKey === 'function' &&
      typeof opts.provider.sign === 'function' &&
      typeof opts.provider.verify === 'function'
    );
  }
  const subtle = getSubtle(opts);
  if (!subtle || typeof subtle.importKey !== 'function') {
    return false;
  }
  if (!opts || opts.subtle === undefined) {
    if (cachedWebCryptoEd25519Support !== null) {
      return cachedWebCryptoEd25519Support;
    }
  }
  try {
    const probeSeed = new Uint8Array(32).fill(1);
    const key = await subtle.importKey('pkcs8', wrapEd25519Pkcs8(probeSeed), { name: 'Ed25519' }, true, ['sign']);
    const jwk = await subtle.exportKey('jwk', key);
    const supported = Boolean(jwk && typeof jwk.x === 'string');
    if (!opts || opts.subtle === undefined) {
      cachedWebCryptoEd25519Support = supported;
    }
    return supported;
  } catch {
    if (!opts || opts.subtle === undefined) {
      cachedWebCryptoEd25519Support = false;
    }
    return false;
  }
}

function isUnsupportedCryptoError(err) {
  if (!err) return false;
  if (err.name === 'NotSupportedError' || err.code === 'ERR_CRYPTO_INVALID_KEY_OBJECT_TYPE') {
    return true;
  }
  const msg = String(err.message || '');
  return /unrecognized|not supported|unsupported|ed25519/i.test(msg);
}

/**
 * Derive a 64-char lowercase hex Ed25519 public key from a 32-byte seed (or 64-char hex seed).
 * Refuses honestly with ED25519_NOT_AVAILABLE when Ed25519 is unavailable.
 * @param {Uint8Array | string} secretKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<string>}
 */
export async function deriveEd25519PublicKey(secretKey, opts = {}) {
  const seed = normalizeEd25519Seed(secretKey);
  if (opts && opts.provider !== undefined) {
    if (!opts.provider || typeof opts.provider.derivePublicKey !== 'function') {
      throw new PerimeterError(
        ERROR_CODES.ED25519_NOT_AVAILABLE,
        'Ed25519 is not available (provider disabled or incomplete)'
      );
    }
    const pub = await opts.provider.derivePublicKey(seed);
    return bytesToHex(normalizeEd25519PublicKey(pub));
  }
  const subtle = getSubtle(opts);
  if (!subtle) {
    throw new PerimeterError(
      ERROR_CODES.ED25519_NOT_AVAILABLE,
      'Ed25519 is not available: WebCrypto SubtleCrypto is unavailable in this environment'
    );
  }
  try {
    const key = await subtle.importKey('pkcs8', wrapEd25519Pkcs8(seed), { name: 'Ed25519' }, true, ['sign']);
    const jwk = await subtle.exportKey('jwk', key);
    if (!jwk || typeof jwk.x !== 'string') {
      throw new PerimeterError(ERROR_CODES.ED25519_NOT_AVAILABLE, 'WebCrypto Ed25519 JWK export did not include public key x');
    }
    const pubBytes = base64UrlToBytes(jwk.x);
    if (pubBytes.length !== 32) {
      throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'Derived Ed25519 public key is not 32 bytes');
    }
    return bytesToHex(pubBytes);
  } catch (err) {
    if (err instanceof PerimeterError) throw err;
    throw new PerimeterError(
      ERROR_CODES.ED25519_NOT_AVAILABLE,
      `Ed25519 is not available in WebCrypto: ${err && err.message ? err.message : String(err)}`
    );
  }
}

/**
 * Sign arbitrary message bytes/string with a 32-byte Ed25519 seed.
 * Returns a 128-char lowercase hex signature (64 bytes).
 * @param {string | Uint8Array | ArrayBufferView | number[]} message
 * @param {Uint8Array | string} secretKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<string>}
 */
export async function signEd25519(message, secretKey, opts = {}) {
  const msgBytes = toUint8Array(message);
  const seed = normalizeEd25519Seed(secretKey);
  if (opts && opts.provider !== undefined) {
    if (!opts.provider || typeof opts.provider.sign !== 'function') {
      throw new PerimeterError(
        ERROR_CODES.ED25519_NOT_AVAILABLE,
        'Ed25519 is not available (provider disabled or incomplete)'
      );
    }
    const sig = await opts.provider.sign(msgBytes, seed);
    return bytesToHex(normalizeEd25519Signature(sig));
  }
  const subtle = getSubtle(opts);
  if (!subtle) {
    throw new PerimeterError(
      ERROR_CODES.ED25519_NOT_AVAILABLE,
      'Ed25519 is not available: WebCrypto SubtleCrypto is unavailable in this environment'
    );
  }
  try {
    const key = await subtle.importKey('pkcs8', wrapEd25519Pkcs8(seed), { name: 'Ed25519' }, false, ['sign']);
    const sigBuf = await subtle.sign('Ed25519', key, msgBytes);
    return bytesToHex(new Uint8Array(sigBuf));
  } catch (err) {
    if (err instanceof PerimeterError) throw err;
    throw new PerimeterError(
      ERROR_CODES.ED25519_NOT_AVAILABLE,
      `Ed25519 signing failed or is unavailable: ${err && err.message ? err.message : String(err)}`
    );
  }
}

/**
 * Verify an Ed25519 signature over arbitrary message bytes/string.
 * Refuses honestly with ED25519_NOT_AVAILABLE when Ed25519 is unavailable.
 * @param {string | Uint8Array | ArrayBufferView | number[]} message
 * @param {Uint8Array | string} publicKey
 * @param {Uint8Array | string} signature
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean>}
 */
export async function verifyEd25519(message, publicKey, signature, opts = {}) {
  const msgBytes = toUint8Array(message);
  const pubBytes = normalizeEd25519PublicKey(publicKey);
  const sigBytes = normalizeEd25519Signature(signature);
  if (opts && opts.provider !== undefined) {
    if (!opts.provider || typeof opts.provider.verify !== 'function') {
      throw new PerimeterError(
        ERROR_CODES.ED25519_NOT_AVAILABLE,
        'Ed25519 is not available (provider disabled or incomplete)'
      );
    }
    return Boolean(await opts.provider.verify(msgBytes, pubBytes, sigBytes));
  }
  const subtle = getSubtle(opts);
  if (!subtle) {
    throw new PerimeterError(
      ERROR_CODES.ED25519_NOT_AVAILABLE,
      'Ed25519 is not available: WebCrypto SubtleCrypto is unavailable in this environment'
    );
  }
  let key;
  try {
    key = await subtle.importKey('raw', pubBytes, { name: 'Ed25519' }, false, ['verify']);
  } catch (err) {
    if (isUnsupportedCryptoError(err)) {
      throw new PerimeterError(
        ERROR_CODES.ED25519_NOT_AVAILABLE,
        `Ed25519 is not available in WebCrypto: ${err && err.message ? err.message : String(err)}`
      );
    }
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      `Invalid Ed25519 public key: ${err && err.message ? err.message : String(err)}`
    );
  }
  try {
    return Boolean(await subtle.verify('Ed25519', key, sigBytes, msgBytes));
  } catch (err) {
    if (isUnsupportedCryptoError(err)) {
      throw new PerimeterError(
        ERROR_CODES.ED25519_NOT_AVAILABLE,
        `Ed25519 is not available in WebCrypto: ${err && err.message ? err.message : String(err)}`
      );
    }
    return false;
  }
}
