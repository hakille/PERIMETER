//! Générateur déterministe de vecteurs de test dorés inter-langages et auto-audit (v0.7).
//!
//! Permet aux SDK Web, Swift, Kotlin, WASM et tiers de vérifier leur exacte conformité
//! bit-à-bit avec `perimeter-core` (SHA-256, RFC 4231 HMAC-SHA-256, RFC 5869
//! HKDF-SHA-256, chaînes canoniques v1/v2/v3, `signal_hash`, annonce BLE 10 octets,
//! GATT + découpage ATT MTU 23, Ed25519 si activé, racine Merkle et engagement de
//! présence salé `PERIMETER-COMMIT-V1`).

use crate::ble::{BleAdvertisement, EphemeralIdRotator, ReplayCache, PERIMETER_BLE_SERVICE_UUID};
use crate::commitment::{create_presence_commitment, verify_presence_commitment};
use crate::crypto::{
    ct_eq, ed25519_available, hex_decode, hex_encode, hkdf_sha256, hmac_sha256, sha256,
    Ed25519SecretKey,
};
use crate::gatt::{
    chunk_att_payload, encode_gatt_signal_compact, AttReassembler, AttReassemblyState,
    FailSafeAction, GattSession, ATT_DEFAULT_MTU, GATT_MAX_PAYLOAD_BYTES,
    PERIMETER_GATT_RECEIPT_CHAR_UUID, PERIMETER_GATT_SIGNAL_CHAR_UUID,
};
use crate::json::{escape_json_str, parse_json};
use crate::mesh::{
    verify_venue_bundle, MeshBystander, MeshSensor, SensorKind, SpatialMeshCoordinator,
};
use crate::policy::{
    evaluate_openxr_frame, BoundingBox3D, BystanderObservation, Pose3D, Rect, RedactionStyle,
};
use crate::receipt::{signal_hash, FlagHonourStatus, FlagsHonoured, ReceiptChain, ReceiptV2};
use crate::signal::{AllowEntry, Flags, Signal};

/// Horodatage de référence déterministe pour les vecteurs dorés (2027-01-01 00:00:00 UTC).
pub const GOLDEN_NOW_UNIX: u64 = 1_798_761_600;
/// Expiration de référence (+1 heure : `1798765200` = `0x6B36FA90`).
pub const GOLDEN_EXPIRES_AT: u64 = 1_798_765_200;
/// `ephemeral_id` de référence (`SPEC-V2.md` §2.2).
pub const GOLDEN_EPHEMERAL_ID: u32 = 0x1234_5678;
/// Sel déterministe de référence pour le vecteur d'engagement de présence (`[0x11; 32]`).
pub const GOLDEN_COMMITMENT_SALT: [u8; 32] = [0x11u8; 32];

/// Résultat d'un invariant individuel vérifié par [`run_security_audit`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditCheck {
    pub name: &'static str,
    pub pass: bool,
    pub detail: String,
}

/// Génère un document JSON RFC 8259 strict contenant l'ensemble des vecteurs
/// dorés déterministes de `perimeter-core` v0.7.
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
    let golden_place_key =
        crate::crypto::Ed25519PublicKey::from_hex(&"aa".repeat(32)).expect("clé lieu dorée");
    signal.allow.push(AllowEntry::for_place(
        "doctor",
        GOLDEN_EXPIRES_AT,
        &golden_place_key,
    ));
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
        let person_sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        let person_pk = person_sk.public_key().expect("person pk");
        let mut sig_ed = signal.clone();
        sig_ed
            .sign_ed25519_with(&person_sk)
            .expect("person sign ed25519");
        let canon_v2 = sig_ed.ed25519_canonical_string(&person_pk);
        let sig_v2_hex = sig_ed.signature_v2.clone().unwrap_or_default();

        let place_sk = Ed25519SecretKey::from_bytes([9u8; 32]);
        let mut rcpt = ReceiptV2::for_signal(&signal, 2, 2, 0, GOLDEN_NOW_UNIX);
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
        let mut r = ReceiptV2::for_signal(&signal, 2, 2, 0, GOLDEN_NOW_UNIX + i * 60);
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

    // Graduated receipt vector (PERIMETER-3, canonical v4): partial
    // honour declared per flag — no-retain not honoured, the doctrine
    // case. JS must reproduce the canonical bytes bit-for-bit and
    // refuse the « ok » verdict naming no-retain.
    let mut graded_flags = FlagsHonoured::all_honoured_for(signal.flags);
    graded_flags.no_retain = FlagHonourStatus::NotHonoured;
    let mut graded_receipt =
        ReceiptV2::for_signal(&signal, 2, 2, 0, GOLDEN_NOW_UNIX).with_flags_honoured(graded_flags);
    graded_receipt.place_id = Some("cafe-lexemple".to_string());
    let graded_receipt_json = graded_receipt.to_json();
    let graded_canonical_v4 = graded_receipt.receipt_canonical_v4().unwrap_or_default();
    let graded_canonical_v4_hex = hex_encode(&graded_canonical_v4);
    let graded_canonical_v4_sha256 = hex_encode(&sha256(&graded_canonical_v4));

    // Presence commitment vector (salt = [0x11; 32], golden signal_hash, "cafe-lexemple", 1798761600)
    let commit_salt_hex = hex_encode(&GOLDEN_COMMITMENT_SALT);
    let commit_place_id = "cafe-lexemple";
    let (golden_commit, _opening) = create_presence_commitment(
        GOLDEN_COMMITMENT_SALT,
        sig_hash.clone(),
        commit_place_id,
        GOLDEN_NOW_UNIX,
    );

    format!(
        "{{\"schema\":\"perimeter-golden-vectors-v0.7\",\"core_version\":\"{}\",\"ed25519_enabled\":{},\"sha256\":{{\"empty\":\"{sha_empty}\",\"abc\":\"{sha_abc}\"}},\"hmac_sha256_rfc4231\":{{\"case1\":\"{hmac_case1}\",\"case2\":\"{hmac_case2}\"}},\"hkdf_sha256_rfc5869\":{{\"case1_okm\":\"{hkdf_case1}\"}},\"signal\":{{\"subject\":\"{}\",\"issued_at\":{GOLDEN_NOW_UNIX},\"expires_at\":{GOLDEN_EXPIRES_AT},\"canonical_v1\":\"{}\",\"canonical_v3_sha256\":\"{canonical_v3_sha256}\",\"signal_hash\":\"{sig_hash}\",\"hmac_key_utf8\":\"{hmac_key}\",\"hmac_signature\":\"{hmac_sig}\",\"compact_json\":\"{}\"}},\"ble\":{{\"service_uuid\":\"{PERIMETER_BLE_SERVICE_UUID}\",\"ephemeral_id\":{GOLDEN_EPHEMERAL_ID},\"expires_at\":{GOLDEN_EXPIRES_AT},\"packet_hex\":\"{ble_packet_hex}\"}},\"gatt\":{{\"signal_char_uuid\":\"{PERIMETER_GATT_SIGNAL_CHAR_UUID}\",\"receipt_char_uuid\":\"{PERIMETER_GATT_RECEIPT_CHAR_UUID}\",\"max_payload_bytes\":{GATT_MAX_PAYLOAD_BYTES},\"default_att_mtu\":{ATT_DEFAULT_MTU},\"framed_signal_bytes\":{},\"framed_signal_hex\":\"{}\",\"att_mtu23_chunk_count\":{},\"att_mtu23_first_chunk_hex\":\"{first_chunk_hex}\"}},\"ed25519\":{ed25519_json},\"merkle_chain\":{{\"entry_count\":{},\"entry_hashes\":[{}],\"merkle_root_hex\":\"{merkle_root_hex}\"}},\"receipt_graduated\":{{\"version\":\"PERIMETER-3\",\"json\":\"{}\",\"canonical_v4_hex\":\"{graded_canonical_v4_hex}\",\"canonical_v4_sha256\":\"{graded_canonical_v4_sha256}\",\"flags_honoured\":{}}},\"commitment\":{{\"salt_hex\":\"{commit_salt_hex}\",\"signal_hash\":\"{sig_hash}\",\"place_id\":\"{commit_place_id}\",\"timestamp\":{GOLDEN_NOW_UNIX},\"epoch_15m\":{},\"commitment_hex\":\"{}\",\"nullifier_hex\":\"{}\"}}}}",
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
        escape_json_str(&graded_receipt_json),
        graded_flags.to_json(),
        golden_commit.epoch_15m,
        golden_commit.commitment_hex(),
        golden_commit.nullifier_hex(),
    )
}

/// Exécute les 12 invariants de sécurité de `perimeter-core` (v0.7.0 +
/// durcissement de spec du 2026-12-14, invariants 10 à 12).
/// Partagé par la CLI (`perimeter audit`) et le moteur WASM (`perimeter_wasm_audit`).
pub fn run_security_audit() -> Vec<AuditCheck> {
    let now = GOLDEN_NOW_UNIX;
    let mut checks: Vec<AuditCheck> = Vec::with_capacity(12);

    // 1. SHA-256 + RFC 4231 HMAC + RFC 5869 HKDF + ct_eq
    let sha_ok = hex_encode(&sha256(b"abc"))
        == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let hmac_ok = hex_encode(&hmac_sha256(&[0x0bu8; 20], b"Hi There"))
        == "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7";
    let mut hkdf_out = [0u8; 42];
    let hkdf_ok = hkdf_sha256(
        &hex_decode("000102030405060708090a0b0c").unwrap_or_default(),
        &hex_decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap_or_default(),
        &hex_decode("f0f1f2f3f4f5f6f7f8f9").unwrap_or_default(),
        &mut hkdf_out,
    )
    .is_ok()
        && hex_encode(&hkdf_out)
            == "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865";
    let ct_ok = ct_eq(b"perimeter", b"perimeter") && !ct_eq(b"perimeter", b"perimeteR");
    checks.push(AuditCheck {
        name: "crypto_primitives",
        pass: sha_ok && hmac_ok && hkdf_ok && ct_ok,
        detail: "SHA-256 + RFC4231 HMAC + RFC5869 HKDF + ct_eq".to_string(),
    });

    // 2. JSON strict anti-smuggling & anti-duplication & u32 wraparound
    let smuggled = r#"{"note":"\"no-face\":false","version":"PERIMETER-1","subject":"ephemeral-audit","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"issued_at":1798761600,"expires_at":1798765200}"#;
    let smug_ok = Signal::from_json(smuggled).is_ok_and(|s| s.flags.no_face);
    let dup_rejected = parse_json(r#"{"a":1,"a":2}"#).is_err();
    let wrap_rejected = ReceiptV2::from_json(
        r#"{"version":"PERIMETER-2","cameras_seen":1,"honoured":1,"stored":4294967296,"timestamp":1798761600,"place_id":null,"signal_hash":"aa","camera_signature":null}"#,
    )
    .is_err();
    let delim_rejected = Signal::new("ephemeral|inject", Flags::default(), now + 10)
        .validate(now)
        .is_err();
    checks.push(AuditCheck {
        name: "json_and_canonical_hardening",
        pass: smug_ok && dup_rejected && wrap_rejected && delim_rejected,
        detail: "anti-smuggling + duplicate-key + u32 overflow + delimiter injection".to_string(),
    });

    // 3. BLE + EphemeralIdRotator + ReplayCache
    let rot = EphemeralIdRotator::new([0x77; 32]);
    let id1 = rot.id_for_time(now, 0);
    let id2 = rot.id_for_time(now + 900, 0);
    let mut cache = ReplayCache::default();
    let replay_ok =
        cache.check_and_insert(id1, now).is_ok() && cache.check_and_insert(id1, now + 5).is_err();
    let adv_overflow_ok = BleAdvertisement {
        flags: Flags::default(),
        expires_at: u64::from(u32::MAX) + 1,
        ephemeral_id: id1,
    }
    .try_encode()
    .is_err();
    checks.push(AuditCheck {
        name: "ble_rotation_and_replay_cache",
        pass: id1 != id2 && replay_ok && adv_overflow_ok,
        detail: format!("15-min unlinkable rotation (0x{id1:08x} -> 0x{id2:08x}) + ReplayCache"),
    });

    // 4. Ed25519 contract
    let mut sig = Signal::new(
        "ephemeral-audit",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    sig.issued_at = Some(now);
    let audit_place_key =
        crate::crypto::Ed25519PublicKey::from_hex(&"aa".repeat(32)).expect("clé lieu audit");
    sig.allow.push(AllowEntry::for_place(
        "doctor",
        now + 3600,
        &audit_place_key,
    ));
    sig.sign(b"audit-hmac");
    #[cfg(feature = "ed25519")]
    let ed_check_ok = {
        let sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        // En mode Ed25519 v2, la signature Ed25519 remplace le HMAC v1 sur le fil GATT (≤ 770 o).
        sig.signature = None;
        sig.sign_ed25519_with(&sk).is_ok() && sig.verify_ed25519_signal().unwrap_or(false)
    };
    #[cfg(not(feature = "ed25519"))]
    let ed_check_ok = {
        let sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        matches!(
            sig.sign_ed25519_with(&sk),
            Err(crate::error::Error::Ed25519NotAvailable)
        )
    };
    checks.push(AuditCheck {
        name: "ed25519_contract",
        pass: ed_check_ok,
        detail: if ed25519_available() {
            "Ed25519 verify_strict active & verified".to_string()
        } else {
            "Ed25519 honestly refuses with Ed25519NotAvailable".to_string()
        },
    });

    // 5. GATT compact framing + ATT MTU 23 + GattSession fail-safe timeout
    let framed = encode_gatt_signal_compact(&sig);
    let gatt_ok = if let Ok(ref payload) = framed {
        let chunks = chunk_att_payload(payload, ATT_DEFAULT_MTU).unwrap_or_default();
        let mut r = AttReassembler::new();
        let mut rebuilt = None;
        for c in chunks {
            if let Ok(AttReassemblyState::Complete(d)) = r.push_chunk(&c) {
                rebuilt = Some(d);
            }
        }
        let mut session = GattSession::new();
        let adv = BleAdvertisement::from_signal(&sig, id1);
        let _ = session.on_advertisement(adv, now, None);
        let to_action = session.tick(now + 4);
        rebuilt.as_deref() == Some(payload.as_slice())
            && payload.len() <= GATT_MAX_PAYLOAD_BYTES
            && to_action == Some(FailSafeAction::BlurOnDoubt)
    } else {
        false
    };
    checks.push(AuditCheck {
        name: "gatt_att_and_failsafe_session",
        pass: gatt_ok,
        detail: format!(
            "compact GATT {}B <= 770B + ATT MTU 23 + BlurOnDoubt timeout",
            framed.as_ref().map_or(0, Vec::len)
        ),
    });

    // 6. Merkle receipt chain + tamper detection
    let h = signal_hash(&sig);
    let mut chain = ReceiptChain::new();
    for i in 0..3u64 {
        let _ = chain.push(ReceiptV2::for_signal(&sig, 2, 2, 0, now + i * 30));
    }
    let merkle_ok = chain.verify_chain().is_ok()
        && chain
            .merkle_root()
            .zip(chain.merkle_proof(1))
            .is_some_and(|(root, proof)| proof.verify(&root));
    checks.push(AuditCheck {
        name: "merkle_receipt_chain",
        pass: merkle_ok,
        detail: "3-entry hash chain + SHA-256 Merkle inclusion proof".to_string(),
    });

    // 7. OpenXR spatial policy engine
    let dir = evaluate_openxr_frame(
        &[BystanderObservation {
            ephemeral_id: id1,
            signal: Some(sig.clone()),
            advertisement: None,
            face_region_2d: Some(Rect {
                x: 0,
                y: 0,
                w: 32,
                h: 32,
            }),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(0.0, 1.6, -2.0),
                Pose3D::new(0.3, 0.9, 0.3),
            )),
            distance_meters: 2.0,
        }],
        None,
        now,
        RedactionStyle::Blur,
    );
    let xr_ok = dir.protected_bystander_count == 1
        && dir.block_scene_recording
        && dir.block_spatial_mesh_persistence
        && dir.mute_microphone
        && dir.disable_face_recognition;
    checks.push(AuditCheck {
        name: "openxr_spatial_policy",
        pass: xr_ok,
        detail: dir.wearer_indicator,
    });

    // 8. Unlinkable salted presence commitment & selective disclosure
    let (commit_a, opening_a) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, h.clone(), "cafe-lexemple", now);
    let (commit_next, _) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, h, "cafe-lexemple", now + 900);
    let mut tampered_opening = opening_a.clone();
    tampered_opening.place_id = "other-venue".to_string();
    let commit_ok = verify_presence_commitment(&commit_a, &opening_a)
        && !verify_presence_commitment(&commit_a, &tampered_opening)
        && commit_a.commitment != commit_next.commitment
        && commit_a.nullifier != commit_next.nullifier
        && format!("{opening_a:?}").contains("[REDACTED]");
    checks.push(AuditCheck {
        name: "presence_commitment",
        pass: commit_ok,
        detail: format!(
            "salted SHA-256 commitment + 15m nullifier (epoch={}) + redacted opening",
            commit_a.epoch_15m
        ),
    });

    // 9. Multi-camera spatial mesh coordinator & venue transparency log
    let mesh_ok = if let Ok(mut mesh) = SpatialMeshCoordinator::new("audit-clinic") {
        mesh.register_sensor(MeshSensor::new(
            "ar-01",
            SensorKind::ArGlasses,
            None,
            Pose3D::new(0.0, 1.65, 0.0),
        ));
        mesh.register_sensor(MeshSensor::new(
            "cam-02",
            SensorKind::FixedCamera,
            None,
            Pose3D::new(2.0, 2.5, -1.0),
        ));
        mesh.register_sensor(MeshSensor::new(
            "bot-03",
            SensorKind::DeliveryRobot,
            None,
            Pose3D::new(-1.5, 0.8, -1.0),
        ));
        mesh.register_sensor(
            MeshSensor::new(
                "med-04",
                SensorKind::MedicalDevice,
                Some("doctor".to_string()),
                Pose3D::new(0.4, 1.5, -0.5),
            )
            .with_place_key(audit_place_key),
        );
        let adv = BleAdvertisement::from_signal(&sig, id1);
        let bystander = MeshBystander {
            ephemeral_id: id1,
            signal: Some(sig),
            advertisement: Some(adv),
            face_region_2d: Some(Rect {
                x: 10,
                y: 10,
                w: 48,
                h: 48,
            }),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(0.0, 1.6, -1.8),
                Pose3D::new(0.3, 0.9, 0.3),
            )),
            pose: Pose3D::new(0.0, 1.6, -1.8),
        };
        #[cfg(feature = "ed25519")]
        let (place_sk_opt, place_pk_opt) = {
            let sk = Ed25519SecretKey::from_bytes([9u8; 32]);
            let pk = sk.public_key().ok();
            (Some(sk), pk)
        };
        #[cfg(not(feature = "ed25519"))]
        let (place_sk_opt, place_pk_opt): (
            Option<Ed25519SecretKey>,
            Option<crate::crypto::Ed25519PublicKey>,
        ) = (None, None);

        if let Ok(evals) =
            mesh.process_frame(&[bystander.clone(), bystander], now, place_sk_opt.as_ref())
        {
            let bundle = mesh.build_audit_bundle();
            let verdict = verify_venue_bundle(&bundle, now, place_pk_opt.as_ref());
            // Exemption doctor seulement si la signature Ed25519 du signal
            // est vérifiable dans ce build ; sinon fail-safe (flouter).
            let scope_ok = evals.len() == 4
                && evals[0].faces_blurred == 1
                && evals[1].faces_blurred == 1
                && evals[2].faces_blurred == 1
                && evals[3].faces_blurred == usize::from(!cfg!(feature = "ed25519"))
                && evals[3].scope_exempted_signals == usize::from(cfg!(feature = "ed25519"))
                && mesh.deduplicated_count() == 1;
            #[cfg(feature = "ed25519")]
            let sig_ok = verdict.fully_verified_with_signatures();
            #[cfg(not(feature = "ed25519"))]
            let sig_ok = verdict.ok();
            scope_ok && sig_ok
        } else {
            false
        }
    } else {
        false
    };
    checks.push(AuditCheck {
        name: "spatial_mesh_coordinator",
        pass: mesh_ok,
        detail: "4 heterogeneous sensors + doctor scope exemption + ReplayCache + VenueAuditBundle"
            .to_string(),
    });

    // 10. Mode scène (I-01) : un signal protège toute la scène, pairing
    // déclaré "scene", jamais de protection par personne revendiquée.
    let scene_sig = Signal::new_at(
        "ephemeral-scene",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now,
        now + 900,
    );
    let faces = [
        Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        },
        Rect {
            x: 16,
            y: 0,
            w: 8,
            h: 8,
        },
    ];
    let scene_ok = crate::policy::honour(&scene_sig, now, &faces).len() == 2
        && crate::policy::PolicyEngine::new(None)
            .evaluate(std::slice::from_ref(&scene_sig), now)
            .pairing
            == crate::policy::PairingMode::Scene;
    checks.push(AuditCheck {
        name: "scene_mode_pairing",
        pass: scene_ok,
        detail: "one valid signal blurs every face in scene; pairing=scene".to_string(),
    });

    // 11. allow authentifié (I-05 + passe d'attaque) : le mot seul ne lève
    // rien, et une entrée nommant la bonne clé du lieu dans un signal NON
    // signé ne lève rien non plus (l'empreinte est publique, injectable
    // par un relais). L'exemption exige une signature Ed25519 vérifiée.
    let mut patient = scene_sig.clone();
    patient
        .allow
        .push(AllowEntry::for_place("doctor", now + 900, &audit_place_key));
    let unauth = crate::policy::PolicyEngine::new(Some("doctor".to_string()))
        .evaluate(std::slice::from_ref(&patient), now);
    let auth = crate::policy::PolicyEngine::new(Some("doctor".to_string()))
        .with_place_key(audit_place_key)
        .evaluate(std::slice::from_ref(&patient), now);
    let allow_ok = unauth.blur_faces
        && auth.blur_faces
        && !auth.scope_exempted
        && auth.block_identification
        && auth.forbid_retention
        && !patient.allows("doctor", now)
        && !patient.allows_authenticated("doctor", &audit_place_key, now);
    checks.push(AuditCheck {
        name: "authenticated_allow",
        pass: allow_ok,
        detail: "scope word alone lifts nothing; unsigned allow naming the place key lifts nothing (verified Ed25519 signal required)".to_string(),
    });

    // 12. Durée bornée + rotation unifiée (I-02/I-06) : > 1 h invalide,
    // subject 128 bits et clé de fenêtre tournent avec l'époque de 15 min.
    let long_lived = Signal::new_at("ephemeral-long", Flags::default(), now, now + 3601);
    let rot = EphemeralIdRotator::new([0x42; 32]);
    let lifetime_ok = long_lived.validate(now).is_err()
        && rot.subject_for_time(now, 0).len() == "ephemeral-".len() + 32
        && rot.subject_for_time(now, 0) != rot.subject_for_time(now + 900, 0)
        && rot.window_end(now) - rot.window_start(now) == 900;
    checks.push(AuditCheck {
        name: "bounded_lifetime_and_rotation",
        pass: lifetime_ok,
        detail: "issued_at required, lifetime <= 3600s, 128-bit subject rotates every 15 min"
            .to_string(),
    });

    checks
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
            Some("perimeter-golden-vectors-v0.7")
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
        let commit_obj = parsed
            .get("commitment")
            .expect("vecteur commitment présent");
        assert_eq!(
            commit_obj.get("place_id").and_then(|v| v.as_str()),
            Some("cafe-lexemple")
        );
        assert_eq!(
            commit_obj.get("timestamp").and_then(|v| v.as_u64()),
            Some(GOLDEN_NOW_UNIX)
        );
        assert_eq!(
            commit_obj
                .get("commitment_hex")
                .and_then(|v| v.as_str())
                .map(str::len),
            Some(64)
        );
        assert_eq!(
            commit_obj
                .get("nullifier_hex")
                .and_then(|v| v.as_str())
                .map(str::len),
            Some(64)
        );
    }

    #[test]
    fn security_audit_passes_all_twelve_invariants() {
        let checks = run_security_audit();
        assert_eq!(checks.len(), 12);
        for check in &checks {
            assert!(
                check.pass,
                "invariant {} échoué : {}",
                check.name, check.detail
            );
        }
    }
}
