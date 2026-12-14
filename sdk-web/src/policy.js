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

import { VERSION } from './constants.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import { allowsAuthenticated, allowsAuthenticatedVerified, isPlainObject, isSignalValidAt, isUint32, normalizeMaxSkewSecs, normalizeNow, parseSignal } from './signal.js';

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
export function decide(signal, now, faceRects, opts = {}) {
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
export async function decideVerified(signal, now, faceRects, opts = {}) {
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
export function mergeSignals(signals, now, opts) {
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
