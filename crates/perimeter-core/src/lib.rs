//! PERIMETER-2 — cœur de référence modulaire et durci (v0.7.0).
//!
//! Zéro dépendance externe par défaut (`unsafe_code = "forbid"`). Tout est local :
//! aucune donnée n'est envoyée, aucun visage n'est uploadé, la protection est en mode scène (SPEC.md §7.1).
//!
//! ## Architecture modulaire
//! - [`error`] : erreurs typées de protocole, cryptographie et validation.
//! - [`json`] : parser et sérialiseur JSON RFC 8259 strict, zéro dépendance,
//!   profondeur bornée et rejet des clés dupliquées (anti-smuggling).
//! - [`crypto`] : SHA-256 streaming, HMAC-SHA-256, HKDF-SHA-256, comparaison
//!   temps constant (`ct_eq`), Ed25519 strict (`verify_strict`, feature `ed25519`),
//!   clé secrète non-`Copy` zéroïsée sur `Drop`, [`KeyRotation`] et [`KeyRing`].
//! - [`signal`] : [`Signal`], [`Flags`], [`AllowEntry`], validation stricte,
//!   règle d'or, chaînes canoniques v1/v2/v3, fusion multi-signaux et JSON compact.
//! - [`ble`] : annonce BLE 10 octets ([`BleAdvertisement`]), rotation HKDF
//!   ([`EphemeralIdRotator`]) et cache anti-rejeu borné ([`ReplayCache`]).
//! - [`gatt`] : framing GATT 770 octets, découpage/réassemblage ATT MTU
//!   ([`chunk_att_payload`], [`AttReassembler`]) et machine à états sans-I/O
//!   ([`GattSession`]).
//! - [`receipt`] : reçus v1 et gradués par drapeau `PERIMETER-3` ([`Receipt`], [`ReceiptV2`], [`FlagsHonoured`]), vérification locale
//!   et signée, et chaîne d'audit inviolable + arbre de Merkle ([`ReceiptChain`]).
//! - [`policy`] : [`honour`], [`honour_with_scope`], [`PolicyEngine`], politique
//!   spatiale OpenXR ([`evaluate_openxr_frame`]) et masquage pixel sécurisé.
//! - [`place_policy`] : politique de lieu signée ([`PlacePolicy`], plancher
//!   protocolaire — `warn-only` n'est jamais conforme), révocation signée,
//!   non-honneur déclaré ([`NonHonourDeclaration`]) et durcissement `allow`
//!   (scopes opaques, durée ≤ 15 min, exemption sous politique signée).
//! - [`commitment`] : engagements de présence salés non reliables
//!   ([`PresenceCommitment`], [`CommitmentOpening`]) et divulgation sélective.
//! - [`mesh`] : coordinateur de maillage spatial multi-capteurs
//!   ([`SpatialMeshCoordinator`]) et journal de transparence de lieu
//!   ([`VenueAuditBundle`], [`verify_venue_bundle`]).
//! - [`vectors`] : générateur déterministe de vecteurs dorés inter-langages
//!   et auto-audit des 12 invariants ([`run_security_audit`]).
//!
//! Spécifications : `../../docs/specs/SPEC.md`, `../../docs/specs/SPEC-V2.md`,
//! `../../docs/specs/SPEC-GATT.md`, `../../docs/specs/SPEC-OPENXR.md`.

#![forbid(unsafe_code)]

pub mod ble;
pub mod commitment;
pub mod crypto;
pub mod error;
pub mod gatt;
pub mod json;
pub mod mesh;
pub mod place_policy;
pub mod policy;
pub mod receipt;
pub mod signal;
pub mod vectors;

/// Version sémantique courante de `perimeter-core`.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------
// Ré-exports racine (compatibilité v0.1–v0.6 + surface publique v0.7)
// ---------------------------------------------------------------------------

pub use ble::{
    BleAdvertisement, EphemeralIdRotator, ReplayCache, BLE_ADVERTISEMENT_LEN,
    BLE_ADVERTISEMENT_VERSION, EPHEMERAL_ID_ROTATION_SECS, PERIMETER_BLE_SERVICE_UUID,
};
pub use commitment::{
    create_presence_commitment, verify_presence_commitment, CommitmentOpening, PresenceCommitment,
    COMMITMENT_DOMAIN, COMMITMENT_EPOCH_SECS, NULLIFIER_DOMAIN,
};
pub use crypto::{
    ct_eq, ed25519_available, hex_decode, hex_encode, hkdf_expand, hkdf_extract, hkdf_sha256,
    hmac_sha256, sha256, sign_ed25519_bytes, verify_ed25519_bytes, Ed25519PublicKey,
    Ed25519SecretKey, Ed25519Signature, KeyHandoff, KeyRing, KeyRotation, Sha256,
    ED25519_KEY_GRACE_SECS, ED25519_KEY_LIFETIME_SECS, WINDOW_KEY_LIFETIME_SECS,
};
pub use error::{Error, Result};
pub use gatt::{
    chunk_att_payload, decode_gatt_receipt, decode_gatt_signal, decode_gatt_signal_at,
    encode_gatt_receipt, encode_gatt_signal, encode_gatt_signal_compact, AttReassembler,
    AttReassemblyState, FailSafeAction, GattOutcome, GattRateLimiter, GattSession, GattState,
    ATT_DEFAULT_MTU, ATT_HEADER_BYTES, GATT_CONNECT_TIMEOUT_SECS, GATT_MAX_PAYLOAD_BYTES,
    GATT_RATE_LIMIT_GLOBAL, GATT_RATE_LIMIT_MAX_PEERS, GATT_RATE_LIMIT_PER_PEER,
    GATT_RATE_LIMIT_WINDOW_SECS, GATT_READ_TIMEOUT_SECS, GATT_SESSION_TIMEOUT_SECS,
    PERIMETER_GATT_RECEIPT_CHAR_UUID, PERIMETER_GATT_SIGNAL_CHAR_UUID,
};
pub use json::{
    escape_json_str, parse_json, to_json_string, JsonValue, MAX_JSON_BYTES, MAX_JSON_DEPTH,
};
pub use mesh::{
    verify_venue_bundle, MeshBystander, MeshSensor, SensorEvaluation, SensorKind,
    SpatialMeshCoordinator, VenueAuditBundle, VenueBundleVerification,
};
pub use place_policy::{
    allow_exemption_strict, allow_exemption_under_policy, allow_names_place, assess_allow_entries,
    check_non_honour, check_place_policy, is_opaque_allow_scope, AllowAssessment, AllowExemption,
    AllowWarning, FlagPolicy, HonourLevel, NonHonourCheck, NonHonourDeclaration, NonHonourReason,
    PlaceAllowScope, PlaceFlagPolicies, PlacePolicy, PlacePolicyCheck, PlacePolicyRevocation,
    PlacePolicyWarning, PlaceZone, RevocationReason, SeenPlacePolicy, ZoneMode,
    MAX_ALLOW_DURATION_FLOOR_SECS, MAX_NON_HONOUR_VALIDITY_SECS, MAX_PLACE_ALLOW_SCOPES,
    MAX_PLACE_POLICY_JSON_BYTES, MAX_PLACE_POLICY_VALIDITY_SECS, MAX_PLACE_ZONES,
    NON_HONOUR_VERSION, PLACE_POLICY_REVOCATION_VERSION, PLACE_POLICY_VERSION, PROTOCOL_FLOOR_ID,
};
pub use policy::{
    blur_region, blur_region_rgba, evaluate_openxr_frame, evaluate_openxr_frame_authenticated,
    honour, honour_with_authenticated_scope, honour_with_scope, pixelate_region, redact_region,
    BoundingBox3D, BystanderObservation, OpenXrFrameDirective, PairingMode, PassthroughMask,
    PolicyDecision, PolicyEngine, Pose3D, Rect, RedactionStyle,
};
pub use receipt::{
    sign_receipt_v2, signal_hash, verify_receipt_v2, verify_receipt_v2_signature,
    verify_receipt_v2_signed, verify_receipt_v2_signed_with_skew, verify_receipt_v2_with_skew,
    ChainedReceipt, ClockDeclaration, FlagHonourStatus, FlagsHonoured, MerkleProof,
    PlaceKeyDeclaration, Receipt, ReceiptChain, ReceiptCheck, ReceiptV2, GENESIS_PREV_HASH,
    MAX_RECEIPT_JSON_BYTES, RECEIPT_VERSION,
};
pub use signal::{
    place_key_hash, sign_ed25519, verify_ed25519, AllowEntry, Flags, Signal, CLOCK_TOLERANCE_SECS,
    FLAG_NAMES, IDENTIFIER_ROTATION_SECS, MAX_ALLOW_ENTRIES, MAX_CLOCK_SKEW_SECS,
    MAX_SIGNAL_JSON_BYTES, MAX_SIGNAL_LIFETIME_SECS,
};
pub use vectors::{
    generate_golden_vectors_json, run_security_audit, AuditCheck, GOLDEN_COMMITMENT_SALT,
    GOLDEN_EPHEMERAL_ID, GOLDEN_EXPIRES_AT, GOLDEN_NOW_UNIX,
};
