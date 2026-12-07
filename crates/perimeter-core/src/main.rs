//! CLI de démonstration de `perimeter-core`.
//!
//! Usage :
//! ```sh
//! cargo run -- --help
//! cargo run -- example
//! cargo run -- verify '{"version":"PERIMETER-1",...}'
//! ```
//! Aucune donnée n'est envoyée : tout est local.

use perimeter_core::{
    BleAdvertisement, Ed25519PublicKey, Ed25519SecretKey, Flags, Receipt, ReceiptCheck,
    ReceiptV2, Rect, Signal, blur_region, decode_gatt_signal, encode_gatt_signal, honour,
    signal_hash, verify_receipt_v2, verify_receipt_v2_signed,
};
use std::env;

/// Décode 64 caractères hex en 32 octets (graine Ed25519).
/// `None` si le format est invalide.
fn hex64_to_seed(hex: &str) -> Option<[u8; 32]> {
    let hex = hex.trim();
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    let bytes = hex.as_bytes();
    for i in 0..32 {
        let hi = (bytes[i * 2] as char).to_digit(16)?;
        let lo = (bytes[i * 2 + 1] as char).to_digit(16)?;
        out[i] = ((hi << 4) | lo) as u8;
    }
    Some(out)
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn print_help() {
    println!("perimeter — CLI de démonstration PERIMETER-1/2");
    println!();
    println!("  perimeter example            Génère un signal d'exemple, le signe, le vérifie");
    println!("  perimeter verify <json>      Parse et valide un signal JSON");
    println!("  perimeter blur               Démo du floutage de référence sur une image 6x6");
    println!("  perimeter receipt            Affiche un reçu d'exemple");
    println!("  perimeter verify-receipt <receipt-json> <signal-json> [place-public-key-hex]");
    println!("                               Vérifie un reçu v2 contre son signal (local, voir VERIFY.md)");
    println!("                               Avec une 4e arg. (clé publique du lieu, hex 64 car.) :");
    println!("                               vérifie aussi la signature Ed25519 du lieu (v0.4).");
    println!("  perimeter place-keygen       Génère une paire de clés Ed25519 pour un lieu");
    println!("                               (aléatoire, /dev/urandom — démo seulement : en");
    println!("                               production, la clé vit dans le trousseau de l'OS).");
    println!("  perimeter place-keygen-from-seed <seed-hex-64>");
    println!("                               Même chose, déterministe (tests / démos).");
    println!("  perimeter place-sign-receipt <receipt-json> <place-secret-hex-64>");
    println!("                               Signe un reçu v2 avec la clé du lieu, affiche le");
    println!("                               reçu signé + la clé publique du lieu (v0.4).");
    println!("  perimeter exchange           Échange complet simulé (v0.5) : personne → annonce");
    println!("                               BLE → lecture GATT → floutage → reçu signé par le");
    println!("                               lieu → vérification. Tout en local, aucune radio.");
    println!("  perimeter --help             Cette aide");
}

fn example() {
    let mut signal = Signal::new(
        "ephemeral-abc123",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        1_798_761_600 + 3600,
    );
    signal.allow.push(perimeter_core::AllowEntry {
        scope: "doctor".to_string(),
        until: 1_798_761_600 + 3600,
    });
    signal.sign(b"cle-secrete-appareil");
    println!("Signal JSON :");
    println!("{}", signal.to_json());
    println!();
    println!("Signature vérifiée : {}", signal.verify(b"cle-secrete-appareil"));
    println!("Signature avec mauvaise clé : {}", signal.verify(b"mauvaise-cle"));
    println!(
        "Valide maintenant (2027-01-01) : {}",
        signal.validate(1_798_761_600).is_ok()
    );
    println!("Autorise \"doctor\" : {}", signal.allows("doctor", 1_798_761_600));
    println!("Autorise \"gym\" : {}", signal.allows("gym", 1_798_761_600));
    let faces = [Rect { x: 1, y: 1, w: 2, h: 2 }];
    println!(
        "Régions à flouter : {}",
        honour(&signal, 1_798_761_600, &faces).len()
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => print_help(),
        Some("example") => example(),
        Some("verify") => {
            let Some(json) = args.get(2) else {
                eprintln!("Usage : perimeter verify '<json>'");
                std::process::exit(2);
            };
            match Signal::from_json(json) {
                Ok(signal) => {
                    println!("Signal parsé :");
                    println!("{}", signal.to_json());
                    // « maintenant » approximatif : on valide contre expires_at.
                    match signal.validate(signal.expires_at.saturating_sub(1)) {
                        Ok(()) => println!("Valide (non expiré à expires_at - 1s)."),
                        Err(e) => println!("Invalide : {e}"),
                    }
                    println!("Signature présente : {}", signal.signature.is_some());
                }
                Err(e) => {
                    eprintln!("Signal invalide : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("blur") => {
            let mut img = vec![0u8; 36];
            for y in 0..6 {
                for x in 0..6 {
                    img[y * 6 + x] = if (x + y) % 2 == 0 { 0 } else { 255 };
                }
            }
            let out = blur_region(
                &img,
                6,
                6,
                &[Rect { x: 0, y: 0, w: 3, h: 3 }],
            );
            println!("Avant (6x6, damier 0/255) :");
            for y in 0..6 {
                println!("  {:?}", &img[y * 6..(y + 1) * 6]);
            }
            println!("Après floutage de la région (0,0,3,3) :");
            for y in 0..6 {
                println!("  {:?}", &out[y * 6..(y + 1) * 6]);
            }
        }
        Some("receipt") => {
            let receipt = Receipt::new(2, 2, 0);
            println!("{receipt}");
            println!("Totalement respecté : {}", receipt.fully_honoured());
        }
        Some("verify-receipt") => {
            // v0.3 : vérification d'un reçu v2 contre son signal.
            // Tout est local (voir VERIFY.md) ; le code de sortie
            // est 0 si le reçu est vérifié, 1 sinon.
            let (Some(receipt_json), Some(signal_json)) = (args.get(2), args.get(3)) else {
                eprintln!(
                    "Usage : perimeter verify-receipt '<receipt-json>' '<signal-json>'"
                );
                std::process::exit(2);
            };
            let receipt = match ReceiptV2::from_json(receipt_json) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Reçu invalide : {e}");
                    std::process::exit(1);
                }
            };
            let signal = match Signal::from_json(signal_json) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Signal invalide : {e}");
                    std::process::exit(1);
                }
            };
            // « maintenant » : le plus tardif entre l'horodatage du
            // reçu et l'expiration du signal, pour ne pas rejeter
            // un reçu simplement parce qu'on le vérifie plus tard.
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(receipt.timestamp);
            // v0.4 : 4e argument optionnel = clé publique du lieu
            // (hex 64 car.) pour vérifier la signature du reçu.
            match args.get(4) {
                Some(pk_hex) => {
                    let Ok(pk_bytes) = hex64_to_seed(pk_hex).ok_or(()) else {
                        eprintln!("Clé publique du lieu invalide : 64 caractères hex attendus.");
                        std::process::exit(2);
                    };
                    let place_key = Ed25519PublicKey(pk_bytes);
                    let check = verify_receipt_v2_signed(&receipt, &signal, &place_key, now);
                    print_receipt_check(&receipt, &signal, &check);
                    println!(
                        "  signature du lieu vérifiée : {}",
                        match check.camera_signature_valid {
                            Some(true) => "oui ✓ (le reçu vient bien de ce lieu)",
                            Some(false) => "NON — signature invalide",
                            None => "non vérifiable (reçu non signé, ou Ed25519 non disponible dans cette build)",
                        }
                    );
                    if check.fully_verified_with_signature() {
                        println!("Verdict : REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓");
                    } else if check.ok() {
                        println!("Verdict : REÇU VÉRIFIÉ (5 contrôles), signature du lieu non vérifiée — voir VERIFY.md.");
                        std::process::exit(1);
                    } else {
                        println!("Verdict : REÇU NON VÉRIFIÉ — voir VERIFY.md (ce que ça prouve, et ce que ça ne prouve pas).");
                        std::process::exit(1);
                    }
                }
                None => {
                    let check = verify_receipt_v2(&receipt, &signal, now);
                    print_receipt_check(&receipt, &signal, &check);
                    if check.ok() {
                        println!("Verdict : REÇU VÉRIFIÉ ✓");
                    } else {
                        println!("Verdict : REÇU NON VÉRIFIÉ — voir VERIFY.md (ce que ça prouve, et ce que ça ne prouve pas).");
                        std::process::exit(1);
                    }
                }
            }
        }
        Some("place-keygen") => {
            // v0.4 : paire de clés Ed25519 pour un lieu. Démo
            // seulement : en production, la clé secrète est générée
            // et conservée dans le trousseau de l'OS, jamais dans
            // un fichier ni un terminal (voir PLACE.md §4).
            let seed = match std::fs::read("/dev/urandom") {
                Ok(bytes) if bytes.len() >= 32 => {
                    let mut seed = [0u8; 32];
                    seed.copy_from_slice(&bytes[..32]);
                    seed
                }
                _ => {
                    eprintln!("Impossible de lire /dev/urandom (Unix requis).");
                    eprintln!("Utilise : perimeter place-keygen-from-seed <seed-hex-64>");
                    std::process::exit(1);
                }
            };
            print_place_keypair(&Ed25519SecretKey::from_bytes(seed));
        }
        Some("place-keygen-from-seed") => {
            let Some(seed_hex) = args.get(2) else {
                eprintln!("Usage : perimeter place-keygen-from-seed <seed-hex-64>");
                std::process::exit(2);
            };
            let Some(seed) = hex64_to_seed(seed_hex) else {
                eprintln!("Graine invalide : 64 caractères hex attendus (32 octets).");
                std::process::exit(2);
            };
            print_place_keypair(&Ed25519SecretKey::from_bytes(seed));
        }
        Some("place-sign-receipt") => {
            // v0.4 : signe un reçu v2 avec la clé secrète du lieu.
            let (Some(receipt_json), Some(secret_hex)) = (args.get(2), args.get(3)) else {
                eprintln!(
                    "Usage : perimeter place-sign-receipt '<receipt-json>' <place-secret-hex-64>"
                );
                std::process::exit(2);
            };
            let mut receipt = match ReceiptV2::from_json(receipt_json) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Reçu invalide : {e}");
                    std::process::exit(1);
                }
            };
            let Some(seed) = hex64_to_seed(secret_hex) else {
                eprintln!("Clé secrète invalide : 64 caractères hex attendus (32 octets).");
                std::process::exit(2);
            };
            let secret = Ed25519SecretKey::from_bytes(seed);
            match receipt.sign_with_place_key(&secret) {
                Ok(public_key) => {
                    println!("Reçu signé :");
                    println!("{}", receipt.to_json());
                    println!();
                    println!("Clé publique du lieu (à publier, voir PLACE.md §4) :");
                    println!("{}", public_key.to_hex());
                }
                Err(e) => {
                    eprintln!("Impossible de signer : {e}");
                    eprintln!("Astuce : recompile avec --features ed25519.");
                    std::process::exit(1);
                }
            }
        }
        Some("exchange") => {
            // v0.5 : échange complet simulé, de bout en bout.
            // Aucune radio : le transport (BLE + GATT) est simulé
            // avec les fonctions d'encodage/décodage de la crate.
            // Voir tests/e2e_exchange.rs pour la version testée.
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(1_798_761_600);
            // 1. La personne crée son signal.
            let mut signal = Signal::new(
                "ephemeral-echange",
                Flags {
                    no_face: true,
                    no_voice: true,
                    no_identify: true,
                    no_retain: true,
                },
                now + 3600,
            );
            signal.sign(b"cle-secrete-appareil");
            println!("1. Personne — signal créé (HMAC signé) :");
            println!("   {}", signal.to_json());
            // 1b. Avec le feature flag, la personne signe aussi en Ed25519
            // (graine de démo fixe — jamais une vraie clé en production).
            #[cfg(feature = "ed25519")]
            {
                let person_secret = Ed25519SecretKey::from_bytes([11u8; 32]);
                let mut signed = signal.clone();
                if signed.sign_ed25519_with(&person_secret).is_ok() {
                    println!("   + signé en Ed25519 (feature ed25519) — vérifié : {}",
                        signed.verify_ed25519_signal().unwrap_or(false));
                    signal = signed;
                }
            }
            // 2. Annonce BLE (10 octets).
            let adv = BleAdvertisement::from_signal(&signal, 0x12345678);
            let adv_bytes = adv.encode();
            println!("2. Caméra — annonce BLE reçue (10 octets) : {:02x?}", adv_bytes);
            let adv_back = BleAdvertisement::decode(&adv_bytes).expect("décodage BLE");
            println!("   drapeaux décodés : no-face={} no-voice={} no-identify={} no-retain={}",
                adv_back.flags.no_face, adv_back.flags.no_voice,
                adv_back.flags.no_identify, adv_back.flags.no_retain);
            // 3. Lecture GATT du signal complet.
            let gatt = encode_gatt_signal(&signal.to_json()).expect("encodage GATT");
            let full = decode_gatt_signal(&gatt).expect("décodage GATT");
            println!("3. Caméra — signal complet lu via GATT ({} octets), valide : {}",
                gatt.len(), full.validate(now).is_ok());
            // 4. Floutage.
            let faces = [Rect { x: 10, y: 20, w: 30, h: 40 }];
            let regions = honour(&full, now, &faces);
            println!("4. Caméra — régions à flouter : {} (avant tout stockage)", regions.len());
            // 5. Reçu du lieu (signé avec le flag Ed25519, sinon non signé).
            let mut receipt = ReceiptV2::new(1, 1, 0, now, signal_hash(&signal));
            receipt.place_id = Some("cafe-lexemple".to_string());
            #[cfg(feature = "ed25519")]
            let place_key: Option<Ed25519PublicKey> = {
                let place_secret = Ed25519SecretKey::from_bytes([12u8; 32]);
                match receipt.sign_with_place_key(&place_secret) {
                    Ok(pk) => {
                        println!("5. Lieu — reçu signé par le lieu (Ed25519) :");
                        Some(pk)
                    }
                    Err(e) => {
                        println!("5. Lieu — signature impossible : {e}");
                        None
                    }
                }
            };
            #[cfg(not(feature = "ed25519"))]
            let place_key: Option<Ed25519PublicKey> = {
                println!("5. Lieu — reçu émis (non signé : recompile avec --features ed25519 pour la signature du lieu) :");
                None
            };
            println!("   {}", receipt.to_json());
            // 6. La personne vérifie le reçu.
            match place_key {
                Some(pk) => {
                    let check = verify_receipt_v2_signed(&receipt, &signal, &pk, now);
                    println!("6. Personne — vérification : {}", if check.fully_verified_with_signature() {
                        "REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓"
                    } else if check.ok() {
                        "REÇU VÉRIFIÉ (signature du lieu non vérifiée)"
                    } else {
                        "REÇU NON VÉRIFIÉ"
                    });
                    if !check.fully_verified_with_signature() {
                        std::process::exit(1);
                    }
                }
                None => {
                    let check = verify_receipt_v2(&receipt, &signal, now);
                    println!("6. Personne — vérification : {}", if check.ok() {
                        "REÇU VÉRIFIÉ ✓"
                    } else {
                        "REÇU NON VÉRIFIÉ"
                    });
                    if !check.ok() {
                        std::process::exit(1);
                    }
                }
            }
        }
        Some(other) => {
            eprintln!("Commande inconnue : {other}");
            print_help();
            std::process::exit(2);
        }
    }
}

/// Affiche les 5 contrôles d'une vérification de reçu (v0.3+).
fn print_receipt_check(receipt: &ReceiptV2, signal: &Signal, check: &ReceiptCheck) {
    println!("Reçu : {receipt}");
    println!("  hash du signal : {}", signal_hash(signal));
    println!("  hash du signal correspond : {}", check.signal_hash_matches);
    println!(
        "  signal valide au moment du reçu : {}",
        check.signal_valid_at_receipt
    );
    println!("  rien stocké (stored == 0) : {}", check.stored_is_zero);
    println!(
        "  toutes les caméras vues ont respecté : {}",
        check.honoured_all_seen
    );
    println!(
        "  reçu non daté dans le futur : {}",
        check.timestamp_not_in_future
    );
}

/// Affiche une paire de clés Ed25519 pour un lieu (v0.4).
/// La clé secrète est affichée une seule fois, pour la démo :
/// en production, elle ne sort jamais du trousseau de l'OS
/// (voir PLACE.md §4) — ne jamais la commiter ni la partager.
fn print_place_keypair(secret: &Ed25519SecretKey) {
    match secret.public_key() {
        Ok(public_key) => {
            println!("Clé secrète du lieu (hex 64 car. — À GARDER SECRÈTE, jamais publiée) :");
            println!("{}", hex_encode(&secret.to_bytes()));
            println!();
            println!("Clé publique du lieu (hex 64 car. — À PUBLIER sur place.html et .well-known/perimeter) :");
            println!("{}", public_key.to_hex());
        }
        Err(e) => {
            eprintln!("Impossible de dériver la clé publique : {e}");
            eprintln!("Astuce : recompile avec --features ed25519.");
            std::process::exit(1);
        }
    }
}
