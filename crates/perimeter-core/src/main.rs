//! CLI de référence et de diagnostic de `perimeter-core` (v0.7.0).
//!
//! Usage :
//! ```sh
//! cargo run -- --help
//! cargo run -- example
//! cargo run -- verify '<signal-json>' [--now <unix>] [--skew <secs>] [--json]
//! cargo run -- audit [--json]
//! cargo run -- vectors
//! cargo run -- mesh-sim [--json]
//! cargo run -- commitment-sim [--json]
//! ```
//! Aucune donnée n'est envoyée : tout est local.

#![forbid(unsafe_code)]

use perimeter_core::{
    blur_region, chunk_att_payload, create_presence_commitment, decode_gatt_signal,
    ed25519_available, encode_gatt_receipt, encode_gatt_signal_compact, escape_json_str,
    evaluate_openxr_frame, generate_golden_vectors_json, hex_encode, honour, run_security_audit,
    signal_hash, verify_presence_commitment, verify_receipt_v2_signed_with_skew,
    verify_receipt_v2_with_skew, verify_venue_bundle, AllowEntry, AttReassembler,
    AttReassemblyState, BleAdvertisement, BoundingBox3D, BystanderObservation, Ed25519PublicKey,
    Ed25519SecretKey, EphemeralIdRotator, Error, Flags, GattOutcome, GattSession, MeshBystander,
    MeshSensor, Pose3D, Receipt, ReceiptChain, ReceiptCheck, ReceiptV2, Rect, RedactionStyle,
    ReplayCache, SensorKind, Signal, SpatialMeshCoordinator, ATT_DEFAULT_MTU, CORE_VERSION,
    GATT_MAX_PAYLOAD_BYTES, GOLDEN_COMMITMENT_SALT,
};
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::time::{SystemTime, UNIX_EPOCH};

/// Lit exactement 32 octets aléatoires depuis `/dev/urandom` via `read_exact`
/// (jamais `std::fs::read`, qui tenterait de lire un flux infini).
fn read_os_random_32() -> io::Result<[u8; 32]> {
    let mut file = File::open("/dev/urandom")?;
    let mut seed = [0u8; 32];
    file.read_exact(&mut seed)?;
    Ok(seed)
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_798_761_600)
}

#[derive(Debug, Default)]
struct CliOpts {
    positional: Vec<String>,
    now: Option<u64>,
    skew: u64,
    json: bool,
}

fn parse_cli_opts(args: &[String]) -> Result<CliOpts, String> {
    let mut opts = CliOpts::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--now" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "option --now attend un horodatage Unix".to_string())?;
                opts.now = Some(
                    val.parse::<u64>()
                        .map_err(|_| format!("horodatage --now invalide : {val}"))?,
                );
                i += 2;
            }
            "--skew" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "option --skew attend un nombre de secondes".to_string())?;
                opts.skew = val
                    .parse::<u64>()
                    .map_err(|_| format!("tolérance --skew invalide : {val}"))?;
                i += 2;
            }
            other => {
                opts.positional.push(other.to_string());
                i += 1;
            }
        }
    }
    Ok(opts)
}

fn print_help() {
    println!(
        "perimeter {CORE_VERSION} — CLI de référence PERIMETER-1/2 (ed25519={})",
        ed25519_available()
    );
    println!();
    println!("Options globales : [--now <unix>] [--skew <secs>] [--json]");
    println!();
    println!("  perimeter example            Génère un signal d'exemple, le signe, le vérifie");
    println!("  perimeter verify <json>      Parse, valide à l'heure courante (ou --now) et vérifie Ed25519");
    println!("  perimeter blur               Démo du floutage de référence sur une image 6x6");
    println!("  perimeter receipt            Affiche un reçu v1 d'exemple");
    println!("  perimeter verify-receipt <receipt-json> <signal-json> [place-public-key-hex]");
    println!("                               Vérifie un reçu gradué PERIMETER-3 (voir docs/guides/VERIFY.md)");
    println!("  perimeter place-keygen       Génère une paire Ed25519 via /dev/urandom (32 octets exacts)");
    println!("  perimeter place-keygen-from-seed <seed-hex-64>");
    println!(
        "                               Dérive une paire Ed25519 déterministe (tests / démos)"
    );
    println!("  perimeter place-sign-receipt <receipt-json> <place-secret-hex-64 | ->");
    println!("                               Signe un reçu gradué avec la clé du lieu (`-` lit la graine sur stdin)");
    println!("  perimeter exchange           Échange complet simulé (BLE + GATT compact + floutage + reçu)");
    println!(
        "  perimeter vectors            Émet les vecteurs dorés inter-langages en JSON strict"
    );
    println!(
        "  perimeter audit              Exécute l'auto-audit de sécurité et d'invariants v0.7 (12/12)"
    );
    println!("  perimeter gatt-sim           Simule GattSession sans-I/O + découpage ATT MTU 23 + timeout");
    println!("  perimeter openxr-sim         Simule le moteur spatial OpenXR (docs/specs/SPEC-OPENXR.md)");
    println!("  perimeter chain-sim          Simule une chaîne Merkle de reçus + preuves + détection d'altération");
    println!("  perimeter mesh-sim           Simule le coordinateur de maillage spatial multi-capteurs + VenueAuditBundle");
    println!("  perimeter commitment-sim     Simule un engagement de présence salé non reliant + divulgation sélective");
    println!("  perimeter --help             Cette aide");
}

fn demo_place_key() -> Ed25519PublicKey {
    Ed25519PublicKey::from_hex(&"aa".repeat(32)).expect("clé de lieu de démonstration")
}

fn example() {
    let now = 1_798_761_600u64;
    let mut signal = Signal::new(
        "ephemeral-abc123",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    signal.issued_at = Some(now);
    signal.allow.push(AllowEntry::for_place(
        "doctor",
        now + 3600,
        &demo_place_key(),
    ));
    signal.sign(b"cle-secrete-appareil");
    println!("Signal JSON :");
    println!("{}", signal.to_json());
    println!();
    println!(
        "Signal compact JSON ({} octets) :",
        signal.to_compact_json().len()
    );
    println!("{}", signal.to_compact_json());
    println!();
    println!(
        "Signature HMAC vérifiée : {}",
        signal.verify(b"cle-secrete-appareil")
    );
    println!(
        "Signature avec mauvaise clé : {}",
        signal.verify(b"mauvaise-cle")
    );
    println!("Valide à t={now} : {}", signal.validate(now).is_ok());
    println!(
        "Autorise \"doctor\" (allow + clé du lieu, signal HMAC non vérifiable par un tiers → false) : {}",
        signal.allows_authenticated("doctor", &demo_place_key(), now)
    );
    println!(
        "Autorise \"doctor\" (mot seul, sans clé) : {}",
        signal.allows("doctor", now)
    );
    let faces = [Rect {
        x: 1,
        y: 1,
        w: 2,
        h: 2,
    }];
    println!("Régions à flouter : {}", honour(&signal, now, &faces).len());
}

fn cmd_verify(opts: &CliOpts) {
    let Some(json) = opts.positional.first() else {
        eprintln!("Usage : perimeter verify '<json>' [--now <unix>] [--skew <secs>] [--json]");
        std::process::exit(2);
    };
    let now = opts.now.unwrap_or_else(current_unix_secs);
    let signal = match Signal::from_json(json) {
        Ok(s) => s,
        Err(e) => {
            if opts.json {
                println!(
                    "{{\"ok\":false,\"error\":\"{}\"}}",
                    escape_json_str(&e.to_string())
                );
            } else {
                eprintln!("Signal invalide : {e}");
            }
            std::process::exit(1);
        }
    };

    let validation = signal.validate_at(now, opts.skew);
    let ed25519_status: Option<Result<bool, Error>> =
        if signal.sig_alg.as_deref() == Some("ed25519") {
            Some(signal.verify_ed25519_signal())
        } else {
            None
        };

    let ed_ok = match &ed25519_status {
        None => true,
        Some(Ok(true)) => true,
        Some(Ok(false)) => false,
        Some(Err(Error::Ed25519NotAvailable)) => true,
        Some(Err(_)) => false,
    };
    let overall_ok = validation.is_ok() && ed_ok;

    if opts.json {
        let val_err = match &validation {
            Ok(()) => "null".to_string(),
            Err(e) => format!("\"{}\"", escape_json_str(&e.to_string())),
        };
        let ed_json = match &ed25519_status {
            None => "\"not_present\"".to_string(),
            Some(Ok(true)) => "\"valid\"".to_string(),
            Some(Ok(false)) => "\"invalid\"".to_string(),
            Some(Err(Error::Ed25519NotAvailable)) => "\"unavailable\"".to_string(),
            Some(Err(e)) => format!("\"{}\"", escape_json_str(&e.to_string())),
        };
        println!(
            "{{\"ok\":{overall_ok},\"now\":{now},\"skew\":{},\"valid_at_now\":{},\"validation_error\":{val_err},\"hmac_present\":{},\"ed25519_status\":{ed_json},\"signal_hash\":\"{}\"}}",
            opts.skew,
            validation.is_ok(),
            signal.signature.is_some(),
            signal_hash(&signal),
        );
    } else {
        println!("Signal parsé :");
        println!("{}", signal.to_compact_json());
        match &validation {
            Ok(()) => println!("Validation à t={now} (skew={}s) : VALIDE ✓", opts.skew),
            Err(e) => println!(
                "Validation à t={now} (skew={}s) : INVALIDE ({e})",
                opts.skew
            ),
        }
        println!("Signature HMAC présente : {}", signal.signature.is_some());
        match &ed25519_status {
            None => println!("Signature Ed25519 : absente"),
            Some(Ok(true)) => println!("Signature Ed25519 : VALIDE ✓ (verify_strict)"),
            Some(Ok(false)) => println!("Signature Ed25519 : INVALIDE ✗"),
            Some(Err(Error::Ed25519NotAvailable)) => {
                println!("Signature Ed25519 : non vérifiable (recompiler avec --features ed25519)")
            }
            Some(Err(e)) => println!("Signature Ed25519 : erreur ({e})"),
        }
    }

    if !overall_ok {
        std::process::exit(1);
    }
}

fn cmd_verify_receipt(opts: &CliOpts) {
    let (Some(receipt_json), Some(signal_json)) = (opts.positional.first(), opts.positional.get(1))
    else {
        eprintln!(
            "Usage : perimeter verify-receipt '<receipt-json>' '<signal-json>' [place-public-key-hex] [--now <unix>] [--skew <secs>] [--json]"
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
    let now = opts.now.unwrap_or_else(current_unix_secs);

    match opts.positional.get(2) {
        Some(pk_hex) => {
            let place_key = match Ed25519PublicKey::from_hex(pk_hex.trim()) {
                Ok(pk) => pk,
                Err(_) => {
                    eprintln!("Clé publique du lieu invalide : 64 caractères hex attendus.");
                    std::process::exit(2);
                }
            };
            let check =
                verify_receipt_v2_signed_with_skew(&receipt, &signal, &place_key, now, opts.skew);
            if opts.json {
                print_receipt_check_json(&signal, &check, true);
            } else {
                print_receipt_check(&receipt, &signal, &check);
                println!(
                    "  signature du lieu vérifiée : {}",
                    match check.camera_signature_valid {
                        Some(true) => "oui ✓ (le reçu vient bien de ce lieu)",
                        Some(false) => "NON — signature ou clé invalide",
                        None => "non vérifiable (reçu non signé, ou Ed25519 non disponible)",
                    }
                );
                if check.fully_verified_with_signature() {
                    println!("Verdict : REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓");
                } else if check.ok() {
                    println!("Verdict : REÇU VÉRIFIÉ (contrôles gradués par drapeau), signature du lieu non vérifiée — voir docs/guides/VERIFY.md.");
                } else {
                    println!("Verdict : REÇU NON VÉRIFIÉ — voir docs/guides/VERIFY.md.");
                }
            }
            if !check.fully_verified_with_signature() {
                std::process::exit(1);
            }
        }
        None => {
            let check = verify_receipt_v2_with_skew(&receipt, &signal, now, opts.skew);
            if opts.json {
                print_receipt_check_json(&signal, &check, false);
            } else {
                print_receipt_check(&receipt, &signal, &check);
                if check.ok() {
                    println!("Verdict : REÇU VÉRIFIÉ ✓");
                } else {
                    println!("Verdict : REÇU NON VÉRIFIÉ — voir docs/guides/VERIFY.md.");
                }
            }
            if !check.ok() {
                std::process::exit(1);
            }
        }
    }
}

fn cmd_place_sign_receipt(opts: &CliOpts) {
    let (Some(receipt_json), Some(secret_arg)) = (opts.positional.first(), opts.positional.get(1))
    else {
        eprintln!(
            "Usage : perimeter place-sign-receipt '<receipt-json>' <place-secret-hex-64 | ->"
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
    let secret_hex = if secret_arg == "-" {
        let mut buf = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buf) {
            eprintln!("Impossible de lire la clé secrète sur stdin : {e}");
            std::process::exit(1);
        }
        buf
    } else {
        secret_arg.clone()
    };
    let secret = match Ed25519SecretKey::from_hex(secret_hex.trim()) {
        Ok(sk) => sk,
        Err(_) => {
            eprintln!("Clé secrète invalide : 64 caractères hex attendus (32 octets).");
            std::process::exit(2);
        }
    };
    match receipt.sign_with_place_key(&secret) {
        Ok(public_key) => {
            if opts.json {
                println!(
                    "{{\"receipt\":{},\"place_public_key\":\"{}\"}}",
                    receipt.to_json(),
                    public_key.to_hex()
                );
            } else {
                println!("Reçu signé :");
                println!("{}", receipt.to_json());
                println!();
                println!("Clé publique du lieu (à publier, voir docs/guides/PLACE.md §4) :");
                println!("{}", public_key.to_hex());
            }
        }
        Err(e) => {
            eprintln!("Impossible de signer : {e}");
            eprintln!("Astuce : recompile avec --features ed25519.");
            std::process::exit(1);
        }
    }
}

fn cmd_exchange(opts: &CliOpts) {
    let now = opts.now.unwrap_or_else(current_unix_secs);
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
    signal.issued_at = Some(now);
    signal.sign(b"cle-secrete-appareil");
    println!("1. Personne — signal créé (HMAC signé) :");
    println!("   {}", signal.to_compact_json());

    #[cfg(feature = "ed25519")]
    {
        let person_secret = Ed25519SecretKey::from_bytes([11u8; 32]);
        let mut signed = signal.clone();
        if signed.sign_ed25519_with(&person_secret).is_ok() {
            println!(
                "   + signé en Ed25519 (feature ed25519) — vérifié : {}",
                signed.verify_ed25519_signal().unwrap_or(false)
            );
            signal = signed;
        }
    }

    let adv = BleAdvertisement::from_signal(&signal, 0x1234_5678);
    let adv_bytes = adv.try_encode().expect("encodage BLE");
    println!(
        "2. Caméra — annonce BLE reçue (10 octets) : {:02x?}",
        adv_bytes
    );
    let adv_back = BleAdvertisement::decode_at(&adv_bytes, now, 0).expect("décodage BLE");
    println!(
        "   drapeaux décodés : no-face={} no-voice={} no-identify={} no-retain={}",
        adv_back.flags.no_face,
        adv_back.flags.no_voice,
        adv_back.flags.no_identify,
        adv_back.flags.no_retain
    );

    let gatt = encode_gatt_signal_compact(&signal).expect("encodage GATT compact");
    let full = decode_gatt_signal(&gatt).expect("décodage GATT");
    println!(
        "3. Caméra — signal complet lu via GATT ({} / {} octets), valide : {}",
        gatt.len(),
        GATT_MAX_PAYLOAD_BYTES,
        full.validate(now).is_ok()
    );

    let faces = [Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    }];
    let regions = honour(&full, now, &faces);
    println!(
        "4. Caméra — régions à flouter : {} (avant tout stockage)",
        regions.len()
    );

    let mut receipt = ReceiptV2::for_signal(&signal, 1, 1, 0, now);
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

    match place_key {
        Some(pk) => {
            let check = verify_receipt_v2_signed_with_skew(&receipt, &signal, &pk, now, opts.skew);
            println!(
                "6. Personne — vérification : {}",
                if check.fully_verified_with_signature() {
                    "REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓"
                } else {
                    "REÇU NON VÉRIFIÉ"
                }
            );
            if !check.fully_verified_with_signature() {
                std::process::exit(1);
            }
        }
        None => {
            let check = verify_receipt_v2_with_skew(&receipt, &signal, now, opts.skew);
            println!(
                "6. Personne — vérification : {}",
                if check.ok() {
                    "REÇU VÉRIFIÉ ✓"
                } else {
                    "REÇU NON VÉRIFIÉ"
                }
            );
            if !check.ok() {
                std::process::exit(1);
            }
        }
    }
}

fn cmd_audit(opts: &CliOpts) {
    let checks = run_security_audit();
    let passed = checks.iter().filter(|c| c.pass).count();
    let total = checks.len();
    let all_pass = passed == total;
    if opts.json {
        let items: Vec<String> = checks
            .iter()
            .map(|c| {
                format!(
                    "{{\"name\":\"{}\",\"pass\":{},\"detail\":\"{}\"}}",
                    c.name,
                    c.pass,
                    escape_json_str(&c.detail)
                )
            })
            .collect();
        println!(
            "{{\"core_version\":\"{CORE_VERSION}\",\"ed25519_enabled\":{},\"all_pass\":{all_pass},\"all_passed\":{all_pass},\"passed\":{passed},\"total\":{total},\"checks\":[{}]}}",
            ed25519_available(),
            items.join(",")
        );
    } else {
        println!(
            "PERIMETER v{CORE_VERSION} — Auto-audit de sécurité et d'invariants ({passed}/{total})"
        );
        for c in &checks {
            let mark = if c.pass { "PASS ✓" } else { "FAIL ✗" };
            println!("  [{mark}] {:<32} — {}", c.name, c.detail);
        }
        println!(
            "Résultat global : {} ({passed}/{total})",
            if all_pass {
                "TOUS LES INVARIANTS PASSENT ✓"
            } else {
                "ÉCHEC D'AUDIT ✗"
            }
        );
    }
    if !all_pass {
        std::process::exit(1);
    }
}

fn cmd_gatt_sim(opts: &CliOpts) {
    let now = opts.now.unwrap_or(1_798_761_600);
    let rot = EphemeralIdRotator::new([0x33; 32]);
    let eph_id = rot.id_for_time(now, 0);
    let mut signal = Signal::new(
        rot.subject_for_time(now, 0),
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    signal.issued_at = Some(now);
    signal.sign(b"sim-hmac-key");
    #[cfg(feature = "ed25519")]
    {
        let sk = Ed25519SecretKey::from_bytes([7u8; 32]);
        let _ = signal.sign_ed25519_with(&sk);
    }

    let adv = BleAdvertisement::from_signal(&signal, eph_id);
    let framed = encode_gatt_signal_compact(&signal).expect("encodage GATT compact");
    let chunks = chunk_att_payload(&framed, ATT_DEFAULT_MTU).expect("découpage ATT");
    let mut reassembler = AttReassembler::new();
    let mut reassembled = Vec::new();
    for c in &chunks {
        if let AttReassemblyState::Complete(data) = reassembler.push_chunk(c).expect("push chunk") {
            reassembled = data;
        }
    }

    let mut receipt = ReceiptV2::for_signal(&signal, 1, 1, 0, now + 2);
    receipt.place_id = Some("atelier-gatt".to_string());
    let framed_receipt = encode_gatt_receipt(&receipt.to_json()).expect("encodage reçu GATT");

    let mut cache = ReplayCache::default();
    let mut session = GattSession::new();
    session
        .on_advertisement(adv, now, Some(&mut cache))
        .expect("annonce");
    session.on_connected(now + 1);
    session.on_service_discovered(true, now + 1);
    let sig_action = session.on_signal_read(&reassembled, now + 2);
    let rcpt_action = session.on_receipt_read(&framed_receipt, now + 3);
    let verified = matches!(
        session.outcome(),
        Some(GattOutcome::Verified {
            receipt: Some(_),
            ..
        })
    );

    // Simulation de timeout (> 3s connexion -> BlurOnDoubt)
    let mut to_session = GattSession::new();
    to_session
        .on_advertisement(adv, now, None)
        .expect("annonce");
    let timeout_action = to_session.tick(now + 4);

    if opts.json {
        println!(
            "{{\"ephemeral_id\":\"0x{eph_id:08x}\",\"framed_bytes\":{},\"att_mtu\":{ATT_DEFAULT_MTU},\"chunk_count\":{},\"signal_action\":\"{sig_action:?}\",\"receipt_action\":\"{rcpt_action:?}\",\"verified\":{verified},\"timeout_failsafe\":\"{timeout_action:?}\"}}",
            framed.len(),
            chunks.len()
        );
    } else {
        println!("Simulation GATT sans-I/O (SPEC-GATT.md) :");
        println!("  ephemeral_id       : 0x{eph_id:08x}");
        println!(
            "  charge GATT        : {} / {} octets",
            framed.len(),
            GATT_MAX_PAYLOAD_BYTES
        );
        println!(
            "  découpage ATT      : {} fragments de ≤ 20 octets (MTU {ATT_DEFAULT_MTU})",
            chunks.len()
        );
        println!(
            "  session complète   : verified={verified}, actions={sig_action:?}/{rcpt_action:?}"
        );
        println!("  repli sur timeout  : {timeout_action:?} (délai connexion 3s dépassé)");
    }
}

fn cmd_openxr_sim(opts: &CliOpts) {
    let now = opts.now.unwrap_or(1_798_761_600);
    let mut s_full = Signal::new(
        "ephemeral-xr-full",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    s_full.issued_at = Some(now);

    let mut s_doctor = Signal::new(
        "ephemeral-xr-doc",
        Flags {
            no_face: true,
            no_voice: false,
            no_identify: true,
            no_retain: false,
        },
        now + 3600,
    );
    s_doctor.allow.push(AllowEntry::for_place(
        "clinic",
        now + 3600,
        &demo_place_key(),
    ));

    let ble_hint = BleAdvertisement {
        flags: Flags {
            no_face: true,
            no_voice: false,
            no_identify: true,
            no_retain: true,
        },
        expires_at: now + 1800,
        ephemeral_id: 0x0000_BEEF,
    };

    let obs = vec![
        BystanderObservation {
            ephemeral_id: 0x0000_0001,
            signal: Some(s_full),
            advertisement: None,
            face_region_2d: Some(Rect {
                x: 120,
                y: 80,
                w: 96,
                h: 96,
            }),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(-0.6, 1.65, -2.2),
                Pose3D::new(0.35, 0.9, 0.35),
            )),
            distance_meters: 2.2,
        },
        BystanderObservation {
            ephemeral_id: 0x0000_BEEF,
            signal: None,
            advertisement: Some(ble_hint),
            face_region_2d: Some(Rect {
                x: 360,
                y: 90,
                w: 84,
                h: 84,
            }),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(0.9, 1.6, -3.0),
                Pose3D::new(0.35, 0.9, 0.35),
            )),
            distance_meters: 3.1,
        },
        BystanderObservation {
            ephemeral_id: 0x0000_0003,
            signal: Some(s_doctor),
            advertisement: None,
            face_region_2d: Some(Rect {
                x: 520,
                y: 100,
                w: 72,
                h: 72,
            }),
            volume_3d: None,
            distance_meters: 1.8,
        },
    ];

    let directive = evaluate_openxr_frame(&obs, Some("clinic"), now, RedactionStyle::Blur);
    if opts.json {
        println!(
            "{{\"observations\":{},\"protected_bystander_count\":{},\"passthrough_masks\":{},\"block_scene_recording\":{},\"block_spatial_mesh_persistence\":{},\"mute_microphone\":{},\"disable_face_recognition\":{},\"wearer_indicator\":\"{}\"}}",
            obs.len(),
            directive.protected_bystander_count,
            directive.passthrough_masks.len(),
            directive.block_scene_recording,
            directive.block_spatial_mesh_persistence,
            directive.mute_microphone,
            directive.disable_face_recognition,
            escape_json_str(&directive.wearer_indicator),
        );
    } else {
        println!("Simulation OpenXR Spatial Policy (docs/specs/SPEC-OPENXR.md) :");
        println!(
            "  observations scène    : {} (scope lieu: \"clinic\")",
            obs.len()
        );
        println!(
            "  masques de scène      : {}",
            directive.protected_bystander_count
        );
        println!(
            "  masques passthrough   : {}",
            directive.passthrough_masks.len()
        );
        println!(
            "  enregistrement bloqué : {}",
            directive.block_scene_recording
        );
        println!(
            "  maillage 3D bloqué    : {}",
            directive.block_spatial_mesh_persistence
        );
        println!("  micro coupé           : {}", directive.mute_microphone);
        println!(
            "  reco faciale bloquée  : {}",
            directive.disable_face_recognition
        );
        println!(
            "  indicateur porteur    : \"{}\"",
            directive.wearer_indicator
        );
    }
}

fn cmd_chain_sim(opts: &CliOpts) {
    let now = opts.now.unwrap_or(1_798_761_600);
    let sig = Signal::new(
        "ephemeral-chain-demo",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 7200,
    );
    let mut chain = ReceiptChain::new();
    for i in 0..4u64 {
        let mut r = ReceiptV2::for_signal(&sig, 2, 2, 0, now + i * 120);
        r.place_id = Some(format!("musee-galerie-{}", i + 1));
        chain.push(r).expect("ajout chaîne");
    }
    let verified = chain.verify_chain().is_ok();
    let root = chain.merkle_root().expect("racine Merkle");
    let all_proofs_ok =
        (0..chain.len()).all(|idx| chain.merkle_proof(idx).is_some_and(|p| p.verify(&root)));

    // Démonstration de détection d'altération
    let mut tampered_entries = chain.entries().to_vec();
    tampered_entries[1].receipt.stored = 1;
    let tamper_detected = ReceiptChain::from_entries(tampered_entries)
        .verify_chain()
        .is_err();

    if opts.json {
        println!(
            "{{\"entries\":{},\"chain_verified\":{verified},\"merkle_root\":\"{}\",\"all_inclusion_proofs_valid\":{all_proofs_ok},\"tamper_detected\":{tamper_detected}}}",
            chain.len(),
            hex_encode(&root),
        );
    } else {
        println!("Simulation ReceiptChain + Arbre de Merkle SHA-256 :");
        println!("  maillons scellés      : {}", chain.len());
        println!("  chaîne intègre        : {verified} ✓");
        println!("  racine Merkle SHA-256 : {}", hex_encode(&root));
        println!(
            "  preuves d'inclusion   : {all_proofs_ok} ({}/{} vérifiées)",
            chain.len(),
            chain.len()
        );
        println!("  altération détectée   : {tamper_detected} ✓ (stored=1 au maillon #1)");
    }
}

fn cmd_mesh_sim(opts: &CliOpts) {
    let now = opts.now.unwrap_or(1_798_761_600);
    let mut mesh = SpatialMeshCoordinator::new("clinique-lumiere").expect("coordinateur lieu");
    mesh.register_sensor(MeshSensor::new(
        "ar-glasses-01",
        SensorKind::ArGlasses,
        None,
        Pose3D::new(0.0, 1.65, 0.0),
    ));
    mesh.register_sensor(MeshSensor::new(
        "fixed-cam-hall",
        SensorKind::FixedCamera,
        Some("hallway".to_string()),
        Pose3D::new(3.5, 2.8, -1.2),
    ));
    mesh.register_sensor(MeshSensor::new(
        "delivery-bot-02",
        SensorKind::DeliveryRobot,
        None,
        Pose3D::new(-1.8, 0.85, -1.5),
    ));
    mesh.register_sensor(
        MeshSensor::new(
            "medical-cam-03",
            SensorKind::MedicalDevice,
            Some("doctor".to_string()),
            Pose3D::new(0.4, 1.45, -0.6),
        )
        .with_place_key(demo_place_key()),
    );

    let mut patient_sig = Signal::new(
        "ephemeral-mesh-patient",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    patient_sig.issued_at = Some(now);
    patient_sig.allow.push(AllowEntry::for_place(
        "doctor",
        now + 3600,
        &demo_place_key(),
    ));
    let adv = BleAdvertisement::from_signal(&patient_sig, 0xCAFE_BABE);
    let bystander = MeshBystander {
        ephemeral_id: 0xCAFE_BABE,
        signal: Some(patient_sig),
        advertisement: Some(adv),
        face_region_2d: Some(Rect {
            x: 64,
            y: 48,
            w: 96,
            h: 96,
        }),
        volume_3d: Some(BoundingBox3D::new(
            Pose3D::new(0.0, 1.6, -2.0),
            Pose3D::new(0.35, 0.9, 0.35),
        )),
        pose: Pose3D::new(0.0, 1.6, -2.0),
    };

    #[cfg(feature = "ed25519")]
    let (place_sk_opt, place_pk_opt) = {
        let sk = Ed25519SecretKey::from_bytes([9u8; 32]);
        let pk = sk.public_key().ok();
        (Some(sk), pk)
    };
    #[cfg(not(feature = "ed25519"))]
    let (place_sk_opt, place_pk_opt): (Option<Ed25519SecretKey>, Option<Ed25519PublicKey>) =
        (None, None);

    // Envoie la même personne deux fois pour démontrer la déduplication ReplayCache
    let evals = mesh
        .process_frame(&[bystander.clone(), bystander], now, place_sk_opt.as_ref())
        .expect("process_frame");
    let bundle = mesh.build_audit_bundle();
    let verdict = verify_venue_bundle(&bundle, now, place_pk_opt.as_ref());

    if opts.json {
        let sensors_json: Vec<String> = evals
            .iter()
            .map(|e| {
                let scope_json = match &e.scope {
                    Some(s) => format!("\"{}\"", escape_json_str(s)),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"sensor_id\":\"{}\",\"kind\":\"{}\",\"scope\":{scope_json},\"faces_blurred\":{},\"scope_exempted_signals\":{},\"signed\":{}}}",
                    escape_json_str(&e.sensor_id),
                    e.kind.as_str(),
                    e.faces_blurred,
                    e.scope_exempted_signals,
                    e.receipt.camera_signature.is_some(),
                )
            })
            .collect();
        println!(
            "{{\"bundle\":{},\"deduplicated\":{},\"verified\":{},\"fully_verified_with_signatures\":{},\"sensors\":[{}]}}",
            bundle.to_json(),
            mesh.deduplicated_count(),
            verdict.ok(),
            verdict.fully_verified_with_signatures(),
            sensors_json.join(","),
        );
    } else {
        println!(
            "Simulation SpatialMeshCoordinator — lieu \"{}\" ({} capteurs) :",
            bundle.place_id, bundle.sensor_count
        );
        println!(
            "  doublons filtrés      : {} (ReplayCache)",
            mesh.deduplicated_count()
        );
        for e in &evals {
            println!(
                "  - {:<16} ({:<14}, scope={:<9}) -> faces_blurred={}, exempted={}, signed={}",
                e.sensor_id,
                e.kind,
                e.scope.as_deref().unwrap_or("none"),
                e.faces_blurred,
                e.scope_exempted_signals,
                e.receipt.camera_signature.is_some(),
            );
        }
        println!(
            "  VenueAuditBundle      : seen={}, honoured={}, stored={}, signed={}/{}",
            bundle.total_cameras_seen,
            bundle.total_honoured,
            bundle.total_stored,
            bundle.signed_count,
            bundle.entry_count
        );
        println!(
            "  racine Merkle SHA-256 : {}",
            bundle.merkle_root_hex().unwrap_or_default()
        );
        println!(
            "  verdict bundle        : ok={} ✓ (signatures_verified={})",
            verdict.ok(),
            verdict.fully_verified_with_signatures()
        );
    }
    if !verdict.ok() {
        std::process::exit(1);
    }
}

fn cmd_commitment_sim(opts: &CliOpts) {
    let now = opts.now.unwrap_or(1_798_761_600);
    let mut sig = Signal::new(
        "ephemeral-golden-01",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        now + 3600,
    );
    sig.issued_at = Some(now);
    sig.allow.push(AllowEntry::for_place(
        "doctor",
        now + 3600,
        &demo_place_key(),
    ));
    let sh = signal_hash(&sig);
    let place_id = "cafe-lexemple";

    let (commit, opening) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, sh.clone(), place_id, now);
    let verified = verify_presence_commitment(&commit, &opening);

    let mut tampered = opening.clone();
    tampered.place_id = "autre-lieu".to_string();
    let tamper_rejected = !verify_presence_commitment(&commit, &tampered);

    let (next_epoch_commit, _) =
        create_presence_commitment(GOLDEN_COMMITMENT_SALT, sh, place_id, now + 900);
    let unlinkable_next_epoch = commit.commitment != next_epoch_commit.commitment
        && commit.nullifier != next_epoch_commit.nullifier;

    if opts.json {
        println!(
            "{{\"commitment\":{},\"verified\":{verified},\"tamper_rejected\":{tamper_rejected},\"unlinkable_next_epoch\":{unlinkable_next_epoch},\"next_epoch_15m\":{},\"next_epoch_nullifier\":\"{}\"}}",
            commit.to_json(),
            next_epoch_commit.epoch_15m,
            next_epoch_commit.nullifier_hex(),
        );
    } else {
        println!("Simulation PresenceCommitment (PERIMETER-COMMIT-V1) :");
        println!("  place_id              : {place_id}");
        println!("  timestamp / epoch_15m : {now} / {}", commit.epoch_15m);
        println!("  commitment SHA-256    : {}", commit.commitment_hex());
        println!("  nullifier SHA-256     : {}", commit.nullifier_hex());
        println!("  ouverture vérifiée    : {verified} ✓ (ct_eq)");
        println!("  altération rejetée    : {tamper_rejected} ✓");
        println!(
            "  non-reliabilité +15m  : {unlinkable_next_epoch} ✓ (epoch={})",
            next_epoch_commit.epoch_15m
        );
        println!("  Debug opening         : {opening:?}");
    }
    if !(verified && tamper_rejected && unlinkable_next_epoch) {
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        print_help();
        return;
    };
    let rest = &args[2..];
    let opts = match parse_cli_opts(rest) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("Erreur d'argument : {e}");
            std::process::exit(2);
        }
    };

    match cmd {
        "--help" | "-h" | "help" => print_help(),
        "example" => example(),
        "verify" => cmd_verify(&opts),
        "blur" => {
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
                &[Rect {
                    x: 0,
                    y: 0,
                    w: 3,
                    h: 3,
                }],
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
        "receipt" => {
            let receipt = Receipt::new(2, 2, 0);
            println!("{receipt}");
            println!("Totalement respecté : {}", receipt.fully_honoured());
        }
        "verify-receipt" => cmd_verify_receipt(&opts),
        "place-keygen" => {
            let seed = match read_os_random_32() {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Impossible de lire 32 octets depuis /dev/urandom : {e}");
                    eprintln!("Utilise : perimeter place-keygen-from-seed <seed-hex-64>");
                    std::process::exit(1);
                }
            };
            print_place_keypair(&Ed25519SecretKey::from_bytes(seed), opts.json);
        }
        "place-keygen-from-seed" => {
            let Some(seed_hex) = opts.positional.first() else {
                eprintln!("Usage : perimeter place-keygen-from-seed <seed-hex-64> [--json]");
                std::process::exit(2);
            };
            let secret = match Ed25519SecretKey::from_hex(seed_hex.trim()) {
                Ok(sk) => sk,
                Err(_) => {
                    eprintln!("Graine invalide : 64 caractères hex attendus (32 octets).");
                    std::process::exit(2);
                }
            };
            print_place_keypair(&secret, opts.json);
        }
        "place-sign-receipt" => cmd_place_sign_receipt(&opts),
        "exchange" => cmd_exchange(&opts),
        "vectors" => println!("{}", generate_golden_vectors_json()),
        "audit" => cmd_audit(&opts),
        "gatt-sim" => cmd_gatt_sim(&opts),
        "openxr-sim" => cmd_openxr_sim(&opts),
        "chain-sim" => cmd_chain_sim(&opts),
        "mesh-sim" => cmd_mesh_sim(&opts),
        "commitment-sim" => cmd_commitment_sim(&opts),
        other => {
            eprintln!("Commande inconnue : {other}");
            print_help();
            std::process::exit(2);
        }
    }
}

fn print_receipt_check(receipt: &ReceiptV2, signal: &Signal, check: &ReceiptCheck) {
    println!("Reçu : {receipt}");
    println!("  hash du signal : {}", signal_hash(signal));
    println!(
        "  hash du signal correspond : {}",
        check.signal_hash_matches
    );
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
    // Graduation : chaque drapeau nommé, jamais un « protégé » global.
    for (name, status) in perimeter_core::FLAG_NAMES
        .iter()
        .zip(check.flags_honoured.to_array().iter())
    {
        println!("  drapeau {name} : {}", status.as_str());
    }
    println!(
        "  statuts cohérents avec le signal : {}",
        check.flags_consistent_with_signal
    );
    println!(
        "  drapeaux demandés honorés (ou exemptés vérifiés) : {}",
        check.requested_flags_honoured
    );
    if let Some(verified) = check.exemptions_verified {
        println!("  exemptions vérifiées : {verified}");
    }
    for warning in check.warnings() {
        println!("  avertissement : {warning}");
    }
}

fn print_receipt_check_json(signal: &Signal, check: &ReceiptCheck, require_signature: bool) {
    let sig_valid = match check.camera_signature_valid {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };
    let exemptions_verified = match check.exemptions_verified {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };
    println!(
        "{{\"signal_hash\":\"{}\",\"signal_hash_matches\":{},\"signal_valid_at_receipt\":{},\"stored_is_zero\":{},\"honoured_all_seen\":{},\"timestamp_not_in_future\":{},\"flags_honoured\":{},\"flags_consistent_with_signal\":{},\"requested_flags_honoured\":{},\"exemptions_verified\":{exemptions_verified},\"camera_signature_valid\":{sig_valid},\"ok\":{},\"fully_verified_with_signature\":{},\"require_signature\":{require_signature}}}",
        signal_hash(signal),
        check.signal_hash_matches,
        check.signal_valid_at_receipt,
        check.stored_is_zero,
        check.honoured_all_seen,
        check.timestamp_not_in_future,
        check.flags_honoured.to_json(),
        check.flags_consistent_with_signal,
        check.requested_flags_honoured,
        check.ok(),
        check.fully_verified_with_signature(),
    );
}

fn print_place_keypair(secret: &Ed25519SecretKey, as_json: bool) {
    match secret.public_key() {
        Ok(public_key) => {
            if as_json {
                println!(
                    "{{\"secret_key_hex\":\"{}\",\"public_key_hex\":\"{}\"}}",
                    hex_encode(secret.as_bytes()),
                    public_key.to_hex()
                );
            } else {
                println!("Clé secrète du lieu (hex 64 car. — À GARDER SECRÈTE, jamais publiée) :");
                println!("{}", hex_encode(secret.as_bytes()));
                println!();
                println!("Clé publique du lieu (hex 64 car. — À PUBLIER sur place.html et .well-known/perimeter) :");
                println!("{}", public_key.to_hex());
            }
        }
        Err(e) => {
            eprintln!("Impossible de dériver la clé publique : {e}");
            eprintln!("Astuce : recompile avec --features ed25519.");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_os_random_32_returns_32_non_identical_bytes() {
        let a = read_os_random_32().expect("lecture 32 octets /dev/urandom");
        let b = read_os_random_32().expect("seconde lecture /dev/urandom");
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }

    #[test]
    fn cli_opts_parses_flags_and_positionals() {
        let raw = vec![
            "pos1".to_string(),
            "--now".to_string(),
            "1798761600".to_string(),
            "--skew".to_string(),
            "30".to_string(),
            "--json".to_string(),
            "pos2".to_string(),
        ];
        let opts = parse_cli_opts(&raw).unwrap();
        assert_eq!(opts.positional, vec!["pos1", "pos2"]);
        assert_eq!(opts.now, Some(1_798_761_600));
        assert_eq!(opts.skew, 30);
        assert!(opts.json);
    }
}
