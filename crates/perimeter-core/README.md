# perimeter-core — cœur de référence PERIMETER-1/2 (v0.7.0)

Crate Rust **zéro dépendance externe par défaut** (`unsafe_code = "forbid"`).
Elle implémente la partie vérifiable des spécifications
[`PERIMETER-1`](../../docs/specs/SPEC.md),
[`PERIMETER-2`](../../docs/specs/SPEC-V2.md),
[`SPEC-GATT`](../../docs/specs/SPEC-GATT.md) et
[`SPEC-OPENXR`](../../docs/specs/SPEC-OPENXR.md).

## Architecture modulaire (v0.7.0)

| Module | Rôle |
|---|---|
| `src/error.rs` | Erreurs typées (`Error`, `Result`) couvrant JSON, crypto, BLE, GATT, rejeu et intégrité de chaîne. |
| `src/json.rs` | Parser & sérialiseur JSON RFC 8259 strict zéro dépendance (profondeur max 32, rejet des clés dupliquées, `\uXXXX` + surrogates, échappement complet `0x00..=0x1F`). |
| `src/crypto.rs` | `Sha256` streaming, `hmac_sha256` (RFC 4231), `hkdf_sha256` (RFC 5869), `ct_eq` (`black_box`), `Ed25519SecretKey` non-`Copy` zéroïsée sur `Drop` et `Debug` masqué, `verify_strict` (feature `ed25519`), `KeyRotation` & `KeyRing` (passation signée). |
| `src/signal.rs` | `Signal`, `Flags`, `AllowEntry`, règle d'or sur drapeaux inconnus, anti-injection de délimiteurs, `canonical_v3` préfixé par longueur, `to_compact_json()`, `Signal::merge()`. |
| `src/ble.rs` | `BleAdvertisement` (10 octets, encodage vérifié `try_encode`, `decode_at`), `EphemeralIdRotator` (HKDF 15 min), `ReplayCache` borné zéroïsé sur `Drop`. |
| `src/gatt.rs` | Framing GATT 770 octets, découpage/réassemblage ATT MTU 23 (`chunk_att_payload` / `AttReassembler`), machine à états sans-I/O `GattSession` (timeouts 3 s / 2 s / 5 s, repli `FailSafeAction::BlurOnDoubt`). |
| `src/receipt.rs` | `Receipt`, reçu gradué par drapeau `PERIMETER-3` (`ReceiptV2`, `FlagsHonoured`, `u32::try_from` strict), vérification locale et signée par drapeau (`verify_receipt_v2_signed`, canonique v4), et chaîne d'audit liée par hachage + arbre de Merkle SHA-256 (`ReceiptChain`, `MerkleProof`). |
| `src/policy.rs` | `honour`, `honour_with_scope`, `PolicyEngine` multi-signaux, moteur spatial OpenXR (`evaluate_openxr_frame`) et redaction pixel sécurisée (`blur_region`, `pixelate_region`, `blur_region_rgba`). |
| `src/commitment.rs` | Engagements de présence salés non reliables (`PresenceCommitment`, `CommitmentOpening` zéroïsé sur `Drop` et `Debug` masqué), nullifier par époque de 15 minutes et vérification temps constant (`verify_presence_commitment`). |
| `src/mesh.rs` | Coordinateur de maillage spatial multi-capteurs (`SpatialMeshCoordinator`, `SensorKind`: `ArGlasses`, `FixedCamera`, `DeliveryRobot`, `MedicalDevice`) et journal de transparence de lieu (`VenueAuditBundle`, `verify_venue_bundle`). |
| `src/vectors.rs` | Générateur déterministe de vecteurs dorés inter-langages (`generate_golden_vectors_json`, inclut `commitment`) et auto-audit des 12 invariants (`run_security_audit`). |

## Tester & auditer

```sh
cargo test                       # zéro dépendance externe
cargo test --features ed25519    # avec Ed25519 réel (ed25519-dalek 2.x, verify_strict)
cargo clippy --all-targets -- -D warnings
cargo clippy --features ed25519 --all-targets -- -D warnings
```

## CLI `perimeter`

```sh
cargo run -- --help
cargo run -- example
cargo run -- verify '{"version":"PERIMETER-1","subject":"ephemeral-abc123","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"allow":[],"expires_at":1798765200}' --now 1798761600
cargo run -- verify-receipt '<receipt-json>' '<signal-json>' [place-public-key-hex] [--now <unix>] [--skew <secs>] [--json]

# Reçus signés par un lieu (--features ed25519, voir ../../docs/guides/PLACE.md & ../../docs/guides/VERIFY.md) :
cargo run --features ed25519 -- place-keygen
cargo run --features ed25519 -- place-keygen-from-seed <seed-hex-64>
echo "<place-secret-hex-64>" | cargo run --features ed25519 -- place-sign-receipt '<receipt-json>' -

# Simulations & diagnostics v0.7 :
cargo run -- exchange
cargo run --features ed25519 -- exchange
cargo run -- audit [--json]          # 9/12 invariants de sécurité
cargo run -- vectors                 # vecteurs dorés v0.7 (inclut commitment)
cargo run -- gatt-sim [--json]
cargo run -- openxr-sim [--json]
cargo run -- chain-sim [--json]
cargo run -- mesh-sim [--json]
cargo run -- commitment-sim [--json]
```

Aucune donnée n'est envoyée nulle part : tout est local, les visages ne sont jamais uploadés, l'appariement est éphémère (voir [`SPEC.md` §7](../../docs/specs/SPEC.md)).
