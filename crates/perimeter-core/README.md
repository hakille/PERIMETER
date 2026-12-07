# perimeter-core — cœur de référence PERIMETER-1/2 (v0.3.0)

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
- `blur_region` / `honour` : floutage de référence (box blur)
  d'une image en niveaux de gris, uniquement dans les régions
  des personnes qui ont activé `no-face`.
- `Receipt` : reçu vérifiable localement
  (`cameras_seen`, `honoured`, `stored`).

## Tester

```sh
cargo test                       # 24 tests, zéro dépendance
cargo test --features ed25519    # 25 tests, Ed25519 réel
```

## Démo CLI

```sh
cargo run -- --help
cargo run -- example
cargo run -- verify '{"version":"PERIMETER-1","subject":"ephemeral-abc123","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"allow":[],"expires_at":1798761600}'
cargo run -- verify-receipt '<receipt-json>' '<signal-json>'
```

Aucune donnée n'est envoyée nulle part : tout est local,
les visages ne sont jamais uploadés, l'appariement est
éphémère (voir SPEC.md §7).
