# perimeter-core — cœur de référence PERIMETER-1

Crate Rust **zéro dépendance externe** (que la bibliothèque standard).
Elle implémente la partie vérifiable de la spec `PERIMETER-1`
(voir `../../SPEC.md`) :

- `Signal` : parse et validation d'un signal JSON
  (`version`, `subject`, drapeaux `no-face` / `no-voice` /
  `no-identify` / `no-retain`, `allow`, `expires_at`).
- Signature / vérification **HMAC-SHA-256** (SHA-256 implémenté
  dans la crate, sans dépendance). En v0.1, la clé est un secret
  d'appareil ; en v0.2, la signature passe à Ed25519 via
  l'attribut EUDI Wallet (voir SPEC.md §6) — la v0.1 ne prétend
  pas être une identité d'État.
- `blur_region` / `honour` : floutage de référence (box blur)
  d'une image en niveaux de gris, uniquement dans les régions
  des personnes qui ont activé `no-face`.
- `Receipt` : reçu vérifiable localement
  (`cameras_seen`, `honoured`, `stored`).

## Tester

```sh
cargo test
```

## Démo CLI

```sh
cargo run -- --help
cargo run -- example
cargo run -- verify '{"version":"PERIMETER-1","subject":"ephemeral-abc123","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"allow":[],"expires_at":1798761600}'
```

Aucune donnée n'est envoyée nulle part : tout est local,
les visages ne sont jamais uploadés, l'appariement est
éphémère (voir SPEC.md §7).
