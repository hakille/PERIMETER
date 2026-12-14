//! PERIMETER-2 — Moteur WebAssembly zéro-`wasm-bindgen` (v0.7.0).
//!
//! Expose l'ABI binaire compacte `extern "C"` directement compilée vers
//! `wasm32-unknown-unknown` sans aucune dépendance JS générée (`wasm-bindgen`).
//!
//! Toutes les fonctions de requête retournent un `u64` empaqueté :
//! `((ptr as u64) << 32) | (len as u64)` pointant vers un tampon UTF-8 JSON
//! alloué via [`perimeter_alloc`] et devant être libéré par l'appelant via
//! [`perimeter_dealloc`].
//!
//! `unsafe` est strictement cantonné à l'allocateur FFI (`perimeter_alloc` /
//! `perimeter_dealloc`) et à la lecture des tranches mémoire linéaire WASM.
//! Toute la logique protocolaire et cryptographique s'exécute dans
//! `perimeter-core` (`#![forbid(unsafe_code)]`).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use perimeter_core::{
    create_presence_commitment, ed25519_available, escape_json_str, evaluate_openxr_frame,
    evaluate_openxr_frame_authenticated,
    generate_golden_vectors_json, hex_decode, hex_encode, parse_json, run_security_audit,
    signal_hash, verify_receipt_v2, verify_receipt_v2_signed, BleAdvertisement,
    BystanderObservation, Ed25519PublicKey, Error, Flags, JsonValue, ReceiptV2, Rect,
    RedactionStyle, Signal, CORE_VERSION,
};
use std::alloc::{alloc, dealloc, Layout};

/// Version de l'ABI binaire WebAssembly `perimeter-wasm`.
pub const WASM_ABI_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// Allocateur linéaire WASM & empaquetage (ptr << 32 | len)
// ---------------------------------------------------------------------------

/// Alloue `len` octets (alignement 1) dans la mémoire linéaire WebAssembly.
#[no_mangle]
pub extern "C" fn perimeter_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return core::ptr::NonNull::dangling().as_ptr();
    }
    let Ok(layout) = Layout::from_size_align(len, 1) else {
        return core::ptr::null_mut();
    };
    // SAFETY: `layout` a une taille non nulle et un alignement valide (1).
    unsafe { alloc(layout) }
}

/// Libère un tampon précédemment alloué par [`perimeter_alloc`].
#[no_mangle]
pub extern "C" fn perimeter_dealloc(ptr: *mut u8, len: usize) {
    if len == 0 || ptr.is_null() {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 1) {
        // SAFETY: `ptr` provient de `perimeter_alloc(len)` avec le même alignement 1.
        unsafe { dealloc(ptr, layout) };
    }
}

fn pack_utf8(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let ptr = perimeter_alloc(len);
    if ptr.is_null() {
        return 0;
    }
    if len > 0 {
        // SAFETY: `ptr` vient d'être alloué pour exactement `len` octets non chevauchants.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, len);
        }
    }
    ((ptr as usize as u64) << 32) | (len as u32 as u64)
}

unsafe fn read_slice<'a>(ptr: *const u8, len: usize) -> Result<&'a [u8], &'static str> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err("null pointer with non-zero length");
    }
    // SAFETY: l'hôte garantit que `[ptr..ptr + len]` est une plage valide en mémoire linéaire.
    Ok(unsafe { core::slice::from_raw_parts(ptr, len) })
}

unsafe fn read_utf8<'a>(ptr: *const u8, len: usize) -> Result<&'a str, &'static str> {
    // SAFETY: délégué à `read_slice`.
    let bytes = unsafe { read_slice(ptr, len)? };
    core::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 input")
}

fn err_json(msg: &str) -> String {
    format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json_str(msg))
}

// ---------------------------------------------------------------------------
// Implémentations Rust pures (testables en natif & appelées par l'ABI WASM)
// ---------------------------------------------------------------------------

pub fn info_json() -> String {
    format!(
        "{{\"version\":\"{CORE_VERSION}\",\"ed25519_enabled\":{},\"abi\":{WASM_ABI_VERSION}}}",
        ed25519_available()
    )
}

pub fn audit_json() -> String {
    let checks = run_security_audit();
    let passed = checks.iter().filter(|c| c.pass).count();
    let total = checks.len();
    let all_passed = passed == total;
    let items: Vec<String> = checks
        .iter()
        .map(|c| {
            format!(
                "{{\"name\":\"{}\",\"passed\":{},\"detail\":\"{}\"}}",
                c.name,
                c.pass,
                escape_json_str(&c.detail)
            )
        })
        .collect();
    format!(
        "{{\"version\":\"{CORE_VERSION}\",\"ed25519_enabled\":{},\"all_passed\":{all_passed},\"passed\":{passed},\"total\":{total},\"checks\":[{}]}}",
        ed25519_available(),
        items.join(",")
    )
}

pub fn vectors_json() -> String {
    generate_golden_vectors_json()
}

pub fn verify_signal_json(json: &str, now_unix: u64, max_skew: u64) -> String {
    let signal = match Signal::from_json(json) {
        Ok(s) => s,
        Err(e) => return err_json(&e.to_string()),
    };

    let validation = signal.validate_at(now_unix, max_skew);
    let ed25519_status = if signal.sig_alg.as_deref() == Some("ed25519") {
        Some(signal.verify_ed25519_signal())
    } else {
        None
    };

    let ed_ok = match &ed25519_status {
        None => true,
        Some(Ok(true)) => true,
        Some(Ok(false)) => false,
        Some(Err(Error::Ed25519NotAvailable)) => true,
        Some(Err(_)) => false,
    };
    let overall_ok = validation.is_ok() && ed_ok;

    let val_err = match &validation {
        Ok(()) => "null".to_string(),
        Err(e) => format!("\"{}\"", escape_json_str(&e.to_string())),
    };
    let ed_json = match &ed25519_status {
        None => "\"not_present\"".to_string(),
        Some(Ok(true)) => "\"valid\"".to_string(),
        Some(Ok(false)) => "\"invalid\"".to_string(),
        Some(Err(Error::Ed25519NotAvailable)) => "\"unavailable\"".to_string(),
        Some(Err(e)) => format!("\"{}\"", escape_json_str(&e.to_string())),
    };

    format!(
        "{{\"ok\":{overall_ok},\"valid_at_now\":{},\"validation_error\":{val_err},\"subject\":\"{}\",\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"expires_at\":{},\"hmac_present\":{},\"ed25519_status\":{ed_json},\"signal_hash\":\"{}\"}}",
        validation.is_ok(),
        escape_json_str(&signal.subject),
        signal.flags.no_face,
        signal.flags.no_voice,
        signal.flags.no_identify,
        signal.flags.no_retain,
        signal.expires_at,
        signal.signature.is_some(),
        signal_hash(&signal),
    )
}

pub fn verify_receipt_json(
    receipt_json: &str,
    signal_json: &str,
    pubkey_hex: Option<&str>,
    now_unix: u64,
) -> String {
    let receipt = match ReceiptV2::from_json(receipt_json) {
        Ok(r) => r,
        Err(e) => return err_json(&format!("invalid receipt: {e}")),
    };
    let signal = match Signal::from_json(signal_json) {
        Ok(s) => s,
        Err(e) => return err_json(&format!("invalid signal: {e}")),
    };

    let check = match pubkey_hex.map(str::trim).filter(|s| !s.is_empty()) {
        Some(hex) => {
            let pk = match Ed25519PublicKey::from_hex(hex) {
                Ok(pk) => pk,
                Err(e) => return err_json(&format!("invalid public key: {e}")),
            };
            verify_receipt_v2_signed(&receipt, &signal, &pk, now_unix)
        }
        None => verify_receipt_v2(&receipt, &signal, now_unix),
    };

    let sig_valid_json = match check.camera_signature_valid {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };
    let exemptions_json = match check.exemptions_verified {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };

    format!(
        "{{\"ok\":{},\"fully_verified_with_signature\":{},\"signal_hash\":\"{}\",\"signal_hash_matches\":{},\"signal_valid_at_receipt\":{},\"stored_is_zero\":{},\"honoured_all_seen\":{},\"timestamp_not_in_future\":{},\"flags_honoured\":{},\"flags_consistent_with_signal\":{},\"requested_flags_honoured\":{},\"exemptions_verified\":{exemptions_json},\"camera_signature_valid\":{sig_valid_json}}}",
        check.ok(),
        check.fully_verified_with_signature(),
        signal_hash(&signal),
        check.signal_hash_matches,
        check.signal_valid_at_receipt,
        check.stored_is_zero,
        check.honoured_all_seen,
        check.timestamp_not_in_future,
        check.flags_honoured.to_json(),
        check.flags_consistent_with_signal,
        check.requested_flags_honoured,
    )
}

pub fn encode_ble_json(flags_mask: u32, expires_at: u64, ephemeral_id: u32) -> String {
    if flags_mask > 0x0F {
        return err_json("flags_mask has reserved bits set (must be 0..=15)");
    }
    let flags = Flags {
        no_face: flags_mask & 0x01 != 0,
        no_voice: flags_mask & 0x02 != 0,
        no_identify: flags_mask & 0x04 != 0,
        no_retain: flags_mask & 0x08 != 0,
    };
    let adv = BleAdvertisement {
        flags,
        expires_at,
        ephemeral_id,
    };
    match adv.try_encode() {
        Ok(bytes) => {
            let byte_list: Vec<String> = bytes.iter().map(u8::to_string).collect();
            format!(
                "{{\"ok\":true,\"hex\":\"{}\",\"bytes\":[{}],\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"flags_mask\":{flags_mask},\"expires_at\":{expires_at},\"ephemeral_id\":{ephemeral_id}}}",
                hex_encode(&bytes),
                byte_list.join(","),
                flags.no_face,
                flags.no_voice,
                flags.no_identify,
                flags.no_retain,
            )
        }
        Err(e) => err_json(&e.to_string()),
    }
}

pub fn decode_ble_json(bytes: &[u8]) -> String {
    match BleAdvertisement::decode(bytes) {
        Ok(adv) => format!(
            "{{\"ok\":true,\"version\":2,\"hex\":\"{}\",\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"flags_mask\":{},\"expires_at\":{},\"ephemeral_id\":{}}}",
            hex_encode(bytes),
            adv.flags.no_face,
            adv.flags.no_voice,
            adv.flags.no_identify,
            adv.flags.no_retain,
            adv.flags.to_bitmask(),
            adv.expires_at,
            adv.ephemeral_id,
        ),
        Err(e) => err_json(&e.to_string()),
    }
}

fn json_number_as_f32(val: &JsonValue) -> Option<f32> {
    match val {
        JsonValue::Float(f) => Some(*f as f32),
        JsonValue::Int(n) => Some(*n as f32),
        _ => None,
    }
}

fn parse_optional_rect(val: Option<&JsonValue>) -> Result<Option<Rect>, String> {
    match val {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => {
            let obj = v
                .as_object()
                .ok_or_else(|| "face_region_2d must be an object".to_string())?;
            let x = obj
                .get("x")
                .and_then(JsonValue::as_u64)
                .ok_or_else(|| "face_region_2d.x must be u64".to_string())?
                as usize;
            let y = obj
                .get("y")
                .and_then(JsonValue::as_u64)
                .ok_or_else(|| "face_region_2d.y must be u64".to_string())?
                as usize;
            let w = obj
                .get("w")
                .and_then(JsonValue::as_u64)
                .ok_or_else(|| "face_region_2d.w must be u64".to_string())?
                as usize;
            let h = obj
                .get("h")
                .and_then(JsonValue::as_u64)
                .ok_or_else(|| "face_region_2d.h must be u64".to_string())?
                as usize;
            Ok(Some(Rect { x, y, w, h }))
        }
    }
}

pub fn openxr_eval_json(req_json: &str) -> String {
    let root = match parse_json(req_json) {
        Ok(v) => v,
        Err(e) => return err_json(&format!("invalid request JSON: {e}")),
    };
    let Some(obj) = root.as_object() else {
        return err_json("request must be a JSON object");
    };

    let Some(now_unix) = obj.get("now_unix").and_then(JsonValue::as_u64) else {
        return err_json("missing or invalid now_unix (u64)");
    };
    let scope = match obj.get("scope") {
        None | Some(JsonValue::Null) => None,
        Some(v) => match v.as_str() {
            Some(s) => Some(s),
            None => return err_json("scope must be a string or null"),
        },
    };
    // Optional place public key (hex): required for any `allow`
    // exemption; a scope word alone lifts nothing (scene mode).
    let place_key = match obj.get("place_public_key") {
        None | Some(JsonValue::Null) => None,
        Some(v) => match v.as_str().and_then(|h| Ed25519PublicKey::from_hex(h).ok()) {
            Some(k) => Some(k),
            None => return err_json("place_public_key must be 64 hex chars or null"),
        },
    };
    let style = match obj.get("style").and_then(JsonValue::as_str) {
        None | Some("blur") => RedactionStyle::Blur,
        Some("pixelate") => RedactionStyle::Pixelate { block_size: 8 },
        Some("silhouette") => RedactionStyle::Silhouette,
        Some(other) => return err_json(&format!("unsupported style: {other}")),
    };

    let Some(bystanders_arr) = obj.get("bystanders").and_then(JsonValue::as_array) else {
        return err_json("missing or invalid bystanders array");
    };

    let mut observations = Vec::with_capacity(bystanders_arr.len());
    for (idx, item) in bystanders_arr.iter().enumerate() {
        let Some(b_obj) = item.as_object() else {
            return err_json(&format!("bystanders[{idx}] must be an object"));
        };
        let id = b_obj
            .get("id")
            .and_then(JsonValue::as_u32)
            .unwrap_or(idx as u32 + 1);
        let distance_meters = b_obj
            .get("distance_m")
            .and_then(json_number_as_f32)
            .unwrap_or(2.0);

        let signal = match b_obj.get("signal_json") {
            None | Some(JsonValue::Null) => None,
            Some(JsonValue::String(s)) => match Signal::from_json(s) {
                Ok(sig) => Some(sig),
                Err(e) => {
                    return err_json(&format!("bystanders[{idx}].signal_json invalid: {e}"));
                }
            },
            Some(v @ JsonValue::Object(_)) => match Signal::from_json(&v.to_json()) {
                Ok(sig) => Some(sig),
                Err(e) => {
                    return err_json(&format!("bystanders[{idx}].signal_json invalid: {e}"));
                }
            },
            Some(_) => {
                return err_json(&format!(
                    "bystanders[{idx}].signal_json must be a JSON string or object"
                ));
            }
        };

        let advertisement = match b_obj.get("ble_hex") {
            None | Some(JsonValue::Null) => None,
            Some(v) => {
                let Some(hex) = v.as_str() else {
                    return err_json(&format!("bystanders[{idx}].ble_hex must be a string"));
                };
                let Some(raw) = hex_decode(hex) else {
                    return err_json(&format!("bystanders[{idx}].ble_hex invalid hex"));
                };
                match BleAdvertisement::decode(&raw) {
                    Ok(adv) => Some(adv),
                    Err(e) => return err_json(&format!("bystanders[{idx}].ble_hex invalid: {e}")),
                }
            }
        };

        let face_region_2d = match parse_optional_rect(b_obj.get("face_region_2d")) {
            Ok(r) => r,
            Err(e) => return err_json(&format!("bystanders[{idx}]: {e}")),
        };

        observations.push(BystanderObservation {
            ephemeral_id: id,
            signal,
            advertisement,
            face_region_2d,
            volume_3d: None,
            distance_meters,
        });
    }

    let dir = match &place_key {
        Some(key) => {
            evaluate_openxr_frame_authenticated(&observations, scope, Some(key), now_unix, style)
        }
        None => evaluate_openxr_frame(&observations, scope, now_unix, style),
    };
    let style_name = match style {
        RedactionStyle::Blur => "blur",
        RedactionStyle::Pixelate { .. } => "pixelate",
        RedactionStyle::Silhouette => "silhouette",
    };

    let masks_json: Vec<String> = dir
        .passthrough_masks
        .iter()
        .map(|m| {
            let reg = match m.region_2d {
                Some(r) => format!(
                    "{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}",
                    r.x, r.y, r.w, r.h
                ),
                None => "null".to_string(),
            };
            format!(
                "{{\"ephemeral_id\":{},\"region_2d\":{reg},\"style\":\"{style_name}\",\"block_identification\":{},\"mute_audio_sector\":{},\"forbid_mesh_retention\":{}}}",
                m.ephemeral_id,
                m.block_identification,
                m.mute_audio_sector,
                m.forbid_mesh_retention,
            )
        })
        .collect();

    format!(
        "{{\"ok\":true,\"pairing\":\"{}\",\"scene_protected\":{},\"protected_bystander_count\":{},\"block_scene_recording\":{},\"block_spatial_mesh_persistence\":{},\"mute_microphone\":{},\"disable_face_recognition\":{},\"wearer_indicator\":\"{}\",\"passthrough_masks\":[{}]}}",
        dir.pairing.as_str(),
        dir.scene_protected,
        dir.protected_bystander_count,
        dir.block_scene_recording,
        dir.block_spatial_mesh_persistence,
        dir.mute_microphone,
        dir.disable_face_recognition,
        escape_json_str(&dir.wearer_indicator),
        masks_json.join(","),
    )
}

pub fn commitment_create_json(
    salt_hex: &str,
    signal_hash_str: &str,
    place_id: &str,
    timestamp: u64,
) -> String {
    let Some(salt_vec) = hex_decode(salt_hex.trim()) else {
        return err_json("salt_hex is not valid hexadecimal");
    };
    let Ok(salt): Result<[u8; 32], _> = salt_vec.try_into() else {
        return err_json("salt_hex must decode to exactly 32 bytes (64 hex chars)");
    };
    let (commit, _opening) = create_presence_commitment(salt, signal_hash_str, place_id, timestamp);
    format!(
        "{{\"ok\":true,\"version\":\"PERIMETER-COMMIT-V1\",\"commitment\":\"{}\",\"nullifier\":\"{}\",\"epoch_15m\":{}}}",
        commit.commitment_hex(),
        commit.nullifier_hex(),
        commit.epoch_15m
    )
}

// ---------------------------------------------------------------------------
// Exports C / WebAssembly (ABI v1)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn perimeter_wasm_info() -> u64 {
    pack_utf8(&info_json())
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_audit() -> u64 {
    pack_utf8(&audit_json())
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_vectors() -> u64 {
    pack_utf8(&vectors_json())
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_verify_signal(
    json_ptr: *const u8,
    json_len: usize,
    now_unix: u64,
    max_skew: u64,
) -> u64 {
    // SAFETY: `json_ptr..json_ptr + json_len` est fourni par l'hôte via `perimeter_alloc`.
    let out = match unsafe { read_utf8(json_ptr, json_len) } {
        Ok(json) => verify_signal_json(json, now_unix, max_skew),
        Err(msg) => err_json(msg),
    };
    pack_utf8(&out)
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_verify_receipt(
    receipt_ptr: *const u8,
    receipt_len: usize,
    signal_ptr: *const u8,
    signal_len: usize,
    pubkey_ptr: *const u8,
    pubkey_len: usize,
    now_unix: u64,
) -> u64 {
    // SAFETY: chaque tranche est allouée et renseignée par l'hôte dans la mémoire linéaire.
    let out = match (
        unsafe { read_utf8(receipt_ptr, receipt_len) },
        unsafe { read_utf8(signal_ptr, signal_len) },
        unsafe { read_utf8(pubkey_ptr, pubkey_len) },
    ) {
        (Ok(receipt), Ok(signal), Ok(pk)) => {
            let pk_opt = if pk.trim().is_empty() { None } else { Some(pk) };
            verify_receipt_json(receipt, signal, pk_opt, now_unix)
        }
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => err_json(e),
    };
    pack_utf8(&out)
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_encode_ble(
    flags_mask: u32,
    expires_at: u64,
    ephemeral_id: u32,
) -> u64 {
    pack_utf8(&encode_ble_json(flags_mask, expires_at, ephemeral_id))
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_decode_ble(bytes_ptr: *const u8, bytes_len: usize) -> u64 {
    // SAFETY: `bytes_ptr..bytes_ptr + bytes_len` est alloué par l'hôte via `perimeter_alloc`.
    let out = match unsafe { read_slice(bytes_ptr, bytes_len) } {
        Ok(bytes) => decode_ble_json(bytes),
        Err(msg) => err_json(msg),
    };
    pack_utf8(&out)
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_openxr_eval(req_ptr: *const u8, req_len: usize) -> u64 {
    // SAFETY: `req_ptr..req_ptr + req_len` est alloué par l'hôte via `perimeter_alloc`.
    let out = match unsafe { read_utf8(req_ptr, req_len) } {
        Ok(req) => openxr_eval_json(req),
        Err(msg) => err_json(msg),
    };
    pack_utf8(&out)
}

#[no_mangle]
pub extern "C" fn perimeter_wasm_commitment_create(
    salt_hex_ptr: *const u8,
    salt_hex_len: usize,
    signal_hash_ptr: *const u8,
    signal_hash_len: usize,
    place_id_ptr: *const u8,
    place_id_len: usize,
    timestamp: u64,
) -> u64 {
    // SAFETY: chaque tranche est fournie par l'hôte dans la mémoire linéaire.
    let out = match (
        unsafe { read_utf8(salt_hex_ptr, salt_hex_len) },
        unsafe { read_utf8(signal_hash_ptr, signal_hash_len) },
        unsafe { read_utf8(place_id_ptr, place_id_len) },
    ) {
        (Ok(salt_hex), Ok(sig_hash), Ok(place_id)) => {
            commitment_create_json(salt_hex, sig_hash, place_id, timestamp)
        }
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => err_json(e),
    };
    pack_utf8(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use perimeter_core::{AllowEntry, GOLDEN_EPHEMERAL_ID, GOLDEN_EXPIRES_AT, GOLDEN_NOW_UNIX};

    #[test]
    fn wasm_info_audit_and_vectors_return_valid_json() {
        let info = parse_json(&info_json()).unwrap();
        assert_eq!(
            info.get("version").and_then(JsonValue::as_str),
            Some("0.7.0")
        );
        assert_eq!(info.get("abi").and_then(JsonValue::as_u64), Some(1));

        let audit = parse_json(&audit_json()).unwrap();
        assert_eq!(
            audit.get("all_passed").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(audit.get("total").and_then(JsonValue::as_u64), Some(12));
        assert_eq!(
            audit
                .get("checks")
                .and_then(JsonValue::as_array)
                .map(<[_]>::len),
            Some(12)
        );

        let vecs = parse_json(&vectors_json()).unwrap();
        assert_eq!(
            vecs.get("schema").and_then(JsonValue::as_str),
            Some("perimeter-golden-vectors-v0.7")
        );
    }

    #[test]
    fn wasm_ble_round_trip_and_error_handling() {
        let enc = parse_json(&encode_ble_json(
            0x0F,
            GOLDEN_EXPIRES_AT,
            GOLDEN_EPHEMERAL_ID,
        ))
        .unwrap();
        assert_eq!(enc.get("ok").and_then(JsonValue::as_bool), Some(true));
        assert_eq!(
            enc.get("hex").and_then(JsonValue::as_str),
            Some("020f90fa366b78563412")
        );

        let raw = hex_decode("020f90fa366b78563412").unwrap();
        let dec = parse_json(&decode_ble_json(&raw)).unwrap();
        assert_eq!(dec.get("ok").and_then(JsonValue::as_bool), Some(true));
        assert_eq!(
            dec.get("ephemeral_id").and_then(JsonValue::as_u32),
            Some(GOLDEN_EPHEMERAL_ID)
        );

        let bad = parse_json(&encode_ble_json(0xF0, GOLDEN_EXPIRES_AT, 1)).unwrap();
        assert_eq!(bad.get("ok").and_then(JsonValue::as_bool), Some(false));
    }

    #[test]
    fn wasm_verify_signal_receipt_openxr_and_commitment() {
        let mut sig = Signal::new(
            "ephemeral-wasm-01",
            Flags {
                no_face: true,
                no_voice: true,
                no_identify: true,
                no_retain: true,
            },
            GOLDEN_EXPIRES_AT,
        );
        sig.issued_at = Some(GOLDEN_NOW_UNIX);
        sig.allow.push(AllowEntry {
            scope: "doctor".to_string(),
            until: GOLDEN_EXPIRES_AT,
            place_key_hash: None,
        });
        let sig_json = sig.to_compact_json();

        let vs = parse_json(&verify_signal_json(&sig_json, GOLDEN_NOW_UNIX, 0)).unwrap();
        assert_eq!(vs.get("ok").and_then(JsonValue::as_bool), Some(true));

        let mut rcpt = ReceiptV2::for_signal(&sig, 2, 2, 0, GOLDEN_NOW_UNIX);
        rcpt.place_id = Some("cafe-lexemple".to_string());
        let vr = parse_json(&verify_receipt_json(
            &rcpt.to_json(),
            &sig_json,
            None,
            GOLDEN_NOW_UNIX,
        ))
        .unwrap();
        assert_eq!(vr.get("ok").and_then(JsonValue::as_bool), Some(true));

        let req = format!(
            "{{\"now_unix\":{GOLDEN_NOW_UNIX},\"scope\":null,\"bystanders\":[{{\"id\":1,\"distance_m\":2.0,\"face_region_2d\":{{\"x\":0,\"y\":0,\"w\":32,\"h\":32}},\"signal_json\":\"{}\"}}]}}",
            escape_json_str(&sig_json)
        );
        let xr = parse_json(&openxr_eval_json(&req)).unwrap();
        assert_eq!(xr.get("ok").and_then(JsonValue::as_bool), Some(true));
        assert_eq!(
            xr.get("protected_bystander_count")
                .and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(xr.get("pairing").and_then(JsonValue::as_str), Some("scene"));
        assert_eq!(
            xr.get("scene_protected").and_then(JsonValue::as_bool),
            Some(true)
        );

        let salt_hex = "11".repeat(32);
        let c = parse_json(&commitment_create_json(
            &salt_hex,
            &signal_hash(&sig),
            "cafe-lexemple",
            GOLDEN_NOW_UNIX,
        ))
        .unwrap();
        assert_eq!(c.get("ok").and_then(JsonValue::as_bool), Some(true));
        assert_eq!(
            c.get("commitment")
                .and_then(JsonValue::as_str)
                .map(str::len),
            Some(64)
        );
    }
}
