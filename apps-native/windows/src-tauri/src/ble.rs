//! PERIMETER-2 — diffusion BLE et cadrage GATT sur Windows (SPEC-V2.md §2, SPEC-GATT.md).
//!
//! État : **câblage protocole complet via `perimeter-core`, non testé sur un vrai PC Windows.**
//! Ce module ne touche pas encore à la radio Windows : toute la logique
//! d'encodage/décodage BLE (10 octets) et de cadrage GATT (u16 LE + JSON,
//! max 512 octets) est déléguée directement à `perimeter_core` — zéro
//! duplication de codec.
//!
//! La diffusion radio réelle utilisera l'API Windows
//! `BluetoothLEAdvertisementPublisher` + `GattServiceProvider`
//! (`Windows::Devices::Bluetooth::Advertisement` / `GenericAttributeProfile`,
//! crate `windows`) une fois testée sur matériel Windows 10/11 réel.
//!
//! UUIDs PROVISOIRES (SPEC-V2.md §2.1, SPEC-GATT.md §2.1) : non attribués par
//! le Bluetooth SIG, à valider avant standardisation.
//! Aucune donnée personnelle n'est émise : 10 octets (version 0x02, 4 bits de
//! drapeaux, expiration u32 LE, identifiant éphémère tournant toutes les
//! 15 minutes) — jamais de nom, de photo ni d'adresse MAC statique.

use perimeter_core::{
    decode_gatt_receipt, decode_gatt_signal, encode_gatt_receipt, encode_gatt_signal,
    BleAdvertisement, Flags, ReceiptV2, Result as CoreResult, Signal, BLE_ADVERTISEMENT_LEN,
    BLE_ADVERTISEMENT_VERSION, EPHEMERAL_ID_ROTATION_SECS, GATT_MAX_PAYLOAD_BYTES,
    GATT_SESSION_TIMEOUT_SECS, PERIMETER_BLE_SERVICE_UUID, PERIMETER_GATT_RECEIPT_CHAR_UUID,
    PERIMETER_GATT_SIGNAL_CHAR_UUID,
};

pub use perimeter_core::{
    BLE_ADVERTISEMENT_LEN as PAYLOAD_LENGTH, BLE_ADVERTISEMENT_VERSION as ADVERTISEMENT_VERSION,
    EPHEMERAL_ID_ROTATION_SECS as ROTATION_SECS, GATT_MAX_PAYLOAD_BYTES as GATT_MAX_BYTES,
    GATT_SESSION_TIMEOUT_SECS as GATT_TIMEOUT_SECS,
    PERIMETER_BLE_SERVICE_UUID as SERVICE_UUID,
    PERIMETER_GATT_RECEIPT_CHAR_UUID as GATT_RECEIPT_CHAR_UUID,
    PERIMETER_GATT_SIGNAL_CHAR_UUID as GATT_SIGNAL_CHAR_UUID,
};

/// Construit la charge utile BLE de 10 octets en déléguant directement à
/// `perimeter_core::BleAdvertisement::encode` (ordre fixe SPEC-V2.md §2.2).
pub fn payload(
    no_face: bool,
    no_voice: bool,
    no_identify: bool,
    no_retain: bool,
    expires_at: u32,
    ephemeral_id: u32,
) -> [u8; BLE_ADVERTISEMENT_LEN] {
    BleAdvertisement {
        flags: Flags {
            no_face,
            no_voice,
            no_identify,
            no_retain,
        },
        expires_at: expires_at as u64,
        ephemeral_id,
    }
    .encode()
}

/// Décode une charge utile BLE de 10 octets via `perimeter_core`.
#[allow(dead_code)]
pub fn decode_payload(bytes: &[u8]) -> CoreResult<BleAdvertisement> {
    BleAdvertisement::decode(bytes)
}

/// Encadre un signal JSON pour lecture GATT (u16 LE + JSON UTF-8, ≤ 512 o).
pub fn gatt_encode_signal(signal_json: &str) -> CoreResult<Vec<u8>> {
    encode_gatt_signal(signal_json)
}

/// Décode une charge GATT en `Signal` PERIMETER via `perimeter_core`.
#[allow(dead_code)]
pub fn gatt_decode_signal(bytes: &[u8]) -> CoreResult<Signal> {
    decode_gatt_signal(bytes)
}

/// Encadre un reçu v2 JSON pour lecture GATT (u16 LE + JSON UTF-8, ≤ 512 o).
#[allow(dead_code)]
pub fn gatt_encode_receipt(receipt_json: &str) -> CoreResult<Vec<u8>> {
    encode_gatt_receipt(receipt_json)
}

/// Décode une charge GATT en `ReceiptV2` via `perimeter_core`.
#[allow(dead_code)]
pub fn gatt_decode_receipt(bytes: &[u8]) -> CoreResult<ReceiptV2> {
    decode_gatt_receipt(bytes)
}

/// Convertit un slice d'octets en hexadécimal espacé lisible (ex. `02 0F ...`).
pub fn format_hex_spaced(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Statut honnête de la diffusion BLE / GATT sur ce PC Windows (v0.6.0).
/// TODO (PC Windows 10/11 réel requis) : brancher
/// `BluetoothLEAdvertisementPublisher` et `GattServiceProvider` (crate `windows`),
/// mesurer la portée à 2–3 m, vérifier la rotation 15 min de l'`ephemeral_id`,
/// et ne jamais journaliser d'adresse MAC ni d'identifiant éphémère.
pub fn ble_status() -> String {
    format!(
        "Radio BLE Windows non branchée (v0.6.0, non testé sur PC Windows réel) — \
         codec BLE ({BLE_ADVERTISEMENT_LEN} o, v0x{BLE_ADVERTISEMENT_VERSION:02x}) et \
         cadrage GATT ({GATT_MAX_PAYLOAD_BYTES} o max, timeout {GATT_SESSION_TIMEOUT_SECS} s, \
         rotation {EPHEMERAL_ID_ROTATION_SECS} s) délégués au cœur Rust perimeter-core \
         (service {PERIMETER_BLE_SERVICE_UUID}, signal {PERIMETER_GATT_SIGNAL_CHAR_UUID}, \
         reçu {PERIMETER_GATT_RECEIPT_CHAR_UUID})."
    )
}
