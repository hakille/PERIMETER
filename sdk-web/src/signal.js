/**
 * PERIMETER-1 / PERIMETER-2 Signal parsing, validation, canonicalization,
 * serialization, HMAC/Ed25519 signing & verification, key rotation, and
 * `.well-known/perimeter` manifest discrimination.
 *
 * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
 * `docs/specs/SPEC-V2.md`, and `docs/guides/PLACE.md`.
 */

import {
  CLOCK_TOLERANCE_SECS,
  ED25519_GRACE_SECS,
  ED25519_KEY_LIFETIME_SECS,
  KNOWN_FLAGS,
  MAX_ALLOW_ENTRIES,
  MAX_SIGNAL_JSON_BYTES,
  MAX_SIGNAL_LIFETIME_SECS,
  PAIRING_MODE_SCENE,
  VERSION,
  VERSION_V2,
} from './constants.js';
import { parseJsonStrictDetailed } from './json.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  bytesToHex,
  constantTimeEqual,
  deriveEd25519PublicKey,
  hexToBytes,
  hmacSha256Hex,
  sha256Bytes,
  sha256Hex,
  signEd25519,
  toUint8Array,
  utf8Bytes,
  verifyEd25519,
} from './crypto.js';

/** Canonical delimiters (`|`, `:`, `,`) and ASCII control chars (0x00–0x1F, 0x7F).
 * Legacy helper; validation now uses the closed token charset below. */
export const FORBIDDEN_CANONICAL_RE = /[|:,\x00-\x1f\x7f]/;

/** Closed token charset for subject / allow.scope / place_id (SPEC.md §3.2):
 * `^[a-z0-9][a-z0-9-]{0,63}$`. Defense in depth on top of the
 * length-prefixed canonical v3. */
export const CANONICAL_TOKEN_RE = /^[a-z0-9][a-z0-9-]{0,63}$/;

export function isCanonicalToken(value) {
  return typeof value === 'string' && CANONICAL_TOKEN_RE.test(value);
}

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
 * Resolve a `maxSkewSecs` option: default is the normative
 * `CLOCK_TOLERANCE_SECS` (120 s, I-17). Stricter values (0..=120) are
 * honoured; more than the normative tolerance is non-conforming and
 * rejected rather than silently applied.
 * @param {{ maxSkewSecs?: number } | number | undefined | null} opts
 * @returns {number}
 */
export function normalizeMaxSkewSecs(opts) {
  const value =
    typeof opts === 'number'
      ? opts
      : opts && opts.maxSkewSecs !== undefined
        ? opts.maxSkewSecs
        : CLOCK_TOLERANCE_SECS;
  if (!isUnsignedSafeInt(value) || value > CLOCK_TOLERANCE_SECS) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      `maxSkewSecs must be an integer in 0..=${CLOCK_TOLERANCE_SECS} (normative clock tolerance)`
    );
  }
  return value;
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
  return parseJsonObjectDetailed(input, label).obj;
}

function parseJsonObjectDetailed(input, label) {
  let obj;
  let floatPaths = [];
  if (typeof input === 'string') {
    // Strict RFC 8259 parser (duplicate keys rejected): JSON.parse would
    // silently keep the last duplicate — a parser differential (I-04).
    try {
      const detailed = parseJsonStrictDetailed(input);
      obj = detailed.value;
      floatPaths = detailed.floatPaths;
    } catch (e) {
      if (e instanceof PerimeterError) throw e;
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid ${label} JSON: ${e.message}`);
    }
  } else {
    obj = input;
  }
  if (!isPlainObject(obj)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid ${label}: expected JSON object`);
  }
  return { obj, floatPaths };
}

/**
 * Reject a float literal (`1.0`, `1e3`) in an integer field: Rust reads
 * it as `Float` and rejects, JS numbers alone cannot tell (I-04).
 */
export function rejectFloatLiteral(floatPaths, path, label) {
  if (floatPaths.includes(path)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      `Invalid ${label}: expected integer literal, not a float/exponent literal`
    );
  }
}

/**
 * Validate and normalize a PERIMETER-1 signal (JSON string or plain object).
 * @param {string | Record<string, unknown>} input
 */
export function parseSignal(input) {
  if (typeof input === 'string' && utf8Bytes(input).length > MAX_SIGNAL_JSON_BYTES) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      `Signal JSON exceeds ${MAX_SIGNAL_JSON_BYTES} bytes (any transport)`
    );
  }
  const { obj, floatPaths } = parseJsonObjectDetailed(input, 'signal');
  rejectFloatLiteral(floatPaths, 'expires_at', 'expires_at');
  rejectFloatLiteral(floatPaths, 'issued_at', 'issued_at');

  if (obj.version === undefined || obj.version === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: version');
  }
  if (typeof obj.version !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid version: expected string');
  }
  if (obj.version !== VERSION) {
    throw new PerimeterError(
      ERROR_CODES.UNSUPPORTED_VERSION,
      `Unsupported signal version: ${String(obj.version)}`
    );
  }
  // `pairing` is not a v1 signal field (scene mode by construction), but
  // an explicit claim of another mode — "person" — is never silently
  // ignored (parity with Rust `Signal::from_json`).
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

  if (obj.subject === undefined || obj.subject === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: subject');
  }
  if (typeof obj.subject !== 'string') {
    throw new PerimeterError(ERROR_CODES.INVALID_SUBJECT, 'Invalid subject: expected string');
  }
  if (!isCanonicalToken(obj.subject)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_CANONICAL_FIELD,
      'Invalid subject: must match ^[a-z0-9][a-z0-9-]{0,63}$ (random ephemeral pseudonym, never a name)'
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
  if (obj.expires_at > 0xffffffff) {
    throw new PerimeterError(
      ERROR_CODES.TIMESTAMP_OUT_OF_RANGE,
      'Invalid expires_at: exceeds unsigned 32-bit range (rejected, never truncated)'
    );
  }

  // issued_at is REQUIRED and lifetime is bounded (revocation = short
  // expiry + stop emitting; no central revocation list).
  if (obj.issued_at === undefined || obj.issued_at === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: issued_at');
  }
  if (!isUnsignedSafeInt(obj.issued_at)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid issued_at: expected non-negative safe integer'
    );
  }
  const issuedAt = obj.issued_at;
  if (
    obj.expires_at <= issuedAt ||
    obj.expires_at - issuedAt > MAX_SIGNAL_LIFETIME_SECS
  ) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      `Invalid lifetime: expires_at - issued_at must be in 1..=${MAX_SIGNAL_LIFETIME_SECS}`
    );
  }

  // Flags: reject non-object; enforce strict booleans on known flags;
  // Golden Rule (SPEC.md §4): any unknown truthy flag sets `no-retain = true`.
  if (obj.flags === undefined) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: flags');
  }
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
    if (obj.allow.length > MAX_ALLOW_ENTRIES) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid allow: ${obj.allow.length} entries, maximum ${MAX_ALLOW_ENTRIES}`
      );
    }
    const seenAllow = new Set();
    for (let i = 0; i < obj.allow.length; i++) {
      const entry = obj.allow[i];
      if (!isPlainObject(entry)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid allow[${i}]: expected object`
        );
      }
      if (!isCanonicalToken(entry.scope)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_CANONICAL_FIELD,
          `Invalid allow[${i}].scope: must match ^[a-z0-9][a-z0-9-]{0,63}$`
        );
      }
      if (entry.until === undefined || entry.until === null) {
        throw new PerimeterError(
          ERROR_CODES.MISSING_FIELD,
          `Missing required field: allow[${i}].until`
        );
      }
      rejectFloatLiteral(floatPaths, `allow.${i}.until`, `allow[${i}].until`);
      if (!isUnsignedSafeInt(entry.until)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid allow[${i}].until: expected non-negative safe integer`
        );
      }
      if (entry.until < issuedAt || entry.until > obj.expires_at) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_FLAG,
          `Invalid allow[${i}].until: must be within [issued_at, expires_at] (allow never outlives its signal)`
        );
      }
      let placeKeyHash = null;
      if (entry.place_key_hash !== undefined && entry.place_key_hash !== null) {
        if (!isHexString(entry.place_key_hash, 64)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_FLAG,
            `Invalid allow[${i}].place_key_hash: expected 64 hex characters (SHA-256 of place public key)`
          );
        }
        placeKeyHash = entry.place_key_hash.toLowerCase();
      }
      const dupKey = `${entry.scope}|${entry.until}|${placeKeyHash ?? ''}`;
      if (seenAllow.has(dupKey)) {
        throw new PerimeterError(ERROR_CODES.INVALID_FLAG, 'Invalid allow: duplicate entry');
      }
      seenAllow.add(dupKey);
      allow.push({ scope: entry.scope, until: entry.until, place_key_hash: placeKeyHash });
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
  } else if (publicKey !== null || signatureV2 !== null) {
    // Anti-downgrade/confusion: Ed25519 fields without sig_alg "ed25519"
    // are invalid, never silently ignored.
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      'Invalid signal: public_key/signature_v2 present without sig_alg "ed25519"'
    );
  }
  if (signature !== null && !isHexString(signature, 64)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      'Invalid signature: HMAC-SHA-256 must be 64 hex characters'
    );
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
    allow: s.allow.map((a) =>
      a.place_key_hash
        ? { scope: a.scope, until: a.until, place_key_hash: a.place_key_hash }
        : { scope: a.scope, until: a.until }
    ),
    expires_at: s.expires_at,
  };
  out.issued_at = s.issued_at;
  if (!compact || s.signature !== null) out.signature = s.signature;
  if (!compact || s.sig_alg !== null) out.sig_alg = s.sig_alg;
  if (!compact || s.public_key !== null) out.public_key = s.public_key;
  if (!compact || s.signature_v2 !== null) out.signature_v2 = s.signature_v2;
  return JSON.stringify(out);
}

/**
 * Returns `true` if `signal` is expired at `now` (Unix seconds, floored).
 * Exact by default (`now == expires_at` is still valid); pass
 * `{ maxSkewSecs }` to apply a clock tolerance explicitly. Honouring
 * decisions (`decide`, `mergeSignals`) apply the normative 120 s
 * tolerance by default — see `CLOCK_TOLERANCE_SECS`.
 * @param {string | Record<string, unknown>} signal
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts]
 * @returns {boolean}
 */
export function isExpired(signal, now, opts) {
  const s = parseSignal(signal);
  const skew = opts === undefined ? 0 : normalizeMaxSkewSecs(opts);
  return normalizeNow(now) > s.expires_at + skew;
}

/**
 * Validate a signal's validity window at `now` with clock tolerance
 * (I-17, parity with Rust `Signal::validate_at` /
 * `validate_with_clock_tolerance`). Default tolerance is the normative
 * ±120 s inclusive: valid iff `now + skew >= issued_at` and
 * `now <= expires_at + skew`. Throws `NOT_YET_VALID` / `EXPIRED`
 * outside the window; returns the parsed signal inside it. Tolerance
 * never extends the 1 h lifetime bound (checked at parse) and never
 * widens an `allow` exemption.
 * @param {string | Record<string, unknown>} signal
 * @param {number} [now]
 * @param {{ maxSkewSecs?: number }} [opts]
 */
export function validateSignalAt(signal, now, opts) {
  const s = parseSignal(signal);
  const t = normalizeNow(now);
  const skew = normalizeMaxSkewSecs(opts);
  if (t + skew < s.issued_at) {
    throw new PerimeterError(
      ERROR_CODES.NOT_YET_VALID,
      'Signal not yet valid (issued_at is in the future beyond clock tolerance)'
    );
  }
  if (t > s.expires_at + skew) {
    throw new PerimeterError(ERROR_CODES.EXPIRED, 'Signal expired');
  }
  return s;
}

/** Boolean form of `validateSignalAt` (structural parse errors still throw). */
export function isSignalValidAt(signal, now, opts) {
  try {
    validateSignalAt(signal, now, opts);
    return true;
  } catch (e) {
    if (
      e instanceof PerimeterError &&
      (e.code === ERROR_CODES.EXPIRED || e.code === ERROR_CODES.NOT_YET_VALID)
    ) {
      return false;
    }
    throw e;
  }
}

/**
 * Unauthenticated scope check. Since the 2026-12-14 hardening, pronouncing
 * a scope word ("doctor") proves nothing: this always returns `false`.
 * Use `allowsAuthenticated` with the place's public key.
 * @param {string | Record<string, unknown>} signal
 * @param {string} scope
 * @param {number} [now]
 * @returns {boolean}
 */
export function allows(signal, scope, now) {
  parseSignal(signal);
  void scope;
  void now;
  return false;
}

/**
 * SHA-256 hex fingerprint of a place Ed25519 public key (32 bytes or
 * 64 hex chars) — the value an authenticated `allow` entry names.
 * @param {string | Uint8Array} placePublicKey
 * @returns {string}
 */
export function placeKeyHash(placePublicKey) {
  const bytes =
    typeof placePublicKey === 'string'
      ? hexToBytes(placePublicKey, 32, ERROR_CODES.INVALID_KEY)
      : toUint8Array(placePublicKey, ERROR_CODES.INVALID_KEY);
  if (bytes.length !== 32) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_KEY,
      `Invalid place public key: expected 32 bytes, got ${bytes.length}`
    );
  }
  return sha256Hex(bytes);
}

/**
 * Binding check ONLY: returns `true` if an `allow` entry names `scope`
 * and the fingerprint of `placePublicKey`, within its window.
 *
 * ⚠️ This is NOT sufficient to lift blurring (attack pass 2026-12-14):
 * `place_key_hash` is the fingerprint of a PUBLIC key, hence public —
 * any relay can inject such an entry into an unsigned signal. Exemption
 * requires a verified Ed25519 window signature on the signal itself:
 * use `allowsAuthenticatedVerified` (async), or `decideVerified`.
 * `decide()` therefore only exempts with `opts.signalVerified === true`.
 * Clock tolerance never widens this exemption: `now` must lie in
 * `[issued_at, until]` exactly, even when honoured within ±120 s.
 * @param {string | Record<string, unknown>} signal
 * @param {string} scope
 * @param {string | Uint8Array} placePublicKey
 * @param {number} [now]
 * @returns {boolean}
 */
export function allowsAuthenticated(signal, scope, placePublicKey, now) {
  const s = parseSignal(signal);
  if (typeof scope !== 'string' || scope.length === 0) return false;
  const t = normalizeNow(now);
  if (t < s.issued_at || t > s.expires_at) return false;
  const expected = placeKeyHash(placePublicKey);
  return s.allow.some(
    (a) =>
      a.scope === scope &&
      t <= a.until &&
      a.place_key_hash !== null &&
      constantTimeEqual(a.place_key_hash, expected)
  );
}

/**
 * Full exemption check (parity Rust `Signal::allows_authenticated`):
 * binding (`allowsAuthenticated`) AND a verified Ed25519 window
 * signature on the signal. Unsigned or HMAC-only signals never exempt —
 * HMAC is unverifiable by a third-party sensor. Async because WebCrypto
 * Ed25519 verification is async.
 * @param {string | Record<string, unknown>} signal
 * @param {string} scope
 * @param {string | Uint8Array} placePublicKey
 * @param {number} [now]
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean>}
 */
export async function allowsAuthenticatedVerified(signal, scope, placePublicKey, now, opts = {}) {
  const s = parseSignal(signal);
  if (!allowsAuthenticated(s, scope, placePublicKey, now)) return false;
  try {
    return (await verifySignalEd25519(s, opts)) === true;
  } catch {
    return false;
  }
}

/**
 * Scope-less binding check, for verifying an exemption declared in a
 * graduated receipt (docs/specs/SPEC-V2.md §5): the receipt does not
 * copy the `scope` (it can reveal a context, e.g. health), so the
 * exemption is bound to the place KEY — an authenticated `allow`
 * entry naming this key's fingerprint, inside its exact window.
 * Binding only, like `allowsAuthenticated`: use
 * `allowsAuthenticatedAnyScopeVerified` for the full check.
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array} placePublicKey
 * @param {number} [now]
 * @returns {boolean}
 */
export function allowsAuthenticatedAnyScope(signal, placePublicKey, now) {
  const s = parseSignal(signal);
  const t = normalizeNow(now);
  if (t < s.issued_at || t > s.expires_at) return false;
  const expected = placeKeyHash(placePublicKey);
  return s.allow.some(
    (a) =>
      t <= a.until &&
      a.place_key_hash !== null &&
      constantTimeEqual(a.place_key_hash, expected)
  );
}

/**
 * Full scope-less exemption check (parity Rust
 * `Signal::allows_authenticated_any_scope`): binding to the place
 * key AND a verified Ed25519 window signature on the signal.
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array} placePublicKey
 * @param {number} [now]
 * @param {{ provider?: object | null, subtle?: SubtleCrypto | null }} [opts]
 * @returns {Promise<boolean>}
 */
export async function allowsAuthenticatedAnyScopeVerified(signal, placePublicKey, now, opts = {}) {
  const s = parseSignal(signal);
  if (!allowsAuthenticatedAnyScope(s, placePublicKey, now)) return false;
  try {
    return (await verifySignalEd25519(s, opts)) === true;
  } catch {
    return false;
  }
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
 * PERIMETER-1 canonical string — LEGACY, kept only to read old vectors.
 * It is no longer signed or verified (hardening 2026-12-14); the signed
 * form is `canonicalV3`. Never use it for a new signature.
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
 * PERIMETER-2 Ed25519 canonical string — LEGACY, see `canonicalString`.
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

function canonicalWriteLp(parts, value) {
  const bytes = utf8Bytes(value);
  const len = new Uint8Array(4);
  new DataView(len.buffer).setUint32(0, bytes.length, false);
  parts.push(len, bytes);
}

function canonicalWriteLpOpt(parts, value) {
  if (value === null || value === undefined) {
    parts.push(new Uint8Array([0]));
  } else {
    parts.push(new Uint8Array([1]));
    canonicalWriteLp(parts, value);
  }
}

function canonicalWriteU64(parts, value) {
  const out = new Uint8Array(8);
  new DataView(out.buffer).setBigUint64(0, BigInt(value), false);
  parts.push(out);
}

function canonicalWriteU32(parts, value) {
  const out = new Uint8Array(4);
  new DataView(out.buffer).setUint32(0, value, false);
  parts.push(out);
}

function canonicalConcat(parts) {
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
 * Canonical v3 bytes — the ONLY signed form since the 2026-12-14 hardening
 * (HMAC and Ed25519 alike), byte-for-byte identical to Rust
 * `Signal::canonical_v3()`: domain `PERIMETER-3\0`, length-prefixed
 * strings, big-endian integers, allow entries sorted by
 * (scope, until, place_key_hash), binding issued_at, the effective
 * algorithm and the presented public key. No separator collision is
 * possible; tampering with issued_at invalidates the signature.
 * @param {string | Record<string, unknown>} signal
 * @param {{ sigAlg?: string, publicKey?: string | Uint8Array | null }} [opts]
 * @returns {Uint8Array}
 */
export function canonicalV3(signal, opts = {}) {
  const s = parseSignal(signal);
  const sigAlg =
    opts.sigAlg !== undefined
      ? opts.sigAlg
      : s.sig_alg === 'ed25519'
        ? 'ed25519'
        : 'hmac-sha256';
  let publicKeyHex = null;
  if (sigAlg === 'ed25519') {
    const pk = opts.publicKey !== undefined ? opts.publicKey : s.public_key;
    if (typeof pk === 'string') {
      if (!isHexString(pk, 64)) {
        throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'Invalid Ed25519 public key: expected 64 hex characters');
      }
      publicKeyHex = pk.toLowerCase();
    } else if (pk !== null && pk !== undefined) {
      const bytes = toUint8Array(pk, ERROR_CODES.INVALID_KEY);
      if (bytes.length !== 32) {
        throw new PerimeterError(ERROR_CODES.INVALID_KEY, `Invalid Ed25519 public key: expected 32 bytes, got ${bytes.length}`);
      }
      publicKeyHex = bytesToHex(bytes);
    } else {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing Ed25519 public key');
    }
  }
  const parts = [utf8Bytes('PERIMETER-3\0')];
  canonicalWriteLp(parts, s.version);
  canonicalWriteLp(parts, s.subject);
  parts.push(
    new Uint8Array([
      (s.flags['no-face'] ? 1 : 0) |
        (s.flags['no-voice'] ? 2 : 0) |
        (s.flags['no-identify'] ? 4 : 0) |
        (s.flags['no-retain'] ? 8 : 0),
    ])
  );
  canonicalWriteU64(parts, s.issued_at);
  canonicalWriteU64(parts, s.expires_at);
  canonicalWriteLp(parts, sigAlg);
  canonicalWriteLpOpt(parts, publicKeyHex);
  const allowSorted = [...s.allow].sort((a, b) => {
    const byScope = compareUtf8(a.scope, b.scope);
    if (byScope !== 0) return byScope;
    if (a.until !== b.until) return a.until - b.until;
    const ha = a.place_key_hash ?? '';
    const hb = b.place_key_hash ?? '';
    return ha < hb ? -1 : ha > hb ? 1 : 0;
  });
  canonicalWriteU32(parts, allowSorted.length);
  for (const entry of allowSorted) {
    canonicalWriteLp(parts, entry.scope);
    canonicalWriteU64(parts, entry.until);
    canonicalWriteLpOpt(parts, entry.place_key_hash);
  }
  return canonicalConcat(parts);
}

/** Hex encoding of `canonicalV3` (the signed bytes). */
export function canonicalV3Hex(signal, opts = {}) {
  return bytesToHex(canonicalV3(signal, opts));
}

/**
 * SHA-256 hex `signal_hash` for ReceiptV2: domain-separated hash of the
 * canonical v3 of the signal actually presented (issued_at, algorithm,
 * presented key and allow entries bound). Parity with Rust `signal_hash`.
 * @param {string | Record<string, unknown>} signal
 * @returns {string}
 */
export function signalHash(signal) {
  const domain = utf8Bytes('PERIMETER-3-SIGNAL-HASH\0');
  const canon = canonicalV3(signal);
  const input = new Uint8Array(domain.length + canon.length);
  input.set(domain, 0);
  input.set(canon, domain.length);
  return bytesToHex(sha256Bytes(input));
}

/**
 * Sign a signal with HMAC-SHA-256 (PERIMETER-1 v0.1 device secret).
 * Returns a new signed signal object (does not mutate input).
 * @param {string | Record<string, unknown>} signal
 * @param {string | Uint8Array | number[]} key
 */
export function signSignalHmac(signal, key) {
  const s = parseSignal(signal);
  const mac = hmacSha256Hex(key, canonicalV3(s, { sigAlg: 'hmac-sha256' }));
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
  const expected = hmacSha256Hex(key, canonicalV3(s, { sigAlg: 'hmac-sha256' }));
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
  const msg = canonicalV3(s, { sigAlg: 'ed25519', publicKey: publicKeyHex });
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
  const msg = canonicalV3(s, { sigAlg: 'ed25519', publicKey: s.public_key });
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

  // Hardening 2026-12-14 (SPEC.md §6.2): /.well-known/perimeter is reserved
  // to PLACES. A person never publishes their signal at a stable URL — that
  // URL would be a stable identifier and a network-presence oracle.
  if (obj.subject !== undefined) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid well-known document: a person signal must never be published at a stable URL; /.well-known/perimeter is reserved to places'
    );
  }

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
    if (!isCanonicalToken(obj.place_id)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_CANONICAL_FIELD,
        'Invalid place_id: must match ^[a-z0-9][a-z0-9-]{0,63}$'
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

  throw new PerimeterError(
    ERROR_CODES.INVALID_JSON,
    'Invalid well-known document: expected a place manifest with place_id'
  );
}
