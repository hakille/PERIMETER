# perimeter-core — cœur de référence PERIMETER-1/2 (v0.5.0)

Crate Rust **zéro dépendance externe par défaut** (que la
bibliothèque standard). Elle implémente la partie vérifiable
des specs `PERIMETER-1` (voir `../../SPEC.md`) et
`PERIMETER-2` (voir `../../SPEC-V2.md`) :

- `Signal` : parse et validation d'un signal JSON
  (`version`, `subject`, drapeaux `no-face` / `no-voice` /
  `no-identify` / `no-retain`, `allow`, `expires_at`).
- Signature / vérification **HMAC-SHA-256** (SHA-256 implémenté
  dans la crate, sans dépendance). En v0.1, la clé est un secret
  d'appareil.
- **Ed25519 réel (v0.3)** : `sign_ed25519` / `verify_ed25519`
  avec `ed25519-dalek` 2.x, derrière le feature flag `ed25519`
  (**désactivé par défaut**). Sans le flag, les mêmes fonctions
  refusent explicitement (`Ed25519NotAvailable`) — jamais de
  fausse signature. La clé secrète (32 octets) est fournie par
  l'appelant ; sur un vrai appareil, elle vit dans le trousseau
  de l'OS. Voir SPEC-V2.md §4.5.
- Format BLE exact (10 octets, `BleAdvertisement`), reçu v2
  (`ReceiptV2`) et vérification de reçu (`verify_receipt_v2`,
  voir `../../VERIFY.md`).
- **Reçus signés par le lieu (v0.4)** : un lieu génère une
  paire de clés Ed25519, signe ses reçus
  (`ReceiptV2::sign_with_place_key`) et publie sa clé
  publique ; `verify_receipt_v2_signed` vérifie les 5
  contrôles + la signature du lieu. Voir SPEC-V2.md §5.1
  et `../../VERIFY.md`.
- **Lecture GATT (v0.4)** : `encode_gatt_signal` /
  `decode_gatt_signal` et `encode_gatt_receipt` /
  `decode_gatt_receipt` — charge de 512 octets maximum
  (longueur u16 LE + JSON). Voir `../../SPEC-GATT.md`.
- **Échange complet simulé (v0.5)** : `tests/e2e_exchange.rs`
  — personne → annonce BLE → lecture GATT → floutage → reçu
  (signé par le lieu avec le flag) → vérification ; plus la
  commande CLI `perimeter exchange`. Aucune radio : le transport
  est simulé, jamais testé entre deux appareils réels.
- `blur_region` / `honour` : floutage de référence (box blur)
  d'une image en niveaux de gris, uniquement dans les régions
  des personnes qui ont activé `no-face`.
- `Receipt` : reçu vérifiable localement
  (`cameras_seen`, `honoured`, `stored`).

## Tester

```sh
cargo test                       # 32 tests (30 unitaires + 2 d'échange), zéro dépendance
cargo test --features ed25519    # 34 tests (31 unitaires + 3 d'échange), Ed25519 réel
```

## Démo CLI

```sh
cargo run -- --help
cargo run -- example
cargo run -- verify '{"version":"PERIMETER-1","subject":"ephemeral-abc123","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"allow":[],"expires_at":1798761600}'
cargo run -- verify-receipt '<receipt-json>' '<signal-json>'
cargo run -- verify-receipt '<receipt-json>' '<signal-json>' '<place-public-key-hex>'
# Reçus signés par un lieu (v0.4, --features ed25519) :
cargo run --features ed25519 -- place-keygen-from-seed <seed-hex-64>
cargo run --features ed25519 -- place-sign-receipt '<receipt-json>' <place-secret-hex-64>
# Échange complet simulé (v0.5) :
cargo run -- exchange
cargo run --features ed25519 -- exchange   # avec reçu signé par le lieu
```

Aucune donnée n'est envoyée nulle part : tout est local,
les visages ne sont jamais uploadés, l'appariement est
éphémère (voir SPEC.md §7).
