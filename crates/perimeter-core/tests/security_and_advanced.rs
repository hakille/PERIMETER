//! Tests d'intégration de sécurité et fonctionnalités avancées (v0.6.0).
//!
//! Couvre l'ensemble des durcissements et invariants :
//! - Anti-smuggling JSON RFC 8259, clés dupliquées, profondeur max 32, contrôle ASCII.
//! - Anti-injection de délimiteurs canoniques (`|`, `:`, `,`) et `canonical_v3`.
//! - Règle d'or sur drapeaux inconnus, fusion multi-signaux (`Signal::merge`).
//! - Protection anti-wraparound `u32` (`4294967296 -> 0`) sur `ReceiptV2`.
//! - Vérification Ed25519 stricte (`verify_strict`), rejet de clé publique invalide
//!   (`Some(false)` et jamais `None`), `Debug` masqué de `Ed25519SecretKey`.
//! - Compatibilité GATT < 770 octets pour signaux double-signés (HMAC + Ed25519).
//! - Découpage/réassemblage ATT MTU 23, `ReplayCache`, `EphemeralIdRotator`, `GattSession`.
//! - Rotation de clés `KeyRing` avec passation signée `KeyHandoff`.
//! - Chaîne d'audit inviolable `ReceiptChain` et preuves d'inclusion Merkle SHA-256.
//! - Politique `honour_with_scope`, `PolicyEngine`, moteur spatial OpenXR et redaction
//!   pixel sécurisée contre tout débordement arithmétique.
//! - Générateur de vecteurs dorés inter-langages.

use perimeter_core::{
    blur_region, blur_region_rgba, chunk_att_payload, decode_gatt_receipt, decode_gatt_signal,
    encode_gatt_receipt, encode_gatt_signal, encode_gatt_signal_compact, evaluate_openxr_frame,
    generate_golden_vectors_json, hex_encode, honour_with_authenticated_scope, honour_with_scope,
    parse_json, pixelate_region, redact_region, signal_hash, verify_receipt_v2,
    verify_receipt_v2_with_skew, AllowEntry, AttReassembler, AttReassemblyState, BleAdvertisement,
    BoundingBox3D, BystanderObservation, Ed25519PublicKey, Ed25519SecretKey, EphemeralIdRotator,
    Error, FailSafeAction, Flags, GattOutcome, GattSession, KeyRing, KeyRotation, PolicyEngine,
    Pose3D, ReceiptChain, ReceiptV2, Rect, RedactionStyle, ReplayCache, Signal, ATT_DEFAULT_MTU,
    ED25519_KEY_GRACE_SECS, ED25519_KEY_LIFETIME_SECS, GATT_MAX_PAYLOAD_BYTES, MAX_JSON_DEPTH,
};

const NOW: u64 = 1_798_761_600;

fn full_signal() -> Signal {
    let mut s = Signal::new(
        "ephemeral-sec-test",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        NOW + 3600,
    );
    s.issued_at = Some(NOW);
    let place_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
    s.allow
        .push(AllowEntry::for_place("doctor", NOW + 3600, &place_key));
    #[cfg(feature = "ed25519")]
    s.sign_ed25519_with(&Ed25519SecretKey::from_bytes([7u8; 32]))
        .unwrap();
    s
}

#[test]
fn json_hardening_blocks_field_smuggling_duplicates_depth_and_trailing_garbage() {
    // 1. Contrebande de `"no-face":false` dans une chaîne avant le vrai `"flags"`
    let smuggled = r#"{"comment":"fake \"no-face\":false inside string","version":"PERIMETER-1","subject":"ephemeral-safe","flags":{"no-face":true,"no-voice":false,"no-identify":false,"no-retain":false},"issued_at":1798761600,"expires_at":1798765200}"#;
    let sig = Signal::from_json(smuggled).expect("parse valide");
    assert!(
        sig.flags.no_face,
        "la contrebande ne doit jamais désactiver no-face"
    );

    // 2. Clés dupliquées rejetées (top-level et imbriquées)
    let dup_top = r#"{"version":"PERIMETER-1","subject":"a","subject":"b","flags":{"no-face":true},"issued_at":1798761600,"expires_at":1798765200}"#;
    assert!(matches!(
        Signal::from_json(dup_top),
        Err(Error::InvalidJson(_))
    ));
    let dup_flag = r#"{"version":"PERIMETER-1","subject":"a","flags":{"no-face":true,"no-face":false},"issued_at":1798761600,"expires_at":1798765200}"#;
    assert!(matches!(
        Signal::from_json(dup_flag),
        Err(Error::InvalidJson(_))
    ));

    // 3. Profondeur excessive rejetée
    let too_deep = "[".repeat(MAX_JSON_DEPTH + 2) + &"]".repeat(MAX_JSON_DEPTH + 2);
    assert!(parse_json(&too_deep).is_err());

    // 4. Queue numérique invalide rejetée
    let bad_num = r#"{"version":"PERIMETER-1","subject":"a","flags":{"no-face":true},"expires_at":1798765200xyz}"#;
    assert!(Signal::from_json(bad_num).is_err());
}

#[test]
fn canonical_delimiter_injection_is_blocked_everywhere() {
    for bad in ["a|b", "a:b", "a,b", "a\x00b", "a\nb"] {
        let s = Signal::new(bad, Flags::default(), NOW + 100);
        assert!(
            matches!(
                s.validate(NOW),
                Err(Error::InvalidCanonicalField(_) | Error::InvalidSubject)
            ),
            "subject {bad:?} doit être rejeté"
        );

        let mut s2 = full_signal();
        s2.allow.push(AllowEntry {
            scope: bad.to_string(),
            until: NOW + 100,
            place_key_hash: None,
        });
        assert!(
            matches!(s2.validate(NOW), Err(Error::InvalidCanonicalField(_))),
            "allow.scope {bad:?} doit être rejeté"
        );
    }

    // place_id avec '|' rejeté dans receipt_canonical_string et ReceiptV2::from_json
    let s = full_signal();
    let mut r = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&s));
    r.place_id = Some("cafe|spoofed".to_string());
    assert!(matches!(
        r.receipt_canonical_string(),
        Err(Error::InvalidCanonicalField(_))
    ));
    assert!(matches!(
        ReceiptV2::from_json(&r.to_json()),
        Err(Error::InvalidCanonicalField(_))
    ));
}

#[test]
fn receipt_u32_wraparound_and_vacuous_zero_cameras_are_blocked() {
    let s = full_signal();
    let h = signal_hash(&s);
    // 2^32 == 4294967296 ne doit JAMAIS devenir stored == 0 !
    let wrapped = format!(
        r#"{{"version":"PERIMETER-3","cameras_seen":1,"honoured":1,"stored":4294967296,"flags_honoured":{{"no-face":"honoured","no-voice":"honoured","no-identify":"honoured","no-retain":"honoured"}},"timestamp":{NOW},"place_id":null,"signal_hash":"{h}","camera_signature":null}}"#
    );
    assert!(ReceiptV2::from_json(&wrapped).is_err());

    // cameras_seen == 0 -> rejeté
    let zero_cams = ReceiptV2::new(0, 0, 0, NOW, h.clone());
    let check = verify_receipt_v2(&zero_cams, &s, NOW);
    assert!(!check.honoured_all_seen);
    assert!(!check.ok());

    // Hash en majuscules accepté (comparaison hex insensible à la casse + temps constant)
    let mut upper = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
    upper.signal_hash = h.to_uppercase();
    assert!(verify_receipt_v2(&upper, &s, NOW).ok());

    // timestamp < issued_at : rejeté en contrôle exact (skew 0), accepté
    // avec skew suffisant et par défaut (tolérance normative 120 s, I-17).
    let early = ReceiptV2::for_signal(&s, 2, 2, 0, NOW - 5);
    assert!(!verify_receipt_v2_with_skew(&early, &s, NOW, 0).ok());
    assert!(verify_receipt_v2_with_skew(&early, &s, NOW, 5).ok());
    assert!(verify_receipt_v2(&early, &s, NOW).ok());
}

#[test]
fn golden_rule_and_signal_merge_enforce_most_protective() {
    let future_flag_json = r#"{"version":"PERIMETER-1","subject":"ephemeral-gr","flags":{"no-face":false,"no-voice":false,"no-identify":false,"no-retain":false,"no-biometric-mesh":true},"issued_at":1798761600,"expires_at":1798765200}"#;
    let s = Signal::from_json(future_flag_json).unwrap();
    assert!(
        s.flags.no_retain,
        "règle d'or : drapeau inconnu actif => no_retain"
    );

    let s_a = Signal::new(
        "ephemeral-a",
        Flags {
            no_face: true,
            ..Flags::default()
        },
        NOW + 100,
    );
    let s_b = Signal::new(
        "ephemeral-b",
        Flags {
            no_voice: true,
            no_identify: true,
            ..Flags::default()
        },
        NOW + 100,
    );
    let merged = Signal::merge(&[s_a, s_b], NOW).unwrap();
    assert!(merged.no_face && merged.no_voice && merged.no_identify && !merged.no_retain);
}

#[test]
fn secret_key_is_redacted_in_debug() {
    let sk = Ed25519SecretKey::from_bytes([0xAB; 32]);
    let dbg = format!("{sk:?}");
    assert_eq!(dbg, "Ed25519SecretKey([REDACTED])");
    assert!(!dbg.contains("ab") && !dbg.contains("171"));
}

#[test]
fn ble_checked_encode_rotator_unlinkability_and_replay_cache() {
    let overflow = BleAdvertisement {
        flags: Flags::default(),
        expires_at: u64::from(u32::MAX) + 10,
        ephemeral_id: 1,
    };
    assert!(matches!(
        overflow.try_encode(),
        Err(Error::TimestampOutOfRange(_))
    ));

    let rot = EphemeralIdRotator::new([0x19; 32]);
    let mut ids = Vec::new();
    for epoch in 0..8u64 {
        ids.push(rot.id_for_time(NOW + epoch * 900, 0));
    }
    // Tous distincts sur 8 époques consécutives de 15 minutes
    for i in 0..ids.len() {
        for j in (i + 1)..ids.len() {
            assert_ne!(ids[i], ids[j]);
        }
    }

    let mut cache = ReplayCache::new(3, 900);
    assert!(cache.check_and_insert(ids[0], NOW).is_ok());
    assert!(matches!(
        cache.check_and_insert(ids[0], NOW + 1),
        Err(Error::ReplayDetected(_))
    ));
    cache.evict_expired(NOW + 901);
    assert!(cache.check_and_insert(ids[0], NOW + 901).is_ok());
}

#[test]
fn gatt_att_mtu23_and_session_timeouts_fail_safe() {
    // 1. Signal Ed25519 + allow + issued_at (sans HMAC redondant) tient largement sous 770B
    let mut sig = full_signal();
    #[cfg(feature = "ed25519")]
    {
        let sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        sig.sign_ed25519_with(&sk).expect("signature Ed25519");
    }
    #[cfg(not(feature = "ed25519"))]
    {
        sig.sign(b"device-hmac-key");
    }

    let framed = encode_gatt_signal_compact(&sig).expect("GATT compact <= 770B");
    assert!(framed.len() <= GATT_MAX_PAYLOAD_BYTES);

    // 2. Signal double-signé (HMAC + Ed25519, sans allow) tient également sous 770B via compaction !
    let mut dual = Signal::new(
        "ephemeral-dual",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        NOW + 3600,
    );
    dual.issued_at = Some(NOW);
    dual.sign(b"device-hmac-key");
    #[cfg(feature = "ed25519")]
    {
        let sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        dual.sign_ed25519_with(&sk).expect("signature Ed25519 dual");
    }
    let dual_framed =
        encode_gatt_signal(&dual.to_json()).expect("auto-compaction GATT dual <= 770B");
    assert!(dual_framed.len() <= GATT_MAX_PAYLOAD_BYTES);
    assert_eq!(decode_gatt_signal(&dual_framed).unwrap(), dual);

    // encode_gatt_signal auto-compacte également si la version verbeuse dépasse 510B
    let auto_framed = encode_gatt_signal(&sig.to_json()).expect("auto-compaction GATT");
    assert!(auto_framed.len() <= GATT_MAX_PAYLOAD_BYTES);
    assert_eq!(decode_gatt_signal(&auto_framed).unwrap(), sig);

    // Découpage ATT MTU 23 (<= 20 octets/fragment) et réassemblage
    let chunks = chunk_att_payload(&framed, ATT_DEFAULT_MTU).unwrap();
    assert!(chunks.iter().all(|c| c.len() <= 20));
    let mut reassembler = AttReassembler::new();
    let mut rebuilt = None;
    for ch in chunks {
        if let AttReassemblyState::Complete(data) = reassembler.push_chunk(&ch).unwrap() {
            rebuilt = Some(data);
        }
    }
    let rebuilt = rebuilt.expect("trame réassemblée");
    assert_eq!(rebuilt, framed);

    // Rejet anticipé d'une longueur ATT déclarée à 0 ou > 510
    let mut bad_r = AttReassembler::new();
    assert!(bad_r.push_chunk(&[0x00, 0x00]).is_err());
    assert!(bad_r.push_chunk(&[0xFF, 0x03]).is_err());

    // Session sans-I/O complète avec reçu
    let adv = BleAdvertisement::from_signal(&sig, 0xDEAD_BEEF);
    let rcpt = ReceiptV2::new(1, 1, 0, NOW + 2, signal_hash(&sig));
    let framed_rcpt = encode_gatt_receipt(&rcpt.to_json()).unwrap();
    assert_eq!(decode_gatt_receipt(&framed_rcpt).unwrap(), rcpt);

    let mut session = GattSession::new();
    session.on_advertisement(adv, NOW, None).unwrap();
    session.on_connected(NOW + 1);
    session.on_service_discovered(true, NOW + 1);
    assert_eq!(
        session.on_signal_read(&rebuilt, NOW + 2),
        FailSafeAction::HonourSignal
    );
    assert_eq!(
        session.on_receipt_read(&framed_rcpt, NOW + 3),
        FailSafeAction::HonourSignal
    );
    assert!(matches!(
        session.outcome(),
        Some(GattOutcome::Verified {
            receipt: Some(_),
            ..
        })
    ));

    // Timeout total 5s -> BlurOnDoubt
    let mut s_total = GattSession::new();
    s_total.on_advertisement(adv, NOW, None).unwrap();
    s_total.on_connected(NOW + 2);
    s_total.on_service_discovered(true, NOW + 3);
    assert_eq!(s_total.tick(NOW + 6), Some(FailSafeAction::BlurOnDoubt));

    // Caractéristique absente -> repli sûr sur annonce
    let mut s_badge = GattSession::new();
    s_badge.on_advertisement(adv, NOW, None).unwrap();
    s_badge.on_connected(NOW + 1);
    assert_eq!(
        s_badge.on_service_discovered(false, NOW + 1),
        FailSafeAction::BlurOnDoubt
    );
}

#[test]
fn key_rotation_and_keyring_lifecycle() {
    let rot = KeyRotation::new(NOW);
    assert!(!rot.old_key_still_verifiable(NOW + 50, NOW));
    assert!(rot.old_key_still_verifiable(NOW, NOW + ED25519_KEY_GRACE_SECS));
    assert!(!rot.old_key_still_verifiable(NOW, NOW + ED25519_KEY_GRACE_SECS + 1));

    let k1 = Ed25519PublicKey([1u8; 32]);
    let k2 = Ed25519PublicKey([2u8; 32]);
    let mut ring = KeyRing::new(k1, NOW);
    assert!(!ring.needs_rotation(NOW + ED25519_KEY_LIFETIME_SECS - 1));
    assert!(ring.needs_rotation(NOW + ED25519_KEY_LIFETIME_SECS));

    let rot_time = NOW + ED25519_KEY_LIFETIME_SECS;
    ring.rotate(k2, rot_time, None).unwrap();
    assert!(ring.is_key_accepted(&k2, rot_time));
    assert!(ring.is_key_accepted(&k1, rot_time + ED25519_KEY_GRACE_SECS));
    assert!(!ring.is_key_accepted(&k1, rot_time + ED25519_KEY_GRACE_SECS + 1));

    ring.prune_expired(rot_time + ED25519_KEY_GRACE_SECS + 1);
    assert_eq!(
        ring.active_keys(rot_time + ED25519_KEY_GRACE_SECS + 1),
        vec![k2]
    );
}

#[test]
#[cfg(feature = "ed25519")]
fn ed25519_strict_verification_and_signed_key_handoff() {
    use perimeter_core::{verify_ed25519, verify_receipt_v2_signed, Ed25519Signature, KeyHandoff};

    // 1. Passation de clé signée PERIMETER-2-ROTATE
    let old_sk = Ed25519SecretKey::from_bytes([7u8; 32]);
    let old_pk = old_sk.public_key().unwrap();
    let new_sk = Ed25519SecretKey::from_bytes([8u8; 32]);
    let new_pk = new_sk.public_key().unwrap();

    let mut ring = KeyRing::new(old_pk, NOW);
    let rot_at = NOW + ED25519_KEY_LIFETIME_SECS;
    let handoff = ring
        .rotate_with_secret(&old_sk, new_pk, rot_at)
        .expect("rotation signée");
    assert!(handoff.verify().unwrap());
    assert_eq!(
        KeyHandoff::canonical_string(&new_pk, rot_at),
        format!("PERIMETER-2-ROTATE|{}|{rot_at}", new_pk.to_hex())
    );
    assert!(ring.is_key_accepted(&old_pk, rot_at + 100));
    assert!(ring.is_key_accepted(&new_pk, rot_at + 100));

    // Passation falsifiée rejetée
    let mut bad_handoff = handoff.clone();
    bad_handoff.rotated_at += 1;
    assert!(!bad_handoff.verify().unwrap());

    // 2. Signature Ed25519 malléable / point d'ordre faible (tout-zéro / identité) rejetée par verify_strict
    let s = full_signal();
    let identity_pk = Ed25519PublicKey([
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ]);
    let zero_sig = Ed25519Signature([0u8; 64]);
    let res = verify_ed25519(&s, &identity_pk, &zero_sig);
    assert!(matches!(res, Ok(false) | Err(_)));

    // 3. verify_receipt_v2_signed renvoie Some(false) sur clé publique invalide (jamais None)
    let mut r = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&s));
    r.sign_with_place_key(&old_sk).unwrap();
    let bad_point = Ed25519PublicKey([0xFF; 32]);
    let chk = verify_receipt_v2_signed(&r, &s, &bad_point, NOW);
    assert_eq!(chk.camera_signature_valid, Some(false));
    assert!(!chk.fully_verified_with_signature());
}

#[test]
fn merkle_receipt_chain_verifies_all_sizes_and_detects_tampering() {
    let s = full_signal();
    let h = signal_hash(&s);

    for count in 1..=8usize {
        let mut chain = ReceiptChain::new();
        for i in 0..count {
            let mut r = ReceiptV2::new(1, 1, 0, NOW + (i as u64) * 10, h.clone());
            r.place_id = Some(format!("zone-{i}"));
            chain.push(r).unwrap();
        }
        assert!(chain.verify_chain().is_ok());
        let root = chain.merkle_root().unwrap();
        for idx in 0..count {
            let proof = chain.merkle_proof(idx).unwrap();
            assert!(
                proof.verify(&root),
                "preuve échouée pour count={count} idx={idx}"
            );
        }
    }

    // Horodatage non monotone rejeté à l'insertion
    let mut chain = ReceiptChain::new();
    chain
        .push(ReceiptV2::new(1, 1, 0, NOW + 100, h.clone()))
        .unwrap();
    assert!(matches!(
        chain.push(ReceiptV2::new(1, 1, 0, NOW + 99, h)),
        Err(Error::ChainIntegrityError(_))
    ));
}

#[test]
fn policy_openxr_and_overflow_safe_redaction() {
    let s = full_signal();
    let faces = [Rect {
        x: 2,
        y: 2,
        w: 4,
        h: 4,
    }];
    // Scope prononcé sans clé : floutage de scène ; allow authentifié +
    // signature Ed25519 vérifiée : levé (fail-safe sans le feature).
    assert_eq!(honour_with_scope(&s, Some("doctor"), NOW, &faces), faces);
    let place_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
    assert_eq!(
        honour_with_authenticated_scope(&s, Some("doctor"), &place_key, NOW, &faces).is_empty(),
        cfg!(feature = "ed25519")
    );

    let engine = PolicyEngine::new(Some("mall".to_string()));
    assert_eq!(
        engine.evaluate_faces(std::slice::from_ref(&s), NOW, &faces),
        faces
    );

    // OpenXR : bystander avec signal complet -> passthrough masqué, mesh & micro bloqués
    let bbox = BoundingBox3D::new(Pose3D::new(0.0, 1.7, -2.0), Pose3D::new(0.4, 0.9, 0.4));
    assert!(bbox.contains(&Pose3D::new(0.1, 1.5, -2.1)));
    let dir = evaluate_openxr_frame(
        &[BystanderObservation {
            ephemeral_id: 42,
            signal: Some(s),
            advertisement: None,
            face_region_2d: Some(faces[0]),
            volume_3d: Some(bbox),
            distance_meters: 2.0,
        }],
        None,
        NOW,
        RedactionStyle::Pixelate { block_size: 4 },
    );
    assert_eq!(dir.protected_bystander_count, 1);
    assert!(dir.block_spatial_mesh_persistence);
    assert!(dir.mute_microphone);

    // Redaction pixel overflow-safe
    let img = vec![200u8; 64];
    let huge = [Rect {
        x: usize::MAX - 2,
        y: usize::MAX - 2,
        w: 100,
        h: 100,
    }];
    assert_eq!(blur_region(&img, 8, 8, &huge), img);
    assert_eq!(pixelate_region(&img, 8, 8, &huge, 4), img);
    assert_eq!(
        redact_region(&img, 8, 8, &[faces[0]], RedactionStyle::Silhouette)[2 * 8 + 2],
        128
    );
    let rgba = vec![255u8; 8 * 8 * 4];
    assert_eq!(blur_region_rgba(&rgba, usize::MAX, 4, &faces), rgba);
}

#[test]
fn golden_vectors_json_is_parseable_and_consistent() {
    let raw = generate_golden_vectors_json();
    let parsed = parse_json(&raw).expect("JSON RFC 8259 valide");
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
    let root_hex = parsed
        .get("merkle_chain")
        .and_then(|m| m.get("merkle_root_hex"))
        .and_then(|v| v.as_str())
        .unwrap();
    assert_eq!(root_hex.len(), 64);
    let commit_hex = parsed
        .get("commitment")
        .and_then(|c| c.get("commitment_hex"))
        .and_then(|v| v.as_str())
        .unwrap();
    assert_eq!(commit_hex.len(), 64);
    assert_eq!(hex_encode(&[0x02, 0x0f]), "020f");
}

#[test]
fn presence_commitment_unlinkability_and_tamper_resistance() {
    use perimeter_core::{
        create_presence_commitment, verify_presence_commitment, PresenceCommitment,
        GOLDEN_COMMITMENT_SALT,
    };

    let sig = full_signal();
    let sh = signal_hash(&sig);
    let (commit, opening) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, sh.clone(), "cafe-lexemple", NOW);
    assert!(verify_presence_commitment(&commit, &opening));

    let json = commit.to_json();
    let parsed = PresenceCommitment::from_json(&json).expect("round-trip");
    assert_eq!(parsed, commit);

    // Non-reliabilité sur l'époque suivante et autre lieu
    let (next_epoch, _) = create_presence_commitment(
        GOLDEN_COMMITMENT_SALT,
        sh.clone(),
        "cafe-lexemple",
        NOW + 900,
    );
    assert_ne!(commit.commitment, next_epoch.commitment);
    assert_ne!(commit.nullifier, next_epoch.nullifier);

    let (other_venue, _) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, sh, "musee-nord", NOW);
    assert_ne!(commit.commitment, other_venue.commitment);

    // Rejet d'altération et Debug masqué
    let mut bad = opening.clone();
    bad.timestamp += 1;
    assert!(!verify_presence_commitment(&commit, &bad));
    assert!(format!("{opening:?}").contains("[REDACTED]"));
}

#[test]
fn spatial_mesh_coordinator_and_venue_bundle_end_to_end() {
    use perimeter_core::{
        verify_venue_bundle, MeshBystander, MeshSensor, SensorKind, SpatialMeshCoordinator,
    };

    let mut mesh = SpatialMeshCoordinator::new("clinique-integration").unwrap();
    mesh.register_sensor(MeshSensor::new(
        "ar-1",
        SensorKind::ArGlasses,
        None,
        Pose3D::new(0.0, 1.7, 0.0),
    ));
    mesh.register_sensor(MeshSensor::new(
        "cam-2",
        SensorKind::FixedCamera,
        None,
        Pose3D::new(2.5, 2.6, -1.0),
    ));
    mesh.register_sensor(MeshSensor::new(
        "bot-3",
        SensorKind::DeliveryRobot,
        None,
        Pose3D::new(-2.0, 0.9, -1.5),
    ));
    mesh.register_sensor(
        MeshSensor::new(
            "med-4",
            SensorKind::MedicalDevice,
            Some("doctor".to_string()),
            Pose3D::new(0.5, 1.5, -0.5),
        )
        .with_place_key(Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap()),
    );

    let sig = full_signal();
    let adv = BleAdvertisement::from_signal(&sig, 0xFACE_0001);
    let bystander = MeshBystander {
        ephemeral_id: 0xFACE_0001,
        signal: Some(sig),
        advertisement: Some(adv),
        face_region_2d: Some(Rect {
            x: 16,
            y: 16,
            w: 64,
            h: 64,
        }),
        volume_3d: Some(BoundingBox3D::new(
            Pose3D::new(0.0, 1.6, -2.0),
            Pose3D::new(0.35, 0.9, 0.35),
        )),
        pose: Pose3D::new(0.0, 1.6, -2.0),
    };

    #[cfg(feature = "ed25519")]
    let (sk_opt, pk_opt) = {
        let sk = Ed25519SecretKey::from_bytes([9u8; 32]);
        let pk = sk.public_key().unwrap();
        (Some(sk), Some(pk))
    };
    #[cfg(not(feature = "ed25519"))]
    let (sk_opt, pk_opt): (Option<Ed25519SecretKey>, Option<Ed25519PublicKey>) = (None, None);

    let evals = mesh
        .process_frame(&[bystander.clone(), bystander], NOW, sk_opt.as_ref())
        .unwrap();
    assert_eq!(mesh.deduplicated_count(), 1);
    assert_eq!(evals.len(), 4);
    assert_eq!(evals[0].faces_blurred, 1);
    assert_eq!(evals[1].faces_blurred, 1);
    assert_eq!(evals[2].faces_blurred, 1);
    assert_eq!(
        evals[3].faces_blurred,
        usize::from(!cfg!(feature = "ed25519"))
    );
    assert_eq!(
        evals[3].scope_exempted_signals,
        usize::from(cfg!(feature = "ed25519"))
    );

    let bundle = mesh.build_audit_bundle();
    let verdict = verify_venue_bundle(&bundle, NOW, pk_opt.as_ref());
    assert!(verdict.ok());
    #[cfg(feature = "ed25519")]
    assert!(verdict.fully_verified_with_signatures());
}
