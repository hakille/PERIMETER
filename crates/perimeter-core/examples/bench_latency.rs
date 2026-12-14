//! Mesure locale du coût CPU du chemin « annonce → décision » (issue #16).
//!
//! Ce que ceci mesure : décodage BLE, parse JSON strict + validation,
//! canonique v3 + SHA-256, vérification HMAC, vérification Ed25519
//! (feature `ed25519`), décision de politique. Ce que ceci ne mesure
//! PAS : scan BLE, connexion GATT, pipeline caméra — aucun matériel
//! réel ici, donc aucun budget bout-en-bout n'est revendiqué.
//!
//! Lancer : `cargo run --release -p perimeter-core --example bench_latency`
//!          `cargo run --release -p perimeter-core --features ed25519 --example bench_latency`

use perimeter_core::{
    honour, signal_hash, AllowEntry, BleAdvertisement, Ed25519PublicKey, Flags, PolicyEngine, Rect,
    Signal,
};
use std::hint::black_box;
use std::time::Instant;

const NOW: u64 = 1_798_761_600;
const ITERS: u32 = 5_000;
const BATCHES: usize = 5;

fn bench<F: FnMut()>(name: &str, f: F) {
    bench_n(name, ITERS, f);
}

fn bench_n<F: FnMut()>(name: &str, iters: u32, mut f: F) {
    // Échauffement puis médiane de lots (ns/op).
    for _ in 0..200 {
        f();
    }
    let mut samples: Vec<f64> = Vec::with_capacity(BATCHES);
    for _ in 0..BATCHES {
        let start = Instant::now();
        for _ in 0..iters {
            f();
        }
        samples.push(start.elapsed().as_nanos() as f64 / f64::from(iters));
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = samples[BATCHES / 2];
    println!(
        "{name:<44} {median:>10.0} ns/op  ({:.2} µs)",
        median / 1000.0
    );
}

fn main() {
    let mut signal = Signal::new_at(
        "ephemeral-bench-0123456789abcdef",
        Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        },
        NOW,
        NOW + 900,
    );
    let place = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
    signal
        .allow
        .push(AllowEntry::for_place("doctor", NOW + 900, &place));
    signal.sign(b"bench-device-key");
    let json = signal.to_compact_json();
    let adv_bytes = BleAdvertisement::from_signal(&signal, 0x1234_5678)
        .try_encode()
        .unwrap();
    let faces = [Rect {
        x: 0,
        y: 0,
        w: 64,
        h: 64,
    }; 4];
    let engine = PolicyEngine::new(Some("doctor".to_string())).with_place_key(place);

    println!("PERIMETER bench_latency — {ITERS} itérations/lot, médiane de {BATCHES} lots");
    println!("signal JSON compact : {} octets", json.len());

    bench("BLE decode_at (10 octets, fenêtre bornée)", || {
        black_box(BleAdvertisement::decode_at(black_box(&adv_bytes), NOW, 0).unwrap());
    });
    bench("Signal::from_json (parse strict + structure)", || {
        black_box(Signal::from_json(black_box(&json)).unwrap());
    });
    bench("parse + validate_at", || {
        let s = Signal::from_json(black_box(&json)).unwrap();
        s.validate_at(NOW, 120).unwrap();
        black_box(());
    });
    bench("canonical_v3 + signal_hash (SHA-256)", || {
        black_box(signal_hash(black_box(&signal)));
    });
    bench("HMAC-SHA-256 verify (canonique v3)", || {
        black_box(signal.verify(black_box(b"bench-device-key")));
    });
    bench("honour (mode scène, 4 visages)", || {
        black_box(honour(black_box(&signal), NOW, black_box(&faces)));
    });
    bench("PolicyEngine::evaluate (1 signal, allow)", || {
        black_box(engine.evaluate(std::slice::from_ref(black_box(&signal)), NOW));
    });

    #[cfg(feature = "ed25519")]
    {
        use perimeter_core::Ed25519SecretKey;
        let mut signed = signal.clone();
        signed.signature = None;
        signed
            .sign_ed25519_with(&Ed25519SecretKey::from_bytes([7u8; 32]))
            .unwrap();
        bench_n("Ed25519 verify_strict (canonique v3)", 500, || {
            black_box(signed.verify_ed25519_signal().unwrap());
        });
        let signed_json = signed.to_compact_json();
        println!(
            "signal signé Ed25519 JSON compact : {} octets",
            signed_json.len()
        );
        bench_n("parse + validate + Ed25519 verify", 500, || {
            let s = Signal::from_json(black_box(&signed_json)).unwrap();
            s.validate_at(NOW, 120).unwrap();
            black_box(s.verify_ed25519_signal().unwrap());
        });
    }
    #[cfg(not(feature = "ed25519"))]
    println!("Ed25519 : non mesuré (relancer avec --features ed25519)");
}
