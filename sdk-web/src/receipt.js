/**
 * PERIMETER-2 Receipt parsing, serialization, building, Ed25519 place signing,
 * 5+1 check verification, Merkle root computation, and multi-receipt chain audit.
 *
 * Parity with Rust `ReceiptV2` / `ReceiptCheck` (`crates/perimeter-core/src/lib.rs`),
 * `docs/specs/SPEC-V2.md` §5, and `docs/guides/VERIFY.md`.
 */

import { VERSION_V2 } from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  bytesToHex,
  constantTimeEqual,
  sha256Bytes,
  sha256Hex,
  signEd25519,
  utf8Bytes,
  verifyEd25519,
} from './crypto.js';
import {
  FORBIDDEN_CANONICAL_RE,
  isHexString,
  isPlainObject,
  isUint32,
  isUnsignedSafeInt,
  normalizeNow,
  oldKeyStillVerifiable,
  parseSignal,
  signalHash,
} from './signal.js';

/**
 * Strictly parse and validate a PERIMETER-2 receipt (JSON string or plain object).
 * Blocks `undefined === undefined`, negative numbers, floats, u32 overflow/wraparound,
 * `null -> 0` timestamp coercion, invalid hex, and canonical delimiter injection.
 * @param {string | Record<string, unknown>} input
 */
export function parseReceipt(input) {
  let obj;
  if (typeof input === 'string') {
    try {
      obj = JSON.parse(input);
    } catch (e) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid receipt JSON: ${e.message}`);
    }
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
    if (FORBIDDEN_CANONICAL_RE.test(obj.place_id)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_CANONICAL_FIELD,
        'Invalid place_id: contains forbidden canonical delimiter (|, :, ,) or ASCII control character'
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
 * Canonical string signed by a place's Ed25519 key (docs/specs/SPEC-V2.md §5.1).
 * Byte-for-byte identical to Rust `ReceiptV2::receipt_canonical_string()`.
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
    signal_valid_at_receipt: r.timestamp <= s.expires_at,
    stored_is_zero: r.stored === 0,
    honoured_all_seen: r.honoured === r.cameras_seen,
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
  const sigHex = await signEd25519(receiptCanonicalString(r), secretKey, opts);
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
  return verifyEd25519(receiptCanonicalString(r), placePublicKey, r.camera_signature, opts);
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
    ok: base.ok,
    fullyVerifiedWithSignature: base.ok && sigValid === true,
  };
}

/**
 * Compute a deterministic RFC 6962-style domain-separated SHA-256 Merkle root over
 * an ordered list of PERIMETER-2 receipts:
 * - Empty list: `sha256Hex('')`
 * - Leaf: `sha256(0x00 || utf8(receiptCanonicalString(r)))`
 * - Node: `sha256(0x01 || left || right)` (duplicating the last node on odd levels)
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

  let level = receipts.map((item) => {
    const canonBytes = utf8Bytes(receiptCanonicalString(item));
    const leafInput = new Uint8Array(1 + canonBytes.length);
    leafInput[0] = 0x00;
    leafInput.set(canonBytes, 1);
    return sha256Bytes(leafInput);
  });

  while (level.length > 1) {
    const next = [];
    for (let i = 0; i < level.length; i += 2) {
      const left = level[i];
      const right = i + 1 < level.length ? level[i + 1] : left;
      const nodeInput = new Uint8Array(1 + 32 + 32);
      nodeInput[0] = 0x01;
      nodeInput.set(left, 1);
      nodeInput.set(right, 33);
      next.push(sha256Bytes(nodeInput));
    }
    level = next;
  }

  return bytesToHex(level[0]);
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
    const canon = receiptCanonicalString(r);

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
      ok: base.ok,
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
