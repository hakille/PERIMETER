//! Passe d'attaque 2026-12-14 (mission sécurité) : format signé v3 et
//! mode scène. Chaque test nomme l'attaque, le résultat attendu après
//! correction, et — quand l'attaque reste possible par construction
//! (faux signal anonyme, rejeu dans la fenêtre) — la borne qui la limite.
//! Rapport complet : `security/ATTACK-PASS-2026-12-14.md`.

use perimeter_core::{
    decode_gatt_signal, encode_gatt_receipt, encode_gatt_signal_compact, honour, parse_json,
    place_key_hash, signal_hash, AllowEntry, BleAdvertisement, Ed25519PublicKey, FailSafeAction,
    Flags, GattOutcome, GattRateLimiter, GattSession, PolicyEngine, ReceiptV2, Rect, Signal,
    GATT_RATE_LIMIT_GLOBAL, MAX_JSON_BYTES,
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

fn patient() -> Signal {
    let mut s = Signal::new_at("ephemeral-patient", full_flags(), NOW, NOW + 900);
    s.allow
        .push(AllowEntry::for_place("doctor", NOW + 900, &place_key()));
    s
}

// --- allow forgé -----------------------------------------------------------
// place_key_hash est l'empreinte d'une clé PUBLIQUE : sans signature du
// signal, un relais injecte l'entrée et lève le floutage. Corrigé :
// l'exemption exige une signature Ed25519 de fenêtre vérifiée.
#[test]
fn forged_allow_in_unsigned_or_hmac_signal_lifts_nothing() {
    let faces = [Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    }];
    for mut forged in [patient(), patient()] {
        let engine = PolicyEngine::new(Some("doctor".to_string())).with_place_key(place_key());
        let d = engine.evaluate(std::slice::from_ref(&forged), NOW);
        assert!(d.blur_faces && !d.scope_exempted);
        assert!(!forged.allows_authenticated("doctor", &place_key(), NOW));
        assert_eq!(honour(&forged, NOW, &faces), faces.to_vec());
        forged.sign(b"cle-attaquant");
        let d2 = engine.evaluate(std::slice::from_ref(&forged), NOW);
        assert!(d2.blur_faces && !d2.scope_exempted);
    }
    // L'empreinte elle-même est bien celle, publique, du lieu.
    assert_eq!(
        patient().allow[0].place_key_hash.as_deref(),
        Some(place_key_hash(&place_key()).as_str())
    );
}

// --- faux signal = déni visuel (assumé, borné) -----------------------------
// N'importe qui peut émettre un signal valide (anonyme par construction) :
// la scène est floutée. Bornes : expiration ≤ 1 h, annonce ≤ now+1 h,
// rate-limit GATT. Aucune signature ne peut distinguer un refus légitime
// d'un refus forgé sans identité — c'est le prix du mode scène anonyme.
#[test]
fn fake_signal_blurs_scene_but_only_within_bounded_window() {
    let fake = Signal::new_at("ephemeral-fake", full_flags(), NOW, NOW + 900);
    let faces = [Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    }];
    assert_eq!(honour(&fake, NOW, &faces), faces.to_vec());
    // Après expiration + tolérance d'horloge normative (120 s) : plus rien.
    assert_eq!(honour(&fake, NOW + 900 + 120, &faces), faces.to_vec());
    assert!(honour(&fake, NOW + 900 + 121, &faces).is_empty());
    // Durée > 1 h : invalide dès la validation.
    let eternal = Signal::new_at("ephemeral-fake", full_flags(), NOW, NOW + 86_400);
    assert!(eternal.validate(NOW).is_err());
}

// --- annonce BLE forgée expirant en 2106 -----------------------------------
#[test]
fn ble_advertisement_expiring_in_2106_is_rejected() {
    let adv = BleAdvertisement {
        flags: full_flags(),
        expires_at: u64::from(u32::MAX),
        ephemeral_id: 1,
    };
    let bytes = adv.try_encode().unwrap();
    assert!(BleAdvertisement::decode(&bytes).is_ok()); // décodage brut
    assert!(BleAdvertisement::decode_at(&bytes, NOW, 0).is_err());
    assert!(adv.validate_at(NOW, 0).is_err());
    // Borne exacte : now + 3600 accepté, now + 3601 rejeté.
    let edge = BleAdvertisement {
        expires_at: NOW + 3600,
        ..adv
    };
    assert!(edge.validate_at(NOW, 0).is_ok());
    let over = BleAdvertisement {
        expires_at: NOW + 3601,
        ..adv
    };
    assert!(over.validate_at(NOW, 0).is_err());
    // Une session GATT refuse aussi l'annonce lointaine et l'annonce vide.
    let mut session = GattSession::new();
    assert!(session.on_advertisement(adv, NOW, None).is_err());
    let empty = BleAdvertisement {
        flags: Flags::default(),
        expires_at: NOW + 900,
        ephemeral_id: 2,
    };
    let mut session2 = GattSession::new();
    assert!(session2.on_advertisement(empty, NOW, None).is_err());
}

// --- bait-and-switch annonce ↔ signal GATT ---------------------------------
#[test]
fn gatt_signal_inconsistent_with_advertisement_falls_back_to_blur() {
    let victim = Signal::new_at("ephemeral-victim", full_flags(), NOW, NOW + 900);
    let adv = BleAdvertisement::from_signal(&victim, 0xBEEF);
    // L'attaquant sert un signal vide (aucun drapeau) sous la même annonce.
    let empty = Signal::new_at("ephemeral-attacker", Flags::default(), NOW, NOW + 900);
    let mut session = GattSession::new();
    session.on_advertisement(adv, NOW, None).unwrap();
    session.on_connected(NOW);
    session.on_service_discovered(true, NOW);
    let action = session.on_signal_read(&encode_gatt_signal_compact(&empty).unwrap(), NOW);
    assert_eq!(action, FailSafeAction::BlurOnDoubt);
    assert!(matches!(
        session.outcome(),
        Some(GattOutcome::FallbackToAdvertisement { .. })
    ));
    // Même attaque via expiration différente.
    let shifted = Signal::new_at("ephemeral-attacker", full_flags(), NOW, NOW + 1800);
    let mut session2 = GattSession::new();
    session2.on_advertisement(adv, NOW, None).unwrap();
    session2.on_connected(NOW);
    session2.on_service_discovered(true, NOW);
    assert_eq!(
        session2.on_signal_read(&encode_gatt_signal_compact(&shifted).unwrap(), NOW),
        FailSafeAction::BlurOnDoubt
    );
}

// --- reçu d'un autre signal -------------------------------------------------
#[test]
fn gatt_receipt_for_another_signal_is_discarded() {
    let s = Signal::new_at("ephemeral-a", full_flags(), NOW, NOW + 900);
    let adv = BleAdvertisement::from_signal(&s, 7);
    let other = Signal::new_at("ephemeral-b", full_flags(), NOW, NOW + 900);
    let foreign_receipt = ReceiptV2::new(1, 1, 0, NOW + 1, signal_hash(&other));
    let mut session = GattSession::new();
    session.on_advertisement(adv, NOW, None).unwrap();
    session.on_connected(NOW);
    session.on_service_discovered(true, NOW);
    assert_eq!(
        session.on_signal_read(&encode_gatt_signal_compact(&s).unwrap(), NOW),
        FailSafeAction::HonourSignal
    );
    session.on_receipt_read(
        &encode_gatt_receipt(&foreign_receipt.to_json()).unwrap(),
        NOW + 1,
    );
    assert!(matches!(
        session.outcome(),
        Some(GattOutcome::Verified { receipt: None, .. })
    ));
}

// --- rate-limit GATT (#15) ---------------------------------------------------
#[test]
fn gatt_rate_limiter_bounds_per_peer_and_global_flood() {
    let mut limiter = GattRateLimiter::new();
    // Première lecture légitime : toujours acceptée.
    assert!(limiter.try_acquire(42, NOW).is_ok());
    // > 1 connexion/min du même pair : refusée avec délai.
    let retry = limiter.try_acquire(42, NOW + 10).unwrap_err();
    assert!((1..=60).contains(&retry));
    // Après la fenêtre : acceptée, et l'état du pair a été oublié.
    assert!(limiter.try_acquire(42, NOW + 61).is_ok());
    assert_eq!(limiter.tracked_peers(NOW + 200), 0);

    // Inondation à ephemeral_id tournants : le plafond global borne.
    let mut flood = GattRateLimiter::new();
    let mut accepted = 0;
    for i in 0..10_000u64 {
        if flood.try_acquire(i, NOW).is_ok() {
            accepted += 1;
        }
    }
    assert_eq!(accepted, GATT_RATE_LIMIT_GLOBAL);
}

// --- expiration / tolérance d'horloge ---------------------------------------
#[test]
fn huge_clock_skew_cannot_resurrect_expired_signal() {
    let s = Signal::new_at("ephemeral-old", full_flags(), NOW, NOW + 900);
    // Skew demandé énorme : plafonné à 120 s.
    assert!(s.validate_at(NOW + 900 + 120, u64::MAX).is_ok());
    assert!(s.validate_at(NOW + 900 + 121, u64::MAX).is_err());
    assert!(s.validate_at(NOW - 121, u64::MAX).is_err());
}

// --- canonique v3 : collisions et casse hex ---------------------------------
#[test]
fn canonical_v3_no_separator_collision_and_hex_case_normalized() {
    // Champs qui collisionnaient dans les canoniques à séparateurs.
    let mut a = Signal::new_at("ephemeral-a", full_flags(), NOW, NOW + 900);
    a.allow.push(AllowEntry::new("doctor", NOW + 900));
    let mut b = Signal::new_at("ephemeral-a", full_flags(), NOW, NOW + 900);
    b.allow.push(AllowEntry::new("doctor", NOW + 900));
    b.flags.no_voice = false;
    assert_ne!(a.canonical_v3(), b.canonical_v3());
    // Ordre des allow indifférent (trié), contenu différent = octets différents.
    let mut c = a.clone();
    c.allow.push(AllowEntry::new("gym", NOW + 900));
    let mut d = a.clone();
    d.allow.insert(0, AllowEntry::new("gym", NOW + 900));
    assert_eq!(c.canonical_v3(), d.canonical_v3());
    d.allow[0].until = NOW + 899;
    assert_ne!(c.canonical_v3(), d.canonical_v3());

    // Même clé publique en majuscules : normalisée au parse, même hash.
    let mut signed = patient();
    signed.sig_alg = Some("ed25519".to_string());
    signed.public_key = Some("ab".repeat(32));
    signed.signature_v2 = Some("cd".repeat(64));
    let upper_json = signed
        .to_json()
        .replace(&"ab".repeat(32), &"AB".repeat(32))
        .replace(&"cd".repeat(64), &"CD".repeat(64));
    let parsed = Signal::from_json(&upper_json).unwrap();
    assert_eq!(parsed.public_key.as_deref(), Some("ab".repeat(32).as_str()));
    assert_eq!(signal_hash(&parsed), signal_hash(&signed));
    // Construction directe en majuscules : validation rejette.
    let mut direct = signed.clone();
    direct.public_key = Some("AB".repeat(32));
    assert!(direct.validate(NOW).is_err());
}

// --- parseur : profondeur, doublons unicode, nombres, taille -----------------
#[test]
fn parser_attack_surface() {
    // Profondeur 32 ok, 33 rejetée.
    let ok = "[".repeat(32) + &"]".repeat(32);
    assert!(parse_json(&ok).is_ok());
    let deep = "[".repeat(33) + &"]".repeat(33);
    assert!(parse_json(&deep).is_err());
    // Doublon de clé via échappement unicode : rejeté après décodage.
    assert!(parse_json(r#"{"a":1,"\u0061":2}"#).is_err());
    // Nombres : zéros de tête, exposant vide, flottant non fini, entier géant.
    for bad in [
        "01", "1e", "1e999", "-01", "+1", ".5", "1.", "NaN", "Infinity",
    ] {
        assert!(parse_json(bad).is_err(), "{bad} doit être rejeté");
    }
    let giant = "9".repeat(100);
    assert!(parse_json(&giant).is_err());
    // Surrogates non appariés, contrôle non échappé, __proto__ inoffensif.
    assert!(parse_json(r#""\ud800""#).is_err());
    assert!(parse_json(r#""\udc00""#).is_err());
    assert!(parse_json("\"\u{0001}\"").is_err());
    let proto = parse_json(r#"{"__proto__":{"polluted":true}}"#).unwrap();
    assert!(proto.get("__proto__").is_some());
    // Taille bornée.
    let big = format!("\"{}\"", "x".repeat(MAX_JSON_BYTES));
    assert!(parse_json(&big).is_err());
    // Signal géant rejeté avant parse (768 octets max).
    let big_signal = format!(
        "{{\"version\":\"PERIMETER-1\",\"pad\":\"{}\"}}",
        "x".repeat(800)
    );
    assert!(Signal::from_json(&big_signal).is_err());
    // Reçu géant rejeté aussi.
    assert!(ReceiptV2::from_json(&big_signal).is_err());
    // GATT : longueur mensongère / troncature.
    let framed = encode_gatt_signal_compact(&patient()).unwrap();
    assert!(decode_gatt_signal(&framed[..framed.len() - 1]).is_err());
    let mut lying = framed.clone();
    lying[0] = 0xff;
    lying[1] = 0xff;
    assert!(decode_gatt_signal(&lying).is_err());
}

// --- rejeu dans la fenêtre (assumé, borné) -----------------------------------
// Un signal capturé reste rejouable jusqu'à expires_at (≤ 1 h) : pas de
// challenge-réponse en v1. Le rejeu ne peut que flouter (fail-safe), jamais
// lever une protection : modifier le signal casse la signature, et un
// allow injecté dans un rejeu non signé ne lève rien (test ci-dessus).
#[test]
fn replay_within_window_only_blurs_and_dies_at_expiry() {
    let captured = patient();
    let faces = [Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    }];
    assert_eq!(honour(&captured, NOW + 899, &faces), faces.to_vec());
    assert!(honour(&captured, NOW + 900 + 121, &faces).is_empty());
}
