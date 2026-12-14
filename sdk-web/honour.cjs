// honour.js — PERIMETER Web SDK (v0.7.0)
//
// GENERATED FROM sdk-web/src/*.js via `node sdk-web/scripts/build-umd.mjs`.
// Do NOT hand-edit — edit files in sdk-web/src/ and re-run build-umd.mjs.
//
// Zero-dependency UMD bundle:
//   - Browser (<script src="honour.js"> on file://, HTTP, HTTPS): exposes `globalThis.Perimeter`
//   - CommonJS (require('./honour.cjs') or require('@perimeter-protocol/sdk-web')): exports full API
//   - ESM: import from '@perimeter-protocol/sdk-web' (sdk-web/src/index.js)
//
// 100% parity with Rust `crates/perimeter-core`, `docs/specs/SPEC.md`,
// `docs/specs/SPEC-V2.md`, `docs/specs/SPEC-GATT.md`, `docs/specs/SPEC-OPENXR.md`,
// and `docs/guides/VERIFY.md`.
// Zero face detection, zero biometrics, zero network calls.
// License: Apache-2.0.

(function (root, factory) {
  var api = factory();
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
  if (root) {
    root.Perimeter = api;
  }
})(typeof globalThis !== 'undefined' ? globalThis : (typeof self !== 'undefined' ? self : this), function () {
  'use strict';

  // ==========================================================================
  // src/constants.js
  // ==========================================================================
  /**
   * PERIMETER Protocol constants (v0.7.0).
   * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
   * `docs/specs/SPEC-V2.md`, `docs/specs/SPEC-GATT.md`, and `docs/specs/SPEC-OPENXR.md`.
   */

  const SDK_VERSION = '0.7.0';

  /** PERIMETER-1 signal version string (docs/specs/SPEC.md §3.1). */
  const VERSION = 'PERIMETER-1';

  /** PERIMETER-2 Ed25519/BLE version string (docs/specs/SPEC-V2.md §4.2). */
  const VERSION_V2 = 'PERIMETER-2';

  /**
   * Graduated receipt wire version (docs/specs/SPEC-V2.md §5,
   * graduation 2026-12-14): mandatory per-flag `flags_honoured`,
   * canonical v4 signed form. The old PERIMETER-2 receipt without
   * graduation is rejected, never read as honoured.
   */
  const RECEIPT_VERSION = 'PERIMETER-3';

  /** Unlinkable salted presence commitment version string (v0.7.0). */
  const COMMITMENT_VERSION = 'PERIMETER-COMMIT-V1';

  /** Provisional BLE service UUID (ASCII "PERIMETER" + 0x00 + ...0001; docs/specs/SPEC-V2.md §2.1). */
  const PERIMETER_BLE_SERVICE_UUID = '50455249-4D45-5445-5200-000000000001';

  /** Provisional GATT signal characteristic UUID (docs/specs/SPEC-GATT.md §2.1). */
  const PERIMETER_GATT_SIGNAL_CHAR_UUID = '50455249-4D45-5445-5200-000000000002';

  /** Provisional GATT receipt characteristic UUID (docs/specs/SPEC-GATT.md §2.1). */
  const PERIMETER_GATT_RECEIPT_CHAR_UUID = '50455249-4D45-5445-5200-000000000003';

  /** BLE advertisement format version byte (docs/specs/SPEC-V2.md §2.2). */
  const BLE_ADVERTISEMENT_VERSION = 0x02;

  /** Exact BLE advertisement payload length in bytes (docs/specs/SPEC-V2.md §2.2). */
  const BLE_ADVERTISEMENT_LEN = 10;

  /** Ephemeral ID rotation period: 15 minutes in seconds (docs/specs/SPEC-V2.md §2.4). */
  const EPHEMERAL_ID_ROTATION_SECS = 900;

  /** Identifier rotation period: subject, ephemeral_id, MAC (via OS) and the
   * presented window key rotate together, at most every 15 minutes
   * (docs/specs/SPEC-V2.md §2.4, hardening 2026-12-14). */
  const IDENTIFIER_ROTATION_SECS = 900;

  /** Maximum lifetime of the PRESENTED window key: 15 minutes. The 30-day
   * device master key never leaves the device and is never presented. */
  const WINDOW_KEY_LIFETIME_SECS = 900;

  /** Maximum signal lifetime in seconds: expires_at - issued_at <= 3600,
   * issued_at required. Revocation = stop emitting + short expiry. */
  const MAX_SIGNAL_LIFETIME_SECS = 3600;

  /** Normative clock tolerance (spec-hardening I-17): ±120 s, inclusive
   * bounds, applied symmetrically to the validity window
   * (`issued_at`/`expires_at`) by honouring devices and receipt
   * verification by default. Valid iff `now + 120 >= issued_at` and
   * `now <= expires_at + 120` (±119/±120 s valid, ±121 s invalid).
   * It never extends the 1 h max lifetime, never widens an `allow`
   * exemption (`until` stays exact — tolerance widens protection, never
   * exemption), and never applies to signature validity itself.
   * Callers may choose stricter (down to 0); more than 120 s is
   * non-conforming and rejected by the high-level JS options. */
  const CLOCK_TOLERANCE_SECS = 120;

  /** Maximum number of allow entries in a signal. */
  const MAX_ALLOW_ENTRIES = 8;

  /** Maximum signal JSON size in bytes, any transport. 768 (not 512): the
   * hardened full form (128-bit subject, authenticated allow, Ed25519 window
   * key + signature) measures ~582 bytes compact. */
  const MAX_SIGNAL_JSON_BYTES = 768;

  /** The only pairing mode in v1: scene protection by presence. Per-person
   * pairing does not exist in the v1 spec (roadmap v2+). */
  const PAIRING_MODE_SCENE = 'scene';

  /** Device MASTER key lifetime: 30 days. Never presented to sensors —
   * only the 15-minute window key is (docs/specs/SPEC-V2.md §4.3). */
  const ED25519_KEY_LIFETIME_SECS = 2592000;

  /** Old Ed25519 key verification grace window: 7 days in seconds (docs/specs/SPEC-V2.md §4.3). */
  const ED25519_GRACE_SECS = 604800;

  /** Maximum GATT payload size in bytes including 2-byte u16 LE length header (docs/specs/SPEC-GATT.md §2.2). */
  const GATT_MAX_PAYLOAD_BYTES = 770;

  /** Maximum total duration of a single ephemeral GATT session in seconds (docs/specs/SPEC-GATT.md §3). */
  const GATT_SESSION_TIMEOUT_SECS = 5;

  /** Maximum receipt JSON size in bytes, any transport (parity Rust). */
  const MAX_RECEIPT_JSON_BYTES = 768;

  /** GATT rate-limit window in seconds (SPEC-GATT.md §3, issue #15). */
  const GATT_RATE_LIMIT_WINDOW_SECS = 60;
  /** GATT sessions accepted per peer per window: 1 (SPEC-GATT.md §3). */
  const GATT_RATE_LIMIT_PER_PEER = 1;
  /** Global GATT session-start ceiling per window, all peers combined:
   * bounds ephemeral_id-rotation floods (parity Rust `GattRateLimiter`). */
  const GATT_RATE_LIMIT_GLOBAL = 30;
  /** Maximum peers tracked simultaneously by the rate limiter. */
  const GATT_RATE_LIMIT_MAX_PEERS = 256;

  /** Canonical list of PERIMETER-1 protection flags (docs/specs/SPEC.md §4). */
  const KNOWN_FLAGS = Object.freeze([
    'no-face',
    'no-voice',
    'no-identify',
    'no-retain',
  ]);

  /**
   * Closed set of per-flag honour statuses in a graduated receipt
   * (docs/specs/SPEC-V2.md §5), in canonical v4 byte order
   * (0 = not-requested, 1 = honoured, 2 = not-honoured, 3 = exempted).
   * `exempted` is only possible on no-face/no-voice.
   */
  const FLAG_HONOUR_STATUSES = Object.freeze([
    'not-requested',
    'honoured',
    'not-honoured',
    'exempted',
  ]);

  // ==========================================================================
  // src/errors.js
  // ==========================================================================
  /**
   * Structured error class & error codes matching `perimeter-core`.
   */

  const ERROR_CODES = Object.freeze({
    INVALID_JSON: 'INVALID_JSON',
    MISSING_FIELD: 'MISSING_FIELD',
    UNSUPPORTED_VERSION: 'UNSUPPORTED_VERSION',
    EXPIRED: 'EXPIRED',
    NOT_YET_VALID: 'NOT_YET_VALID',
    TIMESTAMP_OUT_OF_RANGE: 'TIMESTAMP_OUT_OF_RANGE',
    BAD_SIGNATURE: 'BAD_SIGNATURE',
    INVALID_SUBJECT: 'INVALID_SUBJECT',
    INVALID_FLAG: 'INVALID_FLAG',
    INVALID_CANONICAL_FIELD: 'INVALID_CANONICAL_FIELD',
    INVALID_BLE_FRAME: 'INVALID_BLE_FRAME',
    INVALID_GATT_PAYLOAD: 'INVALID_GATT_PAYLOAD',
    PAYLOAD_TOO_LARGE: 'PAYLOAD_TOO_LARGE',
    ED25519_NOT_AVAILABLE: 'ED25519_NOT_AVAILABLE',
    INVALID_KEY: 'INVALID_KEY',
    CHAIN_INTEGRITY_ERROR: 'CHAIN_INTEGRITY_ERROR',
    WASM_ERROR: 'WASM_ERROR',
  });

  class PerimeterError extends Error {
    /**
     * @param {string} code
     * @param {string} message
     * @param {Record<string, unknown>} [details]
     */
    constructor(code, message, details) {
      super(message);
      this.name = 'PerimeterError';
      this.code = code;
      if (details !== undefined) {
        this.details = details;
      }
      if (Object.setPrototypeOf) {
        Object.setPrototypeOf(this, new.target.prototype);
      }
    }
  }

  // ==========================================================================
  // src/flags.js
  // ==========================================================================
  /**
   * Graduated per-flag honour declarations (docs/specs/SPEC-V2.md §5,
   * anti-abuse doctrine §3.3): each flag is declared individually in
   * the receipt — `honoured`, `not-honoured`, `not-requested`, or
   * `exempted` (authenticated `allow`, no-face/no-voice only) — never
   * folded into a global "protected" boolean. `no-face` is reversible
   * blur, `no-retain` destroys potential evidence, `no-identify` is
   * absolute, `no-voice` suspends scene audio: the receipt must say
   * which is which. No status names or identifies the emitter.
   *
   * Parity with Rust `FlagHonourStatus` / `FlagsHonoured`
   * (`crates/perimeter-core/src/receipt.rs`).
   */



  function isPlainObjectLocal(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
  }

  /** Canonical v4 status byte (SPEC-V2.md §5.1): fixed flag order. */
  function flagHonourStatusCode(status) {
    const code = FLAG_HONOUR_STATUSES.indexOf(status);
    if (code < 0) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid flag honour status: ${String(status)}`
      );
    }
    return code;
  }

  /**
   * Strictly parse a `flags_honoured` declaration: mandatory object,
   * exactly the 4 known flags, closed status set. Unlike signal flags
   * (golden rule), an unknown key or status in a *declaration* is
   * rejected, never interpreted. `exempted` on no-identify/no-retain
   * is rejected here: those flags are never lifted by anyone.
   * @param {unknown} value
   * @returns {{ 'no-face': string, 'no-voice': string, 'no-identify': string, 'no-retain': string }}
   */
  function parseFlagsHonoured(value) {
    if (value === undefined || value === null) {
      throw new PerimeterError(
        ERROR_CODES.MISSING_FIELD,
        'Missing required field: flags_honoured'
      );
    }
    if (!isPlainObjectLocal(value)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid flags_honoured: expected JSON object'
      );
    }
    const keys = Object.keys(value);
    if (keys.length !== KNOWN_FLAGS.length) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid flags_honoured: must declare exactly the 4 flags, got ${keys.length} key(s)`
      );
    }
    const out = {};
    for (let i = 0; i < KNOWN_FLAGS.length; i++) {
      const name = KNOWN_FLAGS[i];
      if (!Object.prototype.hasOwnProperty.call(value, name)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid flags_honoured: missing ${name}`
        );
      }
      const status = value[name];
      if (!FLAG_HONOUR_STATUSES.includes(status)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid flags_honoured.${name}: must be "honoured", "not-honoured", "not-requested" or "exempted"`
        );
      }
      if (status === 'exempted' && i > 1) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid flags_honoured.${name}: "exempted" is impossible — no-identify and no-retain are never lifted`
        );
      }
      out[name] = status;
    }
    return out;
  }

  /**
   * Declaration of a sensor applying the whole request: requested
   * flags `honoured`, the rest `not-requested` (never inflated).
   * @param {Record<string, unknown>} requestedFlags signal `flags` object
   */
  function defaultFlagsHonoured(requestedFlags) {
    const out = {};
    for (const name of KNOWN_FLAGS) {
      out[name] = requestedFlags && requestedFlags[name] === true ? 'honoured' : 'not-requested';
    }
    return out;
  }

  /**
   * Statuses from requested vs effectively applied flags:
   * requested+applied = `honoured`, requested not applied =
   * `not-honoured`, not requested = `not-requested` even if applied
   * for the scene.
   */
  function flagsHonouredFromRequested(requestedFlags, honouredFlags) {
    const out = {};
    for (const name of KNOWN_FLAGS) {
      if (!requestedFlags || requestedFlags[name] !== true) {
        out[name] = 'not-requested';
      } else if (honouredFlags && honouredFlags[name] === true) {
        out[name] = 'honoured';
      } else {
        out[name] = 'not-honoured';
      }
    }
    return out;
  }

  /**
   * Statuses from a policy decision: `effectiveFlags` is the applied
   * union after any exemption. A requested flag lifted by an
   * authenticated scene exemption declares `exempted` — no-face and
   * no-voice only; no-identify/no-retain stay `not-honoured` if not
   * effective, never exempted.
   */
  function flagsHonouredFromPolicy(requestedFlags, effectiveFlags, scopeExempted) {
    const out = flagsHonouredFromRequested(requestedFlags, effectiveFlags);
    if (scopeExempted) {
      for (const name of ['no-face', 'no-voice']) {
        if (
          requestedFlags &&
          requestedFlags[name] === true &&
          (!effectiveFlags || effectiveFlags[name] !== true)
        ) {
          out[name] = 'exempted';
        }
      }
    }
    return out;
  }

  /**
   * Consistency with the bound signal's requested flags (SPEC-V2.md
   * §5): `not-requested` ⟺ not requested; `exempted` only on
   * no-face/no-voice.
   */
  function flagsHonouredConsistent(flagsHonoured, requestedFlags) {
    const fh = parseFlagsHonoured(flagsHonoured);
    for (let i = 0; i < KNOWN_FLAGS.length; i++) {
      const name = KNOWN_FLAGS[i];
      const requested = Boolean(requestedFlags && requestedFlags[name] === true);
      const status = fh[name];
      if (status === 'not-requested') {
        if (requested) return false;
      } else if (!requested) {
        return false;
      }
      if (status === 'exempted' && i > 1) return false;
    }
    return true;
  }

  /**
   * True iff every requested flag is `honoured` — or `exempted` when
   * `exemptionsVerified` is true. An unverified exemption never
   * counts as honour.
   */
  function requestedFlagsAllHonoured(flagsHonoured, requestedFlags, exemptionsVerified) {
    if (!flagsHonouredConsistent(flagsHonoured, requestedFlags)) return false;
    const fh = parseFlagsHonoured(flagsHonoured);
    return KNOWN_FLAGS.every((name) => {
      const status = fh[name];
      if (status === 'not-requested' || status === 'honoured') return true;
      if (status === 'exempted') return exemptionsVerified === true;
      return false;
    });
  }

  // ==========================================================================
  // src/json.js
  // ==========================================================================
  /**
   * Strict RFC 8259 JSON parser (zero dependency), parity with Rust
   * `crates/perimeter-core/src/json.rs`.
   *
   * Why not `JSON.parse`: it silently keeps the LAST duplicate key, accepts
   * some malformed numbers via coercion downstream, and gives two conforming
   * implementations two different readings of the same signal (parser
   * differential, spec-hardening I-04). This parser rejects:
   * - duplicate keys at any nesting level,
   * - trailing garbage, trailing commas, single quotes, unquoted keys,
   * - control characters (U+0000–U+001F) unescaped in strings,
   * - invalid escapes and unpaired UTF-16 surrogates in `\uXXXX`,
   * - numbers with leading zeros, leading `+`, bare `.`/`e`, NaN/Infinity,
   * - nesting deeper than MAX_JSON_DEPTH (32).
   */


  /** Maximum JSON nesting depth (parity with Rust `MAX_JSON_DEPTH`). */
  const MAX_JSON_DEPTH = 32;

  /** Maximum JSON document size (parity with Rust `MAX_JSON_BYTES`).
   * Protocol payloads are far smaller (signal/receipt ≤ 768 bytes). */
  const MAX_JSON_BYTES = 65536;

  function fail(message) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid JSON: ${message}`);
  }

  /**
   * Parse `input` as strict JSON. Throws `PerimeterError` (INVALID_JSON) on
   * any deviation from RFC 8259 or on duplicate keys.
   * @param {string} input
   * @returns {unknown}
   */
  function parseJsonStrict(input) {
    return parseJsonStrictDetailed(input).value;
  }

  /**
   * Strict parse plus metadata: `floatPaths` lists the JSON paths whose
   * number literal used a fraction or exponent (`1.0`, `1e3`). JS numbers
   * cannot distinguish `1` from `1.0` after parsing, but the Rust parser
   * can (`Int` vs `Float`) — without this, `expires_at: 1798762500.0`
   * was accepted by sdk-web and rejected by perimeter-core, exactly the
   * parser differential I-04 forbids. Protocol validators reject float
   * literals in integer fields using these paths.
   * @param {string} input
   * @returns {{ value: unknown, floatPaths: string[] }}
   */
  function parseJsonStrictDetailed(input) {
    if (typeof input !== 'string') {
      fail('expected a string');
    }
    if (input.length > MAX_JSON_BYTES) {
      fail(`document exceeds ${MAX_JSON_BYTES} bytes`);
    }
    let pos = 0;
    const len = input.length;
    const floatPaths = [];

    function skipWs() {
      while (pos < len) {
        const c = input[pos];
        if (c === ' ' || c === '\t' || c === '\n' || c === '\r') pos++;
        else break;
      }
    }

    function parseValue(depth, path) {
      // Parity with Rust: at most MAX_JSON_DEPTH nested containers (the
      // 33rd container, at depth 32, is rejected); scalars are fine.
      if (depth > MAX_JSON_DEPTH) fail(`nesting deeper than ${MAX_JSON_DEPTH}`);
      skipWs();
      if (pos >= len) fail('unexpected end of input');
      const c = input[pos];
      if (c === '{') return parseObject(depth, path);
      if (c === '[') return parseArray(depth, path);
      if (c === '"') return parseString();
      if (c === 't') return parseLiteral('true', true);
      if (c === 'f') return parseLiteral('false', false);
      if (c === 'n') return parseLiteral('null', null);
      if (c === '-' || (c >= '0' && c <= '9')) return parseNumber(path);
      fail(`unexpected character ${JSON.stringify(c)} at offset ${pos}`);
    }

    function parseLiteral(word, value) {
      if (input.startsWith(word, pos)) {
        pos += word.length;
        return value;
      }
      fail(`invalid literal at offset ${pos}`);
    }

    function parseObject(depth, path) {
      if (depth >= MAX_JSON_DEPTH) fail(`nesting deeper than ${MAX_JSON_DEPTH}`);
      pos++; // {
      const obj = {};
      const seen = new Set();
      skipWs();
      if (input[pos] === '}') {
        pos++;
        return obj;
      }
      for (;;) {
        skipWs();
        if (input[pos] !== '"') fail(`expected string key at offset ${pos}`);
        const key = parseString();
        if (seen.has(key)) fail(`duplicate key ${JSON.stringify(key)}`);
        seen.add(key);
        skipWs();
        if (input[pos] !== ':') fail(`expected ':' at offset ${pos}`);
        pos++;
        const value = parseValue(depth + 1, path ? `${path}.${key}` : key);
        // defineProperty so "__proto__" is a plain data key, never a setter.
        Object.defineProperty(obj, key, {
          value,
          enumerable: true,
          writable: true,
          configurable: true,
        });
        skipWs();
        if (input[pos] === ',') {
          pos++;
          continue;
        }
        if (input[pos] === '}') {
          pos++;
          return obj;
        }
        fail(`expected ',' or '}' at offset ${pos}`);
      }
    }

    function parseArray(depth, path) {
      if (depth >= MAX_JSON_DEPTH) fail(`nesting deeper than ${MAX_JSON_DEPTH}`);
      pos++; // [
      const arr = [];
      skipWs();
      if (input[pos] === ']') {
        pos++;
        return arr;
      }
      for (;;) {
        arr.push(parseValue(depth + 1, `${path}.${arr.length}`));
        skipWs();
        if (input[pos] === ',') {
          pos++;
          continue;
        }
        if (input[pos] === ']') {
          pos++;
          return arr;
        }
        fail(`expected ',' or ']' at offset ${pos}`);
      }
    }

    function parseHex4() {
      const hex = input.slice(pos, pos + 4);
      if (!/^[0-9a-fA-F]{4}$/.test(hex)) fail(`invalid \\u escape at offset ${pos}`);
      pos += 4;
      return parseInt(hex, 16);
    }

    function parseString() {
      pos++; // opening quote
      let out = '';
      for (;;) {
        if (pos >= len) fail('unterminated string');
        const c = input[pos];
        if (c === '"') {
          pos++;
          return out;
        }
        if (c === '\\') {
          pos++;
          const esc = input[pos];
          pos++;
          switch (esc) {
            case '"': out += '"'; break;
            case '\\': out += '\\'; break;
            case '/': out += '/'; break;
            case 'b': out += '\b'; break;
            case 'f': out += '\f'; break;
            case 'n': out += '\n'; break;
            case 'r': out += '\r'; break;
            case 't': out += '\t'; break;
            case 'u': {
              const first = parseHex4();
              if (first >= 0xd800 && first <= 0xdbff) {
                if (input[pos] !== '\\' || input[pos + 1] !== 'u') {
                  fail('unpaired high surrogate in \\u escape');
                }
                pos += 2;
                const second = parseHex4();
                if (second < 0xdc00 || second > 0xdfff) {
                  fail('unpaired high surrogate in \\u escape');
                }
                out += String.fromCharCode(first, second);
              } else if (first >= 0xdc00 && first <= 0xdfff) {
                fail('unpaired low surrogate in \\u escape');
              } else {
                out += String.fromCharCode(first);
              }
              break;
            }
            default:
              fail(`invalid escape \\${esc ?? ''} at offset ${pos - 1}`);
          }
          continue;
        }
        if (c < ' ') fail('unescaped control character in string');
        out += c;
        pos++;
      }
    }

    function parseNumber(path) {
      const start = pos;
      if (input[pos] === '-') pos++;
      if (input[pos] === '0') {
        pos++;
      } else if (input[pos] >= '1' && input[pos] <= '9') {
        while (input[pos] >= '0' && input[pos] <= '9') pos++;
      } else {
        fail(`invalid number at offset ${start}`);
      }
      if (input[pos] === '.') {
        pos++;
        if (!(input[pos] >= '0' && input[pos] <= '9')) {
          fail(`invalid number fraction at offset ${start}`);
        }
        while (input[pos] >= '0' && input[pos] <= '9') pos++;
      }
      if (input[pos] === 'e' || input[pos] === 'E') {
        pos++;
        if (input[pos] === '+' || input[pos] === '-') pos++;
        if (!(input[pos] >= '0' && input[pos] <= '9')) {
          fail(`invalid number exponent at offset ${start}`);
        }
        while (input[pos] >= '0' && input[pos] <= '9') pos++;
      }
      const literal = input.slice(start, pos);
      // Parity with Rust i128: integer literals beyond 39 digits are
      // rejected, never silently rounded to a float approximation.
      if (!/[.eE]/.test(literal) && literal.replace('-', '').length > 39) {
        fail(`integer out of range at offset ${start}`);
      }
      if (literal.includes('.') || literal.includes('e') || literal.includes('E')) {
        floatPaths.push(path);
      }
      const value = Number(literal);
      if (!Number.isFinite(value)) fail(`number out of range at offset ${start}`);
      return value;
    }

    const value = parseValue(0, '');
    skipWs();
    if (pos !== len) fail(`trailing characters at offset ${pos}`);
    return { value, floatPaths };
  }

  // ==========================================================================
  // src/crypto.js
  // ==========================================================================
  /**
   * Zero-dependency cryptography primitives for PERIMETER:
   * - Synchronous pure-JS SHA-256 (FIPS 180-4) with proper 64-bit bit-length encoding
   * - Synchronous HMAC-SHA-256 (RFC 2104 / RFC 4231)
   * - Spec-compliant UTF-8 encode/decode (unpaired surrogate -> U+FFFD, fatal decode)
   * - Constant-time comparison
   * - Async WebCrypto Ed25519 (RFC 8410 PKCS#8) with injectable custom provider and
   *   honest ED25519_NOT_AVAILABLE refusal when unavailable (docs/specs/SPEC-V2.md §4.5).
   */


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
  function utf8BytesFallback(text) {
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
  function utf8Bytes(text) {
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
  function utf8DecodeStrict(input) {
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
  function toUint8Array(input, errorCode = ERROR_CODES.INVALID_JSON) {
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
  function bytesToHex(bytes) {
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
  function hexToBytes(hex, expectedByteLength, errorCode = ERROR_CODES.INVALID_KEY) {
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
  function constantTimeEqual(a, b) {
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
  function sha256Bytes(input) {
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
  function sha256Hex(input) {
    return bytesToHex(sha256Bytes(input));
  }

  /**
   * Synchronous pure-JS HMAC-SHA-256 (RFC 2104) returning a 32-byte Uint8Array.
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} key
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[] | string} message
   * @returns {Uint8Array}
   */
  function hmacSha256Bytes(key, message) {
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
  function hmacSha256Hex(key, message) {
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
  function hkdfSha256(salt, ikm, info, length) {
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
  async function isEd25519Supported(opts = {}) {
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
  async function deriveEd25519PublicKey(secretKey, opts = {}) {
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
  async function signEd25519(message, secretKey, opts = {}) {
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
  async function verifyEd25519(message, publicKey, signature, opts = {}) {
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

  // ==========================================================================
  // src/signal.js
  // ==========================================================================
  /**
   * PERIMETER-1 / PERIMETER-2 Signal parsing, validation, canonicalization,
   * serialization, HMAC/Ed25519 signing & verification, key rotation, and
   * `.well-known/perimeter` manifest discrimination.
   *
   * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
   * `docs/specs/SPEC-V2.md`, and `docs/guides/PLACE.md`.
   */





  /** Canonical delimiters (`|`, `:`, `,`) and ASCII control chars (0x00–0x1F, 0x7F).
   * Legacy helper; validation now uses the closed token charset below. */
  const FORBIDDEN_CANONICAL_RE = /[|:,\x00-\x1f\x7f]/;

  /** Closed token charset for subject / allow.scope / place_id (SPEC.md §3.2):
   * `^[a-z0-9][a-z0-9-]{0,63}$`. Defense in depth on top of the
   * length-prefixed canonical v3. */
  const CANONICAL_TOKEN_RE = /^[a-z0-9][a-z0-9-]{0,63}$/;

  function isCanonicalToken(value) {
    return typeof value === 'string' && CANONICAL_TOKEN_RE.test(value);
  }

  function isPlainObject(v) {
    return v !== null && typeof v === 'object' && !Array.isArray(v);
  }

  function isUnsignedSafeInt(v) {
    return typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
  }

  function isUint32(v) {
    return typeof v === 'number' && Number.isSafeInteger(v) && v >= 0 && v <= 0xffffffff;
  }

  function isHexString(str, exactLen) {
    return typeof str === 'string' && str.length === exactLen && /^[0-9a-fA-F]+$/.test(str);
  }

  /**
   * Normalize Unix timestamp in seconds. Floats (e.g. `Date.now() / 1000`) are
   * floored consistently to integer Unix seconds matching Rust `u64`.
   * @param {number | undefined | null} now
   * @returns {number}
   */
  function normalizeNow(now) {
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
  function normalizeMaxSkewSecs(opts) {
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
  function compareUtf8(a, b) {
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
  function rejectFloatLiteral(floatPaths, path, label) {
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
  function parseSignal(input) {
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
  function serializeSignal(signal, opts = {}) {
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
  function isExpired(signal, now, opts) {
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
  function validateSignalAt(signal, now, opts) {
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
  function isSignalValidAt(signal, now, opts) {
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
  function allows(signal, scope, now) {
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
  function placeKeyHash(placePublicKey) {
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
  function allowsAuthenticated(signal, scope, placePublicKey, now) {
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
  async function allowsAuthenticatedVerified(signal, scope, placePublicKey, now, opts = {}) {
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
  function allowsAuthenticatedAnyScope(signal, placePublicKey, now) {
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
  async function allowsAuthenticatedAnyScopeVerified(signal, placePublicKey, now, opts = {}) {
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
  function flagsAny(flagsOrSignal) {
    if (!isPlainObject(flagsOrSignal)) return false;
    const f = isPlainObject(flagsOrSignal.flags) ? flagsOrSignal.flags : flagsOrSignal;
    return Boolean(f['no-face'] || f['no-voice'] || f['no-identify'] || f['no-retain']);
  }

  /**
   * Returns `true` if no protection flags are enabled.
   * @param {Record<string, unknown>} flagsOrSignal
   * @returns {boolean}
   */
  function flagsNone(flagsOrSignal) {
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
  function canonicalString(signal) {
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
  function ed25519CanonicalString(signal, publicKey) {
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
  function canonicalV3(signal, opts = {}) {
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
  function canonicalV3Hex(signal, opts = {}) {
    return bytesToHex(canonicalV3(signal, opts));
  }

  /**
   * SHA-256 hex `signal_hash` for ReceiptV2: domain-separated hash of the
   * canonical v3 of the signal actually presented (issued_at, algorithm,
   * presented key and allow entries bound). Parity with Rust `signal_hash`.
   * @param {string | Record<string, unknown>} signal
   * @returns {string}
   */
  function signalHash(signal) {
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
  function signSignalHmac(signal, key) {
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
  function verifySignalHmac(signal, key) {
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
  async function signSignalEd25519(signal, secretKey, opts = {}) {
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
  async function verifySignalEd25519(signal, opts = {}) {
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
  function needsKeyRotation(createdAt, now) {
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
  function oldKeyStillVerifiable(rotatedAt, now) {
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
  function parseWellKnown(input) {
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

  // ==========================================================================
  // src/ble.js
  // ==========================================================================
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





  /**
   * Generate a cryptographically random 32-bit unsigned ephemeral ID.
   * Uses CSPRNG (`crypto.getRandomValues`) — never `Math.random()`.
   * @returns {number}
   */
  function randomEphemeralId() {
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
  function encodeBleAdvertisement(adv) {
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
  function decodeBleAdvertisement(input) {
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
  function bleFromSignal(signal, ephemeralId) {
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
  function isBleExpired(adv, now, opts) {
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
  function decodeBleAdvertisementAt(input, now, opts) {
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
  function validateBleAdvertisementAt(adv, now, opts) {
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
  function rotationWindow(now) {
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
  function deriveEphemeralSubject(deviceSeed, now, activationNonce) {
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
  function deriveEphemeralId(deviceSeed, now, activationNonce) {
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
  function deriveWindowKeySeed(deviceSeed, now, activationNonce) {
    return hkdfSha256('PERIMETER-3-WINDOW-KEY', deviceSeed, rotationInfo(now, activationNonce), 32);
  }

  // ==========================================================================
  // src/merkle.js
  // ==========================================================================
  /**
   * Domain-Separated SHA-256 Binary Merkle Tree & Hash-Chained Audit Entries.
   *
   * 100% bit-for-bit parity with Rust `crates/perimeter-core/src/receipt.rs`:
   * - `computeChainedEntryHash(seq, prevHashBytes32, receipt)`:
   *     SHA-256("PERIMETER-CHAIN-ENTRY\0" || u64_be(seq) || prev_hash_32
   *             || u32_be(canon.len) || utf8(canon) || (1 || sig_64 | 0))
   * - `merkleLeafHash(entryHashBytes32)`:
   *     SHA-256("PERIMETER-MERKLE-LEAF\0" || entry_hash_32)
   * - `merkleNodeHash(left32, right32)`:
   *     SHA-256("PERIMETER-MERKLE-NODE\0" || left_32 || right_32)
   *   (odd levels duplicate the trailing node, matching `ReceiptChain::merkle_root`).
   */







  const MERKLE_LEAF_DOMAIN = utf8Bytes('PERIMETER-MERKLE-LEAF\0');
  const MERKLE_NODE_DOMAIN = utf8Bytes('PERIMETER-MERKLE-NODE\0');
  const CHAIN_ENTRY_DOMAIN = utf8Bytes('PERIMETER-CHAIN-ENTRY\0');

  /** 32 zero bytes (64-char hex) used as `prev_hash` for seq 0 in a receipt chain. */
  const GENESIS_PREV_HASH_HEX = '00'.repeat(32);

  function merkleNormalizeHash32(input, label) {
    if (typeof input === 'string') {
      return hexToBytes(input, 32, ERROR_CODES.CHAIN_INTEGRITY_ERROR);
    }
    const bytes = toUint8Array(input, ERROR_CODES.CHAIN_INTEGRITY_ERROR);
    if (bytes.length !== 32) {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        `${label} must be exactly 32 bytes (or 64 hex chars), got ${bytes.length} bytes`
      );
    }
    return bytes;
  }

  function merkleWriteU32Be(buf, offset, value) {
    buf[offset] = (value >>> 24) & 0xff;
    buf[offset + 1] = (value >>> 16) & 0xff;
    buf[offset + 2] = (value >>> 8) & 0xff;
    buf[offset + 3] = value & 0xff;
  }

  function merkleWriteU64Be(buf, offset, value) {
    let v;
    if (typeof value === 'bigint') {
      if (value < 0n || value > 0xffffffffffffffffn) {
        throw new PerimeterError(
          ERROR_CODES.CHAIN_INTEGRITY_ERROR,
          'u64 value out of range (0..=2^64-1)'
        );
      }
      v = value;
    } else if (isUnsignedSafeInt(value)) {
      v = BigInt(value);
    } else {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        'Expected non-negative integer or bigint for u64 field'
      );
    }
    buf[offset] = Number((v >> 56n) & 0xffn);
    buf[offset + 1] = Number((v >> 48n) & 0xffn);
    buf[offset + 2] = Number((v >> 40n) & 0xffn);
    buf[offset + 3] = Number((v >> 32n) & 0xffn);
    buf[offset + 4] = Number((v >> 24n) & 0xffn);
    buf[offset + 5] = Number((v >> 16n) & 0xffn);
    buf[offset + 6] = Number((v >> 8n) & 0xffn);
    buf[offset + 7] = Number(v & 0xffn);
  }

  /**
   * Normalize a graduated PERIMETER-3 receipt input (object or JSON
   * string) into its canonical v4 bytes and optional 64-byte Ed25519
   * signature bytes, matching `crates/perimeter-core/src/receipt.rs`.
   */
  function merkleExtractReceiptFields(receipt) {
    let obj;
    let floatPaths = [];
    if (typeof receipt === 'string') {
      const detailed = parseJsonStrictDetailed(receipt);
      obj = detailed.value;
      floatPaths = detailed.floatPaths;
    } else {
      obj = receipt;
    }
    for (const field of ['cameras_seen', 'honoured', 'stored', 'timestamp']) {
      rejectFloatLiteral(floatPaths, field, field);
    }
    if (!isPlainObject(obj)) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid receipt: expected JSON object');
    }
    if (obj.version !== RECEIPT_VERSION) {
      throw new PerimeterError(
        obj.version === undefined || obj.version === null
          ? ERROR_CODES.MISSING_FIELD
          : ERROR_CODES.UNSUPPORTED_VERSION,
        `Invalid or unsupported receipt version: ${String(obj.version)}`
      );
    }
    for (const field of ['cameras_seen', 'honoured', 'stored']) {
      if (obj[field] === undefined || obj[field] === null) {
        throw new PerimeterError(ERROR_CODES.MISSING_FIELD, `Missing required field: ${field}`);
      }
      if (!isUint32(obj[field])) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid ${field}: expected unsigned 32-bit integer`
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
        'Invalid signal_hash: expected 64 hex characters'
      );
    }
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
    let placeId = null;
    if (obj.place_id !== undefined && obj.place_id !== null) {
      if (!isCanonicalToken(obj.place_id)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_CANONICAL_FIELD,
          'Invalid place_id: must match ^[a-z0-9][a-z0-9-]{0,63}$'
        );
      }
      placeId = obj.place_id;
    }
    let sigBytes = null;
    if (obj.camera_signature !== undefined && obj.camera_signature !== null) {
      if (!isHexString(obj.camera_signature, 128)) {
        throw new PerimeterError(
          ERROR_CODES.BAD_SIGNATURE,
          'Invalid camera_signature: expected 128 hex characters'
        );
      }
      sigBytes = hexToBytes(obj.camera_signature, 64, ERROR_CODES.BAD_SIGNATURE);
    }
    // Graduated per-flag declaration, strict (parity parseReceipt).
    const flagsHonoured = parseFlagsHonoured(obj.flags_honoured);
    // Canonical v4 bytes (the signed form), parity with Rust
    // ReceiptV2::receipt_canonical_v4 — no separator collisions.
    const parts = [
      utf8Bytes('PERIMETER-4-RECEIPT\0'),
      utf8Bytes(PAIRING_MODE_SCENE),
      new Uint8Array([0]),
    ];
    const pushU32 = (value) => {
      const out = new Uint8Array(4);
      merkleWriteU32Be(out, 0, value);
      parts.push(out);
    };
    const pushU64 = (value) => {
      const out = new Uint8Array(8);
      merkleWriteU64Be(out, 0, value);
      parts.push(out);
    };
    const pushLp = (value) => {
      const bytes = utf8Bytes(value);
      pushU32(bytes.length);
      parts.push(bytes);
    };
    pushU32(obj.cameras_seen);
    pushU32(obj.honoured);
    pushU32(obj.stored);
    pushU64(obj.timestamp);
    if (placeId === null) {
      parts.push(new Uint8Array([0]));
    } else {
      parts.push(new Uint8Array([1]));
      pushLp(placeId);
    }
    pushLp(obj.signal_hash.toLowerCase());
    // I-17 declarations bound into the signed canonical form (parity Rust
    // `ReceiptV2::receipt_canonical_v4` / sdk-web `receiptCanonicalV4`):
    // absent reads as the honest defaults, anything else is rejected.
    const clock = obj.clock === undefined || obj.clock === null ? 'untrusted' : obj.clock;
    if (clock !== 'trusted' && clock !== 'untrusted') {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid clock: must be "trusted" or "untrusted"');
    }
    const placeKey =
      obj.place_key === undefined || obj.place_key === null ? 'unverified' : obj.place_key;
    if (placeKey !== 'verified' && placeKey !== 'unverified') {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid place_key: must be "verified" or "unverified"'
      );
    }
    pushLp(clock);
    pushLp(placeKey);
    // Per-flag statuses bound into the chain entry, fixed order:
    // flipping no-retain not-honoured -> honoured breaks the chain.
    parts.push(
      new Uint8Array(KNOWN_FLAGS.map((name) => flagHonourStatusCode(flagsHonoured[name])))
    );
    const canonicalBytes = new Uint8Array(parts.reduce((acc, part) => acc + part.length, 0));
    let offset = 0;
    for (const part of parts) {
      canonicalBytes.set(part, offset);
      offset += part.length;
    }
    return { canonicalBytes, sigBytes };
  }

  /**
   * Domain-separated SHA-256 hash of a Merkle leaf (`"PERIMETER-MERKLE-LEAF\0" || entryHash32`).
   * Parity with Rust `merkle_leaf_hash` (`crates/perimeter-core/src/receipt.rs`).
   *
   * @param {Uint8Array | string} entryHashBytes32
   * @returns {Uint8Array} 32-byte SHA-256 digest
   */
  function merkleLeafHash(entryHashBytes32) {
    const entry = merkleNormalizeHash32(entryHashBytes32, 'entryHash');
    const buf = new Uint8Array(MERKLE_LEAF_DOMAIN.length + 32);
    buf.set(MERKLE_LEAF_DOMAIN, 0);
    buf.set(entry, MERKLE_LEAF_DOMAIN.length);
    return sha256Bytes(buf);
  }

  /**
   * Domain-separated SHA-256 hash of an internal Merkle node
   * (`"PERIMETER-MERKLE-NODE\0" || left32 || right32`).
   * Parity with Rust `merkle_node_hash` (`crates/perimeter-core/src/receipt.rs`).
   *
   * @param {Uint8Array | string} left32
   * @param {Uint8Array | string} right32
   * @returns {Uint8Array} 32-byte SHA-256 digest
   */
  function merkleNodeHash(left32, right32) {
    const left = merkleNormalizeHash32(left32, 'left');
    const right = merkleNormalizeHash32(right32, 'right');
    const buf = new Uint8Array(MERKLE_NODE_DOMAIN.length + 64);
    buf.set(MERKLE_NODE_DOMAIN, 0);
    buf.set(left, MERKLE_NODE_DOMAIN.length);
    buf.set(right, MERKLE_NODE_DOMAIN.length + 32);
    return sha256Bytes(buf);
  }

  /**
   * Compute the domain-separated hash-chained entry digest for a graduated receipt at `seq`.
   * Bit-for-bit identical to Rust `compute_chain_entry_hash` (`crates/perimeter-core/src/receipt.rs`):
   *
   *   SHA-256(
   *     "PERIMETER-CHAIN-ENTRY\0"
   *     || u64_be(seq)
   *     || prev_hash_32
   *     || u32_be(canon_v4.length)
   *     || canon_v4
   *     || (sig ? [1, ...sig_64] : [0])
   *   )
   *
   * @param {number | bigint} seq
   * @param {Uint8Array | string} prevHashBytes32
   * @param {string | Record<string, unknown>} receipt
   * @returns {Uint8Array} 32-byte SHA-256 digest
   */
  function computeChainedEntryHash(seq, prevHashBytes32, receipt) {
    const prevHash = merkleNormalizeHash32(prevHashBytes32, 'prevHash');
    const { canonicalBytes: canonBytes, sigBytes } = merkleExtractReceiptFields(receipt);
    const tailLen = sigBytes ? 1 + 64 : 1;
    const totalLen = CHAIN_ENTRY_DOMAIN.length + 8 + 32 + 4 + canonBytes.length + tailLen;
    const buf = new Uint8Array(totalLen);

    let off = 0;
    buf.set(CHAIN_ENTRY_DOMAIN, off);
    off += CHAIN_ENTRY_DOMAIN.length;

    merkleWriteU64Be(buf, off, seq);
    off += 8;

    buf.set(prevHash, off);
    off += 32;

    merkleWriteU32Be(buf, off, canonBytes.length);
    off += 4;

    buf.set(canonBytes, off);
    off += canonBytes.length;

    if (sigBytes) {
      buf[off] = 1;
      buf.set(sigBytes, off + 1);
    } else {
      buf[off] = 0;
    }

    return sha256Bytes(buf);
  }

  /**
   * Build a complete domain-separated binary SHA-256 Merkle tree over an array of
   * 32-byte entry hashes (64-char hex strings or `Uint8Array(32)`).
   * Odd levels duplicate the trailing node (100% parity with Rust `ReceiptChain::merkle_root`).
   *
   * @param {Array<string | Uint8Array>} entryHashesHex
   * @returns {{ root: string | null, levels: string[][], leafCount: number }}
   */
  function buildMerkleTree(entryHashesHex) {
    if (!Array.isArray(entryHashesHex)) {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        'buildMerkleTree expects an array of entry hashes'
      );
    }
    if (entryHashesHex.length === 0) {
      return {
        root: null,
        levels: [],
        leafCount: 0,
      };
    }

    let level = entryHashesHex.map((h) => merkleLeafHash(h));
    const rawLevels = [level];

    while (level.length > 1) {
      const next = [];
      for (let i = 0; i < level.length; i += 2) {
        const left = level[i];
        const right = i + 1 < level.length ? level[i + 1] : left;
        next.push(merkleNodeHash(left, right));
      }
      rawLevels.push(next);
      level = next;
    }

    return {
      root: bytesToHex(level[0]),
      levels: rawLevels.map((lvl) => lvl.map((node) => bytesToHex(node))),
      leafCount: entryHashesHex.length,
    };
  }

  /**
   * Generate a compact binary SHA-256 Merkle inclusion proof for entry `index`.
   * Parity with Rust `ReceiptChain::merkle_proof`.
   *
   * @param {Array<string | Uint8Array>} entryHashesHex
   * @param {number} index
   * @returns {{
   *   leafIndex: number,
   *   leafHash: string,
   *   siblings: Array<{ hash: string, isRight: boolean }>,
   *   root: string
   * }}
   */
  function getMerkleProof(entryHashesHex, index) {
    if (!Array.isArray(entryHashesHex)) {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        'getMerkleProof expects an array of entry hashes'
      );
    }
    if (!Number.isInteger(index) || index < 0 || index >= entryHashesHex.length) {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        `Merkle proof index ${String(index)} out of bounds for ${entryHashesHex.length} entries`
      );
    }

    let level = entryHashesHex.map((h) => merkleLeafHash(h));
    const leafHash = bytesToHex(level[index]);
    let idx = index;
    const siblings = [];

    while (level.length > 1) {
      if (idx % 2 === 0) {
        const right = idx + 1 < level.length ? level[idx + 1] : level[idx];
        siblings.push({ hash: bytesToHex(right), isRight: true });
      } else {
        siblings.push({ hash: bytesToHex(level[idx - 1]), isRight: false });
      }

      const next = [];
      for (let i = 0; i < level.length; i += 2) {
        const left = level[i];
        const right = i + 1 < level.length ? level[i + 1] : left;
        next.push(merkleNodeHash(left, right));
      }
      level = next;
      idx = Math.floor(idx / 2);
    }

    return {
      leafIndex: index,
      leafHash,
      siblings,
      root: bytesToHex(level[0]),
    };
  }

  /**
   * Verify a Merkle inclusion proof against `expectedRootHex` using constant-time comparison.
   * Parity with Rust `MerkleProof::verify`.
   *
   * @param {{
   *   leafIndex?: number,
   *   leafHash?: string | Uint8Array,
   *   leaf_hash?: string | Uint8Array,
   *   siblings: Array<{ hash: string | Uint8Array, isRight?: boolean, is_right?: boolean } | [string | Uint8Array, boolean]>
   * }} proof
   * @param {string | Uint8Array} expectedRootHex
   * @returns {boolean}
   */
  function verifyMerkleProof(proof, expectedRootHex) {
    if (!isPlainObject(proof) || !Array.isArray(proof.siblings)) {
      return false;
    }
    const rawLeaf = proof.leafHash !== undefined ? proof.leafHash : proof.leaf_hash;
    if (rawLeaf === undefined || rawLeaf === null) {
      return false;
    }
    let current;
    let expectedRoot;
    try {
      current = merkleNormalizeHash32(rawLeaf, 'leafHash');
      expectedRoot = merkleNormalizeHash32(expectedRootHex, 'expectedRoot');
    } catch {
      return false;
    }

    for (let i = 0; i < proof.siblings.length; i++) {
      const step = proof.siblings[i];
      let sibRaw;
      let isRight;
      if (Array.isArray(step) && step.length === 2) {
        sibRaw = step[0];
        isRight = step[1];
      } else if (isPlainObject(step)) {
        sibRaw = step.hash;
        isRight = step.isRight !== undefined ? step.isRight : step.is_right;
      } else {
        return false;
      }
      if (typeof isRight !== 'boolean') {
        return false;
      }
      let sibBytes;
      try {
        sibBytes = merkleNormalizeHash32(sibRaw, `siblings[${i}]`);
      } catch {
        return false;
      }
      current = isRight ? merkleNodeHash(current, sibBytes) : merkleNodeHash(sibBytes, current);
    }

    return constantTimeEqual(current, expectedRoot);
  }

  // ==========================================================================
  // src/commitment.js
  // ==========================================================================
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
  function randomSaltHex() {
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
  function createPresenceCommitment(params) {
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
  function verifyPresenceCommitment(commitmentObj, opening) {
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

  // ==========================================================================
  // src/policy.js
  // ==========================================================================
  /**
   * PERIMETER Policy Engine — SCENE mode (docs/specs/SPEC.md §7.1):
   * - `decide(signal, now, faceRects, opts)` — a valid signal protects the
   *   whole scene: every detected face is blurred. PERIMETER does not know
   *   which face belongs to the emitter and never claims to; per-person
   *   pairing does not exist in v1 (roadmap v2+).
   * - `mergeSignals(signals, now)` — most protective wins across the scene.
   *
   * Zero face detection, zero biometric identification, zero network calls.
   */




  /**
   * Decide which face regions must be blurred before any storage or transmission.
   *
   * `faceRects` is an array of locally detected face bounding boxes `[{ x, y, w, h }]`.
   * Never receives images or identities.
   *
   * `no-face` is waived only by an AUTHENTICATED allow on a signal whose
   * Ed25519 window signature has been VERIFIED: `opts.scope` +
   * `opts.placePublicKey` matching the entry's `place_key_hash` +
   * `opts.signalVerified === true` (set it only after
   * `allowsAuthenticatedVerified`, or use `decideVerified`). The
   * fingerprint is public, so an unverified allow lifts nothing
   * (attack pass 2026-12-14). `no-identify`/`no-retain` never waived.
   *
   * @param {string | Record<string, unknown>} signal
   * @param {number} [now]
   * @param {Array<{ x: number, y: number, w: number, h: number }>} [faceRects]
   * @param {{ scope?: string, placePublicKey?: string | Uint8Array, maxSkewSecs?: number }} [opts]
   *   `maxSkewSecs` defaults to the normative 120 s clock tolerance
   *   (I-17): a signal issued up to 120 s "in the future" or expired up
   *   to 120 s ago still blurs the scene. The `allow` exemption below
   *   stays exact — tolerance widens protection, never exemption.
   */
  function decide(signal, now, faceRects, opts = {}) {
    const s = parseSignal(signal);
    const t = normalizeNow(now);
    const rects = Array.isArray(faceRects) ? faceRects : [];

    if (!isSignalValidAt(s, t, opts)) {
      return {
        pairing: 'scene',
        blur: false,
        regions: [],
        allowedScope: null,
        reason: 'signal not currently valid — nothing to blur',
      };
    }
    if (!s.flags['no-face']) {
      return {
        pairing: 'scene',
        blur: false,
        regions: [],
        allowedScope: null,
        reason: 'no-face not requested — nothing to blur',
      };
    }
    if (
      opts &&
      opts.signalVerified === true &&
      typeof opts.scope === 'string' &&
      opts.scope.length > 0 &&
      opts.placePublicKey !== undefined &&
      opts.placePublicKey !== null &&
      allowsAuthenticated(s, opts.scope, opts.placePublicKey, t)
    ) {
      return {
        pairing: 'scene',
        blur: false,
        regions: [],
        allowedScope: opts.scope,
        reason: `authenticated allow scope "${opts.scope}" active — no-face waived for the named place only`,
      };
    }

    return {
      pairing: 'scene',
      blur: true,
      regions: rects.map((r) => ({ x: r.x, y: r.y, w: r.w, h: r.h })),
      allowedScope: null,
      reason: 'no-face active — scene mode: blur every detected face before any storage',
    };
  }

  /**
   * Async `decide` that first verifies the signal's Ed25519 window
   * signature when an exemption is requested. This is the safe entry
   * point for honouring an `allow`: unverified/forged allows keep the
   * scene blurred.
   * @param {string | Record<string, unknown>} signal
   * @param {number} [now]
   * @param {Array<{ x: number, y: number, w: number, h: number }>} [faceRects]
   * @param {{ scope?: string, placePublicKey?: string | Uint8Array, maxSkewSecs?: number, cryptoOpts?: object }} [opts]
   */
  async function decideVerified(signal, now, faceRects, opts = {}) {
    let signalVerified = false;
    if (opts && typeof opts.scope === 'string' && opts.placePublicKey != null) {
      signalVerified = await allowsAuthenticatedVerified(
        signal,
        opts.scope,
        opts.placePublicKey,
        now,
        opts.cryptoOpts ?? {}
      );
    }
    return decide(signal, now, faceRects, { ...opts, signalVerified });
  }

  /**
   * Merge multiple signals or BLE advertisements under SPEC.md §7.5 ("most protective wins"):
   * - Expired entries are ignored.
   * - Flags are combined by logical OR (any active refusal protects the frame).
   * - `allow` scopes are intersected across all active signals with the minimum `until`
   *   (an exception only holds if EVERY active signal explicitly permits that scope).
   * - `expires_at` is the maximum expiry among active signals.
   *
   * Returns a `Signal`-compatible object ready to pass into `decide()`.
   *
   * @param {Array<string | Record<string, unknown>>} signals
   * @param {number} [now]
   * @param {{ maxSkewSecs?: number }} [opts] clock tolerance for deciding
   *   which signals are active; default normative 120 s (I-17). An
   *   `allow` entry only survives while `now <= until` exactly.
   */
  function mergeSignals(signals, now, opts) {
    if (!Array.isArray(signals)) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'mergeSignals expects an array');
    }
    const t = normalizeNow(now);
    const skew = normalizeMaxSkewSecs(opts);
    const active = [];

    for (let i = 0; i < signals.length; i++) {
      const item = signals[i];
      // Accept both full Signal (string/object) and decoded BLE advertisements (no subject)
      if (isPlainObject(item) && item.subject === undefined && isPlainObject(item.flags) && isUint32(item.expires_at)) {
        if (t <= item.expires_at + skew) {
          active.push({
            subject: `ble-${item.ephemeral_id !== undefined ? item.ephemeral_id : i}`,
            flags: {
              'no-face': item.flags['no-face'] === true,
              'no-voice': item.flags['no-voice'] === true,
              'no-identify': item.flags['no-identify'] === true,
              'no-retain': item.flags['no-retain'] === true,
            },
            allow: [],
            issued_at: Math.max(0, item.expires_at - 3600),
            expires_at: item.expires_at,
          });
        }
        continue;
      }
      const parsed = parseSignal(item);
      if (isSignalValidAt(parsed, t, { maxSkewSecs: skew })) {
        active.push(parsed);
      }
    }

    if (active.length === 0) {
      return {
        version: VERSION,
        subject: 'merged-none',
        flags: {
          'no-face': false,
          'no-voice': false,
          'no-identify': false,
          'no-retain': false,
        },
        allow: [],
        expires_at: t > 0 ? t - 1 : 0,
        issued_at: t > 3600 ? t - 3601 : 0,
        signature: null,
        sig_alg: null,
        public_key: null,
        signature_v2: null,
        active_count: 0,
      };
    }

    const mergedFlags = {
      'no-face': false,
      'no-voice': false,
      'no-identify': false,
      'no-retain': false,
    };
    let maxExpiresAt = 0;

    // Build intersected active allow scopes (minimum `until` across all active signals)
    /** @type {Map<string, number> | null} */
    let intersectedAllow = null;

    for (const s of active) {
      if (s.flags['no-face']) mergedFlags['no-face'] = true;
      if (s.flags['no-voice']) mergedFlags['no-voice'] = true;
      if (s.flags['no-identify']) mergedFlags['no-identify'] = true;
      if (s.flags['no-retain']) mergedFlags['no-retain'] = true;
      if (s.expires_at > maxExpiresAt) maxExpiresAt = s.expires_at;

      // Authenticated allow entries only, keyed by scope+place_key_hash: an
      // exception holds in the scene only if EVERY active signal grants it
      // to the same place key. Entries from signals without an Ed25519
      // signature never survive a merge (fingerprint is public/injectable);
      // the caller must still verify each signature before passing
      // `signalVerified: true` to decide() on the merged result.
      const perSignalScopes = new Map();
      for (const a of s.sig_alg === 'ed25519' ? s.allow : []) {
        if (t <= a.until && a.place_key_hash) {
          const key = `${a.scope}|${a.place_key_hash}`;
          const prev = perSignalScopes.get(key);
          if (prev === undefined || a.until > prev.until) {
            perSignalScopes.set(key, { scope: a.scope, until: a.until, place_key_hash: a.place_key_hash });
          }
        }
      }

      if (intersectedAllow === null) {
        intersectedAllow = perSignalScopes;
      } else {
        for (const [key, cur] of intersectedAllow.entries()) {
          const other = perSignalScopes.get(key);
          if (other === undefined) {
            intersectedAllow.delete(key);
          } else if (other.until < cur.until) {
            intersectedAllow.set(key, other);
          }
        }
      }
    }

    const allow = intersectedAllow ? Array.from(intersectedAllow.values()) : [];

    return {
      version: VERSION,
      subject: active.length === 1 ? active[0].subject : `merged-${active.length}`,
      flags: mergedFlags,
      allow,
      expires_at: maxExpiresAt,
      // Synthetic merged signal: issued at the start of its bounded window.
      issued_at: Math.max(0, maxExpiresAt - 3600),
      signature: null,
      sig_alg: null,
      public_key: null,
      signature_v2: null,
      active_count: active.length,
    };
  }

  // ==========================================================================
  // src/spatial.js
  // ==========================================================================
  /**
   * Spatial / OpenXR Runtime Policy Evaluator (v0.7.0).
   *
   * Mirrors Rust `crates/perimeter-core/src/policy.rs`
   * (`evaluate_openxr_frame_authenticated`) and `docs/specs/SPEC-OPENXR.md`:
   * SCENE mode (SPEC.md §7.1) — flags from every valid signal / live BLE
   * advertisement present are fused (most protective wins) and applied to
   * the whole scene: every observed face/volume is masked, including people
   * without a signal. No signal-to-face pairing is performed or claimed;
   * per-person protection does not exist in v1 (roadmap v2+).
   * - An `allow` exception lifts no-face/no-voice only when authenticated
   *   (scope + placePublicKey matching place_key_hash) for EVERY active
   *   source; a bare BLE advertisement blocks the scene exemption.
   *   no-identify/no-retain are never lifted.
   * - Produces a discreet wearer HUD indicator ("scene protected").
   *
   * Zero biometrics, zero identity lookup, zero network calls.
   */




  /**
   * Euclidean distance between two 3D poses in OpenXR session coordinates (meters).
   * Parity with Rust `Pose3D::distance_to`.
   *
   * @param {{ x: number, y: number, z: number }} a
   * @param {{ x: number, y: number, z: number }} b
   * @returns {number}
   */
  function distance3D(a, b) {
    if (!isPlainObject(a) || !isPlainObject(b)) {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'distance3D expects two { x, y, z } poses');
    }
    const dx = a.x - b.x;
    const dy = a.y - b.y;
    const dz = a.z - b.z;
    return Math.sqrt(dx * dx + dy * dy + dz * dz);
  }

  /**
   * Check whether an axis-aligned 3D bounding box (`center` + `halfExtents`) contains `point`.
   * Parity with Rust `BoundingBox3D::contains`.
   *
   * @param {{
   *   center: { x: number, y: number, z: number },
   *   halfExtents?: { x: number, y: number, z: number },
   *   half_extents?: { x: number, y: number, z: number }
   * }} box
   * @param {{ x: number, y: number, z: number }} point
   * @returns {boolean}
   */
  function boundingBoxContains(box, point) {
    if (!isPlainObject(box) || !isPlainObject(box.center) || !isPlainObject(point)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'boundingBoxContains expects a bounding box and a { x, y, z } point'
      );
    }
    const half = box.halfExtents !== undefined ? box.halfExtents : box.half_extents;
    if (!isPlainObject(half)) {
      throw new PerimeterError(
        ERROR_CODES.MISSING_FIELD,
        'BoundingBox3D requires halfExtents (or half_extents)'
      );
    }
    return (
      Math.abs(point.x - box.center.x) <= Math.abs(half.x) &&
      Math.abs(point.y - box.center.y) <= Math.abs(half.y) &&
      Math.abs(point.z - box.center.z) <= Math.abs(half.z)
    );
  }

  function spatialIsSignalValidAt(sig, nowUnix, maxSkewSecs) {
    if (nowUnix > sig.expires_at + maxSkewSecs) {
      return false;
    }
    if (sig.issued_at !== null && nowUnix + maxSkewSecs < sig.issued_at) {
      return false;
    }
    return true;
  }

  function spatialNormalizeAdvertisement(rawAdv) {
    if (rawAdv === undefined || rawAdv === null) {
      return null;
    }
    if (
      rawAdv instanceof Uint8Array ||
      rawAdv instanceof ArrayBuffer ||
      ArrayBuffer.isView(rawAdv) ||
      Array.isArray(rawAdv)
    ) {
      return decodeBleAdvertisement(rawAdv);
    }
    if (isPlainObject(rawAdv) && isPlainObject(rawAdv.flags) && isUint32(rawAdv.expires_at)) {
      return {
        version: 0x02,
        flags: {
          'no-face': rawAdv.flags['no-face'] === true,
          'no-voice': rawAdv.flags['no-voice'] === true,
          'no-identify': rawAdv.flags['no-identify'] === true,
          'no-retain': rawAdv.flags['no-retain'] === true,
        },
        expires_at: rawAdv.expires_at,
        ephemeral_id: isUint32(rawAdv.ephemeral_id) ? rawAdv.ephemeral_id : 0,
      };
    }
    throw new PerimeterError(
      ERROR_CODES.INVALID_BLE_FRAME,
      'Invalid bystander BLE advertisement'
    );
  }

  function spatialUnionFlags(target, source) {
    if (source['no-face']) target['no-face'] = true;
    if (source['no-voice']) target['no-voice'] = true;
    if (source['no-identify']) target['no-identify'] = true;
    if (source['no-retain']) target['no-retain'] = true;
  }

  /**
   * Evaluate all ephemeral bystander observations in an OpenXR passthrough frame.
   *
   * Mirrors Rust `evaluate_openxr_frame` (`crates/perimeter-core/src/policy.rs`) and
   * `docs/specs/SPEC-OPENXR.md` §2:
   * - Each bystander may provide a full GATT `signal` (or `signals` array), a BLE
   *   `advertisement` (decoded object or 10-byte binary frame), or both.
   * - If `scope` matches an active `signal.allow` entry, direct capture flags
   *   (`no-face`, `no-voice`, `no-identify`) are waived for that named scope while
   *   `no-retain` still governs long-term storage (`SPEC.md` §5).
   * - Multi-bystander Golden Rule: an `allow` exception from one bystander never
   *   waives protection for another bystander in the same frame.
   *
   * @param {{
   *   nowUnix?: number,
   *   now?: number,
   *   scope?: string | null,
   *   placeScope?: string | null,
   *   style?: 'blur' | 'pixelate' | 'silhouette',
   *   maxSkewSecs?: number,
   *   bystanders: Array<{
   *     id?: string | number,
   *     ephemeralId?: number,
   *     ephemeral_id?: number,
   *     signal?: string | Record<string, unknown> | null,
   *     signals?: Array<string | Record<string, unknown>>,
   *     advertisement?: Uint8Array | Record<string, unknown> | null,
   *     ble?: Uint8Array | Record<string, unknown> | null,
   *     faceRegion2d?: { x: number, y: number, w: number, h: number } | null,
   *     face_region_2d?: { x: number, y: number, w: number, h: number } | null,
   *     volume3d?: { center: { x: number, y: number, z: number }, halfExtents?: { x: number, y: number, z: number }, half_extents?: { x: number, y: number, z: number } } | null,
   *     volume_3d?: { center: { x: number, y: number, z: number }, halfExtents?: { x: number, y: number, z: number }, half_extents?: { x: number, y: number, z: number } } | null,
   *     distanceMeters?: number,
   *     distance_meters?: number
   *   }>
   * }} params
   * @returns {{
   *   passthroughBlurIds: Array<string | number>,
   *   muteAudioCapture: boolean,
   *   suppressIdentityOverlay: boolean,
   *   forbidRetention: boolean,
   *   protectedCount: number,
   *   wearerHudIndicator: string,
   *   blockSceneRecording: boolean,
   *   blockSpatialMeshPersistence: boolean,
   *   passthroughMasks: Array<{
   *     id: string | number,
   *     region2d: { x: number, y: number, w: number, h: number } | null,
   *     volume3d: Record<string, unknown> | null,
   *     style: 'blur' | 'pixelate' | 'silhouette',
   *     blurFace: boolean,
   *     blockIdentification: boolean,
   *     muteAudioSector: boolean,
   *     forbidMeshRetention: boolean
   *   }>,
   *   effectiveFlags: {
   *     'no-face': boolean,
   *     'no-voice': boolean,
   *     'no-identify': boolean,
   *     'no-retain': boolean
   *   },
   *   exemptedIds: Array<string | number>
   * }}
   */
  function evaluateOpenXrFrame(params) {
    if (!isPlainObject(params)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'evaluateOpenXrFrame expects an options object'
      );
    }
    if (!Array.isArray(params.bystanders)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'evaluateOpenXrFrame expects bystanders to be an array'
      );
    }

    const nowUnix = normalizeNow(params.nowUnix !== undefined ? params.nowUnix : params.now);
    const rawScope = params.scope !== undefined ? params.scope : params.placeScope;
    const scope = typeof rawScope === 'string' && rawScope.length > 0 ? rawScope : null;
    const style = params.style !== undefined ? params.style : 'blur';
    if (style !== 'blur' && style !== 'pixelate' && style !== 'silhouette') {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        `Invalid OpenXR redaction style: ${String(style)}`
      );
    }
    // Default: normative 120 s clock tolerance (I-17), parity Rust
    // `evaluate_openxr_frame_authenticated`. Explicit stricter values ok.
    const maxSkewSecs = normalizeMaxSkewSecs(
      params.maxSkewSecs !== undefined ? { maxSkewSecs: params.maxSkewSecs } : undefined
    );

    const placePublicKey =
      params.placePublicKey !== undefined ? params.placePublicKey : null;
    const frameEffective = {
      'no-face': false,
      'no-voice': false,
      'no-identify': false,
      'no-retain': false,
    };
    // Union requested before exemption: reference for graduated
    // receipt statuses (parity Rust OpenXrFrameDirective).
    const frameRequested = {
      'no-face': false,
      'no-voice': false,
      'no-identify': false,
      'no-retain': false,
    };
    const exemptedIds = [];
    let sceneProtected = false;

    const observations = [];
    for (let i = 0; i < params.bystanders.length; i++) {
      const obs = params.bystanders[i];
      if (!isPlainObject(obs)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid bystanders[${i}]: expected plain object`
        );
      }
      const bystanderId =
        obs.id !== undefined
          ? obs.id
          : obs.ephemeralId !== undefined
            ? obs.ephemeralId
            : obs.ephemeral_id !== undefined
              ? obs.ephemeral_id
              : i;
      observations.push({ obs, bystanderId });

      const contribution = {
        'no-face': false,
        'no-voice': false,
        'no-identify': false,
        'no-retain': false,
      };
      let hasSource = false;
      let validSignalCount = 0;
      let allSignalsExempted = true;

      const rawSignals = [];
      if (obs.signal !== undefined && obs.signal !== null) rawSignals.push(obs.signal);
      if (obs.signals !== undefined && obs.signals !== null) {
        if (!Array.isArray(obs.signals)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_JSON,
            `Invalid bystanders[${i}].signals: expected array`
          );
        }
        for (const raw of obs.signals) rawSignals.push(raw);
      }

      for (const rawSig of rawSignals) {
        const sig = parseSignal(rawSig);
        if (!spatialIsSignalValidAt(sig, nowUnix, maxSkewSecs)) continue;
        hasSource = true;
        spatialUnionFlags(frameRequested, sig.flags);
        validSignalCount++;
        // Exemption requires a VERIFIED Ed25519 signal signature
        // (obs.signalVerified, set only after allowsAuthenticatedVerified):
        // the place fingerprint alone is public and injectable.
        const exempted =
          obs.signalVerified === true &&
          scope !== null &&
          placePublicKey !== null &&
          allowsAuthenticated(sig, scope, placePublicKey, nowUnix);
        if (exempted) {
          if (sig.flags['no-identify']) contribution['no-identify'] = true;
          if (sig.flags['no-retain']) contribution['no-retain'] = true;
        } else {
          allSignalsExempted = false;
          spatialUnionFlags(contribution, sig.flags);
        }
      }

      const signalsExempted = validSignalCount > 0 && allSignalsExempted;
      const rawAdv = obs.advertisement !== undefined ? obs.advertisement : obs.ble;
      let advExempted = true;
      if (rawAdv !== undefined && rawAdv !== null) {
        const adv = spatialNormalizeAdvertisement(rawAdv);
        if (adv !== null && !isBleExpired(adv, nowUnix, { maxSkewSecs })) {
          hasSource = true;
          spatialUnionFlags(frameRequested, adv.flags);
          if (signalsExempted) {
            if (adv.flags['no-identify']) contribution['no-identify'] = true;
            if (adv.flags['no-retain']) contribution['no-retain'] = true;
          } else {
            advExempted = false;
            spatialUnionFlags(contribution, adv.flags);
          }
        }
      }
      if (signalsExempted && advExempted) exemptedIds.push(bystanderId);
      if (
        hasSource &&
        (contribution['no-face'] ||
          contribution['no-voice'] ||
          contribution['no-identify'] ||
          contribution['no-retain'])
      ) {
        sceneProtected = true;
      }
      spatialUnionFlags(frameEffective, contribution);
    }

    // Scene mode: mask EVERY observed region, signal or not.
    const maskScene =
      frameEffective['no-face'] ||
      frameEffective['no-identify'] ||
      frameEffective['no-retain'];
    const passthroughMasks = [];
    const passthroughBlurIds = [];
    if (maskScene) {
      for (const { obs, bystanderId } of observations) {
        const region2d =
          obs.faceRegion2d !== undefined
            ? obs.faceRegion2d
            : obs.face_region_2d !== undefined
              ? obs.face_region_2d
              : null;
        const volume3d =
          obs.volume3d !== undefined
            ? obs.volume3d
            : obs.volume_3d !== undefined
              ? obs.volume_3d
              : null;
        if (region2d === null && volume3d === null) continue;
        passthroughMasks.push({
          id: bystanderId,
          region2d,
          volume3d,
          style,
          blurFace: frameEffective['no-face'],
          blockIdentification: frameEffective['no-identify'],
          muteAudioSector: frameEffective['no-voice'],
          forbidMeshRetention: frameEffective['no-retain'],
        });
        if (frameEffective['no-face']) passthroughBlurIds.push(bystanderId);
      }
    }

    const wearerHudIndicator = !sceneProtected
      ? 'no PERIMETER signal in scene'
      : frameEffective['no-retain']
        ? 'scene protected — all faces blurred, nothing stored'
        : 'scene protected — all faces blurred';

    return {
      pairing: 'scene',
      sceneProtected,
      passthroughBlurIds,
      muteAudioCapture: frameEffective['no-voice'],
      suppressIdentityOverlay: frameEffective['no-identify'],
      forbidRetention: frameEffective['no-retain'],
      protectedCount: passthroughMasks.length,
      wearerHudIndicator,
      blockSceneRecording: frameEffective['no-retain'],
      blockSpatialMeshPersistence: frameEffective['no-retain'],
      passthroughMasks,
      requestedFlags: frameRequested,
      effectiveFlags: frameEffective,
      exemptedIds,
    };
  }

  // ==========================================================================
  // src/receipt.js
  // ==========================================================================
  /**
   * Graduated PERIMETER-3 receipt parsing, serialization, building,
   * Ed25519 place signing, per-flag verification, Merkle root
   * computation, and multi-receipt chain audit. Each flag declares
   * its own status (`flags_honoured`): no global "protected" boolean.
   *
   * Parity with Rust `ReceiptV2` / `ReceiptCheck` (`crates/perimeter-core/src/lib.rs`),
   * `docs/specs/SPEC-V2.md` §5, and `docs/guides/VERIFY.md`.
   */









  /**
   * Strictly parse and validate a graduated PERIMETER-3 receipt (JSON string or plain object).
   * The old PERIMETER-2 receipt without `flags_honoured` is rejected
   * (unsupported version), never read as honoured.
   * Blocks `undefined === undefined`, negative numbers, floats, u32 overflow/wraparound,
   * `null -> 0` timestamp coercion, invalid hex, and canonical delimiter injection.
   * @param {string | Record<string, unknown>} input
   */
  function parseReceipt(input) {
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
  function serializeReceipt(receipt, opts = {}) {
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
  function buildReceipt(signal, opts = {}) {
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
  function receiptCanonicalString(receipt) {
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
  function receiptCanonicalV4(receipt) {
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
  function receiptCanonicalV3(receipt) {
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
  function verifyReceipt(receipt, signal, now, opts) {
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
  function receiptWarnings(receipt, signal) {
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
  async function signReceiptEd25519(receipt, secretKey, opts = {}) {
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
  async function verifyReceiptSignature(receipt, placePublicKey, opts = {}) {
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
  async function verifyReceiptSigned(receipt, signal, placePublicKey, now, opts = {}) {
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
  function computeReceiptMerkleRoot(receipts) {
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
  async function verifyReceiptChain(receipts, signal, opts = {}) {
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

  // ==========================================================================
  // src/gatt.js
  // ==========================================================================
  /**
   * PERIMETER GATT Payload framing + ATT chunking/reassembly (docs/specs/SPEC-GATT.md §2.2, §6).
   *
   * Wire format:
   *   [0..2]  payload byte length, u16 little-endian (1..=510)
   *   [2..]   UTF-8 JSON (total frame <= 770 bytes)
   */






  /**
   * Frame a JSON string into a GATT payload: 2-byte u16 LE length + UTF-8 JSON.
   * Rejects empty payloads or payloads exceeding `GATT_MAX_PAYLOAD_BYTES` (770 bytes total).
   * @param {string} json
   * @returns {Uint8Array}
   */
  function encodeGattPayload(json) {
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
  function decodeGattPayload(input) {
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
  function encodeGattSignal(signal, opts = {}) {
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
  function decodeGattSignal(bytes, opts) {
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
  function encodeGattReceipt(receipt, opts = {}) {
    const json = typeof receipt === 'string' ? receipt : serializeReceipt(receipt, opts);
    return encodeGattPayload(json);
  }

  /**
   * Decode a GATT payload and strictly validate it as a graduated PERIMETER-3 receipt.
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} bytes
   */
  function decodeGattReceipt(bytes) {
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
  function chunkAttPayload(payload, mtu = 23) {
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
  function reassembleAttChunks(chunks, maxBytes = GATT_MAX_PAYLOAD_BYTES) {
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
  function createGattRateLimiter() {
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

  // ==========================================================================
  // src/redaction.js
  // ==========================================================================
  /**
   * PERIMETER Local Canvas / ImageData Redaction Pipeline.
   *
   * Pure pixel redaction (blur, pixelate, silhouette) operating locally on
   * `ImageData`-like RGBA buffers or Canvas2D contexts.
   * - Zero face detection (caller supplies locally detected face rects)
   * - Zero network calls, zero uploads, zero telemetry
   * - Optional `failClosedOnNoRegions` mode: if `no-face` is active (`decision.blur === true`)
   *   but no face regions were detected, redacts the entire frame fail-closed.
   */


  const VALID_MODES = ['blur', 'pixelate', 'silhouette'];
  const VALID_SHAPES = ['rect', 'ellipse'];

  function clampInt(val, min, max) {
    return Math.max(min, Math.min(max, Math.round(val)));
  }

  function insideShape(x, y, x0, y0, x1, y1, shape) {
    if (shape !== 'ellipse') return true;
    const rx = (x1 - x0) / 2;
    const ry = (y1 - y0) / 2;
    if (rx <= 0 || ry <= 0) return false;
    const cx = x0 + rx;
    const cy = y0 + ry;
    const dx = (x + 0.5 - cx) / rx;
    const dy = (y + 0.5 - cy) / ry;
    return dx * dx + dy * dy <= 1;
  }

  /**
   * Separable 2-pass box blur over an RGBA region (clipped to `shape`).
   */
  function applyBoxBlur(src, dst, width, height, region, radius, shape) {
    const x0 = region.x;
    const y0 = region.y;
    const x1 = region.x + region.w;
    const y1 = region.y + region.h;
    if (x1 <= x0 || y1 <= y0) return;

    const rw = x1 - x0;
    const rh = y1 - y0;
    const tmp = new Uint8ClampedArray(rw * rh * 4);

    // Horizontal pass (samples clamped to frame bounds)
    for (let y = y0; y < y1; y++) {
      const rowOff = y * width;
      const tmpRow = (y - y0) * rw;
      for (let x = x0; x < x1; x++) {
        let rSum = 0;
        let gSum = 0;
        let bSum = 0;
        let aSum = 0;
        let count = 0;
        const sx0 = Math.max(0, x - radius);
        const sx1 = Math.min(width - 1, x + radius);
        for (let sx = sx0; sx <= sx1; sx++) {
          const idx = (rowOff + sx) * 4;
          rSum += src[idx];
          gSum += src[idx + 1];
          bSum += src[idx + 2];
          aSum += src[idx + 3];
          count++;
        }
        const outIdx = (tmpRow + (x - x0)) * 4;
        tmp[outIdx] = (rSum / count) | 0;
        tmp[outIdx + 1] = (gSum / count) | 0;
        tmp[outIdx + 2] = (bSum / count) | 0;
        tmp[outIdx + 3] = (aSum / count) | 0;
      }
    }

    // Vertical pass
    for (let y = y0; y < y1; y++) {
      for (let x = x0; x < x1; x++) {
        if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
        let rSum = 0;
        let gSum = 0;
        let bSum = 0;
        let aSum = 0;
        let count = 0;
        const sy0 = Math.max(y0, y - radius);
        const sy1 = Math.min(y1 - 1, y + radius);
        for (let sy = sy0; sy <= sy1; sy++) {
          const idx = ((sy - y0) * rw + (x - x0)) * 4;
          rSum += tmp[idx];
          gSum += tmp[idx + 1];
          bSum += tmp[idx + 2];
          aSum += tmp[idx + 3];
          count++;
        }
        const dstIdx = (y * width + x) * 4;
        dst[dstIdx] = (rSum / count) | 0;
        dst[dstIdx + 1] = (gSum / count) | 0;
        dst[dstIdx + 2] = (bSum / count) | 0;
        dst[dstIdx + 3] = (aSum / count) | 0;
      }
    }
  }

  /**
   * Pixelate an RGBA region into averaged `blockSize x blockSize` tiles.
   */
  function applyPixelate(src, dst, width, region, blockSize, shape) {
    const x0 = region.x;
    const y0 = region.y;
    const x1 = region.x + region.w;
    const y1 = region.y + region.h;
    if (x1 <= x0 || y1 <= y0) return;

    for (let by = y0; by < y1; by += blockSize) {
      const byEnd = Math.min(y1, by + blockSize);
      for (let bx = x0; bx < x1; bx += blockSize) {
        const bxEnd = Math.min(x1, bx + blockSize);
        let rSum = 0;
        let gSum = 0;
        let bSum = 0;
        let aSum = 0;
        let count = 0;

        for (let y = by; y < byEnd; y++) {
          for (let x = bx; x < bxEnd; x++) {
            const idx = (y * width + x) * 4;
            rSum += src[idx];
            gSum += src[idx + 1];
            bSum += src[idx + 2];
            aSum += src[idx + 3];
            count++;
          }
        }
        const rAvg = (rSum / count) | 0;
        const gAvg = (gSum / count) | 0;
        const bAvg = (bSum / count) | 0;
        const aAvg = (aSum / count) | 0;

        for (let y = by; y < byEnd; y++) {
          for (let x = bx; x < bxEnd; x++) {
            if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
            const idx = (y * width + x) * 4;
            dst[idx] = rAvg;
            dst[idx + 1] = gAvg;
            dst[idx + 2] = bAvg;
            dst[idx + 3] = aAvg;
          }
        }
      }
    }
  }

  /**
   * Fill an RGBA region with a solid privacy silhouette color.
   */
  function applySilhouette(dst, width, region, color, shape) {
    const x0 = region.x;
    const y0 = region.y;
    const x1 = region.x + region.w;
    const y1 = region.y + region.h;
    if (x1 <= x0 || y1 <= y0) return;

    for (let y = y0; y < y1; y++) {
      for (let x = x0; x < x1; x++) {
        if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
        const idx = (y * width + x) * 4;
        dst[idx] = color[0];
        dst[idx + 1] = color[1];
        dst[idx + 2] = color[2];
        dst[idx + 3] = color[3];
      }
    }
  }

  /**
   * Create a local pixel-redaction pipeline for Canvas2D and pure `ImageData`.
   * @param {{
   *   mode?: 'blur' | 'pixelate' | 'silhouette',
   *   radius?: number,
   *   blockSize?: number,
   *   padRatio?: number,
   *   shape?: 'rect' | 'ellipse',
   *   silhouetteColor?: [number, number, number, number],
   *   failClosedOnNoRegions?: boolean
   * }} [options]
   */
  function createRedactionPipeline(options = {}) {
    const mode = options.mode !== undefined ? options.mode : 'blur';
    if (!VALID_MODES.includes(mode)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        `Invalid redaction mode "${String(mode)}": expected blur, pixelate, or silhouette`
      );
    }
    const shape = options.shape !== undefined ? options.shape : 'ellipse';
    if (!VALID_SHAPES.includes(shape)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        `Invalid redaction shape "${String(shape)}": expected rect or ellipse`
      );
    }
    const radius = options.radius !== undefined ? clampInt(options.radius, 1, 64) : 12;
    const blockSize = options.blockSize !== undefined ? clampInt(options.blockSize, 2, 128) : 12;
    const padRatio =
      typeof options.padRatio === 'number' && Number.isFinite(options.padRatio) && options.padRatio >= 0
        ? options.padRatio
        : 0.15;
    const failClosedOnNoRegions = Boolean(options.failClosedOnNoRegions);
    const silhouetteColor =
      Array.isArray(options.silhouetteColor) && options.silhouetteColor.length === 4
        ? options.silhouetteColor.map((c) => clampInt(c, 0, 255))
        : [18, 24, 38, 255];

    const config = Object.freeze({
      mode,
      radius,
      blockSize,
      padRatio,
      shape,
      silhouetteColor: Object.freeze(silhouetteColor),
      failClosedOnNoRegions,
    });

    function expandRegions(regions, width, height) {
      if (!Array.isArray(regions)) return [];
      const out = [];
      for (const r of regions) {
        if (!r || typeof r.x !== 'number' || typeof r.y !== 'number' || typeof r.w !== 'number' || typeof r.h !== 'number') {
          continue;
        }
        if (r.w <= 0 || r.h <= 0) continue;
        const padX = r.w * padRatio;
        const padY = r.h * padRatio;
        const x0 = Math.max(0, Math.floor(r.x - padX));
        const y0 = Math.max(0, Math.floor(r.y - padY));
        const x1 = Math.min(width, Math.ceil(r.x + r.w + padX));
        const y1 = Math.min(height, Math.ceil(r.y + r.h + padY));
        if (x1 > x0 && y1 > y0) {
          out.push({ x: x0, y: y0, w: x1 - x0, h: y1 - y0 });
        }
      }
      return out;
    }

    function resolveRegions(regionsOrDecision, width, height) {
      if (regionsOrDecision && !Array.isArray(regionsOrDecision) && typeof regionsOrDecision === 'object') {
        // Decision object from decide()
        if (!regionsOrDecision.blur) {
          return { regions: [], shapeOverride: null, applied: false };
        }
        const expanded = expandRegions(regionsOrDecision.regions || [], width, height);
        if (expanded.length === 0 && failClosedOnNoRegions) {
          return {
            regions: [{ x: 0, y: 0, w: width, h: height }],
            shapeOverride: 'rect',
            applied: true,
          };
        }
        return { regions: expanded, shapeOverride: null, applied: expanded.length > 0 };
      }
      const expanded = expandRegions(regionsOrDecision || [], width, height);
      if (expanded.length === 0 && failClosedOnNoRegions) {
        return {
          regions: [{ x: 0, y: 0, w: width, h: height }],
          shapeOverride: 'rect',
          applied: true,
        };
      }
      return { regions: expanded, shapeOverride: null, applied: expanded.length > 0 };
    }

    /**
     * Redact an `ImageData`-like RGBA buffer (`{ width, height, data }`).
     * Returns a new `{ width, height, data: Uint8ClampedArray }` without mutating input.
     * @param {{ width: number, height: number, data: Uint8ClampedArray | Uint8Array }} imageData
     * @param {Array<{ x: number, y: number, w: number, h: number }> | { blur: boolean, regions: Array<{ x: number, y: number, w: number, h: number }> }} regionsOrDecision
     */
    function redactImageData(imageData, regionsOrDecision) {
      if (
        !imageData ||
        typeof imageData.width !== 'number' ||
        typeof imageData.height !== 'number' ||
        !imageData.data ||
        imageData.data.length !== imageData.width * imageData.height * 4
      ) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          'Invalid ImageData: expected { width, height, data } with length === width * height * 4'
        );
      }
      const { width, height, data } = imageData;
      const dst = new Uint8ClampedArray(data);
      const resolved = resolveRegions(regionsOrDecision, width, height);
      if (!resolved.applied) {
        return { width, height, data: dst };
      }

      const activeShape = resolved.shapeOverride || shape;
      for (const region of resolved.regions) {
        if (mode === 'blur') {
          applyBoxBlur(data, dst, width, height, region, radius, activeShape);
        } else if (mode === 'pixelate') {
          applyPixelate(data, dst, width, region, blockSize, activeShape);
        } else {
          applySilhouette(dst, width, region, silhouetteColor, activeShape);
        }
      }

      return { width, height, data: dst };
    }

    /**
     * Redact an HTMLCanvasElement or OffscreenCanvas in place via its 2D context.
     * @param {HTMLCanvasElement | OffscreenCanvas} canvas
     * @param {Array<{ x: number, y: number, w: number, h: number }> | { blur: boolean, regions: Array<{ x: number, y: number, w: number, h: number }> }} regionsOrDecision
     * @returns {boolean} true if redaction was applied
     */
    function redactCanvas(canvas, regionsOrDecision) {
      if (!canvas || typeof canvas.getContext !== 'function') {
        throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Expected a Canvas with getContext("2d")');
      }
      const ctx = canvas.getContext('2d');
      if (!ctx || typeof ctx.getImageData !== 'function' || typeof ctx.putImageData !== 'function') {
        throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Canvas 2D context unavailable');
      }
      const width = canvas.width;
      const height = canvas.height;
      if (width <= 0 || height <= 0) return false;
      const resolved = resolveRegions(regionsOrDecision, width, height);
      if (!resolved.applied) return false;

      const frame = ctx.getImageData(0, 0, width, height);
      const redacted = redactImageData(frame, regionsOrDecision);
      if (typeof ImageData !== 'undefined') {
        ctx.putImageData(new ImageData(redacted.data, width, height), 0, 0);
      } else {
        frame.data.set(redacted.data);
        ctx.putImageData(frame, 0, 0);
      }
      return true;
    }

    return {
      config,
      expandRegions,
      redactImageData,
      redactCanvas,
    };
  }

  // ==========================================================================
  // src/bluetooth.js
  // ==========================================================================
  /**
   * PERIMETER Web Bluetooth Adapter & SPEC-GATT.md §3 7-Step Ephemeral Reader.
   *
   * Implements:
   * - Capability detection (`getWebBluetoothCapabilities`)
   * - 7-step ephemeral GATT read (`createBleScanner`):
   *   1. Decode 10-byte BLE advertisement
   *   2. Check expiry & 15-minute ephemeral_id deduplication (no repeated reads)
   *   3. Ephemeral GATT connect (no pairing, 5-second AbortController session timeout)
   *   4. Discover PERIMETER service (...0001) + signal characteristic (...0002)
   *   5. Read & validate GATT signal payload + Ed25519 verification (fail-safe to announcement)
   *   6. Optional read of receipt characteristic (...0003)
   *   7. Guaranteed immediate `disconnect()` in `finally`
   * - `stop()` wipes all in-memory ephemeral IDs and aborts active sessions.
   * - Injectable `transport` for deterministic headless unit tests.
   */






  const SERVICE_UUID_LOWER = PERIMETER_BLE_SERVICE_UUID.toLowerCase();
  const SIGNAL_CHAR_UUID_LOWER = PERIMETER_GATT_SIGNAL_CHAR_UUID.toLowerCase();
  const RECEIPT_CHAR_UUID_LOWER = PERIMETER_GATT_RECEIPT_CHAR_UUID.toLowerCase();

  /**
   * Inspect Web Bluetooth capabilities in the current runtime (browser, Edge, or Node).
   * @param {Navigator | Record<string, unknown>} [nav]
   */
  function getWebBluetoothCapabilities(nav) {
    const n = nav !== undefined ? nav : (typeof globalThis !== 'undefined' ? globalThis.navigator : undefined);
    const bt = n && typeof n === 'object' ? n.bluetooth : undefined;
    return {
      supported: Boolean(bt),
      canRequestDevice: Boolean(bt && typeof bt.requestDevice === 'function'),
      canScan: Boolean(bt && typeof bt.requestLEScan === 'function'),
      canGetAvailability: Boolean(bt && typeof bt.getAvailability === 'function'),
      secureContext: Boolean(typeof globalThis !== 'undefined' && globalThis.isSecureContext),
    };
  }

  function createAbortError(message) {
    const err = new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, message, { timedOut: true });
    return err;
  }

  function raceWithAbort(promise, abortSignal, timeoutLabel) {
    if (abortSignal.aborted) {
      return Promise.reject(createAbortError(timeoutLabel));
    }
    return new Promise((resolve, reject) => {
      const onAbort = () => reject(createAbortError(timeoutLabel));
      abortSignal.addEventListener('abort', onAbort, { once: true });
      Promise.resolve(promise).then(
        (val) => {
          abortSignal.removeEventListener('abort', onAbort);
          resolve(val);
        },
        (err) => {
          abortSignal.removeEventListener('abort', onAbort);
          reject(err);
        }
      );
    });
  }

  function defaultWebBluetoothTransport(nav) {
    const n = nav !== undefined ? nav : (typeof globalThis !== 'undefined' ? globalThis.navigator : undefined);
    return {
      async requestDevice(abortSignal) {
        if (!n || !n.bluetooth || typeof n.bluetooth.requestDevice !== 'function') {
          throw new PerimeterError(
            ERROR_CODES.INVALID_BLE_FRAME,
            'Web Bluetooth navigator.bluetooth.requestDevice is unavailable in this environment'
          );
        }
        return raceWithAbort(
          n.bluetooth.requestDevice({
            filters: [{ services: [SERVICE_UUID_LOWER] }],
            optionalServices: [SERVICE_UUID_LOWER],
          }),
          abortSignal,
          'Web Bluetooth device selection timed out'
        );
      },
      async connect(device, abortSignal) {
        if (!device || !device.gatt || typeof device.gatt.connect !== 'function') {
          throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Bluetooth device has no GATT interface');
        }
        const server = await raceWithAbort(
          device.gatt.connect(),
          abortSignal,
          'GATT connection timed out'
        );
        return {
          async getPrimaryService(uuid) {
            return server.getPrimaryService(uuid.toLowerCase());
          },
          disconnect() {
            if (typeof server.disconnect === 'function') {
              server.disconnect();
            } else if (device.gatt && typeof device.gatt.disconnect === 'function') {
              device.gatt.disconnect();
            }
          },
        };
      },
    };
  }

  function normalizeReadBytes(val) {
    if (val instanceof Uint8Array) return val;
    if (val instanceof ArrayBuffer) return new Uint8Array(val);
    if (ArrayBuffer.isView(val)) return new Uint8Array(val.buffer, val.byteOffset, val.byteLength);
    if (Array.isArray(val)) return new Uint8Array(val);
    throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'Unexpected GATT characteristic read value');
  }

  /**
   * Create an ephemeral SPEC-GATT.md §3 BLE/GATT scanner & reader.
   * @param {{
   *   timeoutMs?: number,
   *   dedupeWindowMs?: number,
   *   readReceipt?: boolean,
   *   verifySignature?: boolean,
   *   cryptoOpts?: { provider?: object | null, subtle?: SubtleCrypto | null },
   *   transport?: {
   *     requestDevice?: (abortSignal: AbortSignal) => Promise<unknown>,
   *     connect: (device: unknown, abortSignal: AbortSignal) => Promise<{
   *       getPrimaryService: (uuid: string) => Promise<{
   *         getCharacteristic: (uuid: string) => Promise<{ readValue: () => Promise<Uint8Array | ArrayBuffer | DataView> }>
   *       }>,
   *       disconnect: () => void | Promise<void>
   *     }>
   *   },
   *   navigator?: Navigator,
   *   now?: () => number,
   *   onSignal?: (result: Record<string, unknown>) => void
   * }} [opts]
   */
  function createBleScanner(opts = {}) {
    const timeoutMs =
      typeof opts.timeoutMs === 'number' && opts.timeoutMs > 0
        ? opts.timeoutMs
        : GATT_SESSION_TIMEOUT_SECS * 1000;
    const dedupeWindowMs =
      typeof opts.dedupeWindowMs === 'number' && opts.dedupeWindowMs > 0
        ? opts.dedupeWindowMs
        : EPHEMERAL_ID_ROTATION_SECS * 1000;
    const readReceipt = Boolean(opts.readReceipt);
    const verifySignature = opts.verifySignature !== false;
    const cryptoOpts = opts.cryptoOpts || {};
    const transport = opts.transport || defaultWebBluetoothTransport(opts.navigator);
    const clockMs = typeof opts.now === 'function' ? opts.now : () => Date.now();
    const onSignal = typeof opts.onSignal === 'function' ? opts.onSignal : null;

    /** Ephemeral deduplication map: ephemeral_id -> seenAtMs (never persisted, cleared on stop()). */
    const seenEphemerals = new Map();
    /** GATT session rate limiter (1/min/peer + global ceiling, issue #15). */
    const rateLimiter = createGattRateLimiter();
    /** Active AbortControllers for clean cancellation on stop(). */
    const activeControllers = new Set();
    let stopped = false;

    function pruneSeen(nowMs) {
      const cutoff = nowMs - dedupeWindowMs;
      for (const [id, seenAt] of seenEphemerals.entries()) {
        if (seenAt <= cutoff) {
          seenEphemerals.delete(id);
        }
      }
    }

    /**
     * Execute steps 3–7 of SPEC-GATT.md §3: connect, discover, read signal (+ optional receipt),
     * verify Ed25519, and unconditionally disconnect in `finally` within `timeoutMs`.
     */
    async function readGattSession(device, announcement) {
      const controller = new AbortController();
      activeControllers.add(controller);
      let timer = null;
      let timedOut = false;
      let session = null;
      let disconnected = false;

      const armTimer = () => {
        timer = setTimeout(() => {
          timedOut = true;
          controller.abort();
        }, timeoutMs);
      };

      try {
        armTimer();
        session = await raceWithAbort(
          transport.connect(device, controller.signal),
          controller.signal,
          `GATT session exceeded ${timeoutMs}ms timeout`
        );

        let service;
        try {
          service = await raceWithAbort(
            session.getPrimaryService(SERVICE_UUID_LOWER),
            controller.signal,
            'GATT service discovery timed out'
          );
        } catch (err) {
          if (timedOut || controller.signal.aborted) throw err;
          // Step 3 fallback: service absent -> honour announcement only (Golden Rule)
          return {
            source: 'announcement',
            announcement,
            signal: null,
            signalVerified: null,
            receipt: null,
            fallbackReason: 'PERIMETER GATT service absent — honouring BLE announcement only',
            disconnected: true,
            timedOut: false,
          };
        }

        let signalChar;
        try {
          signalChar = await raceWithAbort(
            service.getCharacteristic(SIGNAL_CHAR_UUID_LOWER),
            controller.signal,
            'GATT signal characteristic discovery timed out'
          );
        } catch (err) {
          if (timedOut || controller.signal.aborted) throw err;
          return {
            source: 'announcement',
            announcement,
            signal: null,
            signalVerified: null,
            receipt: null,
            fallbackReason: 'PERIMETER GATT signal characteristic absent — honouring BLE announcement only',
            disconnected: true,
            timedOut: false,
          };
        }

        // Step 4: read signal characteristic
        const rawSignalVal = await raceWithAbort(
          signalChar.readValue(),
          controller.signal,
          'GATT signal read timed out'
        );
        const signal = decodeGattSignal(normalizeReadBytes(rawSignalVal));

        // Announcement ↔ signal binding (attack pass 2026-12-14): the read
        // signal must carry the same flags and expiry as the advertisement
        // that triggered the session, else fall back to the announcement
        // (blur) — bait-and-switch with an empty/exempted signal must not
        // lift scene protection.
        if (announcement) {
          const sameFlags = ['no-face', 'no-voice', 'no-identify', 'no-retain'].every(
            (f) => signal.flags[f] === announcement.flags[f]
          );
          if (!sameFlags || signal.expires_at !== announcement.expires_at) {
            throw new PerimeterError(
              ERROR_CODES.INVALID_GATT_PAYLOAD,
              'GATT signal inconsistent with BLE announcement (flags/expiry) — honouring announcement'
            );
          }
        }

        // Step 5: verify Ed25519 signature if requested & announced
        let signalVerified = null;
        if (verifySignature && signal.sig_alg === 'ed25519') {
          try {
            signalVerified = await verifySignalEd25519(signal, cryptoOpts);
          } catch (err) {
            if (err instanceof PerimeterError && err.code === ERROR_CODES.ED25519_NOT_AVAILABLE) {
              signalVerified = null;
            } else {
              signalVerified = false;
            }
          }
          // Invalid Ed25519 signature: fall back to the announcement
          // (blur), parity with Rust GattSession — never honour the signal.
          if (signalVerified === false) {
            throw new PerimeterError(
              ERROR_CODES.BAD_SIGNATURE,
              'Ed25519 signal signature invalid — honouring announcement'
            );
          }
        }

        // Step 7 (optional, before disconnect): read receipt characteristic (...0003)
        let receipt = null;
        if (readReceipt) {
          try {
            const receiptChar = await raceWithAbort(
              service.getCharacteristic(RECEIPT_CHAR_UUID_LOWER),
              controller.signal,
              'GATT receipt characteristic discovery timed out'
            );
            const rawReceiptVal = await raceWithAbort(
              receiptChar.readValue(),
              controller.signal,
              'GATT receipt read timed out'
            );
            receipt = decodeGattReceipt(normalizeReadBytes(rawReceiptVal));
            // Receipt must be bound to THIS signal and dated in its window.
            if (
              receipt.signal_hash !== signalHash(signal) ||
              receipt.timestamp < signal.issued_at ||
              receipt.timestamp > signal.expires_at
            ) {
              receipt = null;
            }
          } catch (err) {
            if (timedOut || controller.signal.aborted) throw err;
            // Receipt characteristic is optional; failure does not discard the signal.
            receipt = null;
          }
        }

        return {
          source: 'gatt',
          announcement,
          signal,
          signalVerified,
          receipt,
          fallbackReason: null,
          disconnected: true,
          timedOut: false,
        };
      } catch (err) {
        if (announcement) {
          // Golden Rule (SPEC-GATT §3): if GATT fails or times out after seeing an
          // announcement, fall back safely to honouring the announcement flags.
          return {
            source: 'announcement',
            announcement,
            signal: null,
            signalVerified: null,
            receipt: null,
            fallbackReason: err && err.message ? err.message : 'GATT session failed',
            disconnected: true,
            timedOut: timedOut || Boolean(err && err.details && err.details.timedOut),
          };
        }
        throw err;
      } finally {
        if (timer !== null) {
          clearTimeout(timer);
          timer = null;
        }
        activeControllers.delete(controller);
        // Step 6: GUARANTEED immediate disconnect
        if (session && typeof session.disconnect === 'function') {
          try {
            await session.disconnect();
            disconnected = true;
          } catch {
            // Ignore disconnect errors during cleanup
          }
        } else if (device && device.gatt && typeof device.gatt.disconnect === 'function') {
          try {
            device.gatt.disconnect();
            disconnected = true;
          } catch {
            // Ignore disconnect errors during cleanup
          }
        }
        void disconnected;
      }
    }

    /**
     * Process an observed 10-byte BLE advertisement (SPEC-GATT.md §3 steps 1–7).
     * Deduplicates by `ephemeral_id` for 15 minutes and skips expired advertisements.
     * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} advertisementBytes
     * @param {unknown} [device] Optional BluetoothDevice / mock device for GATT read
     */
    async function handleAdvertisement(advertisementBytes, device) {
      if (stopped) {
        return { ignored: true, reason: 'scanner stopped' };
      }
      const nowMs = clockMs();
      const nowSec = Math.floor(nowMs / 1000);
      pruneSeen(nowMs);

      const announcement = decodeBleAdvertisement(advertisementBytes);
      try {
        // Bounded both ways: expired OR expiry forged far in the future
        // (2106) is ignored — never cached as a permanent blur.
        validateBleAdvertisementAt(announcement, nowSec, { maxSkewSecs: 0 });
      } catch {
        return {
          ignored: true,
          expired: true,
          deduplicated: false,
          announcement,
          signal: null,
          receipt: null,
        };
      }
      // No active flag: nothing to honour, never open a GATT connection.
      if (!Object.values(announcement.flags).some(Boolean)) {
        return {
          ignored: true,
          expired: false,
          deduplicated: false,
          announcement,
          signal: null,
          receipt: null,
        };
      }

      if (seenEphemerals.has(announcement.ephemeral_id)) {
        return {
          ignored: true,
          expired: false,
          deduplicated: true,
          announcement,
          signal: null,
          receipt: null,
        };
      }
      seenEphemerals.set(announcement.ephemeral_id, nowMs);

      let result;
      const rate = rateLimiter.tryAcquire(announcement.ephemeral_id, nowSec);
      if (device && transport && typeof transport.connect === 'function' && rate.ok) {
        result = await readGattSession(device, announcement);
      } else if (device && transport && typeof transport.connect === 'function' && !rate.ok) {
        // Rate-limited: keep honouring the announcement (blur), do not connect.
        result = {
          source: 'announcement',
          announcement,
          signal: null,
          signalVerified: null,
          receipt: null,
          fallbackReason: `GATT rate limit — honouring BLE announcement only (retry in ${rate.retryAfterSecs}s)`,
          disconnected: true,
          timedOut: false,
        };
      } else {
        result = {
          source: 'announcement',
          announcement,
          signal: null,
          signalVerified: null,
          receipt: null,
          fallbackReason: 'No GATT device available — honouring BLE announcement only',
          disconnected: true,
          timedOut: false,
        };
      }

      const finalResult = {
        ignored: false,
        expired: false,
        deduplicated: false,
        ...result,
      };
      if (onSignal) onSignal(finalResult);
      return finalResult;
    }

    /**
     * Interactive Web Bluetooth flow: requests a nearby PERIMETER device and runs
     * the ephemeral GATT read with 5s timeout and guaranteed disconnect.
     */
    async function requestAndRead() {
      if (stopped) {
        throw new PerimeterError(ERROR_CODES.INVALID_GATT_PAYLOAD, 'BLE scanner has been stopped');
      }
      if (!transport || typeof transport.requestDevice !== 'function') {
        throw new PerimeterError(
          ERROR_CODES.INVALID_BLE_FRAME,
          'BLE transport does not support requestDevice()'
        );
      }
      const selectController = new AbortController();
      activeControllers.add(selectController);
      try {
        const device = await transport.requestDevice(selectController.signal);
        const result = await readGattSession(device, null);
        const finalResult = {
          ignored: false,
          expired: false,
          deduplicated: false,
          ...result,
        };
        if (onSignal) onSignal(finalResult);
        return finalResult;
      } finally {
        activeControllers.delete(selectController);
      }
    }

    /**
     * Stop the scanner: aborts any active GATT sessions and wipes all ephemeral IDs from memory.
     */
    function stop() {
      stopped = true;
      for (const c of activeControllers) {
        c.abort();
      }
      activeControllers.clear();
      seenEphemerals.clear();
    }

    /**
     * Re-enable a stopped scanner (starts with a clean ephemeral map).
     */
    function reset() {
      stop();
      stopped = false;
    }

    function getStats() {
      return {
        seenCount: seenEphemerals.size,
        activeSessions: activeControllers.size,
        stopped,
      };
    }

    return {
      handleAdvertisement,
      requestAndRead,
      pruneSeen: () => pruneSeen(clockMs()),
      stop,
      reset,
      getStats,
    };
  }

  // ==========================================================================
  // src/wasm-bridge.js
  // ==========================================================================
  /**
   * Zero-Dependency Rust WebAssembly Bridge for `crates/perimeter-wasm` (v0.7.0).
   *
   * Works in BOTH:
   * - Browser (`URL` / `string` via `fetch` + `WebAssembly.instantiateStreaming` with
   *   automatic `arrayBuffer()` fallback, or `Response`)
   * - Node / Edge (`Uint8Array` / `ArrayBuffer` / `WebAssembly.Module` / `WebAssembly.Instance`)
   *
   * Wraps the exact `crates/perimeter-wasm` linear-memory ABI:
   * - `perimeter_alloc(len: i32) -> i32`
   * - `perimeter_dealloc(ptr: i32, len: i32)`
   * - Packed `u64` `(BigInt(ptr) << 32n) | BigInt(len)` JSON return decoding.
   */





  function wasmFlagsToMask(flagsOrMask) {
    if (typeof flagsOrMask === 'number') {
      if (!Number.isInteger(flagsOrMask) || flagsOrMask < 0 || flagsOrMask > 0x0f) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_FLAG,
          `BLE flagsMask must be an integer 0..=15, got ${String(flagsOrMask)}`
        );
      }
      return flagsOrMask;
    }
    if (isPlainObject(flagsOrMask)) {
      return (
        (flagsOrMask['no-face'] ? 0x01 : 0) |
        (flagsOrMask['no-voice'] ? 0x02 : 0) |
        (flagsOrMask['no-identify'] ? 0x04 : 0) |
        (flagsOrMask['no-retain'] ? 0x08 : 0)
      );
    }
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      'flagsMask must be an integer bitmask (0..=15) or flags object'
    );
  }

  function wasmRequireExport(exportsObj, primaryName, aliases = []) {
    if (typeof exportsObj[primaryName] === 'function') {
      return exportsObj[primaryName];
    }
    for (const alias of aliases) {
      if (typeof exportsObj[alias] === 'function') {
        return exportsObj[alias];
      }
    }
    throw new PerimeterError(
      ERROR_CODES.WASM_ERROR,
      `Missing required WASM export: ${primaryName}`
    );
  }

  async function wasmInstantiateFromSource(source, imports, opts) {
    if (typeof WebAssembly === 'undefined') {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        'WebAssembly is not available in this JavaScript runtime'
      );
    }
    if (source === undefined || source === null) {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        'Missing WASM binary source: provide a Uint8Array, ArrayBuffer, URL, Response, WebAssembly.Module, or WebAssembly.Instance'
      );
    }

    try {
      // 1. Pre-instantiated WebAssembly.Instance
      if (typeof WebAssembly.Instance === 'function' && source instanceof WebAssembly.Instance) {
        return source;
      }

      // 2. Compiled WebAssembly.Module
      if (typeof WebAssembly.Module === 'function' && source instanceof WebAssembly.Module) {
        return await WebAssembly.instantiate(source, imports);
      }

      // 3. Raw binary buffer (Node fs.readFileSync, bundled Uint8Array, ArrayBuffer)
      if (
        source instanceof Uint8Array ||
        source instanceof ArrayBuffer ||
        ArrayBuffer.isView(source)
      ) {
        const bytes =
          source instanceof ArrayBuffer
            ? new Uint8Array(source)
            : new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
        if (bytes.byteLength === 0) {
          throw new PerimeterError(ERROR_CODES.WASM_ERROR, 'WASM binary buffer is empty');
        }
        const res = await WebAssembly.instantiate(bytes, imports);
        return res.instance ? res.instance : res;
      }

      // 4. Fetch URL / string / Response (Browser & Node fetch)
      let response = null;
      if (typeof source === 'string' || (typeof URL !== 'undefined' && source instanceof URL)) {
        const fetchFn =
          opts && typeof opts.fetch === 'function'
            ? opts.fetch
            : typeof globalThis !== 'undefined' && typeof globalThis.fetch === 'function'
              ? globalThis.fetch.bind(globalThis)
              : null;
        if (!fetchFn) {
          throw new PerimeterError(
            ERROR_CODES.WASM_ERROR,
            'fetch() is unavailable in this environment; pass a Uint8Array or ArrayBuffer instead'
          );
        }
        response = await fetchFn(source);
      } else if (
        typeof Response !== 'undefined' &&
        source instanceof Response
      ) {
        response = source;
      } else if (
        isPlainObject(source) &&
        typeof source.arrayBuffer === 'function'
      ) {
        response = source;
      } else {
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          'Unsupported WASM source type: expected Uint8Array, ArrayBuffer, URL string, Response, WebAssembly.Module, or WebAssembly.Instance'
        );
      }

      if (response.ok === false) {
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          `Failed to fetch WASM binary: HTTP ${response.status}`
        );
      }

      if (
        typeof WebAssembly.instantiateStreaming === 'function' &&
        typeof Response !== 'undefined' &&
        response instanceof Response
      ) {
        try {
          const cloned = typeof response.clone === 'function' ? response.clone() : null;
          try {
            const streamed = await WebAssembly.instantiateStreaming(response, imports);
            return streamed.instance;
          } catch (streamErr) {
            if (!cloned) throw streamErr;
            const fallbackBuf = await cloned.arrayBuffer();
            const res = await WebAssembly.instantiate(fallbackBuf, imports);
            return res.instance;
          }
        } catch (err) {
          if (err instanceof PerimeterError) throw err;
          throw new PerimeterError(
            ERROR_CODES.WASM_ERROR,
            `Failed to instantiate WASM stream: ${err && err.message ? err.message : String(err)}`
          );
        }
      }

      const buf = await response.arrayBuffer();
      if (!buf || buf.byteLength === 0) {
        throw new PerimeterError(ERROR_CODES.WASM_ERROR, 'Fetched WASM binary is empty');
      }
      const res = await WebAssembly.instantiate(buf, imports);
      return res.instance;
    } catch (err) {
      if (err instanceof PerimeterError) throw err;
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        `Failed to load PERIMETER WASM module: ${err && err.message ? err.message : String(err)}`
      );
    }
  }

  /**
   * Load and wrap a `crates/perimeter-wasm` WebAssembly module.
   *
   * Accepts a `Uint8Array`, `ArrayBuffer`, URL `string` / `URL`, `Response`,
   * `WebAssembly.Module`, or `WebAssembly.Instance`.
   *
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | string | URL | Response | WebAssembly.Module | WebAssembly.Instance} source
   * @param {{ imports?: WebAssembly.Imports, fetch?: typeof fetch }} [opts]
   * @returns {Promise<{
   *   memory: WebAssembly.Memory,
   *   rawExports: WebAssembly.Exports,
   *   info(): unknown,
   *   audit(): unknown,
   *   vectors(): unknown,
   *   verifySignal(signalJson: string | Record<string, unknown>, nowUnix?: number, maxSkew?: number): unknown,
   *   verifyReceipt(receiptJson: string | Record<string, unknown>, signalJson: string | Record<string, unknown>, placePubKeyHex?: string | null, nowUnix?: number): unknown,
   *   encodeBle(flagsMask: number | Record<string, boolean>, expiresAt: number, ephemeralId: number): unknown,
   *   decodeBle(bytes: Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[] | string): unknown,
   *   openxrEval(reqObj: string | Record<string, unknown>): unknown,
   *   createCommitment(saltHex: string | Record<string, unknown>, signalHash?: string, placeId?: string, timestamp?: number): unknown
   * }>}
   */
  async function loadPerimeterWasm(source, opts = {}) {
    const imports = opts && opts.imports ? opts.imports : {};
    const instance = await wasmInstantiateFromSource(source, imports, opts);
    const exportsObj = instance && instance.exports;

    if (!exportsObj || !(exportsObj.memory instanceof WebAssembly.Memory)) {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        'Invalid PERIMETER WASM module: missing exported WebAssembly.Memory `memory`'
      );
    }
    const alloc = wasmRequireExport(exportsObj, 'perimeter_alloc');
    const dealloc = wasmRequireExport(exportsObj, 'perimeter_dealloc');

    function writeBytes(input) {
      const bytes = typeof input === 'string' ? utf8Bytes(input) : toUint8Array(input, ERROR_CODES.WASM_ERROR);
      if (bytes.length === 0) {
        return { ptr: 0, len: 0 };
      }
      const ptr = alloc(bytes.length) >>> 0;
      if (ptr === 0) {
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          `perimeter_alloc(${bytes.length}) returned null pointer`
        );
      }
      // Always acquire a fresh view of linear memory in case alloc grew memory
      new Uint8Array(exportsObj.memory.buffer, ptr, bytes.length).set(bytes);
      return { ptr, len: bytes.length };
    }

    function freeBytes(buf) {
      if (buf && buf.ptr !== 0 && buf.len > 0) {
        dealloc(buf.ptr, buf.len);
      }
    }

    function readPackedJson(packed) {
      const val = typeof packed === 'bigint' ? packed : BigInt(packed);
      const ptr = Number((val >> 32n) & 0xffffffffn);
      const len = Number(val & 0xffffffffn);
      if (ptr === 0 || len === 0) {
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          'WASM function returned empty packed (ptr << 32 | len) pointer'
        );
      }
      let jsonText;
      try {
        const memView = new Uint8Array(exportsObj.memory.buffer, ptr, len);
        const copy = new Uint8Array(len);
        copy.set(memView);
        jsonText = utf8DecodeStrict(copy);
      } finally {
        dealloc(ptr, len);
      }
      try {
        return parseJsonStrict(jsonText); // strict parser everywhere (I-04)
      } catch (err) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `WASM returned invalid JSON: ${err && err.message ? err.message : String(err)}`
        );
      }
    }

    function toJsonString(val, label) {
      if (typeof val === 'string') return val;
      if (isPlainObject(val)) return JSON.stringify(val);
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `${label} must be a JSON string or plain object`
      );
    }

    return Object.freeze({
      memory: exportsObj.memory,
      rawExports: exportsObj,

      info() {
        const fn = wasmRequireExport(exportsObj, 'perimeter_info', ['perimeter_wasm_info', 'info']);
        return readPackedJson(fn());
      },

      audit() {
        const fn = wasmRequireExport(exportsObj, 'perimeter_audit', ['perimeter_wasm_audit', 'audit']);
        return readPackedJson(fn());
      },

      vectors() {
        const fn = wasmRequireExport(exportsObj, 'perimeter_vectors', ['perimeter_wasm_vectors', 'vectors']);
        return readPackedJson(fn());
      },

      verifySignal(signalJson, nowUnix, maxSkew = 0) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_verify_signal', [
          'perimeter_wasm_verify_signal',
          'verify_signal',
        ]);
        const now = normalizeNow(nowUnix);
        if (!isUnsignedSafeInt(maxSkew)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_JSON,
            'maxSkew must be a non-negative safe integer'
          );
        }
        const sigBuf = writeBytes(toJsonString(signalJson, 'signalJson'));
        try {
          return readPackedJson(fn(sigBuf.ptr, sigBuf.len, BigInt(now), BigInt(maxSkew)));
        } finally {
          freeBytes(sigBuf);
        }
      },

      verifyReceipt(receiptJson, signalJson, placePubKeyHex = '', nowUnix) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_verify_receipt', [
          'perimeter_wasm_verify_receipt',
          'verify_receipt',
        ]);
        const now = normalizeNow(nowUnix);
        const pkStr =
          placePubKeyHex === undefined || placePubKeyHex === null ? '' : String(placePubKeyHex);
        const rcptBuf = writeBytes(toJsonString(receiptJson, 'receiptJson'));
        let sigBuf = null;
        let pkBuf = null;
        try {
          sigBuf = writeBytes(toJsonString(signalJson, 'signalJson'));
          pkBuf = writeBytes(pkStr);
          return readPackedJson(
            fn(
              rcptBuf.ptr,
              rcptBuf.len,
              sigBuf.ptr,
              sigBuf.len,
              pkBuf.ptr,
              pkBuf.len,
              BigInt(now)
            )
          );
        } finally {
          freeBytes(pkBuf);
          freeBytes(sigBuf);
          freeBytes(rcptBuf);
        }
      },

      encodeBle(flagsMask, expiresAt, ephemeralId) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_encode_ble', [
          'perimeter_wasm_encode_ble',
          'encode_ble',
        ]);
        const mask = wasmFlagsToMask(flagsMask);
        if (!isUint32(expiresAt)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_BLE_FRAME,
            'expiresAt must be an unsigned 32-bit integer'
          );
        }
        if (!isUint32(ephemeralId)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_BLE_FRAME,
            'ephemeralId must be an unsigned 32-bit integer'
          );
        }
        return readPackedJson(fn(mask, expiresAt >>> 0, ephemeralId >>> 0));
      },

      decodeBle(bytes) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_decode_ble', [
          'perimeter_wasm_decode_ble',
          'decode_ble',
        ]);
        const raw =
          typeof bytes === 'string' && /^[0-9a-fA-F]+$/.test(bytes) && bytes.length % 2 === 0
            ? hexToBytes(bytes, undefined, ERROR_CODES.INVALID_BLE_FRAME)
            : toUint8Array(bytes, ERROR_CODES.INVALID_BLE_FRAME);
        const buf = writeBytes(raw);
        try {
          return readPackedJson(fn(buf.ptr, buf.len));
        } finally {
          freeBytes(buf);
        }
      },

      openxrEval(reqObj) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_openxr_eval', [
          'perimeter_wasm_openxr_eval',
          'openxr_eval',
          'perimeter_evaluate_openxr',
        ]);
        const buf = writeBytes(toJsonString(reqObj, 'reqObj'));
        try {
          return readPackedJson(fn(buf.ptr, buf.len));
        } finally {
          freeBytes(buf);
        }
      },

      createCommitment(saltHex, signalHash, placeId, timestamp) {
        const fn = wasmRequireExport(exportsObj, 'perimeter_create_commitment', [
          'perimeter_wasm_create_commitment',
          'create_commitment',
        ]);
        let salt = saltHex;
        let sigHash = signalHash;
        let place = placeId;
        let ts = timestamp;
        if (isPlainObject(saltHex) && signalHash === undefined) {
          salt = saltHex.saltHex !== undefined ? saltHex.saltHex : saltHex.salt_hex;
          sigHash = saltHex.signalHash !== undefined ? saltHex.signalHash : saltHex.signal_hash;
          place = saltHex.placeId !== undefined ? saltHex.placeId : saltHex.place_id;
          ts = saltHex.timestamp;
        }
        if (typeof salt !== 'string' || salt.length === 0) {
          throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'saltHex must be a non-empty hex string');
        }
        if (typeof sigHash !== 'string' || sigHash.length === 0) {
          throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'signalHash must be a non-empty string');
        }
        const placeStr = place === undefined || place === null ? '' : String(place);
        if (!isUnsignedSafeInt(ts)) {
          throw new PerimeterError(
            ERROR_CODES.INVALID_JSON,
            'timestamp must be a non-negative safe integer'
          );
        }
        const saltBuf = writeBytes(salt);
        let sigHashBuf = null;
        let placeBuf = null;
        try {
          sigHashBuf = writeBytes(sigHash);
          placeBuf = writeBytes(placeStr);
          return readPackedJson(
            fn(
              saltBuf.ptr,
              saltBuf.len,
              sigHashBuf.ptr,
              sigHashBuf.len,
              placeBuf.ptr,
              placeBuf.len,
              BigInt(ts)
            )
          );
        } finally {
          freeBytes(placeBuf);
          freeBytes(sigHashBuf);
          freeBytes(saltBuf);
        }
      },
    });
  }

  return Object.freeze({
    SDK_VERSION,
    VERSION,
    VERSION_V2,
    RECEIPT_VERSION,
    FLAG_HONOUR_STATUSES,
    COMMITMENT_VERSION,
    PERIMETER_BLE_SERVICE_UUID,
    PERIMETER_GATT_SIGNAL_CHAR_UUID,
    PERIMETER_GATT_RECEIPT_CHAR_UUID,
    BLE_ADVERTISEMENT_VERSION,
    BLE_ADVERTISEMENT_LEN,
    EPHEMERAL_ID_ROTATION_SECS,
    IDENTIFIER_ROTATION_SECS,
    WINDOW_KEY_LIFETIME_SECS,
    MAX_SIGNAL_LIFETIME_SECS,
    MAX_ALLOW_ENTRIES,
    MAX_SIGNAL_JSON_BYTES,
    CLOCK_TOLERANCE_SECS,
    PAIRING_MODE_SCENE,
    ED25519_KEY_LIFETIME_SECS,
    ED25519_GRACE_SECS,
    GATT_MAX_PAYLOAD_BYTES,
    GATT_SESSION_TIMEOUT_SECS,
    MAX_RECEIPT_JSON_BYTES,
    GATT_RATE_LIMIT_WINDOW_SECS,
    GATT_RATE_LIMIT_PER_PEER,
    GATT_RATE_LIMIT_GLOBAL,
    GATT_RATE_LIMIT_MAX_PEERS,
    KNOWN_FLAGS,
    ERROR_CODES,
    PerimeterError,
    MAX_JSON_BYTES,
    MAX_JSON_DEPTH,
    parseJsonStrict,
    parseJsonStrictDetailed,
    utf8Bytes,
    utf8BytesFallback,
    utf8DecodeStrict,
    toUint8Array,
    bytesToHex,
    hexToBytes,
    constantTimeEqual,
    sha256Bytes,
    sha256Hex,
    hmacSha256Bytes,
    hmacSha256Hex,
    hkdfSha256,
    isEd25519Supported,
    deriveEd25519PublicKey,
    signEd25519,
    verifyEd25519,
    FORBIDDEN_CANONICAL_RE,
    CANONICAL_TOKEN_RE,
    isCanonicalToken,
    normalizeNow,
    normalizeMaxSkewSecs,
    compareUtf8,
    parseSignal,
    serializeSignal,
    isExpired,
    validateSignalAt,
    isSignalValidAt,
    allows,
    allowsAuthenticated,
    allowsAuthenticatedVerified,
    allowsAuthenticatedAnyScope,
    allowsAuthenticatedAnyScopeVerified,
    placeKeyHash,
    flagsAny,
    flagsNone,
    canonicalString,
    ed25519CanonicalString,
    canonicalV3,
    canonicalV3Hex,
    signalHash,
    signSignalHmac,
    verifySignalHmac,
    signSignalEd25519,
    verifySignalEd25519,
    needsKeyRotation,
    oldKeyStillVerifiable,
    parseWellKnown,
    randomEphemeralId,
    rotationWindow,
    deriveEphemeralSubject,
    deriveEphemeralId,
    deriveWindowKeySeed,
    encodeBleAdvertisement,
    decodeBleAdvertisement,
    decodeBleAdvertisementAt,
    validateBleAdvertisementAt,
    bleFromSignal,
    isBleExpired,
    GENESIS_PREV_HASH_HEX,
    merkleLeafHash,
    merkleNodeHash,
    computeChainedEntryHash,
    buildMerkleTree,
    getMerkleProof,
    verifyMerkleProof,
    randomSaltHex,
    createPresenceCommitment,
    verifyPresenceCommitment,
    parseFlagsHonoured,
    defaultFlagsHonoured,
    flagsHonouredFromRequested,
    flagsHonouredFromPolicy,
    flagsHonouredConsistent,
    requestedFlagsAllHonoured,
    flagHonourStatusCode,
    decide,
    decideVerified,
    mergeSignals,
    distance3D,
    boundingBoxContains,
    evaluateOpenXrFrame,
    parseReceipt,
    serializeReceipt,
    buildReceipt,
    receiptCanonicalString,
    receiptCanonicalV3,
    receiptCanonicalV4,
    verifyReceipt,
    receiptWarnings,
    signReceiptEd25519,
    verifyReceiptSignature,
    verifyReceiptSigned,
    computeReceiptMerkleRoot,
    verifyReceiptChain,
    encodeGattPayload,
    decodeGattPayload,
    encodeGattSignal,
    decodeGattSignal,
    encodeGattReceipt,
    decodeGattReceipt,
    chunkAttPayload,
    reassembleAttChunks,
    createGattRateLimiter,
    createRedactionPipeline,
    getWebBluetoothCapabilities,
    createBleScanner,
    loadPerimeterWasm
  });
});
