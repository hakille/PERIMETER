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

import { FLAG_HONOUR_STATUSES, KNOWN_FLAGS } from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';

function isPlainObjectLocal(value) {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Canonical v4 status byte (SPEC-V2.md §5.1): fixed flag order. */
export function flagHonourStatusCode(status) {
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
export function parseFlagsHonoured(value) {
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
export function defaultFlagsHonoured(requestedFlags) {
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
export function flagsHonouredFromRequested(requestedFlags, honouredFlags) {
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
export function flagsHonouredFromPolicy(requestedFlags, effectiveFlags, scopeExempted) {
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
export function flagsHonouredConsistent(flagsHonoured, requestedFlags) {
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
export function requestedFlagsAllHonoured(flagsHonoured, requestedFlags, exemptionsVerified) {
  if (!flagsHonouredConsistent(flagsHonoured, requestedFlags)) return false;
  const fh = parseFlagsHonoured(flagsHonoured);
  return KNOWN_FLAGS.every((name) => {
    const status = fh[name];
    if (status === 'not-requested' || status === 'honoured') return true;
    if (status === 'exempted') return exemptionsVerified === true;
    return false;
  });
}
