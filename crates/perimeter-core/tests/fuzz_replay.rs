//! Fuzzing rejouable du parseur et des codecs (issue #9).
//!
//! `cargo-fuzz` exige nightly + libFuzzer, absents de cette machine
//! (stable uniquement) : ce harnais déterministe est le substitut
//! rejouable ici — PRNG seedé (xorshift64*), corpus de graines valides
//! mutées (troncatures, flips d'octets, insertions, doublons de clés,
//! nombres géants…), invariants vérifiés sur chaque entrée :
//! - jamais de panic, quelle que soit l'entrée ;
//! - toute entrée acceptée se re-sérialise et se re-parse à l'identique
//!   (signal/reçu) ;
//! - deux signaux aux champs différents n'ont jamais la même canonique v3.
//!
//! Rejouer : `cargo test -p perimeter-core --test fuzz_replay`
//! Amplifier : `PERIMETER_FUZZ_ITERS=200000 cargo test -p perimeter-core
//! --test fuzz_replay --release`
//! Un échec imprime graine + itération : la même graine rejoue le cas.

use perimeter_core::{
    decode_gatt_receipt, decode_gatt_signal, encode_gatt_signal_compact, parse_json, signal_hash,
    AllowEntry, AttReassembler, BleAdvertisement, Ed25519PublicKey, Flags, ReceiptV2, Signal,
};

const NOW: u64 = 1_798_761_600;
const SEED: u64 = 0x5045_5249_4D45_5445; // "PERIMETE"

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n.max(1) as u64)) as usize
    }
}

fn iterations() -> usize {
    std::env::var("PERIMETER_FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000)
}

fn seed_signal() -> Signal {
    let mut s = Signal::new_at(
        "ephemeral-fuzz-seed",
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
    s.allow
        .push(AllowEntry::for_place("doctor", NOW + 900, &place));
    s.sign(b"fuzz-seed-key");
    s
}

fn corpus() -> Vec<Vec<u8>> {
    let s = seed_signal();
    let receipt = ReceiptV2::new(2, 2, 0, NOW + 1, signal_hash(&s));
    let adv = BleAdvertisement::from_signal(&s, 0x1234_5678);
    vec![
        s.to_json().into_bytes(),
        s.to_compact_json().into_bytes(),
        receipt.to_json().into_bytes(),
        encode_gatt_signal_compact(&s).unwrap(),
        adv.try_encode().unwrap().to_vec(),
        br#"{"a":1,"a":2}"#.to_vec(),
        br#"{"x":"\ud800","y":[1e999,01,-0,1.5e-9]}"#.to_vec(),
        b"[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[".to_vec(),
        br#"{"version":"PERIMETER-1","subject":"x","flags":{"no-face":true,"no-gait":1},"issued_at":1798761600,"expires_at":1798762500}"#.to_vec(),
    ]
}

/// Mutations classiques : flip, troncature, insertion, duplication de
/// tranche, remplacement par un octet « intéressant » JSON/BLE.
fn mutate(rng: &mut Rng, input: &[u8]) -> Vec<u8> {
    let mut out = input.to_vec();
    let rounds = 1 + rng.below(4);
    const INTERESTING: &[u8] = b"{}\",:[]0123456789.eE+-truefalsn\\| \x00\xff";
    for _ in 0..rounds {
        if out.is_empty() {
            out.push(INTERESTING[rng.below(INTERESTING.len())]);
            continue;
        }
        match rng.below(6) {
            0 => {
                let i = rng.below(out.len());
                out[i] ^= 1 << rng.below(8);
            }
            1 => {
                let i = rng.below(out.len());
                out[i] = INTERESTING[rng.below(INTERESTING.len())];
            }
            2 => {
                let keep = rng.below(out.len());
                out.truncate(keep);
            }
            3 => {
                let i = rng.below(out.len() + 1);
                out.insert(i, INTERESTING[rng.below(INTERESTING.len())]);
            }
            4 => {
                // Duplication de tranche (doublons de clés, répétitions).
                let start = rng.below(out.len());
                let len = 1 + rng.below((out.len() - start).min(32));
                let chunk: Vec<u8> = out[start..start + len].to_vec();
                let at = rng.below(out.len() + 1);
                for (j, b) in chunk.into_iter().enumerate() {
                    out.insert(at + j, b);
                }
            }
            _ => {
                let i = rng.below(out.len());
                out.remove(i);
            }
        }
        if out.len() > 4096 {
            out.truncate(4096);
        }
    }
    out
}

#[test]
fn fuzz_parser_and_codecs_never_panic_and_round_trip() {
    let corpus = corpus();
    let mut rng = Rng(SEED);
    let iters = iterations();
    let mut accepted_signals = 0usize;
    for iter in 0..iters {
        let seed = &corpus[rng.below(corpus.len())];
        let mutated = mutate(&mut rng, seed);
        let ctx = format!("seed={SEED:#x} iter={iter} input={mutated:?}");

        // BLE : décodage brut + borné, jamais de panic.
        let _ = BleAdvertisement::decode(&mutated);
        let _ = BleAdvertisement::decode_at(&mutated, NOW, 120);

        // GATT : signal, reçu, réassemblage par fragments aléatoires.
        if let Ok(sig) = decode_gatt_signal(&mutated) {
            accepted_signals += 1;
            let reparsed = Signal::from_json(&sig.to_compact_json())
                .unwrap_or_else(|e| panic!("round-trip signal cassé ({ctx}): {e}"));
            assert_eq!(reparsed, sig, "round-trip signal divergent ({ctx})");
        }
        let _ = decode_gatt_receipt(&mutated);
        let mut reassembler = AttReassembler::new();
        let mut offset = 0;
        while offset < mutated.len() {
            let step = 1 + rng.below(20);
            let end = (offset + step).min(mutated.len());
            if reassembler.push_chunk(&mutated[offset..end]).is_err() {
                break;
            }
            offset = end;
        }

        // JSON / signal / reçu sur l'entrée texte (UTF-8 lossy : le parseur
        // reçoit des &str en production, bornés par les transports).
        let text = String::from_utf8_lossy(&mutated);
        let _ = parse_json(&text);
        if let Ok(sig) = Signal::from_json(&text) {
            accepted_signals += 1;
            assert!(
                sig.validate_structure().is_ok() || sig.validate(NOW).is_err(),
                "{ctx}"
            );
            let reparsed = Signal::from_json(&sig.to_json())
                .unwrap_or_else(|e| panic!("round-trip JSON cassé ({ctx}): {e}"));
            assert_eq!(reparsed, sig, "round-trip JSON divergent ({ctx})");
            // Un signal accepté ne lève jamais rien sans signature vérifiée.
            let place = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
            if !matches!(sig.verify_ed25519_signal(), Ok(true)) {
                assert!(
                    !sig.allows_authenticated("doctor", &place, NOW),
                    "exemption sans signature vérifiée ({ctx})"
                );
            }
        }
        if let Ok(receipt) = ReceiptV2::from_json(&text) {
            let reparsed = ReceiptV2::from_json(&receipt.to_json())
                .unwrap_or_else(|e| panic!("round-trip reçu cassé ({ctx}): {e}"));
            assert_eq!(reparsed, receipt, "round-trip reçu divergent ({ctx})");
        }
    }
    // Le corpus muté doit produire quelques signaux acceptés, sinon le
    // harnais ne teste que des rejets.
    assert!(
        accepted_signals > 0,
        "aucun signal accepté en {iters} itérations"
    );
}

#[test]
fn fuzz_canonical_v3_is_injective_on_generated_signals() {
    let mut rng = Rng(SEED ^ 0xA5A5);
    let mut seen: Vec<(Vec<u8>, Signal)> = Vec::new();
    for i in 0..2_000 {
        let mut s = Signal::new_at(
            format!("ephemeral-{:08x}", rng.next() as u32),
            Flags {
                no_face: rng.next().is_multiple_of(2),
                no_voice: rng.next().is_multiple_of(2),
                no_identify: rng.next().is_multiple_of(2),
                no_retain: rng.next().is_multiple_of(2),
            },
            NOW,
            NOW + 1 + (rng.next() % 3600),
        );
        for _ in 0..rng.below(3) {
            s.allow.push(AllowEntry::new(
                format!("scope-{}", rng.below(5)),
                NOW + 1 + (rng.next() % 900),
            ));
        }
        // Dédupliquer les allow pour rester dans le domaine valide.
        s.allow
            .sort_by(|a, b| a.scope.cmp(&b.scope).then(a.until.cmp(&b.until)));
        s.allow.dedup();
        let canon = s.canonical_v3();
        for (prev_canon, prev) in &seen {
            if *prev_canon == canon {
                assert_eq!(*prev, s, "collision canonique v3 à l'itération {i}");
            }
        }
        seen.push((canon, s));
    }
}
