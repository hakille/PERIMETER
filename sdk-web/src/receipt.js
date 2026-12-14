/**
 * PERIMETER-2 Receipt parsing, serialization, building, Ed25519 place signing,
 * 5+1 check verification, Merkle root computation, and multi-receipt chain audit.
 *
 * Parity with Rust `ReceiptV2` / `ReceiptCheck` (`crates/perimeter-core/src/lib.rs`),
 * `docs/specs/SPEC-V2.md` §5, and `docs/guides/VERIFY.md`.
 */

import { PAIRING_MODE_SCENE, VERSION_V2 } from './constants.js';
import { parseJsonStrict } from './json.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  constantTimeEqual,
  sha256Hex,
  signEd25519,
  verifyEd25519,
} from './crypto.js';
import {
  GENESIS_PREV_HASH_HEX,
  buildMerkleTree,
  computeChainedEntryHash,
} from './merkle.js';
import {
  isCanonicalToken,
  isHexString,
  isPlainObject,
  isUint32,
  isUnsignedSafeInt,
  normalizeNow,
  oldKeyStillVerifiable,
  parseSignal,
  signalHash,
} from './signal.js';
import { utf8Bytes } from './crypto.js';

/**
 * Strictly parse and validate a PERIMETER-2 receipt (JSON string or plain object).
 * Blocks `undefined === undefined`, negative numbers, floats, u32 overflow/wraparound,
 * `null -> 0` timestamp coercion, invalid hex, and canonical delimiter injection.
 * @param {string | Record<string, unknown>} input
 */
export function parseReceipt(input) {
  let obj;
  if (typeof input === 'string') {
    obj = parseJsonStrict(input);
  } else {
    obj = input;
  }
  if (!isPlainObject(obj)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid receipt: expected JSON object');
  }

  if (obj.version === undefined || obj.version === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: version');
  }
  if (obj.version !== VERSION_V2) {
    throw new PerimeterError(
      ERROR_CODES.UNSUPPORTED_VERSION,
      `Unsupported receipt version: ${String(obj.version)}`
    );
  }

  // pairing: absent (legacy receipt) reads as "scene", the only v1 mode.
  // Any other value — including "person" — is rejected: per-person
  // protection does not exist in v1 and must never be claimed.
  if (
    obj.pairing !== undefined &&
    obj.pairing !== null &&
    obj.pairing !== PAIRING_MODE_SCENE
  ) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid pairing: must be "scene" in v1 (no per-person mode)'
    );
  }

  for (const field of ['cameras_seen', 'honoured', 'stored']) {
    if (obj[field] === undefined || obj[field] === null) {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, `Missing required field: ${field}`);
    }
    if (!isUint32(obj[field])) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid ${field}: expected unsigned 32-bit integer (0..=4294967295)`
      );
    }
  }

  if (obj.timestamp === undefined || obj.timestamp === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: timestamp');
  }
  if (!isUnsignedSafeInt(obj.timestamp)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid timestamp: expected non-negative safe integer'
    );
  }

  if (obj.signal_hash === undefined || obj.signal_hash === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: signal_hash');
  }
  if (!isHexString(obj.signal_hash, 64)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid signal_hash: expected 64 hex characters (SHA-256)'
    );
  }

  let placeId = null;
  if (obj.place_id !== undefined && obj.place_id !== null) {
    if (typeof obj.place_id !== 'string') {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid place_id: expected string or null');
    }
    if (!isCanonicalToken(obj.place_id)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_CANONICAL_FIELD,
        'Invalid place_id: must match ^[a-z0-9][a-z0-9-]{0,63}$'
      );
    }
    placeId = obj.place_id;
  }

  let cameraSignature = null;
  if (obj.camera_signature !== undefined && obj.camera_signature !== null) {
    if (!isHexString(obj.camera_signature, 128)) {
      throw new PerimeterError(
        ERROR_CODES.BAD_SIGNATURE,
        'Invalid camera_signature: expected 128 hex characters (Ed25519 signature)'
      );
    }
    cameraSignature = obj.camera_signature.toLowerCase();
  }

  return {
    version: VERSION_V2,
    pairing: PAIRING_MODE_SCENE,
    cameras_seen: obj.cameras_seen,
    honoured: obj.honoured,
    stored: obj.stored,
    timestamp: obj.timestamp,
    place_id: placeId,
    signal_hash: obj.signal_hash.toLowerCase(),
    camera_signature: cameraSignature,
  };
}

/**
 * Deterministic JSON serializer matching Rust `ReceiptV2::to_json()` key order.
 * Pass `{ compact: true }` to omit optional `null` fields.
 * @param {string | Record<string, unknown>} receipt
 * @param {{ compact?: boolean }} [opts]
 * @returns {string}
 */
export function serializeReceipt(receipt, opts = {}) {
  const r = parseReceipt(receipt);
  const compact = Boolean(opts && opts.compact);
  const out = {
    version: r.version,
    pairing: r.pairing,
    cameras_seen: r.cameras_seen,
    honoured: r.honoured,
    stored: r.stored,
    timestamp: r.timestamp,
  };
  if (!compact || r.place_id !== null) out.place_id = r.place_id;
  out.signal_hash = r.signal_hash;
  if (!compact || r.camera_signature !== null) out.camera_signature = r.camera_signature;
  return JSON.stringify(out);
}

/**
 * Build a strictly validated PERIMETER-2 receipt for a signal.
 * Never includes faces, names, locations, MAC addresses, or ephemeral IDs.
 * @param {string | Record<string, unknown>} signal
 * @param {{
 *   camerasSeen?: number,
 *   cameras_seen?: number,
 *   honoured?: number,
 *   stored?: number,
 *   timestamp?: number,
 *   placeId?: string | null,
 *   place_id?: string | null,
 *   signalHash?: string,
 *   signal_hash?: string,
 *   cameraSignature?: string | null,
 *   camera_signature?: string | null
 * }} [opts]
 */
export function buildReceipt(signal, opts = {}) {
  const s = parseSignal(signal);
  const o = opts || {};
  const rawTimestamp = o.timestamp !== undefined ? o.timestamp : normalizeNow(undefined);
  const candidate = {
    version: VERSION_V2,
    pairing: PAIRING_MODE_SCENE,
    cameras_seen: o.camerasSeen !== undefined ? o.camerasSeen : (o.cameras_seen !== undefined ? o.cameras_seen : 0),
    honoured: o.honoured !== undefined ? o.honoured : 0,
    stored: o.stored !== undefined ? o.stored : 0,
    timestamp: typeof rawTimestamp === 'number' && Number.isFinite(rawTimestamp) && rawTimestamp >= 0
      ? Math.floor(rawTimestamp)
      : rawTimestamp,
    place_id: o.placeId !== undefined ? o.placeId : (o.place_id !== undefined ? o.place_id : null),
    signal_hash: o.signalHash !== undefined ? o.signalHash : (o.signal_hash !== undefined ? o.signal_hash : signalHash(s)),
    camera_signature: o.cameraSignature !== undefined
      ? o.cameraSignature
      : (o.camera_signature !== undefined ? o.camera_signature : null),
  };
  return parseReceipt(candidate);
}

/**
 * Legacy canonical string — kept only to read old vectors, no longer
 * signed or verified. The signed form is `receiptCanonicalV3`.
 * @param {string | Record<string, unknown>} receipt
 * @returns {string}
 */
export function receiptCanonicalString(receipt) {
  const r = parseReceipt(receipt);
  return (
    `PERIMETER-2-RECEIPT|${r.cameras_seen}|${r.honoured}|${r.stored}|` +
    `${r.timestamp}|${r.place_id !== null ? r.place_id : ''}|${r.signal_hash}`
  );
}

/**
 * Canonical v3 bytes of a receipt — the ONLY signed form since the
 * 2026-12-14 hardening, byte-for-byte identical to Rust
 * `ReceiptV2::receipt_canonical_v3()`: domain `PERIMETER-3-RECEIPT\0`,
 * pairing, big-endian counters/timestamp, length-prefixed place_id and
 * signal_hash. No separator collision is possible.
 * @param {string | Record<string, unknown>} receipt
 * @returns {Uint8Array}
 */
export function receiptCanonicalV3(receipt) {
  const r = parseReceipt(receipt);
  const parts = [utf8Bytes('PERIMETER-3-RECEIPT\0'), utf8Bytes(r.pairing), new Uint8Array([0])];
  const pushU32 = (value) => {
    const out = new Uint8Array(4);
    new DataView(out.buffer).setUint32(0, value, false);
    parts.push(out);
  };
  const pushU64 = (value) => {
    const out = new Uint8Array(8);
    new DataView(out.buffer).setBigUint64(0, BigInt(value), false);
    parts.push(out);
  };
  const pushLp = (value) => {
    const bytes = utf8Bytes(value);
    pushU32(bytes.length);
    parts.push(bytes);
  };
  pushU32(r.cameras_seen);
  pushU32(r.honoured);
  pushU32(r.stored);
  pushU64(r.timestamp);
  if (r.place_id === null) {
    parts.push(new Uint8Array([0]));
  } else {
    parts.push(new Uint8Array([1]));
    pushLp(r.place_id);
  }
  pushLp(r.signal_hash);
  const total = parts.reduce((acc, part) => acc + part.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const part of parts) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
}

/**
 * Synchronously verify a PERIMETER-2 receipt against its signal (5 checks of `docs/guides/VERIFY.md`).
 * Strictly validates both receipt and signal schemas (including JSON string inputs).
 * `camera_signature_valid` is always `null` here; use `verifyReceiptSigned` for the 6th Ed25519 check.
 * @param {string | Record<string, unknown>} receipt
 * @param {string | Record<string, unknown>} signal
 * @param {number} [now]
 */
export function verifyReceipt(receipt, signal, now) {
  const r = parseReceipt(receipt);
  const s = parseSignal(signal);
  const t = normalizeNow(now);

  const checks = {
    signal_hash_matches: constantTimeEqual(r.signal_hash, signalHash(s)),
    signal_valid_at_receipt: r.timestamp >= s.issued_at && r.timestamp <= s.expires_at,
    stored_is_zero: r.stored === 0,
    honoured_all_seen: r.cameras_seen > 0 && r.honoured === r.cameras_seen,
    timestamp_not_in_future: r.timestamp <= t,
    camera_signature_valid: null,
  };

  const ok =
    checks.signal_hash_matches &&
    checks.signal_valid_at_receipt &&
    checks.stored_is_zero &&
    checks.honoured_all_seen &&
    checks.timestamp_not_in_future;

  return {
    checks,
    ok,
    fullyVerifiedWithSignature: false,
  };
}

/**
 * Sign a PERIMETER-2 receipt with the place's Ed25519 secret key (32-byte seed or 64-hex).
 * Returns a new signed receipt with `camera_signature` populated.
 * @param {string | Record<string, unknown>} receipt
 * @param {Uint8Array | string} secretKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 */
export async function signReceiptEd25519(receipt, secretKey, opts = {}) {
  const r = parseReceipt(receipt);
  const sigHex = await signEd25519(receiptCanonicalV3(r), secretKey, opts);
  return {
    ...r,
    camera_signature: sigHex,
  };
}

/**
 * Verify a receipt's Ed25519 `camera_signature` against a place's public key.
 * Returns `null` if unsigned, `true` if valid, `false` if tampered or wrong key.
 * Throws `ED25519_NOT_AVAILABLE` if Ed25519 crypto is unavailable (matching Rust).
 * @param {string | Record<string, unknown>} receipt
 * @param {Uint8Array | string} placePublicKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean | null>}
 */
export async function verifyReceiptSignature(receipt, placePublicKey, opts = {}) {
  const r = parseReceipt(receipt);
  if (r.camera_signature === null) {
    return null;
  }
  return verifyEd25519(receiptCanonicalV3(r), placePublicKey, r.camera_signature, opts);
}

/**
 * Full 6-check async receipt verification: 5 synchronous `verifyReceipt` checks
 * PLUS Ed25519 place signature verification (`camera_signature_valid`).
 * Parity with Rust `verify_receipt_v2_signed`: if Ed25519 is unavailable,
 * `camera_signature_valid` remains `null` (neither falsely `true` nor `false`).
 * @param {string | Record<string, unknown>} receipt
 * @param {string | Record<string, unknown>} signal
 * @param {Uint8Array | string} placePublicKey
 * @param {number} [now]
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 */
export async function verifyReceiptSigned(receipt, signal, placePublicKey, now, opts = {}) {
  const base = verifyReceipt(receipt, signal, now);
  let sigValid = null;
  try {
    sigValid = await verifyReceiptSignature(receipt, placePublicKey, opts);
  } catch (err) {
    if (err instanceof PerimeterError && err.code === ERROR_CODES.ED25519_NOT_AVAILABLE) {
      sigValid = null;
    } else {
      throw err;
    }
  }
  const checks = {
    ...base.checks,
    camera_signature_valid: sigValid,
  };
  return {
    checks,
    // A present-but-invalid signature is never displayed "ok".
    ok: base.ok && sigValid !== false,
    fullyVerifiedWithSignature: base.ok && sigValid === true,
  };
}

/**
 * Compute the deterministic domain-separated SHA-256 Merkle root over an ordered
 * list of PERIMETER-2 receipts with 100% bit-for-bit parity with Rust
 * `ReceiptChain::merkle_root()` (`crates/perimeter-core/src/receipt.rs`):
 * - Empty list: `sha256Hex('')` (backwards-compatible sentinel)
 * - Entry `i`: `computeChainedEntryHash(i, prevHash, receipts[i])` starting from 32 zero bytes
 * - Leaf: `SHA-256("PERIMETER-MERKLE-LEAF\0" || entryHash)`
 * - Node: `SHA-256("PERIMETER-MERKLE-NODE\0" || left || right)` (duplicating trailing node on odd levels)
 *
 * @param {Array<string | Record<string, unknown>>} receipts
 * @returns {string} 64-char lowercase hex Merkle root
 */
export function computeReceiptMerkleRoot(receipts) {
  if (!Array.isArray(receipts)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'computeReceiptMerkleRoot expects an array');
  }
  if (receipts.length === 0) {
    return sha256Hex('');
  }

  let prevHash = GENESIS_PREV_HASH_HEX;
  const entryHashes = [];
  for (let i = 0; i < receipts.length; i++) {
    const entryHash = computeChainedEntryHash(i, prevHash, receipts[i]);
    entryHashes.push(entryHash);
    prevHash = entryHash;
  }

  return buildMerkleTree(entryHashes).root;
}

/**
 * Audit a multi-receipt session chain against a signal:
 * - Verifies all 5 checks per receipt
 * - Verifies Ed25519 signatures against current & rotated place keys (7-day grace window)
 * - Detects replayed/duplicate receipts
 * - Verifies monotonic non-decreasing timestamps
 * - Computes deterministic Merkle root over the session receipts
 *
 * @param {Array<string | Record<string, unknown>>} receipts
 * @param {string | Record<string, unknown>} signal
 * @param {{
 *   now?: number,
 *   placeKeys?: Array<string | { publicKey: string, rotatedAt?: number | null }>,
 *   requireSignatures?: boolean,
 *   provider?: object | null,
 *   subtle?: SubtleCrypto | null
 * }} [opts]
 */
export async function verifyReceiptChain(receipts, signal, opts = {}) {
  if (!Array.isArray(receipts)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'verifyReceiptChain expects an array of receipts');
  }
  const s = parseSignal(signal);
  const t = normalizeNow(opts.now);
  const requireSignatures = Boolean(opts.requireSignatures);
  const cryptoOpts = { provider: opts.provider, subtle: opts.subtle };
  if (opts.provider === undefined) delete cryptoOpts.provider;
  if (opts.subtle === undefined) delete cryptoOpts.subtle;

  const keyEntries = Array.isArray(opts.placeKeys)
    ? opts.placeKeys.map((entry) => {
        if (typeof entry === 'string') {
          return { publicKey: entry, rotatedAt: null };
        }
        if (isPlainObject(entry) && typeof entry.publicKey === 'string') {
          return {
            publicKey: entry.publicKey,
            rotatedAt: entry.rotatedAt !== undefined && entry.rotatedAt !== null ? entry.rotatedAt : null,
          };
        }
        throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'Invalid placeKeys entry');
      })
    : [];

  const parsedReceipts = receipts.map((r) => parseReceipt(r));
  const seenCanon = new Map();
  const replays = [];
  const results = [];
  let monotonicTimestamps = true;
  let totalCamerasSeen = 0;
  let totalHonoured = 0;
  let totalStored = 0;

  for (let i = 0; i < parsedReceipts.length; i++) {
    const r = parsedReceipts[i];
    const canon = Array.from(receiptCanonicalV3(r)).join(',');

    if (seenCanon.has(canon)) {
      replays.push({ index: i, duplicateOf: seenCanon.get(canon) });
    } else {
      seenCanon.set(canon, i);
    }

    if (i > 0 && r.timestamp < parsedReceipts[i - 1].timestamp) {
      monotonicTimestamps = false;
    }

    totalCamerasSeen += r.cameras_seen;
    totalHonoured += r.honoured;
    totalStored += r.stored;

    const base = verifyReceipt(r, s, t);
    let sigValid = null;
    let matchedKey = null;

    if (r.camera_signature !== null && keyEntries.length > 0) {
      let attemptedKey = false;
      let ed25519Unavailable = false;
      for (const k of keyEntries) {
        if (k.rotatedAt !== null) {
          // Enforce 7-day grace window at both audit time and receipt timestamp
          if (!oldKeyStillVerifiable(k.rotatedAt, t) || !oldKeyStillVerifiable(k.rotatedAt, r.timestamp)) {
            continue;
          }
        }
        attemptedKey = true;
        try {
          const valid = await verifyReceiptSignature(r, k.publicKey, cryptoOpts);
          if (valid === true) {
            sigValid = true;
            matchedKey = k.publicKey.toLowerCase();
            break;
          }
        } catch (err) {
          if (err instanceof PerimeterError && err.code === ERROR_CODES.ED25519_NOT_AVAILABLE) {
            ed25519Unavailable = true;
            break;
          }
          throw err;
        }
      }
      if (sigValid !== true && !ed25519Unavailable) {
        // Signature was present; either no eligible key matched or all eligible keys failed
        sigValid = attemptedKey ? false : false;
      }
    }

    const checks = {
      ...base.checks,
      camera_signature_valid: sigValid,
    };
    const fullyVerifiedWithSignature = base.ok && sigValid === true;
    results.push({
      index: i,
      checks,
      ok: base.ok && sigValid !== false,
      fullyVerifiedWithSignature,
      matchedKey,
    });
  }

  const noReplays = replays.length === 0;
  const allChecksOk = results.length > 0 && results.every((r) => r.ok);
  const allSignedVerified = results.length > 0 && results.every((r) => r.fullyVerifiedWithSignature);
  const ok = allChecksOk && noReplays && (!requireSignatures || allSignedVerified);
  const merkleRoot = computeReceiptMerkleRoot(parsedReceipts);

  return {
    ok,
    allSignedVerified,
    noReplays,
    monotonicTimestamps,
    merkleRoot,
    totals: {
      camerasSeen: totalCamerasSeen,
      honoured: totalHonoured,
      stored: totalStored,
    },
    replays,
    results,
  };
}
