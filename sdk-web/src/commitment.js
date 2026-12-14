/**
 * Unlinkable Salted Presence Commitments & Epoch Nullifiers (v0.7.0).
 *
 * 100% bit-for-bit parity with Rust `crates/perimeter-core/src/commitment.rs`:
 * - `commitment = SHA-256("PERIMETER-COMMIT-V1\0" || salt_32_bytes
 *      || u32_be(utf8(signal_hash_hex).len) || utf8(signal_hash_hex)
 *      || u32_be(utf8(place_id).len) || utf8(place_id)
 *      || u64_be(timestamp))`
 * - `nullifier  = SHA-256("PERIMETER-NULLIFIER-V1\0" || salt_32_bytes
 *      || u64_be(floor(timestamp / 900)))`
 *
 * The resulting commitment object reveals neither `saltHex`, `signalHash`, nor `placeId`,
 * preventing cross-location correlation while enabling selective opening verification.
 */

import { COMMITMENT_VERSION, EPHEMERAL_ID_ROTATION_SECS } from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  bytesToHex,
  constantTimeEqual,
  hexToBytes,
  sha256Hex,
  toUint8Array,
  utf8Bytes,
} from './crypto.js';
import { isPlainObject, isUnsignedSafeInt } from './signal.js';
import { parseJsonStrict } from './json.js';

const COMMIT_DOMAIN = utf8Bytes('PERIMETER-COMMIT-V1\0');
const NULLIFIER_DOMAIN = utf8Bytes('PERIMETER-NULLIFIER-V1\0');

function commitWriteU32Be(buf, offset, value) {
  buf[offset] = (value >>> 24) & 0xff;
  buf[offset + 1] = (value >>> 16) & 0xff;
  buf[offset + 2] = (value >>> 8) & 0xff;
  buf[offset + 3] = value & 0xff;
}

function commitWriteU64Be(buf, offset, value) {
  const v = BigInt(value);
  buf[offset] = Number((v >> 56n) & 0xffn);
  buf[offset + 1] = Number((v >> 48n) & 0xffn);
  buf[offset + 2] = Number((v >> 40n) & 0xffn);
  buf[offset + 3] = Number((v >> 32n) & 0xffn);
  buf[offset + 4] = Number((v >> 24n) & 0xffn);
  buf[offset + 5] = Number((v >> 16n) & 0xffn);
  buf[offset + 6] = Number((v >> 8n) & 0xffn);
  buf[offset + 7] = Number(v & 0xffn);
}

function commitNormalizeSalt(saltHex) {
  if (typeof saltHex === 'string') {
    return hexToBytes(saltHex, 32, ERROR_CODES.INVALID_KEY);
  }
  const bytes = toUint8Array(saltHex, ERROR_CODES.INVALID_KEY);
  if (bytes.length !== 32) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      `Commitment salt must be exactly 32 bytes (64 hex chars), got ${bytes.length} bytes`
    );
  }
  return bytes;
}

/**
 * Generate a cryptographically random 32-byte salt encoded as 64 lowercase hex characters.
 * Uses CSPRNG (`crypto.getRandomValues`) — never `Math.random()`.
 *
 * @returns {string} 64-char lowercase hex salt
 */
export function randomSaltHex() {
  if (
    typeof globalThis === 'undefined' ||
    !globalThis.crypto ||
    typeof globalThis.crypto.getRandomValues !== 'function'
  ) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      'CSPRNG (crypto.getRandomValues) is unavailable for salt generation'
    );
  }
  const bytes = new Uint8Array(32);
  globalThis.crypto.getRandomValues(bytes);
  return bytesToHex(bytes);
}

/**
 * Create an unlinkable salted presence commitment and 15-minute epoch nullifier.
 * Never includes `saltHex`, `signalHash`, or `placeId` in the returned object.
 *
 * @param {{
 *   saltHex?: string | Uint8Array,
 *   salt_hex?: string | Uint8Array,
 *   signalHash?: string,
 *   signal_hash?: string,
 *   placeId?: string,
 *   place_id?: string,
 *   timestamp: number
 * }} params
 * @returns {{
 *   version: 'PERIMETER-COMMIT-V1',
 *   commitment: string,
 *   nullifier: string,
 *   epoch: number,
 *   timestamp: number
 * }}
 */
export function createPresenceCommitment(params) {
  if (!isPlainObject(params)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'createPresenceCommitment expects an options object'
    );
  }

  const rawSalt = params.saltHex !== undefined ? params.saltHex : params.salt_hex;
  if (rawSalt === undefined || rawSalt === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: saltHex');
  }
  const saltBytes = commitNormalizeSalt(rawSalt);

  const signalHashStr =
    params.signalHash !== undefined ? params.signalHash : params.signal_hash;
  if (typeof signalHashStr !== 'string' || signalHashStr.length === 0) {
    throw new PerimeterError(
      ERROR_CODES.MISSING_FIELD,
      'Missing or invalid required field: signalHash (expected non-empty string)'
    );
  }

  const placeIdStr =
    params.placeId !== undefined
      ? params.placeId
      : params.place_id !== undefined
        ? params.place_id
        : '';
  if (typeof placeIdStr !== 'string') {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid placeId: expected string'
    );
  }

  const timestamp = params.timestamp;
  if (!isUnsignedSafeInt(timestamp)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid timestamp: expected non-negative safe integer Unix seconds'
    );
  }

  const sigHashBytes = utf8Bytes(signalHashStr);
  const placeIdBytes = utf8Bytes(placeIdStr);

  // commitment = SHA-256("PERIMETER-COMMIT-V1\0" || salt_32
  //   || u32_be(signal_hash.len) || signal_hash
  //   || u32_be(place_id.len) || place_id
  //   || u64_be(timestamp))
  const commitLen =
    COMMIT_DOMAIN.length + 32 + 4 + sigHashBytes.length + 4 + placeIdBytes.length + 8;
  const commitBuf = new Uint8Array(commitLen);
  let off = 0;
  commitBuf.set(COMMIT_DOMAIN, off);
  off += COMMIT_DOMAIN.length;
  commitBuf.set(saltBytes, off);
  off += 32;
  commitWriteU32Be(commitBuf, off, sigHashBytes.length);
  off += 4;
  commitBuf.set(sigHashBytes, off);
  off += sigHashBytes.length;
  commitWriteU32Be(commitBuf, off, placeIdBytes.length);
  off += 4;
  commitBuf.set(placeIdBytes, off);
  off += placeIdBytes.length;
  commitWriteU64Be(commitBuf, off, timestamp);

  const commitment = sha256Hex(commitBuf);

  // nullifier = SHA-256("PERIMETER-NULLIFIER-V1\0" || salt_32 || u64_be(floor(timestamp / 900)))
  const epoch = Math.floor(timestamp / EPHEMERAL_ID_ROTATION_SECS);
  const nullifierBuf = new Uint8Array(NULLIFIER_DOMAIN.length + 32 + 8);
  nullifierBuf.set(NULLIFIER_DOMAIN, 0);
  nullifierBuf.set(saltBytes, NULLIFIER_DOMAIN.length);
  commitWriteU64Be(nullifierBuf, NULLIFIER_DOMAIN.length + 32, epoch);

  const nullifier = sha256Hex(nullifierBuf);

  return {
    version: COMMITMENT_VERSION,
    commitment,
    nullifier,
    epoch,
    epoch_15m: epoch,
    timestamp,
  };
}

/**
 * Verify a presence commitment against a revealed opening using constant-time
 * comparison on BOTH `commitment` and `nullifier`.
 * Accepts either a commitment object or a JSON string serialized by Rust `PresenceCommitment::to_json()`.
 *
 * @param {string | {
 *   commitment: string,
 *   nullifier: string,
 *   epoch?: number,
 *   epoch_15m?: number,
 *   timestamp?: number
 * }} commitmentObj
 * @param {{
 *   saltHex?: string | Uint8Array,
 *   salt_hex?: string | Uint8Array,
 *   signalHash?: string,
 *   signal_hash?: string,
 *   placeId?: string,
 *   place_id?: string,
 *   timestamp: number
 * }} opening
 * @returns {boolean}
 */
export function verifyPresenceCommitment(commitmentObj, opening) {
  let target = commitmentObj;
  if (typeof target === 'string') {
    try {
      target = parseJsonStrict(target);
    } catch (e) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid commitment JSON: ${e.message}`
      );
    }
  }
  if (!isPlainObject(target)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'verifyPresenceCommitment expects commitmentObj to be a plain object or JSON string'
    );
  }
  if (!isPlainObject(opening)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'verifyPresenceCommitment expects opening to be a plain object'
    );
  }
  if (
    typeof target.commitment !== 'string' ||
    typeof target.nullifier !== 'string'
  ) {
    return false;
  }

  let expected;
  try {
    expected = createPresenceCommitment(opening);
  } catch {
    return false;
  }

  const commitOk = constantTimeEqual(
    target.commitment.toLowerCase(),
    expected.commitment
  );
  const nullifierOk = constantTimeEqual(
    target.nullifier.toLowerCase(),
    expected.nullifier
  );
  const epochOk =
    (target.epoch === undefined || target.epoch === expected.epoch) &&
    (target.epoch_15m === undefined || target.epoch_15m === expected.epoch);
  const tsOk =
    target.timestamp === undefined || target.timestamp === expected.timestamp;

  // Non-short-circuiting combination so timing does not leak which hash failed
  return Boolean((commitOk ? 1 : 0) & (nullifierOk ? 1 : 0) & (epochOk ? 1 : 0) & (tsOk ? 1 : 0));
}
