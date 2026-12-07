//! CLI de démonstration de `perimeter-core`.
//!
//! Usage :
//! ```sh
//! cargo run -- --help
//! cargo run -- example
//! cargo run -- verify '{"version":"PERIMETER-1",...}'
//! ```
//! Aucune donnée n'est envoyée : tout est local.

use perimeter_core::{Flags, Receipt, Rect, Signal, blur_region, honour};
use std::env;

fn print_help() {
    println!("perimeter — CLI de démonstration PERIMETER-1");
    println!();
    println!("  perimeter example            Génère un signal d'exemple, le signe, le vérifie");
    println!("  perimeter verify <json>      Parse et valide un signal JSON");
    println!("  perimeter blur               Démo du floutage de référence sur une image 6x6");
    println!("  perimeter receipt            Affiche un reçu d'exemple");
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
        Some(other) => {
            eprintln!("Commande inconnue : {other}");
            print_help();
            std::process::exit(2);
        }
    }
}
