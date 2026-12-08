/**
 * PERIMETER Protocol constants (v0.7.0).
 * Parity with `crates/perimeter-core/src/lib.rs`, `docs/specs/SPEC.md`,
 * `docs/specs/SPEC-V2.md`, `docs/specs/SPEC-GATT.md`, and `docs/specs/SPEC-OPENXR.md`.
 */

export const SDK_VERSION = '0.7.0';

/** PERIMETER-1 signal version string (docs/specs/SPEC.md §3.1). */
export const VERSION = 'PERIMETER-1';

/** PERIMETER-2 receipt & Ed25519 canonical version string (docs/specs/SPEC-V2.md §4.2, §5). */
export const VERSION_V2 = 'PERIMETER-2';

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

/** Maximum Ed25519 key lifetime: 30 days in seconds (docs/specs/SPEC-V2.md §4.3). */
export const ED25519_KEY_LIFETIME_SECS = 2592000;

/** Old Ed25519 key verification grace window: 7 days in seconds (docs/specs/SPEC-V2.md §4.3). */
export const ED25519_GRACE_SECS = 604800;

/** Maximum GATT payload size in bytes including 2-byte u16 LE length header (docs/specs/SPEC-GATT.md §2.2). */
export const GATT_MAX_PAYLOAD_BYTES = 512;

/** Maximum total duration of a single ephemeral GATT session in seconds (docs/specs/SPEC-GATT.md §3). */
export const GATT_SESSION_TIMEOUT_SECS = 5;

/** Canonical list of PERIMETER-1 protection flags (docs/specs/SPEC.md §4). */
export const KNOWN_FLAGS = Object.freeze([
  'no-face',
  'no-voice',
  'no-identify',
  'no-retain',
]);
