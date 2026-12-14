# Fuzzing PERIMETER (issue #9)

## État honnête

`cargo-fuzz` (libFuzzer) exige un toolchain **nightly**, absent de la
machine de référence (stable uniquement, vérifié 2026-12-14 :
`cargo fuzz` → « no such command »). À la place, un **harnais
déterministe rejouable** tourne dans la suite de tests normale, sans
dépendance ajoutée :

- `crates/perimeter-core/tests/fuzz_replay.rs` — PRNG seedé
  (xorshift64*, graine fixe), corpus de graines valides (signal JSON,
  signal compact, reçu, charge GATT, annonce BLE, JSON hostiles)
  mutées : flips d'octets, troncatures, insertions, duplications de
  tranches (doublons de clés), octets « intéressants ».
- Cibles : parseur JSON strict, `Signal::from_json`,
  `ReceiptV2::from_json`, décodage BLE (brut + fenêtre bornée),
  décodage GATT signal/reçu, réassemblage ATT par fragments
  aléatoires, injectivité de la canonique v3 sur signaux générés.
- Invariants : jamais de panic ; toute entrée acceptée se
  re-sérialise et se re-parse à l'identique ; aucune exemption
  `allow` sans signature Ed25519 vérifiée ; deux signaux différents
  n'ont jamais la même canonique v3.

## Rejouer / amplifier

```sh
cargo test -p perimeter-core --test fuzz_replay            # 20 000 itérations
PERIMETER_FUZZ_ITERS=200000 cargo test -p perimeter-core \
  --test fuzz_replay --release                             # campagne longue
```

Un échec imprime `seed + iter + input` : la même graine rejoue le cas
exactement. Tout crash trouvé doit être minimisé et ajouté comme test
de régression dans `crates/perimeter-core/tests/attack_pass.rs`
(ou signalé via `SECURITY.md` si sensible).

Côté JS, les différentiels de parseur connus (profondeur, doublon de
clé via `\uXXXX`, entier géant, taille) sont couverts par des tests
déterministes dans `sdk-web/test/sdk.test.mjs` (« Attack: parser
differentials »).

## Ce qui reste à faire (contribution bienvenue)

- Cibles `cargo-fuzz` natives sous nightly (mêmes entrées/invariants),
  campagne ≥ 60 s/cible, corpus persistant versionné.
- Fuzzing différentiel Rust ↔ JS sur le même corpus muté.
