//! Échange complet PERIMETER, simulé de bout en bout (v0.5).
//!
//! Aucune radio : on simule le transport (BLE + GATT) avec les
//! fonctions d'encodage/décodage de la crate, pas avec des
//! appareils. Le flux est le vrai flux :
//!
//! ```text
//! 1. Personne  : crée un signal (tous les drapeaux), le signe.
//! 2. Caméra    : reçoit l'annonce BLE (10 octets), la décode.
//! 3. Caméra    : lit le signal complet via la charge GATT, le valide.
//! 4. Caméra    : décide de flouter (honour) les visages détectés.
//! 5. Lieu      : émet un reçu v2, signé par le lieu (avec le
//!                feature flag `ed25519`).
//! 6. Personne  : vérifie le reçu contre son signal.
//! ```
//!
//! Les cas négatifs sont testés aussi : signal expiré (rien à
//! flouter, reçu invalide) et reçu falsifié (signature invalide).

use perimeter_core::{
    decode_gatt_signal, encode_gatt_signal, honour, signal_hash, verify_receipt_v2, AllowEntry,
    BleAdvertisement, Flags, ReceiptV2, Rect, Signal,
};
#[cfg(feature = "ed25519")]
use perimeter_core::{verify_receipt_v2_signed, Ed25519SecretKey};

const NOW: u64 = 1_798_761_600; // 2027-01-01 environ (même NOW que les tests unitaires).

fn sample_signal() -> Signal {
    let mut s = Signal::new(
        "ephemeral-e2e",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        NOW + 3600,
    );
    s.allow.push(AllowEntry {
        scope: "doctor".to_string(),
        until: NOW + 3600,
        place_key_hash: None,
    });
    s
}

#[test]
fn exchange_happy_path_person_to_camera_to_receipt() {
    // 1. La personne crée son signal et le signe (HMAC, v0.1).
    let mut signal = sample_signal();
    signal.sign(b"cle-secrete-appareil");
    assert!(signal.verify(b"cle-secrete-appareil"));
    assert!(signal.validate(NOW).is_ok());

    // 2. La caméra reçoit l'annonce BLE (10 octets) et la décode.
    let adv = BleAdvertisement::from_signal(&signal, 0x12345678);
    let adv_bytes = adv.encode();
    assert_eq!(adv_bytes.len(), 10);
    let adv_back = BleAdvertisement::decode(&adv_bytes).expect("décodage BLE");
    assert_eq!(adv_back.flags, signal.flags);
    assert_eq!(adv_back.expires_at, signal.expires_at);
    assert!(!adv_back.is_expired(NOW));

    // 3. La caméra lit le signal complet via GATT et le valide.
    let gatt = encode_gatt_signal(&signal.to_json()).expect("encodage GATT");
    let full = decode_gatt_signal(&gatt).expect("décodage GATT");
    assert_eq!(full, signal);
    assert!(full.validate(NOW).is_ok());

    // 4. La caméra décide de flouter les visages détectés localement.
    let faces = [Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    }];
    let regions = honour(&full, NOW, &faces);
    assert_eq!(regions, faces.to_vec());

    // 5. Le lieu émet un reçu v2 (non signé sans le flag Ed25519).
    let mut receipt = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&signal));
    receipt.place_id = Some("cafe-lexemple".to_string());
    let receipt_json = receipt.to_json();
    let receipt_back = ReceiptV2::from_json(&receipt_json).expect("parse du reçu");
    assert_eq!(receipt_back, receipt);

    // 6. La personne vérifie le reçu contre son signal.
    let check = verify_receipt_v2(&receipt_back, &signal, NOW);
    assert!(check.ok());
    assert!(check.signal_hash_matches);
    assert!(check.stored_is_zero);
}

#[test]
fn exchange_expired_signal_gets_no_blur_and_receipt_fails() {
    // Signal expiré : la caméra ne floute rien, et un reçu émis
    // pour ce signal ne passe pas la vérification.
    let mut signal = sample_signal();
    signal.expires_at = NOW - 1;
    assert!(signal.validate(NOW).is_err());
    let adv = BleAdvertisement::from_signal(&signal, 0x12345678);
    assert!(adv.is_expired(NOW));

    let faces = [Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    }];
    assert!(honour(&signal, NOW, &faces).is_empty());

    let receipt = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&signal));
    let check = verify_receipt_v2(&receipt, &signal, NOW);
    assert!(!check.ok());
    assert!(!check.signal_valid_at_receipt);

    // Reçu falsifié (stocké = 1) : rejeté même avec le bon signal.
    let mut good = sample_signal();
    good.sign(b"cle-secrete-appareil");
    let stored = ReceiptV2::new(1, 1, 1, NOW, signal_hash(&good));
    assert!(!verify_receipt_v2(&stored, &good, NOW).ok());
}

#[test]
#[cfg(feature = "ed25519")]
fn exchange_place_signed_receipt_end_to_end() {
    // 1. La personne signe son signal en Ed25519 (v0.3).
    let person_secret = Ed25519SecretKey::from_bytes([11u8; 32]);
    let mut signal = sample_signal();
    signal
        .sign_ed25519_with(&person_secret)
        .expect("signature du signal");
    assert_eq!(signal.sig_alg.as_deref(), Some("ed25519"));
    assert!(signal.verify_ed25519_signal().expect("vérification"));

    // 2-3. Annonce BLE + lecture GATT : la signature survit au transport.
    let adv = BleAdvertisement::from_signal(&signal, 0x12345678);
    assert_eq!(BleAdvertisement::decode(&adv.encode()).unwrap(), adv);
    let gatt = encode_gatt_signal(&signal.to_json()).expect("encodage GATT");
    let full = decode_gatt_signal(&gatt).expect("décodage GATT");
    assert_eq!(full, signal);
    assert!(full.verify_ed25519_signal().expect("vérification"));

    // 4. Floutage.
    let faces = [Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    }];
    assert_eq!(honour(&full, NOW, &faces), faces.to_vec());

    // 5. Le lieu signe le reçu avec sa clé (v0.4).
    let place_secret = Ed25519SecretKey::from_bytes([12u8; 32]);
    let place_key = place_secret.public_key().expect("clé publique du lieu");
    let mut receipt = ReceiptV2::new(1, 1, 0, NOW, signal_hash(&signal));
    receipt.place_id = Some("cafe-lexemple".to_string());
    let returned_key = receipt
        .sign_with_place_key(&place_secret)
        .expect("signature du lieu");
    assert_eq!(returned_key, place_key);

    // 6. La personne vérifie : 5 contrôles + signature du lieu.
    let check = verify_receipt_v2_signed(&receipt, &signal, &place_key, NOW);
    assert!(check.ok());
    assert_eq!(check.camera_signature_valid, Some(true));
    assert!(check.fully_verified_with_signature());

    // Reçu modifié après signature : signature invalide.
    let mut tampered = receipt.clone();
    tampered.stored = 1;
    let check2 = verify_receipt_v2_signed(&tampered, &signal, &place_key, NOW);
    assert_eq!(check2.camera_signature_valid, Some(false));
    assert!(!check2.fully_verified_with_signature());
    assert!(!check2.ok());
}
