/**
 * PERIMETER-1 / PERIMETER-2 Signal parsing, validation, canonicalization,
 * serialization, HMAC/Ed25519 signing & verification, key rotation, and
 * `.well-known/perimeter` manifest discrimination.
 *
 * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
 * `docs/specs/SPEC-V2.md`, and `docs/guides/PLACE.md`.
 */

import {
  ED25519_GRACE_SECS,
  ED25519_KEY_LIFETIME_SECS,
  KNOWN_FLAGS,
  VERSION,
  VERSION_V2,
} from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  bytesToHex,
  constantTimeEqual,
  deriveEd25519PublicKey,
  hmacSha256Hex,
  sha256Hex,
  signEd25519,
  toUint8Array,
  utf8Bytes,
  verifyEd25519,
} from './crypto.js';

/** Canonical delimiters (`|`, `:`, `,`) and ASCII control chars (0x00–0x1F, 0x7F). */
export const FORBIDDEN_CANONICAL_RE = /[|:,\x00-\x1f\x7f]/;

export function isPlainObject(v) {
  return v !== null && typeof v === 'object' && !Array.isArray(v);
}

export function isUnsignedSafeInt(v) {
  return typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
}

export function isUint32(v) {
  return typeof v === 'number' && Number.isSafeInteger(v) && v >= 0 && v <= 0xffffffff;
}

export function isHexString(str, exactLen) {
  return typeof str === 'string' && str.length === exactLen && /^[0-9a-fA-F]+$/.test(str);
}

/**
 * Normalize Unix timestamp in seconds. Floats (e.g. `Date.now() / 1000`) are
 * floored consistently to integer Unix seconds matching Rust `u64`.
 * @param {number | undefined | null} now
 * @returns {number}
 */
export function normalizeNow(now) {
  if (now === undefined || now === null) {
    return Math.floor(Date.now() / 1000);
  }
  if (typeof now !== 'number' || !Number.isFinite(now) || now < 0) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'now must be a finite non-negative Unix timestamp in seconds'
    );
  }
  return Math.floor(now);
}

/**
 * Compare two strings lexicographically by UTF-8 byte order (matching Rust `str::cmp`).
 * @param {string} a
 * @param {string} b
 * @returns {number}
 */
export function compareUtf8(a, b) {
  const ba = utf8Bytes(a);
  const bb = utf8Bytes(b);
  const minLen = Math.min(ba.length, bb.length);
  for (let i = 0; i < minLen; i++) {
    if (ba[i] !== bb[i]) return ba[i] - bb[i];
  }
  return ba.length - bb.length;
}

function parseJsonObject(input, label) {
  let obj;
  if (typeof input === 'string') {
    try {
      obj = JSON.parse(input);
    } catch (e) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid ${label} JSON: ${e.message}`);
    }
  } else {
    obj = input;
  }
  if (!isPlainObject(obj)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid ${label}: expected JSON object`);
  }
  return obj;
}

/**
 * Validate and normalize a PERIMETER-1 signal (JSON string or plain object).
 * @param {string | Record<string, unknown>} input
 */
export function parseSignal(input) {
  const obj = parseJsonObject(input, 'signal');

  if (obj.version === undefined || obj.version === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: version');
  }
  if (obj.version !== VERSION) {
    throw new PerimeterError(
      ERROR_CODES.UNSUPPORTED_VERSION,
      `Unsupported signal version: ${String(obj.version)}`
    );
  }

  if (obj.subject === undefined || obj.subject === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: subject');
  }
  if (typeof obj.subject !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_SUBJECT, 'Invalid subject: expected string');
  }
  const subjectByteLen = utf8Bytes(obj.subject).length;
  if (subjectByteLen === 0 || subjectByteLen > 128) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_SUBJECT,
      `Invalid subject: UTF-8 byte length must be 1..=128 (got ${subjectByteLen})`
    );
  }
  if (FORBIDDEN_CANONICAL_RE.test(obj.subject)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_CANONICAL_FIELD,
      'Invalid subject: contains forbidden canonical delimiter (|, :, ,) or ASCII control character'
    );
  }
  if (/\s/.test(obj.subject)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_SUBJECT,
      'Invalid subject: must not contain whitespace'
    );
  }

  if (obj.expires_at === undefined || obj.expires_at === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: expires_at');
  }
  if (!isUnsignedSafeInt(obj.expires_at)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid expires_at: expected non-negative safe integer'
    );
  }

  let issuedAt = null;
  if (obj.issued_at !== undefined && obj.issued_at !== null) {
    if (!isUnsignedSafeInt(obj.issued_at)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid issued_at: expected non-negative safe integer'
      );
    }
    if (obj.issued_at > obj.expires_at) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid issued_at: issued_at must be <= expires_at'
      );
    }
    issuedAt = obj.issued_at;
  }

  // Flags: reject non-object; enforce strict booleans on known flags;
  // Golden Rule (SPEC.md §4): any unknown truthy flag sets `no-retain = true`.
  let rawFlags = {};
  if (obj.flags !== undefined) {
    if (!isPlainObject(obj.flags)) {
      throw new PerimeterError(ERROR_CODES.INVALID_FLAG, 'Invalid flags: expected plain object');
    }
    rawFlags = obj.flags;
  }
  const flags = {
    'no-face': false,
    'no-voice': false,
    'no-identify': false,
    'no-retain': false,
  };
  for (const key of Object.keys(rawFlags)) {
    const val = rawFlags[key];
    if (KNOWN_FLAGS.includes(key)) {
      if (val !== undefined) {
        if (typeof val !== 'boolean') {
          throw new PerimeterError(
            ERROR_CODES.INVALID_FLAG,
            `Invalid flag "${key}": expected boolean`
          );
        }
        flags[key] = val;
      }
    } else if (val) {
      // Golden Rule (docs/specs/SPEC.md §4): unknown truthy flag -> no-retain = true
      flags['no-retain'] = true;
    }
  }

  // Allow list: reject non-array instead of silently coercing.
  const allow = [];
  if (obj.allow !== undefined && obj.allow !== null) {
    if (!Array.isArray(obj.allow)) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid allow: expected array');
    }
    for (let i = 0; i < obj.allow.length; i++) {
      const entry = obj.allow[i];
      if (!isPlainObject(entry)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid allow[${i}]: expected object`
        );
      }
      if (typeof entry.scope !== 'string' || entry.scope.length === 0) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_FLAG,
          `Invalid allow[${i}].scope: expected non-empty string`
        );
      }
      if (FORBIDDEN_CANONICAL_RE.test(entry.scope)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_CANONICAL_FIELD,
          `Invalid allow[${i}].scope: contains forbidden canonical delimiter or control character`
        );
      }
      if (entry.until === undefined || entry.until === null) {
        throw new PerimeterError(
          ERROR_CODES.MISSING_FIELD,
          `Missing required field: allow[${i}].until`
        );
      }
      if (!isUnsignedSafeInt(entry.until)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid allow[${i}].until: expected non-negative safe integer`
        );
      }
      allow.push({ scope: entry.scope, until: entry.until });
    }
  }

  let signature = null;
  if (obj.signature !== undefined && obj.signature !== null) {
    if (typeof obj.signature !== 'string') {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid signature: expected string or null');
    }
    signature = /^[0-9a-fA-F]+$/.test(obj.signature) ? obj.signature.toLowerCase() : obj.signature;
  }

  let sigAlg = null;
  if (obj.sig_alg !== undefined && obj.sig_alg !== null) {
    if (typeof obj.sig_alg !== 'string' || (obj.sig_alg !== 'ed25519' && obj.sig_alg !== 'hmac-sha256')) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        `Unknown sig_alg: ${String(obj.sig_alg)}`
      );
    }
    sigAlg = obj.sig_alg;
  }

  let publicKey = null;
  if (obj.public_key !== undefined && obj.public_key !== null) {
    if (typeof obj.public_key !== 'string') {
      throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'Invalid public_key: expected string or null');
    }
    publicKey = /^[0-9a-fA-F]+$/.test(obj.public_key) ? obj.public_key.toLowerCase() : obj.public_key;
  }

  let signatureV2 = null;
  if (obj.signature_v2 !== undefined && obj.signature_v2 !== null) {
    if (typeof obj.signature_v2 !== 'string') {
      throw new PerimeterError(ERROR_CODES.BAD_SIGNATURE, 'Invalid signature_v2: expected string or null');
    }
    signatureV2 = /^[0-9a-fA-F]+$/.test(obj.signature_v2)
      ? obj.signature_v2.toLowerCase()
      : obj.signature_v2;
  }

  if (sigAlg === 'ed25519') {
    if (publicKey === null) {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: public_key');
    }
    if (!isHexString(publicKey, 64)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_KEY,
        'Invalid public_key: Ed25519 public key must be 64 hex characters (32 bytes)'
      );
    }
    if (signatureV2 === null) {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: signature_v2');
    }
    if (!isHexString(signatureV2, 128)) {
      throw new PerimeterError(
        ERROR_CODES.BAD_SIGNATURE,
        'Invalid signature_v2: Ed25519 signature must be 128 hex characters (64 bytes)'
      );
    }
    publicKey = publicKey.toLowerCase();
    signatureV2 = signatureV2.toLowerCase();
  }

  return {
    version: VERSION,
    subject: obj.subject,
    flags,
    allow,
    expires_at: obj.expires_at,
    issued_at: issuedAt,
    signature,
    sig_alg: sigAlg,
    public_key: publicKey,
    signature_v2: signatureV2,
  };
}

/**
 * Deterministic JSON serializer preserving Rust `Signal::to_json()` key order
 * (notably `{"scope":...,"until":...}` required by `perimeter-core`'s zero-dep parser).
 * Pass `{ compact: true }` to omit optional `null` fields.
 * @param {string | Record<string, unknown>} signal
 * @param {{ compact?: boolean }} [opts]
 * @returns {string}
 */
export function serializeSignal(signal, opts = {}) {
  const s = parseSignal(signal);
  const compact = Boolean(opts && opts.compact);
  const out = {
    version: s.version,
    subject: s.subject,
    flags: {
      'no-face': s.flags['no-face'],
      'no-voice': s.flags['no-voice'],
      'no-identify': s.flags['no-identify'],
      'no-retain': s.flags['no-retain'],
    },
    allow: s.allow.map((a) => ({ scope: a.scope, until: a.until })),
    expires_at: s.expires_at,
  };
  if (!compact || s.issued_at !== null) out.issued_at = s.issued_at;
  if (!compact || s.signature !== null) out.signature = s.signature;
  if (!compact || s.sig_alg !== null) out.sig_alg = s.sig_alg;
  if (!compact || s.public_key !== null) out.public_key = s.public_key;
  if (!compact || s.signature_v2 !== null) out.signature_v2 = s.signature_v2;
  return JSON.stringify(out);
}

/**
 * Returns `true` if `signal` is expired at `now` (Unix seconds, floored).
 * @param {string | Record<string, unknown>} signal
 * @param {number} [now]
 * @returns {boolean}
 */
export function isExpired(signal, now) {
  const s = parseSignal(signal);
  return normalizeNow(now) > s.expires_at;
}

/**
 * Returns `true` if `scope` is explicitly authorized and neither `until` nor `expires_at` has passed.
 * @param {string | Record<string, unknown>} signal
 * @param {string} scope
 * @param {number} [now]
 * @returns {boolean}
 */
export function allows(signal, scope, now) {
  const s = parseSignal(signal);
  if (typeof scope !== 'string' || scope.length === 0) return false;
  const t = normalizeNow(now);
  if (t > s.expires_at) return false;
  return s.allow.some((a) => a.scope === scope && t <= a.until);
}

/**
 * Returns `true` if at least one protection flag is enabled.
 * Accepts either a `Signal` or a `Flags` object.
 * @param {Record<string, unknown>} flagsOrSignal
 * @returns {boolean}
 */
export function flagsAny(flagsOrSignal) {
  if (!isPlainObject(flagsOrSignal)) return false;
  const f = isPlainObject(flagsOrSignal.flags) ? flagsOrSignal.flags : flagsOrSignal;
  return Boolean(f['no-face'] || f['no-voice'] || f['no-identify'] || f['no-retain']);
}

/**
 * Returns `true` if no protection flags are enabled.
 * @param {Record<string, unknown>} flagsOrSignal
 * @returns {boolean}
 */
export function flagsNone(flagsOrSignal) {
  return !flagsAny(flagsOrSignal);
}

function formatCanonicalAllow(allow) {
  return allow
    .map((a) => `${a.scope}:${a.until}`)
    .sort(compareUtf8)
    .join(',');
}

/**
 * PERIMETER-1 canonical string (docs/specs/SPEC.md §3.2).
 * Byte-for-byte identical to Rust `Signal::canonical_string()`.
 * @param {string | Record<string, unknown>} signal
 * @returns {string}
 */
export function canonicalString(signal) {
  const s = parseSignal(signal);
  const allowStr = formatCanonicalAllow(s.allow);
  return (
    `${VERSION}|${s.subject}|` +
    `${s.flags['no-face'] ? 1 : 0}|` +
    `${s.flags['no-voice'] ? 1 : 0}|` +
    `${s.flags['no-identify'] ? 1 : 0}|` +
    `${s.flags['no-retain'] ? 1 : 0}|` +
    `${s.expires_at}|${allowStr}`
  );
}

/**
 * PERIMETER-2 Ed25519 canonical string (docs/specs/SPEC-V2.md §4.2).
 * Byte-for-byte identical to Rust `Signal::ed25519_canonical_string()`.
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array} [publicKey]
 * @returns {string}
 */
export function ed25519CanonicalString(signal, publicKey) {
  const s = parseSignal(signal);
  const pk = publicKey !== undefined ? publicKey : s.public_key;
  let pubHex;
  if (typeof pk === 'string') {
    if (!isHexString(pk, 64)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_KEY,
        'Invalid Ed25519 public key: expected 64 hex characters'
      );
    }
    pubHex = pk.toLowerCase();
  } else if (pk !== null && pk !== undefined) {
    const bytes = toUint8Array(pk, ERROR_CODES.INVALID_KEY);
    if (bytes.length !== 32) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_KEY,
        `Invalid Ed25519 public key: expected 32 bytes, got ${bytes.length}`
      );
    }
    pubHex = bytesToHex(bytes);
  } else {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing Ed25519 public key');
  }
  const allowStr = formatCanonicalAllow(s.allow);
  return (
    `${VERSION_V2}|${s.subject}|` +
    `${s.flags['no-face'] ? 1 : 0}|` +
    `${s.flags['no-voice'] ? 1 : 0}|` +
    `${s.flags['no-identify'] ? 1 : 0}|` +
    `${s.flags['no-retain'] ? 1 : 0}|` +
    `${s.expires_at}|${allowStr}|${pubHex}`
  );
}

/**
 * SHA-256 hex digest of the PERIMETER-1 canonical string (`signal_hash` in ReceiptV2).
 * @param {string | Record<string, unknown>} signal
 * @returns {string}
 */
export function signalHash(signal) {
  return sha256Hex(canonicalString(signal));
}

/**
 * Sign a signal with HMAC-SHA-256 (PERIMETER-1 v0.1 device secret).
 * Returns a new signed signal object (does not mutate input).
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array | number[]} key
 */
export function signSignalHmac(signal, key) {
  const s = parseSignal(signal);
  const mac = hmacSha256Hex(key, canonicalString(s));
  return {
    ...s,
    flags: { ...s.flags },
    allow: s.allow.map((a) => ({ ...a })),
    signature: mac,
  };
}

/**
 * Verify a signal's HMAC-SHA-256 signature in constant time.
 * Returns `false` if unsigned or mismatched.
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array | number[]} key
 * @returns {boolean}
 */
export function verifySignalHmac(signal, key) {
  const s = parseSignal(signal);
  if (!s.signature) return false;
  const expected = hmacSha256Hex(key, canonicalString(s));
  return constantTimeEqual(s.signature.toLowerCase(), expected);
}

/**
 * Sign a signal with Ed25519 (PERIMETER-2, docs/specs/SPEC-V2.md §4.2, §4.5).
 * Returns a new signal object with `sig_alg: 'ed25519'`, `public_key`, and `signature_v2`.
 * Refuses with `ED25519_NOT_AVAILABLE` if Ed25519 is unsupported.
 * @param {string | Record<string, unknown>} signal
 * @param {Uint8Array | string} secretKey
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 */
export async function signSignalEd25519(signal, secretKey, opts = {}) {
  const s = parseSignal(signal);
  const publicKeyHex = await deriveEd25519PublicKey(secretKey, opts);
  const msg = ed25519CanonicalString(s, publicKeyHex);
  const sigHex = await signEd25519(msg, secretKey, opts);
  return {
    ...s,
    flags: { ...s.flags },
    allow: s.allow.map((a) => ({ ...a })),
    sig_alg: 'ed25519',
    public_key: publicKeyHex,
    signature_v2: sigHex,
  };
}

/**
 * Verify a signal's Ed25519 signature.
 * Returns `false` if the signal does not declare `sig_alg: 'ed25519'` or has invalid signature.
 * Throws `ED25519_NOT_AVAILABLE` when Ed25519 is announced but unavailable in this runtime.
 * @param {string | Record<string, unknown>} signal
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean>}
 */
export async function verifySignalEd25519(signal, opts = {}) {
  const s = parseSignal(signal);
  if (s.sig_alg !== 'ed25519' || !s.public_key || !s.signature_v2) {
    return false;
  }
  const msg = ed25519CanonicalString(s, s.public_key);
  return verifyEd25519(msg, s.public_key, s.signature_v2, opts);
}

/**
 * Returns `true` if an Ed25519 key created at `createdAt` has reached its 30-day rotation limit.
 * Parity with Rust `KeyRotation::needs_rotation`.
 * @param {number} createdAt
 * @param {number} [now]
 * @returns {boolean}
 */
export function needsKeyRotation(createdAt, now) {
  if (!isUnsignedSafeInt(createdAt)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'createdAt must be a non-negative safe integer'
    );
  }
  const t = normalizeNow(now);
  return Math.max(0, t - createdAt) >= ED25519_KEY_LIFETIME_SECS;
}

/**
 * Returns `true` if a previous Ed25519 key rotated at `rotatedAt` is still within the
 * 7-day verification grace window. Parity with Rust `KeyRotation::old_key_still_verifiable`.
 * @param {number} rotatedAt
 * @param {number} [now]
 * @returns {boolean}
 */
export function oldKeyStillVerifiable(rotatedAt, now) {
  if (!isUnsignedSafeInt(rotatedAt)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'rotatedAt must be a non-negative safe integer'
    );
  }
  const t = normalizeNow(now);
  return Math.max(0, t - rotatedAt) <= ED25519_GRACE_SECS;
}

/**
 * Parse a `/.well-known/perimeter` document, discriminating between a person's signal
 * (`{ kind: 'signal', signal }`) and a place policy manifest (`{ kind: 'place', place }`,
 * see `docs/guides/PLACE.md`).
 * @param {string | Record<string, unknown>} input
 */
export function parseWellKnown(input) {
  const obj = parseJsonObject(input, 'well-known perimeter document');

  if (obj.place_id !== undefined && obj.subject === undefined) {
    if (obj.version === undefined || obj.version === null) {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: version');
    }
    if (obj.version !== VERSION && obj.version !== VERSION_V2) {
      throw new PerimeterError(
        ERROR_CODES.UNSUPPORTED_VERSION,
        `Unsupported place manifest version: ${String(obj.version)}`
      );
    }
    if (typeof obj.place_id !== 'string' || obj.place_id.length === 0) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid place_id: expected non-empty string'
      );
    }
    if (FORBIDDEN_CANONICAL_RE.test(obj.place_id)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_CANONICAL_FIELD,
        'Invalid place_id: contains forbidden canonical delimiter or ASCII control character'
      );
    }
    if (!Array.isArray(obj.honours)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        'Invalid honours: expected array of flag names'
      );
    }
    const honours = [];
    for (let i = 0; i < obj.honours.length; i++) {
      const f = obj.honours[i];
      if (typeof f !== 'string' || !KNOWN_FLAGS.includes(f)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_FLAG,
          `Invalid honours[${i}]: unknown flag "${String(f)}"`
        );
      }
      if (!honours.includes(f)) honours.push(f);
    }
    if (typeof obj.policy_url !== 'string' || obj.policy_url.trim().length === 0) {
      throw new PerimeterError(
        ERROR_CODES.MISSING_FIELD,
        'Missing or invalid required field: policy_url'
      );
    }
    if (/^\s*javascript:/i.test(obj.policy_url)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid policy_url: javascript: scheme is forbidden'
      );
    }
    if (typeof obj.contact !== 'string' || obj.contact.trim().length === 0) {
      throw new PerimeterError(
        ERROR_CODES.MISSING_FIELD,
        'Missing or invalid required field: contact'
      );
    }
    let placePublicKey = null;
    if (obj.place_public_key !== undefined && obj.place_public_key !== null) {
      if (!isHexString(obj.place_public_key, 64)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_KEY,
          'Invalid place_public_key: expected 64 hex characters (32-byte Ed25519 key)'
        );
      }
      placePublicKey = obj.place_public_key.toLowerCase();
    }
    return {
      kind: 'place',
      place: {
        version: obj.version,
        place_id: obj.place_id,
        honours,
        policy_url: obj.policy_url,
        contact: obj.contact,
        place_public_key: placePublicKey,
      },
    };
  }

  return {
    kind: 'signal',
    signal: parseSignal(obj),
  };
}
