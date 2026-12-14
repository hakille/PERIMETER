//! Tests du durcissement de spec du 2026-12-14 (spec-hardening/SPEC-ISSUES.md
//! I-01 à I-06) : mode scène, rotation unifiée, canonique v3, parse strict,
//! `allow` authentifié, révocation par expiration courte et durée bornée.

#[cfg_attr(not(feature = "ed25519"), allow(unused_imports))]
use perimeter_core::{
    decode_gatt_signal, encode_gatt_signal_compact, evaluate_openxr_frame, honour, place_key_hash,
    signal_hash, AllowEntry, BleAdvertisement, BoundingBox3D, BystanderObservation,
    Ed25519PublicKey, Ed25519SecretKey, EphemeralIdRotator, Flags, PairingMode, PolicyEngine,
    Pose3D, ReceiptV2, Rect, RedactionStyle, Signal, MAX_SIGNAL_JSON_BYTES,
};

const NOW: u64 = 1_798_761_600;

fn full_flags() -> Flags {
    Flags {
        no_face: true,
        no_voice: true,
        no_identify: true,
        no_retain: true,
    }
}

fn place_key() -> Ed25519PublicKey {
    Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap()
}

// I-01 — Mode scène : un signal floute TOUS les visages, sans appariement.
#[test]
fn scene_mode_blurs_every_face_and_never_claims_person_pairing() {
    let s = Signal::new_at("ephemeral-scene-01", full_flags(), NOW, NOW + 900);
    let faces = [
        Rect {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        },
        Rect {
            x: 20,
            y: 0,
            w: 10,
            h: 10,
        },
        Rect {
            x: 40,
            y: 0,
            w: 10,
            h: 10,
        },
    ];
    assert_eq!(honour(&s, NOW, &faces), faces.to_vec());

    let decision = PolicyEngine::new(None).evaluate(std::slice::from_ref(&s), NOW);
    assert_eq!(decision.pairing, PairingMode::Scene);
    assert!(decision.blur_faces && decision.mute_voice);
    assert!(decision.block_identification && decision.forbid_retention);

    // OpenXR : l'observation sans signal est masquée aussi (scène entière).
    let obs = vec![
        BystanderObservation {
            ephemeral_id: 1,
            signal: Some(s),
            advertisement: None,
            face_region_2d: Some(faces[0]),
            volume_3d: None,
            distance_meters: 2.0,
        },
        BystanderObservation {
            ephemeral_id: 2,
            signal: None,
            advertisement: None,
            face_region_2d: Some(faces[1]),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(1.0, 1.6, -2.0),
                Pose3D::new(0.3, 0.9, 0.3),
            )),
            distance_meters: 2.5,
        },
    ];
    let dir = evaluate_openxr_frame(&obs, None, NOW, RedactionStyle::Blur);
    assert_eq!(dir.pairing, PairingMode::Scene);
    assert!(dir.scene_protected);
    assert_eq!(dir.passthrough_masks.len(), 2);

    // Reçu : pairing "scene" sérialisé ; "person" rejeté au parse.
    let receipt = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&obs[0].signal.clone().unwrap()));
    assert!(receipt.to_json().contains("\"pairing\":\"scene\""));
    let person = receipt
        .to_json()
        .replace("\"pairing\":\"scene\"", "\"pairing\":\"person\"");
    assert!(ReceiptV2::from_json(&person).is_err());
}

// I-02 — Rotation unifiée : subject 128 bits, ephemeral_id et clé de fenêtre
// changent ensemble à la frontière de 15 minutes, stables dans la fenêtre.
#[test]
fn identifiers_and_window_key_rotate_together_every_15_minutes() {
    let rot = EphemeralIdRotator::new([0x42; 32]);
    let t0 = NOW - (NOW % 900);
    assert_eq!(rot.window_start(t0 + 10), t0);
    assert_eq!(rot.window_end(t0 + 10), t0 + 900);

    // Vecteurs croisés Rust/JS épinglés (graine 0x42, NOW, nonce 0).
    assert_eq!(
        rot.subject_for_time(NOW, 0),
        "ephemeral-b4add7b7adfe70b07b22657c9f61cab1"
    );
    assert_eq!(rot.id_for_time(NOW, 0), 435_099_199);
    let subject_a = rot.subject_for_time(t0 + 10, 0);
    assert_eq!(subject_a, rot.subject_for_time(t0 + 899, 0));
    assert_eq!(subject_a.len(), "ephemeral-".len() + 32);
    let subject_b = rot.subject_for_time(t0 + 900, 0);
    assert_ne!(subject_a, subject_b);
    // Changement d'activation/drapeaux : nouveau pseudonyme immédiatement.
    assert_ne!(subject_a, rot.subject_for_time(t0 + 10, 1));

    assert_eq!(rot.id_for_time(t0 + 10, 0), rot.id_for_time(t0 + 899, 0));
    assert_ne!(rot.id_for_time(t0 + 10, 0), rot.id_for_time(t0 + 900, 0));

    // Clé de fenêtre : même fenêtre = même graine, fenêtre suivante = autre.
    let key_a = rot.window_key_for_time(t0 + 10, 0);
    let key_a2 = rot.window_key_for_time(t0 + 899, 0);
    let key_b = rot.window_key_for_time(t0 + 900, 0);
    #[cfg(feature = "ed25519")]
    {
        assert_eq!(key_a.public_key().unwrap(), key_a2.public_key().unwrap());
        assert_ne!(key_a.public_key().unwrap(), key_b.public_key().unwrap());
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (key_a, key_a2, key_b);
    }
}

// I-03 — Canonique v3 : aucune collision par séparateurs, issued_at lié,
// charset fermé, hash lié à la forme présentée.
#[test]
fn canonical_v3_has_no_separator_collisions_and_binds_every_field() {
    let mut a = Signal::new_at("ephemeral-a", full_flags(), NOW, NOW + 900);
    let mut b = a.clone();
    b.allow.push(AllowEntry::new("doctor", NOW + 900));
    assert_ne!(a.canonical_v3(), b.canonical_v3());

    // Modifier issued_at invalide la signature HMAC (il est dans la canonique).
    a.sign(b"device-secret");
    assert!(a.verify(b"device-secret"));
    let mut tampered = a.clone();
    tampered.issued_at = Some(NOW + 1);
    assert!(!tampered.verify(b"device-secret"));

    // Charset fermé : majuscules, underscore, séparateurs, trop long rejetés.
    for bad in ["Alice", "a_b", "a|b", "a:b", "-abc", ""] {
        let s = Signal::new_at(bad, full_flags(), NOW, NOW + 900);
        assert!(s.validate(NOW).is_err(), "subject {bad:?} doit être rejeté");
    }
    let long = "a".repeat(65);
    assert!(Signal::new_at(long, full_flags(), NOW, NOW + 900)
        .validate(NOW)
        .is_err());

    // signal_hash lie issued_at et l'algorithme présenté.
    let mut c = a.clone();
    c.signature = None;
    let h1 = signal_hash(&c);
    c.issued_at = Some(NOW + 1);
    assert_ne!(h1, signal_hash(&c));
}

// I-04 — Parse strict : vrai JSON, doublons, types, bornes de taille/allow.
#[test]
fn strict_json_parse_rejects_differentials_and_oversize() {
    let base = |extra: &str| {
        format!(
            "{{\"version\":\"PERIMETER-1\",\"subject\":\"ephemeral-1\",\"flags\":{{\"no-face\":true}},\"issued_at\":{NOW},\"expires_at\":{}{extra}}}",
            NOW + 900
        )
    };
    assert!(Signal::from_json(&base("")).is_ok());
    // Clé dupliquée, booléen non strict, flottant, négatif, contrôle brut.
    assert!(Signal::from_json(&base(",\"subject\":\"ephemeral-2\"")).is_err());
    assert!(Signal::from_json(&base("").replace("\"no-face\":true", "\"no-face\":truex")).is_err());
    assert!(Signal::from_json(&base("").replace(
        &format!("\"expires_at\":{}", NOW + 900),
        "\"expires_at\":1798762500.9"
    ))
    .is_err());
    assert!(Signal::from_json(
        &base("").replace(&format!("\"issued_at\":{NOW}"), "\"issued_at\":-1")
    )
    .is_err());
    // \u0041 décodé en 'A' puis rejeté par le charset (pas lu littéralement).
    assert!(
        Signal::from_json(&base("").replace("ephemeral-1", "\\u0041lice"))
            .and_then(|s| s.validate(NOW))
            .is_err()
    );
    // Plus de 768 octets : rejeté quel que soit le transport.
    let big = base(&format!(
        ",\"note\":\"{}\"",
        "x".repeat(MAX_SIGNAL_JSON_BYTES)
    ));
    assert!(Signal::from_json(&big).is_err());
    // Plus de 8 entrées allow : rejeté.
    let entries: Vec<String> = (0..9)
        .map(|i| format!("{{\"scope\":\"scope-{i}\",\"until\":{}}}", NOW + 900))
        .collect();
    let many = base("").replace(
        "\"flags\"",
        &format!("\"allow\":[{}],\"flags\"", entries.join(",")),
    );
    assert!(Signal::from_json(&many).is_err());
    // Décoder GATT valide la structure (durée incluse), pas seulement le JSON.
    let mut long_lived = Signal::new_at("ephemeral-1", full_flags(), NOW, NOW + 900);
    long_lived.expires_at = NOW + 86_400;
    let framed = encode_gatt_signal_compact(&long_lived);
    if let Ok(bytes) = framed {
        assert!(decode_gatt_signal(&bytes).is_err());
    }
}

// I-05 — allow authentifié seulement ; ne lève jamais identify/retain ;
// l'allow d'une personne ne lève pas la protection d'une autre (scène).
#[test]
fn allow_requires_place_key_and_never_lifts_identify_or_retain() {
    let mut patient = Signal::new_at("ephemeral-patient", full_flags(), NOW, NOW + 900);
    patient
        .allow
        .push(AllowEntry::for_place("doctor", NOW + 900, &place_key()));
    assert_eq!(
        patient.allow[0].place_key_hash.as_deref(),
        Some(place_key_hash(&place_key()).as_str())
    );

    // Sans clé du lieu dans le moteur : aucune exemption.
    let unauth = PolicyEngine::new(Some("doctor".to_string())).evaluate(&[patient.clone()], NOW);
    assert!(unauth.blur_faces && !unauth.scope_exempted);

    // Avec la bonne clé mais signal non signé : rien n'est levé
    // (l'empreinte du lieu est publique, injectable par un relais).
    let unsigned = PolicyEngine::new(Some("doctor".to_string()))
        .with_place_key(place_key())
        .evaluate(&[patient.clone()], NOW);
    assert!(unsigned.blur_faces && unsigned.mute_voice && !unsigned.scope_exempted);

    // Signal signé Ed25519 (clé de fenêtre) + bonne clé du lieu :
    // face/voix levés, identify/retain intacts. Sans le feature
    // ed25519, aucune exemption (fail-safe).
    #[cfg(feature = "ed25519")]
    patient
        .sign_ed25519_with(&Ed25519SecretKey::from_bytes([7u8; 32]))
        .unwrap();
    let auth = PolicyEngine::new(Some("doctor".to_string()))
        .with_place_key(place_key())
        .evaluate(&[patient.clone()], NOW);
    assert_eq!(auth.blur_faces, !cfg!(feature = "ed25519"));
    assert_eq!(auth.mute_voice, !cfg!(feature = "ed25519"));
    assert_eq!(auth.scope_exempted, cfg!(feature = "ed25519"));
    assert!(auth.block_identification && auth.forbid_retention);

    // Une deuxième personne sans allow dans la scène : le refus gagne.
    let other = Signal::new_at("ephemeral-other", full_flags(), NOW, NOW + 900);
    let scene = PolicyEngine::new(Some("doctor".to_string()))
        .with_place_key(place_key())
        .evaluate(&[patient, other], NOW);
    assert!(scene.blur_faces && scene.mute_voice && !scene.scope_exempted);
}

// I-06 — Durée bornée et révocation : issued_at obligatoire, ≤ 1 h,
// expires u32, allow borné par le signal, BLE sans troncature silencieuse.
#[test]
fn lifetime_is_bounded_and_revocation_is_short_expiry() {
    // issued_at absent : parse rejeté.
    let no_issued = format!(
        "{{\"version\":\"PERIMETER-1\",\"subject\":\"ephemeral-1\",\"flags\":{{\"no-face\":true}},\"expires_at\":{}}}",
        NOW + 900
    );
    assert!(Signal::from_json(&no_issued).is_err());

    // Plus d'une heure : invalide, pas seulement ignoré.
    let long = Signal::new_at("ephemeral-1", full_flags(), NOW, NOW + 3601);
    assert!(long.validate(NOW).is_err());
    let exact = Signal::new_at("ephemeral-1", full_flags(), NOW, NOW + 3600);
    assert!(exact.validate(NOW).is_ok());
    assert!(
        exact.validate(NOW + 3600).is_ok(),
        "now == expires_at : valide"
    );
    assert!(exact.validate(NOW + 3601).is_err());

    // allow au-delà du signal : invalide.
    let mut s = Signal::new_at("ephemeral-1", full_flags(), NOW, NOW + 900);
    s.allow
        .push(AllowEntry::for_place("doctor", NOW + 901, &place_key()));
    assert!(s.validate(NOW).is_err());

    // expires_at > u32 : rejeté, jamais tronqué en BLE.
    let adv = BleAdvertisement {
        flags: full_flags(),
        expires_at: u64::from(u32::MAX) + 1,
        ephemeral_id: 1,
    };
    assert!(adv.try_encode().is_err());
}
