/**
 * Graduated PERIMETER-3 receipt parsing, serialization, building,
 * Ed25519 place signing, per-flag verification, Merkle root
 * computation, and multi-receipt chain audit. Each flag declares
 * its own status (`flags_honoured`): no global "protected" boolean.
 *
 * Parity with Rust `ReceiptV2` / `ReceiptCheck` (`crates/perimeter-core/src/lib.rs`),
 * `docs/specs/SPEC-V2.md` §5, and `docs/guides/VERIFY.md`.
 */

import { KNOWN_FLAGS, MAX_RECEIPT_JSON_BYTES, PAIRING_MODE_SCENE, RECEIPT_VERSION } from './constants.js';
import {
  defaultFlagsHonoured,
  flagHonourStatusCode,
  flagsHonouredConsistent,
  parseFlagsHonoured,
  requestedFlagsAllHonoured,
} from './flags.js';
import { parseJsonStrictDetailed } from './json.js';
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
  allowsAuthenticatedAnyScopeVerified,
  normalizeMaxSkewSecs,
  normalizeNow,
  oldKeyStillVerifiable,
  parseSignal,
  rejectFloatLiteral,
  signalHash,
} from './signal.js';
import { utf8Bytes } from './crypto.js';

/**
 * Strictly parse and validate a graduated PERIMETER-3 receipt (JSON string or plain object).
 * The old PERIMETER-2 receipt without `flags_honoured` is rejected
 * (unsupported version), never read as honoured.
 * Blocks `undefined === undefined`, negative numbers, floats, u32 overflow/wraparound,
 * `null -> 0` timestamp coercion, invalid hex, and canonical delimiter injection.
 * @param {string | Record<string, unknown>} input
 */
export function parseReceipt(input) {
  let obj;
  let floatPaths = [];
  if (typeof input === 'string') {
    if (utf8Bytes(input).length > MAX_RECEIPT_JSON_BYTES) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Receipt JSON exceeds ${MAX_RECEIPT_JSON_BYTES} bytes (any transport)`
      );
    }
    const detailed = parseJsonStrictDetailed(input);
    obj = detailed.value;
    floatPaths = detailed.floatPaths;
  } else {
    obj = input;
  }
  for (const field of ['cameras_seen', 'honoured', 'stored', 'timestamp']) {
    rejectFloatLiteral(floatPaths, field, field);
  }
  if (!isPlainObject(obj)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid receipt: expected JSON object');
  }

  if (obj.version === undefined || obj.version === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: version');
  }
  if (typeof obj.version !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid version: expected string');
  }
  if (obj.version !== RECEIPT_VERSION) {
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

  // Graduated per-flag declaration: mandatory, exactly 4 flags,
  // closed statuses, exempted only on no-face/no-voice.
  const flagsHonoured = parseFlagsHonoured(obj.flags_honoured);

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

  // I-17 declarations: absent/null (legacy receipt) reads as the honest
  // defaults clock:"untrusted" / place_key:"unverified" — never silently
  // trusted/verified. Any other value is rejected, never interpreted.
  let clock = 'untrusted';
  if (obj.clock !== undefined && obj.clock !== null) {
    if (obj.clock !== 'trusted' && obj.clock !== 'untrusted') {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid clock: must be "trusted" or "untrusted"'
      );
    }
    clock = obj.clock;
  }
  let placeKey = 'unverified';
  if (obj.place_key !== undefined && obj.place_key !== null) {
    if (obj.place_key !== 'verified' && obj.place_key !== 'unverified') {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid place_key: must be "verified" or "unverified"'
      );
    }
    placeKey = obj.place_key;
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
    version: RECEIPT_VERSION,
    pairing: PAIRING_MODE_SCENE,
    cameras_seen: obj.cameras_seen,
    honoured: obj.honoured,
    stored: obj.stored,
    flags_honoured: flagsHonoured,
    timestamp: obj.timestamp,
    place_id: placeId,
    signal_hash: obj.signal_hash.toLowerCase(),
    camera_signature: cameraSignature,
    clock,
    place_key: placeKey,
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
    // Always explicit, canonical flag order (parity Rust to_json):
    // graduation is never omitted, even in compact mode.
    flags_honoured: {
      'no-face': r.flags_honoured['no-face'],
      'no-voice': r.flags_honoured['no-voice'],
      'no-identify': r.flags_honoured['no-identify'],
      'no-retain': r.flags_honoured['no-retain'],
    },
    timestamp: r.timestamp,
  };
  if (!compact || r.place_id !== null) out.place_id = r.place_id;
  out.signal_hash = r.signal_hash;
  if (!compact || r.camera_signature !== null) out.camera_signature = r.camera_signature;
  // Declarations always explicit (parity Rust `ReceiptV2::to_json`):
  // a reader must never have to guess whether silence meant trusted.
  out.clock = r.clock;
  out.place_key = r.place_key;
  return JSON.stringify(out);
}

/**
 * Build a strictly validated graduated PERIMETER-3 receipt for a signal.
 * Never includes faces, names, locations, MAC addresses, or ephemeral IDs.
 * `flagsHonoured` defaults to every requested flag `honoured` (the
 * declaration of a sensor applying the whole request); pass a
 * partial object to declare individual statuses, e.g.
 * `{ 'no-retain': 'not-honoured' }` or `{ 'no-face': 'exempted' }`.
 * Unknown keys/statuses are rejected by strict parsing.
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
 *   camera_signature?: string | null,
 *   flagsHonoured?: Record<string, string>,
 *   flags_honoured?: Record<string, string>,
 *   clock?: 'trusted' | 'untrusted',
 *   placeKey?: 'verified' | 'unverified',
 *   place_key?: 'verified' | 'unverified'
 * }} [opts]
 */
export function buildReceipt(signal, opts = {}) {
  const s = parseSignal(signal);
  const o = opts || {};
  const rawTimestamp = o.timestamp !== undefined ? o.timestamp : normalizeNow(undefined);
  const flagsOverride =
    o.flagsHonoured !== undefined ? o.flagsHonoured : o.flags_honoured;
  const candidate = {
    version: RECEIPT_VERSION,
    pairing: PAIRING_MODE_SCENE,
    cameras_seen: o.camerasSeen !== undefined ? o.camerasSeen : (o.cameras_seen !== undefined ? o.cameras_seen : 0),
    honoured: o.honoured !== undefined ? o.honoured : 0,
    stored: o.stored !== undefined ? o.stored : 0,
    flags_honoured: {
      ...defaultFlagsHonoured(s.flags),
      ...(flagsOverride && typeof flagsOverride === 'object' ? flagsOverride : {}),
    },
    timestamp: typeof rawTimestamp === 'number' && Number.isFinite(rawTimestamp) && rawTimestamp >= 0
      ? Math.floor(rawTimestamp)
      : rawTimestamp,
    place_id: o.placeId !== undefined ? o.placeId : (o.place_id !== undefined ? o.place_id : null),
    signal_hash: o.signalHash !== undefined ? o.signalHash : (o.signal_hash !== undefined ? o.signal_hash : signalHash(s)),
    camera_signature: o.cameraSignature !== undefined
      ? o.cameraSignature
      : (o.camera_signature !== undefined ? o.camera_signature : null),
    // Honest defaults: only declare trusted/verified when the caller
    // actually has a synchronised clock / verified place key.
    clock: o.clock !== undefined ? o.clock : 'untrusted',
    place_key: o.placeKey !== undefined ? o.placeKey : (o.place_key !== undefined ? o.place_key : 'unverified'),
  };
  return parseReceipt(candidate);
}

/**
 * Legacy canonical string — kept only to read old vectors, no longer
 * signed or verified. The signed form is `receiptCanonicalV4`.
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
 * Canonical v4 bytes of a graduated receipt — the ONLY signed form
 * since the 2026-12-14 graduation, byte-for-byte identical to Rust
 * `ReceiptV2::receipt_canonical_v4()`: domain
 * `PERIMETER-4-RECEIPT\0`, pairing, big-endian counters/timestamp,
 * length-prefixed place_id/signal_hash/clock/place_key, then the 4
 * per-flag status bytes in fixed order
 * (no-face/no-voice/no-identify/no-retain;
 * 0=not-requested, 1=honoured, 2=not-honoured, 3=exempted).
 * Flipping a status after signing invalidates the place signature
 * and the chain entry. No separator collision is possible.
 * @param {string | Record<string, unknown>} receipt
 * @returns {Uint8Array}
 */
export function receiptCanonicalV4(receipt) {
  return receiptCanonicalInner(receipt, 'PERIMETER-4-RECEIPT\0', true);
}

/**
 * Canonical v3 bytes — LEGACY, pre-graduation (no per-flag
 * statuses): kept only to read/diagnose old vectors, never signed
 * or verified. Accepting it in verification would let a signed
 * receipt be stripped of its graduation and still verify.
 * @param {string | Record<string, unknown>} receipt
 * @returns {Uint8Array}
 */
export function receiptCanonicalV3(receipt) {
  return receiptCanonicalInner(receipt, 'PERIMETER-3-RECEIPT\0', false);
}

function receiptCanonicalInner(receipt, domain, graded) {
  const r = parseReceipt(receipt);
  const parts = [utf8Bytes(domain), utf8Bytes(r.pairing), new Uint8Array([0])];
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
  // I-17 declarations bound into the signed form (parity Rust):
  // flipping untrusted->trusted or unverified->verified after
  // signing invalidates the place signature and the chain entry.
  pushLp(r.clock);
  pushLp(r.place_key);
  if (graded) {
    // Per-flag statuses bound into the signed form, fixed order.
    parts.push(
      new Uint8Array(KNOWN_FLAGS.map((name) => flagHonourStatusCode(r.flags_honoured[name])))
    );
  }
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
 * Synchronously verify a graduated PERIMETER-3 receipt against its
 * signal (checks of `docs/guides/VERIFY.md`, per-flag honour
 * included: one requested flag declared `not-honoured` refuses
 * `ok` and is named in `warnings`).
 * Strictly validates both receipt and signal schemas (including JSON string inputs).
 * `camera_signature_valid` is always `null` here; use `verifyReceiptSigned` for the 6th Ed25519 check.
 * @param {string | Record<string, unknown>} receipt
 * @param {string | Record<string, unknown>} signal
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts] clock tolerance, default the
 *   normative 120 s (I-17); pass `{ maxSkewSecs: 0 }` for an exact check.
 */
export function verifyReceipt(receipt, signal, now, opts) {
  const r = parseReceipt(receipt);
  const s = parseSignal(signal);
  const t = normalizeNow(now);
  const skew = normalizeMaxSkewSecs(opts);

  const checks = {
    signal_hash_matches: constantTimeEqual(r.signal_hash, signalHash(s)),
    signal_valid_at_receipt:
      r.timestamp + skew >= s.issued_at && r.timestamp <= s.expires_at + skew,
    stored_is_zero: r.stored === 0,
    honoured_all_seen: r.cameras_seen > 0 && r.honoured === r.cameras_seen,
    timestamp_not_in_future: r.timestamp <= t + skew,
    // Graduated per-flag checks (parity Rust ReceiptCheck): statuses
    // consistent with the bound signal, and every requested flag
    // honoured. Without a place key an `exempted` declaration is
    // never counted as honour; `verifyReceiptSigned` verifies it.
    flags_consistent_with_signal: flagsHonouredConsistent(r.flags_honoured, s.flags),
    requested_flags_honoured: requestedFlagsAllHonoured(r.flags_honoured, s.flags, false),
    exemptions_verified: null,
    camera_signature_valid: null,
  };

  const ok =
    checks.signal_hash_matches &&
    checks.signal_valid_at_receipt &&
    checks.stored_is_zero &&
    checks.honoured_all_seen &&
    checks.timestamp_not_in_future &&
    checks.flags_consistent_with_signal &&
    checks.requested_flags_honoured;

  return {
    checks,
    ok,
    fullyVerifiedWithSignature: false,
    // I-17: declarations surfaced, never silently passed. An offline
    // sensor may legitimately emit untrusted/unverified, but the
    // verifier must display it even when `ok` is true.
    declarations: { clock: r.clock, place_key: r.place_key },
    flags_honoured: r.flags_honoured,
    warnings: receiptWarnings(r, s),
  };
}

/**
 * Warning codes for a parsed receipt: I-17 declarations plus
 * graduated per-flag warnings. Declared non-honour is named flag by
 * flag (`no-retain-not-honoured` distinctly — it is the flag that
 * preserves or destroys evidence). Pass the bound `signal` to also
 * surface status/signal inconsistency.
 */
export function receiptWarnings(receipt, signal) {
  const r = parseReceipt(receipt);
  const warnings = [];
  if (r.clock === 'untrusted') warnings.push('clock-untrusted');
  if (r.place_key === 'unverified') warnings.push('place-key-unverified');
  for (const name of KNOWN_FLAGS) {
    if (r.flags_honoured[name] === 'not-honoured') {
      warnings.push(`${name}-not-honoured`);
    }
  }
  if (KNOWN_FLAGS.some((name) => r.flags_honoured[name] === 'exempted')) {
    warnings.push('exemption-unverified');
  }
  if (signal !== undefined && signal !== null) {
    const s = parseSignal(signal);
    if (!flagsHonouredConsistent(r.flags_honoured, s.flags)) {
      warnings.push('flags-inconsistent-with-signal');
    }
  }
  return warnings;
}

/**
 * Sign a graduated PERIMETER-3 receipt with the place's Ed25519 secret key (32-byte seed or 64-hex).
 * Returns a new signed receipt with `camera_signature` populated.
 * @param {string | Record<string, unknown>} receipt
 * @param {Uint8Array | string} secretKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 */
export async function signReceiptEd25519(receipt, secretKey, opts = {}) {
  const r = parseReceipt(receipt);
  const sigHex = await signEd25519(receiptCanonicalV4(r), secretKey, opts);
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
  return verifyEd25519(receiptCanonicalV4(r), placePublicKey, r.camera_signature, opts);
}

/**
 * Full async receipt verification: synchronous `verifyReceipt`
 * checks PLUS Ed25519 place signature verification
 * (`camera_signature_valid`) and, when a flag declares `exempted`,
 * exemption verification (`exemptions_verified`): valid place
 * signature (proof of possession) AND an authenticated `allow`
 * naming that key on a verified signal, at the receipt timestamp.
 * The `scope` is never copied into the receipt.
 * Parity with Rust `verify_receipt_v2_signed`: if Ed25519 is unavailable,
 * `camera_signature_valid` remains `null` (neither falsely `true` nor `false`).
 * @param {string | Record<string, unknown>} receipt
 * @param {string | Record<string, unknown>} signal
 * @param {Uint8Array | string} placePublicKey
 * @param {number} [now]
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 */
export async function verifyReceiptSigned(receipt, signal, placePublicKey, now, opts = {}) {
  const base = verifyReceipt(receipt, signal, now, opts);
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
  const r = parseReceipt(receipt);
  const s = parseSignal(signal);
  let exemptionsVerified = null;
  let requestedFlagsHonoured = base.checks.requested_flags_honoured;
  let warnings = base.warnings;
  if (KNOWN_FLAGS.some((name) => r.flags_honoured[name] === 'exempted')) {
    exemptionsVerified =
      sigValid === true &&
      (await allowsAuthenticatedAnyScopeVerified(s, placePublicKey, r.timestamp, opts));
    requestedFlagsHonoured = requestedFlagsAllHonoured(
      r.flags_honoured,
      s.flags,
      exemptionsVerified
    );
    if (exemptionsVerified) {
      warnings = warnings.filter((w) => w !== 'exemption-unverified');
    }
  }
  const checks = {
    ...base.checks,
    requested_flags_honoured: requestedFlagsHonoured,
    exemptions_verified: exemptionsVerified,
    camera_signature_valid: sigValid,
  };
  const ok =
    base.checks.signal_hash_matches &&
    base.checks.signal_valid_at_receipt &&
    base.checks.stored_is_zero &&
    base.checks.honoured_all_seen &&
    base.checks.timestamp_not_in_future &&
    base.checks.flags_consistent_with_signal &&
    requestedFlagsHonoured &&
    sigValid !== false;
  return {
    checks,
    // A present-but-invalid signature is never displayed "ok".
    ok,
    fullyVerifiedWithSignature: ok && sigValid === true,
    declarations: base.declarations,
    flags_honoured: base.flags_honoured,
    warnings,
  };
}

/**
 * Compute the deterministic domain-separated SHA-256 Merkle root over an ordered
 * list of graduated PERIMETER-3 receipts with 100% bit-for-bit parity with Rust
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
 *   maxSkewSecs?: number,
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
    const canon = Array.from(receiptCanonicalV4(r)).join(',');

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

    const base = verifyReceipt(r, s, t, { maxSkewSecs: opts.maxSkewSecs });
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

    // Graduated exemption inside a chain: verified only with a
    // matched place signature + authenticated allow naming that key.
    let exemptionsVerified = null;
    let requestedFlagsHonoured = base.checks.requested_flags_honoured;
    let warnings = base.warnings;
    if (KNOWN_FLAGS.some((name) => r.flags_honoured[name] === 'exempted')) {
      exemptionsVerified =
        sigValid === true &&
        matchedKey !== null &&
        (await allowsAuthenticatedAnyScopeVerified(s, matchedKey, r.timestamp, cryptoOpts));
      requestedFlagsHonoured = requestedFlagsAllHonoured(
        r.flags_honoured,
        s.flags,
        exemptionsVerified
      );
      if (exemptionsVerified) {
        warnings = warnings.filter((w) => w !== 'exemption-unverified');
      }
    }
    const checks = {
      ...base.checks,
      requested_flags_honoured: requestedFlagsHonoured,
      exemptions_verified: exemptionsVerified,
      camera_signature_valid: sigValid,
    };
    const entryOk =
      base.checks.signal_hash_matches &&
      base.checks.signal_valid_at_receipt &&
      base.checks.stored_is_zero &&
      base.checks.honoured_all_seen &&
      base.checks.timestamp_not_in_future &&
      base.checks.flags_consistent_with_signal &&
      requestedFlagsHonoured &&
      sigValid !== false;
    const fullyVerifiedWithSignature = entryOk && sigValid === true;
    results.push({
      index: i,
      checks,
      ok: entryOk,
      fullyVerifiedWithSignature,
      matchedKey,
      declarations: base.declarations,
      flags_honoured: base.flags_honoured,
      warnings,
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
