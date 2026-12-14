/**
 * PERIMETER Protocol constants (v0.7.0).
 * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
 * `docs/specs/SPEC-V2.md`, `docs/specs/SPEC-GATT.md`, and `docs/specs/SPEC-OPENXR.md`.
 */

export const SDK_VERSION = '0.7.0';

/** PERIMETER-1 signal version string (docs/specs/SPEC.md §3.1). */
export const VERSION = 'PERIMETER-1';

/** PERIMETER-2 Ed25519/BLE version string (docs/specs/SPEC-V2.md §4.2). */
export const VERSION_V2 = 'PERIMETER-2';

/**
 * Graduated receipt wire version (docs/specs/SPEC-V2.md §5,
 * graduation 2026-12-14): mandatory per-flag `flags_honoured`,
 * canonical v4 signed form. The old PERIMETER-2 receipt without
 * graduation is rejected, never read as honoured.
 */
export const RECEIPT_VERSION = 'PERIMETER-3';

/** Unlinkable salted presence commitment version string (v0.7.0). */
export const COMMITMENT_VERSION = 'PERIMETER-COMMIT-V1';

/** Provisional BLE service UUID (ASCII "PERIMETER" + 0x00 + ...0001; docs/specs/SPEC-V2.md §2.1). */
export const PERIMETER_BLE_SERVICE_UUID = '50455249-4D45-5445-5200-000000000001';

/** Provisional GATT signal characteristic UUID (docs/specs/SPEC-GATT.md §2.1). */
export const PERIMETER_GATT_SIGNAL_CHAR_UUID = '50455249-4D45-5445-5200-000000000002';

/** Provisional GATT receipt characteristic UUID (docs/specs/SPEC-GATT.md §2.1). */
export const PERIMETER_GATT_RECEIPT_CHAR_UUID = '50455249-4D45-5445-5200-000000000003';

/** BLE advertisement format version byte (docs/specs/SPEC-V2.md §2.2). */
export const BLE_ADVERTISEMENT_VERSION = 0x02;

/** Exact BLE advertisement payload length in bytes (docs/specs/SPEC-V2.md §2.2). */
export const BLE_ADVERTISEMENT_LEN = 10;

/** Ephemeral ID rotation period: 15 minutes in seconds (docs/specs/SPEC-V2.md §2.4). */
export const EPHEMERAL_ID_ROTATION_SECS = 900;

/** Identifier rotation period: subject, ephemeral_id, MAC (via OS) and the
 * presented window key rotate together, at most every 15 minutes
 * (docs/specs/SPEC-V2.md §2.4, hardening 2026-12-14). */
export const IDENTIFIER_ROTATION_SECS = 900;

/** Maximum lifetime of the PRESENTED window key: 15 minutes. The 30-day
 * device master key never leaves the device and is never presented. */
export const WINDOW_KEY_LIFETIME_SECS = 900;

/** Maximum signal lifetime in seconds: expires_at - issued_at <= 3600,
 * issued_at required. Revocation = stop emitting + short expiry. */
export const MAX_SIGNAL_LIFETIME_SECS = 3600;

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
export const CLOCK_TOLERANCE_SECS = 120;

/** Maximum number of allow entries in a signal. */
export const MAX_ALLOW_ENTRIES = 8;

/** Maximum signal JSON size in bytes, any transport. 768 (not 512): the
 * hardened full form (128-bit subject, authenticated allow, Ed25519 window
 * key + signature) measures ~582 bytes compact. */
export const MAX_SIGNAL_JSON_BYTES = 768;

/** The only pairing mode in v1: scene protection by presence. Per-person
 * pairing does not exist in the v1 spec (roadmap v2+). */
export const PAIRING_MODE_SCENE = 'scene';

/** Device MASTER key lifetime: 30 days. Never presented to sensors —
 * only the 15-minute window key is (docs/specs/SPEC-V2.md §4.3). */
export const ED25519_KEY_LIFETIME_SECS = 2592000;

/** Old Ed25519 key verification grace window: 7 days in seconds (docs/specs/SPEC-V2.md §4.3). */
export const ED25519_GRACE_SECS = 604800;

/** Maximum GATT payload size in bytes including 2-byte u16 LE length header (docs/specs/SPEC-GATT.md §2.2). */
export const GATT_MAX_PAYLOAD_BYTES = 770;

/** Maximum total duration of a single ephemeral GATT session in seconds (docs/specs/SPEC-GATT.md §3). */
export const GATT_SESSION_TIMEOUT_SECS = 5;

/** Maximum receipt JSON size in bytes, any transport (parity Rust). */
export const MAX_RECEIPT_JSON_BYTES = 768;

/** GATT rate-limit window in seconds (SPEC-GATT.md §3, issue #15). */
export const GATT_RATE_LIMIT_WINDOW_SECS = 60;
/** GATT sessions accepted per peer per window: 1 (SPEC-GATT.md §3). */
export const GATT_RATE_LIMIT_PER_PEER = 1;
/** Global GATT session-start ceiling per window, all peers combined:
 * bounds ephemeral_id-rotation floods (parity Rust `GattRateLimiter`). */
export const GATT_RATE_LIMIT_GLOBAL = 30;
/** Maximum peers tracked simultaneously by the rate limiter. */
export const GATT_RATE_LIMIT_MAX_PEERS = 256;

/** Canonical list of PERIMETER-1 protection flags (docs/specs/SPEC.md §4). */
export const KNOWN_FLAGS = Object.freeze([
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
export const FLAG_HONOUR_STATUSES = Object.freeze([
  'not-requested',
  'honoured',
  'not-honoured',
  'exempted',
]);
