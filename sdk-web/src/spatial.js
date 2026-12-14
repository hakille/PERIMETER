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

import { ERROR_CODES, PerimeterError } from './errors.js';
import { decodeBleAdvertisement, isBleExpired } from './ble.js';
import {
  allowsAuthenticated,
  isPlainObject,
  isUint32,
  normalizeMaxSkewSecs,
  normalizeNow,
  parseSignal,
} from './signal.js';

/**
 * Euclidean distance between two 3D poses in OpenXR session coordinates (meters).
 * Parity with Rust `Pose3D::distance_to`.
 *
 * @param {{ x: number, y: number, z: number }} a
 * @param {{ x: number, y: number, z: number }} b
 * @returns {number}
 */
export function distance3D(a, b) {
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
export function boundingBoxContains(box, point) {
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
export function evaluateOpenXrFrame(params) {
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
