//! Vecteurs normatifs de parse partagés Rust/JS (issue #10) et tolérance
//! d'horloge ±120 s + déclarations de reçu (I-17, issue #12).
//!
//! Le fichier de vecteurs est la source unique, épinglée des deux côtés :
//! `sdk-web/test-vectors/parser-vectors.json` (runner JS dans
//! `sdk-web/test/sdk.test.mjs`, runner Rust ici). Un tiers peut l'exécuter
//! contre sa propre implémentation sans lire le code de référence — voir
//! `sdk-web/test-vectors/README.md`.

use perimeter_core::json::{parse_json, JsonValue};
use perimeter_core::{
    honour, verify_receipt_v2, verify_receipt_v2_with_skew, AllowEntry, ClockDeclaration, Error,
    Flags, PlaceKeyDeclaration, PolicyEngine, ReceiptV2, Rect, Signal, CLOCK_TOLERANCE_SECS,
};

const VECTORS: &str = include_str!("../../../sdk-web/test-vectors/parser-vectors.json");
const NOW: u64 = 1_798_761_600;

fn error_variant(e: &Error) -> &'static str {
    match e {
        Error::InvalidJson(_) => "InvalidJson",
        Error::MissingField(_) => "MissingField",
        Error::UnsupportedVersion(_) => "UnsupportedVersion",
        Error::Expired => "Expired",
        Error::NotYetValid => "NotYetValid",
        Error::BadSignature => "BadSignature",
        Error::InvalidSubject => "InvalidSubject",
        Error::InvalidFlag(_) => "InvalidFlag",
        Error::Ed25519NotAvailable => "Ed25519NotAvailable",
        Error::InvalidCanonicalField(_) => "InvalidCanonicalField",
        Error::InvalidBleFrame(_) => "InvalidBleFrame",
        Error::InvalidGattPayload(_) => "InvalidGattPayload",
        Error::PayloadTooLarge { .. } => "PayloadTooLarge",
        Error::TimestampOutOfRange(_) => "TimestampOutOfRange",
        Error::InvalidKey(_) => "InvalidKey",
        Error::ReplayDetected(_) => "ReplayDetected",
        Error::ChainIntegrityError(_) => "ChainIntegrityError",
    }
}

fn vectors<'a>(doc: &'a JsonValue, key: &str) -> &'a [JsonValue] {
    doc.get(key)
        .and_then(JsonValue::as_array)
        .unwrap_or_else(|| panic!("{key} absent du fichier de vecteurs"))
}

#[test]
fn parser_vectors_signal_rust_passes_every_vector() {
    let doc = parse_json(VECTORS).expect("fichier de vecteurs JSON strict");
    let list = vectors(&doc, "signal_vectors");
    assert!(list.len() >= 30, "au moins 30 vecteurs signal");
    for v in list {
        let id = v.get("id").and_then(JsonValue::as_str).unwrap_or("?");
        let input = v.get("input").and_then(JsonValue::as_str).expect("input");
        let expect = v.get("expect").expect("expect");
        let accept = expect.get("accept").and_then(JsonValue::as_bool).unwrap();
        match Signal::from_json(input) {
            Ok(sig) => {
                assert!(accept, "{id}: accepté par Rust, rejet attendu");
                if let Some(subject) = expect.get("subject").and_then(JsonValue::as_str) {
                    assert_eq!(sig.subject, subject, "{id}");
                }
                if let Some(flags) = expect.get("flags") {
                    let get = |k: &str| flags.get(k).and_then(JsonValue::as_bool).unwrap();
                    assert_eq!(sig.flags.no_face, get("no-face"), "{id}");
                    assert_eq!(sig.flags.no_voice, get("no-voice"), "{id}");
                    assert_eq!(sig.flags.no_identify, get("no-identify"), "{id}");
                    assert_eq!(sig.flags.no_retain, get("no-retain"), "{id}");
                }
                if let Some(n) = expect.get("allow_count").and_then(JsonValue::as_u64) {
                    assert_eq!(sig.allow.len() as u64, n, "{id}");
                }
                if let Some(alg) = expect.get("sig_alg").and_then(JsonValue::as_str) {
                    assert_eq!(sig.sig_alg.as_deref(), Some(alg), "{id}");
                }
                if let Some(pk) = expect.get("public_key").and_then(JsonValue::as_str) {
                    assert_eq!(sig.public_key.as_deref(), Some(pk), "{id}");
                }
            }
            Err(e) => {
                assert!(!accept, "{id}: rejeté par Rust ({e}), acceptation attendue");
                let want = expect
                    .get("rust_error")
                    .and_then(JsonValue::as_str)
                    .expect("rust_error");
                assert_eq!(error_variant(&e), want, "{id}");
            }
        }
    }
}

#[test]
fn parser_vectors_receipt_rust_passes_every_vector() {
    let doc = parse_json(VECTORS).expect("fichier de vecteurs JSON strict");
    for v in vectors(&doc, "receipt_vectors") {
        let id = v.get("id").and_then(JsonValue::as_str).unwrap_or("?");
        let input = v.get("input").and_then(JsonValue::as_str).expect("input");
        let expect = v.get("expect").expect("expect");
        let accept = expect.get("accept").and_then(JsonValue::as_bool).unwrap();
        match ReceiptV2::from_json(input) {
            Ok(r) => {
                assert!(accept, "{id}: accepté par Rust, rejet attendu");
                if let Some(clock) = expect.get("clock").and_then(JsonValue::as_str) {
                    assert_eq!(r.clock.as_str(), clock, "{id}");
                }
                if let Some(pk) = expect.get("place_key").and_then(JsonValue::as_str) {
                    assert_eq!(r.place_key.as_str(), pk, "{id}");
                }
            }
            Err(e) => {
                assert!(!accept, "{id}: rejeté par Rust ({e}), acceptation attendue");
                let want = expect
                    .get("rust_error")
                    .and_then(JsonValue::as_str)
                    .expect("rust_error");
                assert_eq!(error_variant(&e), want, "{id}");
            }
        }
    }
}

fn clock_signal() -> Signal {
    Signal::new_at(
        "ephemeral-clock-01",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        NOW,
        NOW + 900,
    )
}

#[test]
fn clock_tolerance_120s_inclusive_at_both_bounds() {
    assert_eq!(CLOCK_TOLERANCE_SECS, 120);
    let s = clock_signal();
    // Borne issued_at : -119/-120 valides, -121 pas encore valide.
    for early in [119, 120] {
        assert!(
            s.validate_with_clock_tolerance(NOW - early).is_ok(),
            "-{early}"
        );
    }
    assert!(matches!(
        s.validate_with_clock_tolerance(NOW - 121),
        Err(Error::NotYetValid)
    ));
    // Borne expires_at : +119/+120 valides, +121 expiré.
    for late in [119, 120] {
        assert!(
            s.validate_with_clock_tolerance(NOW + 900 + late).is_ok(),
            "+{late}"
        );
    }
    assert!(matches!(
        s.validate_with_clock_tolerance(NOW + 900 + 121),
        Err(Error::Expired)
    ));
    // Contrôle exact toujours disponible ; skew > 120 plafonné à 120.
    assert!(s.validate(NOW + 901).is_err());
    assert!(s.validate_at(NOW + 900 + 121, 10_000).is_err());
    // L'appareil qui honore floute dans la tolérance, plus au-delà.
    let faces = [Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    }];
    assert_eq!(honour(&s, NOW - 120, &faces).len(), 1);
    assert!(honour(&s, NOW - 121, &faces).is_empty());
    assert_eq!(honour(&s, NOW + 900 + 120, &faces).len(), 1);
    assert!(honour(&s, NOW + 900 + 121, &faces).is_empty());
    // PolicyEngine : tolérance normative par défaut.
    let engine = PolicyEngine::new(None);
    assert_eq!(engine.max_skew_secs, CLOCK_TOLERANCE_SECS);
    assert_eq!(
        engine
            .evaluate(std::slice::from_ref(&s), NOW + 900 + 120)
            .active_signal_count,
        1
    );
    assert_eq!(
        engine.evaluate(&[s], NOW + 900 + 121).active_signal_count,
        0
    );
}

#[test]
fn receipt_declarations_defaults_warnings_and_tolerance() {
    let s = clock_signal();
    // Défauts honnêtes + avertissements remontés même quand ok().
    let r = ReceiptV2::for_signal(&s, 1, 1, 0, NOW);
    assert_eq!(r.clock, ClockDeclaration::Untrusted);
    assert_eq!(r.place_key, PlaceKeyDeclaration::Unverified);
    let check = verify_receipt_v2(&r, &s, NOW);
    assert!(check.ok());
    assert_eq!(
        check.warnings(),
        vec!["clock-untrusted", "place-key-unverified"]
    );
    // Déclarations explicites sérialisées et relues.
    let declared = ReceiptV2::for_signal(&s, 1, 1, 0, NOW)
        .with_clock(ClockDeclaration::Trusted)
        .with_place_key_declaration(PlaceKeyDeclaration::Verified);
    let back = ReceiptV2::from_json(&declared.to_json()).expect("round-trip déclarations");
    assert_eq!(back, declared);
    assert!(verify_receipt_v2(&declared, &s, NOW).warnings().is_empty());
    // Valeurs inconnues rejetées au parse.
    let bad = declared.to_json().replace("\"trusted\"", "\"ntp\"");
    assert!(ReceiptV2::from_json(&bad).is_err());
    // Tolérance reçu : +120 après expiration ok par défaut, +121 non,
    // contrôle exact (skew 0) rejette +120.
    let late = ReceiptV2::for_signal(&s, 1, 1, 0, NOW + 900 + 120);
    assert!(verify_receipt_v2(&late, &s, NOW + 900 + 120).ok());
    assert!(!verify_receipt_v2_with_skew(&late, &s, NOW + 900 + 120, 0).ok());
    let too_late = ReceiptV2::for_signal(&s, 1, 1, 0, NOW + 900 + 121);
    assert!(!verify_receipt_v2(&too_late, &s, NOW + 900 + 121).ok());
    // allow sans place_key_hash : parsé, jamais honoré (rappel I-05).
    let mut with_allow = clock_signal();
    with_allow.allow.push(AllowEntry::new("doctor", NOW + 900));
    assert!(Signal::from_json(&with_allow.to_json()).is_ok());
}
