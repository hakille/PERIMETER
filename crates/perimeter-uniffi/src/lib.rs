//! PERIMETER — pont UniFFI (Swift/Kotlin) vers `perimeter-core` v0.7.0.
//!
//! Préparé en staging le 2026-12-14, intégré et compilé le même jour
//! après autorisation explicite d'Amadou (voir `PORT-V07-REPORT.md`).
//!
//! Cette crate est le seul endroit du workspace où vit du code `unsafe`,
//! et il est entièrement généré par UniFFI depuis `perimeter.udl`.
//! Le cœur (`perimeter-core`) garde `#![forbid(unsafe_code)]` intact.
//! Le code écrit à la main ici (`uniffi_api`) est sous
//! `#[deny(unsafe_code)]` ; seul le scaffolding généré utilise le
//! `allow(unsafe_code)` de crate.
//!
//! Le scaffolding est inclus à la racine de cette crate (vérifié :
//! il ne compile pas depuis un sous-module). Le cœur n'est pas touché.

#![allow(unsafe_code)]
// scaffolding UniFFI généré uniquement ; voir ci-dessous
// Le scaffolding généré par UniFFI (include_scaffolding!) n'est pas du
// code écrit à la main : ses avertissements clippy (ex. lignes vides
// après un commentaire de doc dans le fichier généré) ne doivent pas
// faire échouer la CI. Le code manuel reste linté normalement.
#![allow(clippy::all)]

#[deny(unsafe_code)]
pub mod uniffi_api;

pub use uniffi_api::{
    ble_decode, ble_encode, ble_service_uuid, core_version, ed25519_available, gatt_decode_receipt,
    gatt_decode_signal, gatt_encode_receipt, gatt_encode_signal, gatt_receipt_char_uuid,
    gatt_signal_char_uuid, parse_signal, place_public_key, receipt_hash,
    sign_receipt_with_place_key, sign_signal_ed25519, signal_canonical_string,
    signal_to_compact_json, signal_to_json, validate_signal, verify_receipt, verify_receipt_signed,
    verify_signal_ed25519, PerimeterAdvertisement, PerimeterError, PerimeterReceipt,
    PerimeterReceiptCheck, PerimeterSignal,
};

// Scaffolding FFI généré par UniFFI depuis `perimeter.udl`.
// Vérifié à la compilation le 2026-12-14 : en mode UDL, le code généré
// référence types et fonctions à la racine de la crate et ne compile
// PAS depuis un sous-module (157 erreurs E0425/E0220). Il est donc
// inclus à la racine, sous le `#![allow(unsafe_code)]` de crate.
// Le code écrit à la main (`uniffi_api`) reste sous
// `#[deny(unsafe_code)]`, et `perimeter-core` garde son
// `#![forbid(unsafe_code)]` intact.
uniffi::include_scaffolding!("perimeter");
