//! PERIMETER Windows (Tauri) — point d'entrée Rust.
//!
//! Le cœur PERIMETER-1 vient de `perimeter-core` (crate partagée,
//! zéro dépendance) : parse/validation du signal, signature
//! HMAC-SHA-256, décision de floutage, reçu. L'interface (HTML/JS
//! dans `src/`) n'envoie rien : tout est local.

use perimeter_core::{Flags, Receipt, Signal};
use serde::Serialize;

/// Résultat d'une vérification de signal, renvoyé à l'interface.
#[derive(Serialize)]
struct VerifyResult {
    valid: bool,
    message: String,
}

#[tauri::command]
fn perimeter_verify(signal_json: String) -> VerifyResult {
    // « now » : horodatage Unix courant (secondes).
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match Signal::from_json(&signal_json) {
        Ok(signal) => match signal.validate(now) {
            Ok(()) => {
                let count = [
                    signal.flags.no_face,
                    signal.flags.no_voice,
                    signal.flags.no_identify,
                    signal.flags.no_retain,
                ]
                .iter()
                .filter(|f| **f)
                .count();
                VerifyResult {
                    valid: true,
                    message: format!("Signal valide — {count} drapeau(x) actif(s)."),
                }
            }
            Err(e) => VerifyResult {
                valid: false,
                message: format!("Signal invalide : {e}"),
            },
        },
        Err(e) => VerifyResult {
            valid: false,
            message: format!("JSON invalide : {e}"),
        },
    }
}

#[tauri::command]
fn perimeter_example() -> String {
    // Exemple de signal : les 4 drapeaux, 1 h de validité.
    let mut signal = Signal::new(
        "ephemeral-windows-7f3a",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        1_798_761_600 + 3_600,
    );
    signal.sign(b"cle-secrete-appareil");
    signal.to_json()
}

#[tauri::command]
fn perimeter_receipt() -> String {
    // Reçu local, démo simulée : 2 vues, 2 respectées, 0 stockée.
    Receipt::new(2, 2, 0).to_string()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            perimeter_verify,
            perimeter_example,
            perimeter_receipt
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de PERIMETER");
}
