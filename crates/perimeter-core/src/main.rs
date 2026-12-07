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
    Flags, Receipt, ReceiptV2, Rect, Signal, blur_region, honour, signal_hash, verify_receipt_v2,
};
use std::env;

fn print_help() {
    println!("perimeter — CLI de démonstration PERIMETER-1/2");
    println!();
    println!("  perimeter example            Génère un signal d'exemple, le signe, le vérifie");
    println!("  perimeter verify <json>      Parse et valide un signal JSON");
    println!("  perimeter blur               Démo du floutage de référence sur une image 6x6");
    println!("  perimeter receipt            Affiche un reçu d'exemple");
    println!("  perimeter verify-receipt <receipt-json> <signal-json>");
    println!("                               Vérifie un reçu v2 contre son signal (local, voir VERIFY.md)");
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
            let check = verify_receipt_v2(&receipt, &signal, now);
            println!("Reçu : {receipt}");
            println!("  hash du signal : {}", signal_hash(&signal));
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
            if check.ok() {
                println!("Verdict : REÇU VÉRIFIÉ ✓");
            } else {
                println!("Verdict : REÇU NON VÉRIFIÉ — voir VERIFY.md (ce que ça prouve, et ce que ça ne prouve pas).");
                std::process::exit(1);
            }
        }
        Some(other) => {
            eprintln!("Commande inconnue : {other}");
            print_help();
            std::process::exit(2);
        }
    }
}
