/**
 * Spatial / OpenXR Runtime Policy Evaluator (v0.7.0).
 *
 * Mirrors Rust `crates/perimeter-core/src/policy.rs` (`evaluate_openxr_frame`,
 * `Pose3D`, `BoundingBox3D`) and `docs/specs/SPEC-OPENXR.md` §2:
 * - Combines full GATT signals and BLE advertisements per bystander (Golden Rule
 *   safe fallback when GATT signal is absent or expired).
 * - Respects explicit `allow` scope exceptions (e.g. `scope: 'doctor'` allows
 *   authorized medical headsets to render passthrough while non-authorized cameras
 *   still redact, and retains `no-retain` for long-term storage per SPEC.md §5).
 * - Fuses multiple bystanders under Golden Rule "most protective wins".
 * - Produces discreet wearer HUD indicator (`SPEC-OPENXR.md` §2, EDPB Oct 2026).
 *
 * Zero biometrics, zero identity lookup, zero network calls.
 */

import { ERROR_CODES, PerimeterError } from './errors.js';
import { decodeBleAdvertisement, isBleExpired } from './ble.js';
import {
  allows,
  flagsNone,
  isPlainObject,
  isUint32,
  isUnsignedSafeInt,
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
  const maxSkewSecs = params.maxSkewSecs !== undefined ? params.maxSkewSecs : 0;
  if (!isUnsignedSafeInt(maxSkewSecs)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'maxSkewSecs must be a non-negative safe integer'
    );
  }

  const passthroughBlurIds = [];
  const passthroughMasks = [];
  const exemptedIds = [];
  let muteAudioCapture = false;
  let suppressIdentityOverlay = false;
  let forbidRetention = false;
  let protectedCount = 0;

  const frameEffective = {
    'no-face': false,
    'no-voice': false,
    'no-identify': false,
    'no-retain': false,
  };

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

    const effective = {
      'no-face': false,
      'no-voice': false,
      'no-identify': false,
      'no-retain': false,
    };
    let hasActiveSource = false;
    let validSignalCount = 0;
    let allValidSignalsExempted = true;

    // Collect single `signal` and/or multi-signal `signals` array
    const rawSignals = [];
    if (obs.signal !== undefined && obs.signal !== null) {
      rawSignals.push(obs.signal);
    }
    if (obs.signals !== undefined && obs.signals !== null) {
      if (!Array.isArray(obs.signals)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          `Invalid bystanders[${i}].signals: expected array`
        );
      }
      for (const s of obs.signals) {
        rawSignals.push(s);
      }
    }

    for (const rawSig of rawSignals) {
      const sig = parseSignal(rawSig);
      if (!spatialIsSignalValidAt(sig, nowUnix, maxSkewSecs)) {
        continue;
      }
      hasActiveSource = true;
      validSignalCount++;
      const isExempted = scope !== null && allows(sig, scope, nowUnix);
      if (isExempted) {
        // SPEC.md §5: allow waives direct capture for that scope,
        // while `no-retain` still governs long-term retention.
        if (sig.flags['no-retain']) {
          effective['no-retain'] = true;
        }
      } else {
        allValidSignalsExempted = false;
        spatialUnionFlags(effective, sig.flags);
      }
    }

    const signalExempted = validSignalCount > 0 && allValidSignalsExempted;
    if (signalExempted) {
      exemptedIds.push(bystanderId);
    }

    const rawAdv = obs.advertisement !== undefined ? obs.advertisement : obs.ble;
    if (rawAdv !== undefined && rawAdv !== null) {
      const adv = spatialNormalizeAdvertisement(rawAdv);
      if (adv !== null && !isBleExpired(adv, nowUnix)) {
        // Mirror Rust policy.rs: if the full GATT signal explicitly exempted the
        // current scope, do not re-override with the raw BLE advertisement bits.
        if (!signalExempted) {
          hasActiveSource = true;
          spatialUnionFlags(effective, adv.flags);
        }
      }
    }

    if (!hasActiveSource || flagsNone(effective)) {
      continue;
    }

    protectedCount++;
    spatialUnionFlags(frameEffective, effective);

    if (effective['no-retain']) {
      forbidRetention = true;
    }
    if (effective['no-voice']) {
      muteAudioCapture = true;
    }
    if (effective['no-identify']) {
      suppressIdentityOverlay = true;
    }
    if (effective['no-face']) {
      passthroughBlurIds.push(bystanderId);
    }

    if (effective['no-face'] || effective['no-identify'] || effective['no-retain']) {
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

      passthroughMasks.push({
        id: bystanderId,
        region2d,
        volume3d,
        style,
        blurFace: effective['no-face'],
        blockIdentification: effective['no-identify'],
        muteAudioSector: effective['no-voice'],
        forbidMeshRetention: effective['no-retain'],
      });
    }
  }

  let wearerHudIndicator;
  if (protectedCount === 0) {
    wearerHudIndicator = '0 people protected';
  } else if (protectedCount === 1) {
    wearerHudIndicator = '1 person protected — blurred, nothing stored';
  } else {
    wearerHudIndicator = `${protectedCount} people protected — blurred, nothing stored`;
  }

  return {
    passthroughBlurIds,
    muteAudioCapture,
    suppressIdentityOverlay,
    forbidRetention,
    protectedCount,
    wearerHudIndicator,
    blockSceneRecording: forbidRetention,
    blockSpatialMeshPersistence: forbidRetention,
    passthroughMasks,
    effectiveFlags: frameEffective,
    exemptedIds,
  };
}
