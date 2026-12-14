//! PERIMETER Windows (Tauri 2) — point d'entrée Rust (v0.6.0).
//!
//! Le cœur PERIMETER-1/2 vient directement de `perimeter-core` (crate
//! partagée, zéro dépendance sans le feature `ed25519`) : parse/validation
//! du signal, signature HMAC-SHA-256, encodage BLE 10 octets, cadrage GATT
//! 512 octets, reçus v1/v2 et vérification locale des reçus.
//! L'interface (`src/`) n'envoie rien sur le réseau : tout est local.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use perimeter_core::{
    signal_hash, verify_receipt_v2, verify_receipt_v2_signed, Ed25519PublicKey, Flags, Receipt,
    ReceiptV2, Signal, BLE_ADVERTISEMENT_LEN, BLE_ADVERTISEMENT_VERSION,
    EPHEMERAL_ID_ROTATION_SECS, GATT_MAX_PAYLOAD_BYTES, GATT_SESSION_TIMEOUT_SECS,
    PERIMETER_BLE_SERVICE_UUID, PERIMETER_GATT_RECEIPT_CHAR_UUID,
    PERIMETER_GATT_SIGNAL_CHAR_UUID,
};
use serde::Serialize;

mod ble;

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Résultat d'une vérification de signal, renvoyé à l'interface.
#[derive(Serialize)]
struct VerifyResult {
    valid: bool,
    message: String,
    signal_hash: Option<String>,
}

/// Métadonnées de protocole exposées depuis `perimeter-core`.
#[derive(Serialize)]
struct ProtocolInfo {
    app_version: &'static str,
    protocol: &'static str,
    ble_service_uuid: &'static str,
    gatt_signal_char_uuid: &'static str,
    gatt_receipt_char_uuid: &'static str,
    ble_advertisement_version: u8,
    ble_payload_bytes: usize,
    gatt_max_payload_bytes: usize,
    gatt_session_timeout_secs: u64,
    ephemeral_id_rotation_secs: u64,
    ble_status: String,
}

/// Résultat de l'encodage GATT du signal complet (SPEC-GATT.md §2.2).
#[derive(Serialize)]
struct GattEncodeResult {
    ok: bool,
    bytes: Vec<u8>,
    hex: String,
    byte_len: usize,
    max_bytes: usize,
    error: Option<String>,
}

/// Résultat structuré de vérification locale d'un reçu v2 (VERIFY.md).
#[derive(Serialize)]
struct ReceiptVerifyResult {
    ok: bool,
    fully_verified_with_signature: bool,
    /// Un des 4 états DESIGN.md v0.6 :
    /// `"verified_signed"`, `"verified_unsigned"`, `"invalid_signature"`, `"failed"`.
    state: &'static str,
    signal_hash_matches: bool,
    signal_valid_at_receipt: bool,
    stored_is_zero: bool,
    honoured_all_seen: bool,
    timestamp_not_in_future: bool,
    camera_signature_valid: Option<bool>,
    message: String,
}

#[tauri::command]
fn perimeter_protocol_info() -> ProtocolInfo {
    ProtocolInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        protocol: "PERIMETER-2",
        ble_service_uuid: PERIMETER_BLE_SERVICE_UUID,
        gatt_signal_char_uuid: PERIMETER_GATT_SIGNAL_CHAR_UUID,
        gatt_receipt_char_uuid: PERIMETER_GATT_RECEIPT_CHAR_UUID,
        ble_advertisement_version: BLE_ADVERTISEMENT_VERSION,
        ble_payload_bytes: BLE_ADVERTISEMENT_LEN,
        gatt_max_payload_bytes: GATT_MAX_PAYLOAD_BYTES,
        gatt_session_timeout_secs: GATT_SESSION_TIMEOUT_SECS,
        ephemeral_id_rotation_secs: EPHEMERAL_ID_ROTATION_SECS,
        ble_status: ble::ble_status(),
    }
}

#[tauri::command]
fn perimeter_verify(signal_json: String) -> VerifyResult {
    let now = now_unix();
    match Signal::from_json(&signal_json) {
        Ok(signal) => match signal.validate(now) {
            Ok(()) => {
                let count = [
                    signal.flags.no_face,
                    signal.flags.no_voice,
                    signal.flags.no_identify,
                    signal.flags.no_retain,
                ]
                .iter()
                .filter(|f| **f)
                .count();
                let hash = signal_hash(&signal);
                VerifyResult {
                    valid: true,
                    message: format!("Signal valide — {count} drapeau(x) actif(s)."),
                    signal_hash: Some(hash),
                }
            }
            Err(e) => VerifyResult {
                valid: false,
                message: format!("Signal invalide : {e}"),
                signal_hash: None,
            },
        },
        Err(e) => VerifyResult {
            valid: false,
            message: format!("JSON invalide : {e}"),
            signal_hash: None,
        },
    }
}

#[tauri::command]
fn perimeter_example() -> String {
    // Exemple de signal : les 4 drapeaux, 1 h de validité dynamique.
    let now = now_unix();
    let mut signal = Signal::new(
        "ephemeral-windows-7f3a",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now.saturating_add(3_600),
    );
    signal.issued_at = Some(now);
    signal.sign(b"cle-secrete-appareil");
    signal.to_json()
}

#[tauri::command]
fn perimeter_receipt() -> String {
    // Reçu local v1 (démo simulée : 2 vues, 2 respectées déclarées, 0 stockée déclarée).
    Receipt::new(2, 2, 0).to_string()
}

#[tauri::command]
fn perimeter_ble_status() -> String {
    ble::ble_status()
}

#[tauri::command]
fn perimeter_ble_payload(
    no_face: bool,
    no_voice: bool,
    no_identify: bool,
    no_retain: bool,
    expires_at: u32,
    ephemeral_id: u32,
) -> Vec<u8> {
    // Charge utile BLE PERIMETER-2 (10 octets), déléguée à perimeter-core.
    ble::payload(
        no_face,
        no_voice,
        no_identify,
        no_retain,
        expires_at,
        ephemeral_id,
    )
    .to_vec()
}

#[tauri::command]
fn perimeter_gatt_encode_signal(signal_json: String) -> GattEncodeResult {
    match ble::gatt_encode_signal(&signal_json) {
        Ok(bytes) => {
            let byte_len = bytes.len();
            let hex = ble::format_hex_spaced(&bytes);
            GattEncodeResult {
                ok: true,
                bytes,
                hex,
                byte_len,
                max_bytes: GATT_MAX_PAYLOAD_BYTES,
                error: None,
            }
        }
        Err(e) => GattEncodeResult {
            ok: false,
            bytes: Vec::new(),
            hex: String::new(),
            byte_len: signal_json.len().saturating_add(2),
            max_bytes: GATT_MAX_PAYLOAD_BYTES,
            error: Some(e.to_string()),
        },
    }
}

#[tauri::command]
fn perimeter_receipt_v2(
    signal_json: String,
    cameras_seen: u32,
    honoured: u32,
    stored: u32,
    place_id: Option<String>,
) -> std::result::Result<String, String> {
    let signal = Signal::from_json(&signal_json).map_err(|e| format!("Signal invalide : {e}"))?;
    let mut receipt = ReceiptV2::new(
        cameras_seen,
        honoured,
        stored,
        now_unix(),
        signal_hash(&signal),
    );
    receipt.place_id = place_id.filter(|s| !s.trim().is_empty());
    Ok(receipt.to_json())
}

#[tauri::command]
fn perimeter_verify_receipt(
    receipt_json: String,
    signal_json: String,
    place_public_key_hex: Option<String>,
) -> ReceiptVerifyResult {
    let fail = |msg: String| ReceiptVerifyResult {
        ok: false,
        fully_verified_with_signature: false,
        state: "failed",
        signal_hash_matches: false,
        signal_valid_at_receipt: false,
        stored_is_zero: false,
        honoured_all_seen: false,
        timestamp_not_in_future: false,
        camera_signature_valid: None,
        message: msg,
    };

    let signal = match Signal::from_json(&signal_json) {
        Ok(s) => s,
        Err(e) => return fail(format!("Signal invalide : {e}")),
    };
    let receipt = match ReceiptV2::from_json(&receipt_json) {
        Ok(r) => r,
        Err(e) => return fail(format!("Reçu v2 invalide : {e}")),
    };

    let now = now_unix();
    let check = match place_public_key_hex
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(pk_hex) => match Ed25519PublicKey::from_hex(pk_hex) {
            Ok(pk) => verify_receipt_v2_signed(&receipt, &signal, &pk, now),
            Err(e) => return fail(format!("Clé publique du lieu invalide : {e}")),
        },
        None => verify_receipt_v2(&receipt, &signal, now),
    };

    let ok = check.ok();
    let fully = check.fully_verified_with_signature();
    let (state, message) = if fully {
        (
            "verified_signed",
            "Reçu vérifié et signé par la clé Ed25519 du lieu (perimeter-core).".to_string(),
        )
    } else if check.camera_signature_valid == Some(false) {
        (
            "invalid_signature",
            "Signature Ed25519 du lieu invalide : reçu modifié ou mauvaise clé publique."
                .to_string(),
        )
    } else if ok {
        (
            "verified_unsigned",
            "Reçu cohérent (5/5 contrôles locaux OK, signature du lieu non vérifiée)."
                .to_string(),
        )
    } else {
        (
            "failed",
            "Échec de vérification locale : au moins un contrôle du reçu v2 échoue.".to_string(),
        )
    };

    ReceiptVerifyResult {
        ok,
        fully_verified_with_signature: fully,
        state,
        signal_hash_matches: check.signal_hash_matches,
        signal_valid_at_receipt: check.signal_valid_at_receipt,
        stored_is_zero: check.stored_is_zero,
        honoured_all_seen: check.honoured_all_seen,
        timestamp_not_in_future: check.timestamp_not_in_future,
        camera_signature_valid: check.camera_signature_valid,
        message,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            perimeter_protocol_info,
            perimeter_verify,
            perimeter_example,
            perimeter_receipt,
            perimeter_ble_status,
            perimeter_ble_payload,
            perimeter_gatt_encode_signal,
            perimeter_receipt_v2,
            perimeter_verify_receipt
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de PERIMETER");
}
