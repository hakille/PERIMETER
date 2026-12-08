//! Générateur déterministe de vecteurs de test dorés inter-langages (v0.6).
//!
//! Permet aux SDK Web, Swift, Kotlin et tiers de vérifier leur exacte conformité
//! bit-à-bit avec `perimeter-core` (SHA-256, RFC 4231 HMAC-SHA-256, RFC 5869
//! HKDF-SHA-256, chaînes canoniques v1/v2/v3, `signal_hash`, annonce BLE 10 octets,
//! GATT + découpage ATT MTU 23, Ed25519 si activé et racine Merkle).

use crate::ble::{BleAdvertisement, PERIMETER_BLE_SERVICE_UUID};
use crate::crypto::{ed25519_available, hex_decode, hex_encode, hkdf_sha256, hmac_sha256, sha256};
use crate::gatt::{
    chunk_att_payload, encode_gatt_signal_compact, ATT_DEFAULT_MTU, GATT_MAX_PAYLOAD_BYTES,
    PERIMETER_GATT_RECEIPT_CHAR_UUID, PERIMETER_GATT_SIGNAL_CHAR_UUID,
};
use crate::json::escape_json_str;
use crate::receipt::{signal_hash, ReceiptChain, ReceiptV2};
use crate::signal::{AllowEntry, Flags, Signal};

/// Horodatage de référence déterministe pour les vecteurs dorés (2027-01-01 00:00:00 UTC).
pub const GOLDEN_NOW_UNIX: u64 = 1_798_761_600;
/// Expiration de référence (+1 heure : `1798765200` = `0x6B36FA90`).
pub const GOLDEN_EXPIRES_AT: u64 = 1_798_765_200;
/// `ephemeral_id` de référence (`SPEC-V2.md` §2.2).
pub const GOLDEN_EPHEMERAL_ID: u32 = 0x1234_5678;

/// Génère un document JSON RFC 8259 strict contenant l'ensemble des vecteurs
/// dorés déterministes de `perimeter-core` v0.6.
pub fn generate_golden_vectors_json() -> String {
    let sha_empty = hex_encode(&sha256(b""));
    let sha_abc = hex_encode(&sha256(b"abc"));
    let hmac_case1 = hex_encode(&hmac_sha256(&[0x0bu8; 20], b"Hi There"));
    let hmac_case2 = hex_encode(&hmac_sha256(b"Jefe", b"what do ya want for nothing?"));

    let hkdf_ikm = hex_decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap_or_default();
    let hkdf_salt = hex_decode("000102030405060708090a0b0c").unwrap_or_default();
    let hkdf_info = hex_decode("f0f1f2f3f4f5f6f7f8f9").unwrap_or_default();
    let mut hkdf_okm = [0u8; 42];
    let _ = hkdf_sha256(&hkdf_salt, &hkdf_ikm, &hkdf_info, &mut hkdf_okm);
    let hkdf_case1 = hex_encode(&hkdf_okm);

    // Signal doré
    let mut signal = Signal::new(
        "ephemeral-golden-01",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        GOLDEN_EXPIRES_AT,
    );
    signal.issued_at = Some(GOLDEN_NOW_UNIX);
    signal.allow.push(AllowEntry {
        scope: "doctor".to_string(),
        until: GOLDEN_EXPIRES_AT,
    });
    let hmac_key = "perimeter-golden-hmac-key";
    signal.sign(hmac_key.as_bytes());

    let canonical_v1 = signal.canonical_string();
    let canonical_v3_sha256 = hex_encode(&sha256(&signal.canonical_v3()));
    let sig_hash = signal_hash(&signal);
    let hmac_sig = signal.signature.clone().unwrap_or_default();
    let compact_json = signal.to_compact_json();

    // BLE 10-byte packet (SPEC-V2.md §2.2 exact vector)
    let adv = BleAdvertisement::from_signal(&signal, GOLDEN_EPHEMERAL_ID);
    let ble_packet_hex = hex_encode(&adv.try_encode().unwrap_or_else(|_| adv.encode()));

    // GATT framed + ATT MTU 23 chunked
    let framed_gatt = encode_gatt_signal_compact(&signal).unwrap_or_default();
    let att_chunks = chunk_att_payload(&framed_gatt, ATT_DEFAULT_MTU).unwrap_or_default();
    let first_chunk_hex = att_chunks
        .first()
        .map(|c| hex_encode(c))
        .unwrap_or_default();

    // Ed25519 section (seeds [7u8; 32] for person and [9u8; 32] for place)
    let person_seed_hex = "07".repeat(32);
    let place_seed_hex = "09".repeat(32);

    #[cfg(feature = "ed25519")]
    let ed25519_json = {
        use crate::crypto::Ed25519SecretKey;
        let person_sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        let person_pk = person_sk.public_key().expect("person pk");
        let mut sig_ed = signal.clone();
        sig_ed
            .sign_ed25519_with(&person_sk)
            .expect("person sign ed25519");
        let canon_v2 = sig_ed.ed25519_canonical_string(&person_pk);
        let sig_v2_hex = sig_ed.signature_v2.clone().unwrap_or_default();

        let place_sk = Ed25519SecretKey::from_bytes([9u8; 32]);
        let mut rcpt = ReceiptV2::new(2, 2, 0, GOLDEN_NOW_UNIX, sig_hash.clone());
        rcpt.place_id = Some("cafe-lexemple".to_string());
        let place_pk = rcpt
            .sign_with_place_key(&place_sk)
            .expect("place sign receipt");
        let rcpt_canon = rcpt.receipt_canonical_string().expect("rcpt canon");
        let rcpt_sig_hex = rcpt
            .camera_signature
            .map(|s| s.to_hex())
            .unwrap_or_default();

        format!(
            "{{\"available\":true,\"person_seed_hex\":\"{person_seed_hex}\",\"person_public_key_hex\":\"{}\",\"canonical_v2\":\"{}\",\"signal_signature_v2_hex\":\"{sig_v2_hex}\",\"place_seed_hex\":\"{place_seed_hex}\",\"place_public_key_hex\":\"{}\",\"receipt_canonical\":\"{}\",\"receipt_signature_hex\":\"{rcpt_sig_hex}\"}}",
            person_pk.to_hex(),
            escape_json_str(&canon_v2),
            place_pk.to_hex(),
            escape_json_str(&rcpt_canon),
        )
    };

    #[cfg(not(feature = "ed25519"))]
    let ed25519_json = format!(
        "{{\"available\":false,\"person_seed_hex\":\"{person_seed_hex}\",\"place_seed_hex\":\"{place_seed_hex}\"}}"
    );

    // Merkle chain (3 deterministic receipts)
    let mut chain = ReceiptChain::new();
    for i in 0..3u64 {
        let mut r = ReceiptV2::new(2, 2, 0, GOLDEN_NOW_UNIX + i * 60, sig_hash.clone());
        r.place_id = Some(format!("cafe-zone-{}", i + 1));
        let _ = chain.push(r);
    }
    let merkle_root_hex = chain
        .merkle_root()
        .map(|r| hex_encode(&r))
        .unwrap_or_default();
    let entry_hashes_json: Vec<String> = chain
        .entries()
        .iter()
        .map(|e| format!("\"{}\"", e.entry_hash_hex()))
        .collect();

    format!(
        "{{\"schema\":\"perimeter-golden-vectors-v0.6\",\"core_version\":\"{}\",\"ed25519_enabled\":{},\"sha256\":{{\"empty\":\"{sha_empty}\",\"abc\":\"{sha_abc}\"}},\"hmac_sha256_rfc4231\":{{\"case1\":\"{hmac_case1}\",\"case2\":\"{hmac_case2}\"}},\"hkdf_sha256_rfc5869\":{{\"case1_okm\":\"{hkdf_case1}\"}},\"signal\":{{\"subject\":\"{}\",\"issued_at\":{GOLDEN_NOW_UNIX},\"expires_at\":{GOLDEN_EXPIRES_AT},\"canonical_v1\":\"{}\",\"canonical_v3_sha256\":\"{canonical_v3_sha256}\",\"signal_hash\":\"{sig_hash}\",\"hmac_key_utf8\":\"{hmac_key}\",\"hmac_signature\":\"{hmac_sig}\",\"compact_json\":\"{}\"}},\"ble\":{{\"service_uuid\":\"{PERIMETER_BLE_SERVICE_UUID}\",\"ephemeral_id\":{GOLDEN_EPHEMERAL_ID},\"expires_at\":{GOLDEN_EXPIRES_AT},\"packet_hex\":\"{ble_packet_hex}\"}},\"gatt\":{{\"signal_char_uuid\":\"{PERIMETER_GATT_SIGNAL_CHAR_UUID}\",\"receipt_char_uuid\":\"{PERIMETER_GATT_RECEIPT_CHAR_UUID}\",\"max_payload_bytes\":{GATT_MAX_PAYLOAD_BYTES},\"default_att_mtu\":{ATT_DEFAULT_MTU},\"framed_signal_bytes\":{},\"framed_signal_hex\":\"{}\",\"att_mtu23_chunk_count\":{},\"att_mtu23_first_chunk_hex\":\"{first_chunk_hex}\"}},\"ed25519\":{ed25519_json},\"merkle_chain\":{{\"entry_count\":{},\"entry_hashes\":[{}],\"merkle_root_hex\":\"{merkle_root_hex}\"}}}}",
        env!("CARGO_PKG_VERSION"),
        ed25519_available(),
        escape_json_str(&signal.subject),
        escape_json_str(&canonical_v1),
        escape_json_str(&compact_json),
        framed_gatt.len(),
        hex_encode(&framed_gatt),
        att_chunks.len(),
        chain.len(),
        entry_hashes_json.join(","),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;

    #[test]
    fn golden_vectors_output_is_valid_rfc8259_json_and_deterministic() {
        let j1 = generate_golden_vectors_json();
        let j2 = generate_golden_vectors_json();
        assert_eq!(j1, j2);

        let parsed = parse_json(&j1).expect("JSON RFC 8259 valide");
        assert_eq!(
            parsed.get("schema").and_then(|v| v.as_str()),
            Some("perimeter-golden-vectors-v0.6")
        );
        assert_eq!(
            parsed
                .get("ble")
                .and_then(|b| b.get("packet_hex"))
                .and_then(|v| v.as_str()),
            Some("020f90fa366b78563412")
        );
        assert_eq!(
            parsed
                .get("hmac_sha256_rfc4231")
                .and_then(|h| h.get("case1"))
                .and_then(|v| v.as_str()),
            Some("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
        );
        assert_eq!(
            parsed
                .get("merkle_chain")
                .and_then(|m| m.get("merkle_root_hex"))
                .and_then(|v| v.as_str())
                .map(str::len),
            Some(64)
        );
    }
}
