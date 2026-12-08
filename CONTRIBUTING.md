# Contribuer à PERIMETER

Merci de vouloir contribuer. PERIMETER est un petit projet
solo (Amadou) devenu public : les contributions sont
bienvenues, mais la spec reste minuscule par choix. Une
contribution qui complique le protocole sera refusée — pas
par méchanceté, par design (voir [`docs/vision/PLAN.md`](docs/vision/PLAN.md) :
« le jour où PERIMETER devient une app à ouvrir, il perd ce qui
fait gagner une couche »).

## Ce qui est bienvenu

- Corrections de bugs dans `perimeter-core`, `sdk-web`, la démo,
  le site ou les apps natives — avec un test qui reproduit le bug.
- Clarifications de la spec (une phrase ambiguë, un exemple
  qui ne correspond pas au code — voir [`docs/specs/`](docs/README.md)).
- Traductions (le site est FR / EN ; la spec principale est en
  français, `SPEC-OPENXR.md` est en anglais ; une traduction
  complète en anglais de `SPEC.md` / `SPEC-V2.md` est bienvenue).
- Tests sur de vrais appareils (BLE/GATT entre deux téléphones,
  FaceDetector sur Android, apps natives sur iPhone/macOS/Windows) —
  avec le modèle d'appareil et le résultat observé.
- Retours de lieux qui respectent PERIMETER (voir
  [`docs/guides/PLACE.md`](docs/guides/PLACE.md)).

## Ce qui est refusé par principe

- Ajouter un compte, un cloud, une base centrale de visages,
  un assistant, un chat, un paiement ou un score de vérité.
- Ajouter une dépendance à `perimeter-core` sans raison forte
  (zéro dépendance par défaut, `ed25519-dalek` derrière le flag
  `ed25519` — voir [`SECURITY.md`](SECURITY.md) §4).
- « Simuler » une signature ou une vérification : sans vraie
  cryptographie, on refuse explicitement, jamais on ne fait
  semblant ([`docs/specs/SPEC-V2.md`](docs/specs/SPEC-V2.md) §4.5).
- Affirmer un droit légal ou une approbation d'un régulateur
  ou d'une entreprise sans preuve
  ([`docs/specs/SPEC.md`](docs/specs/SPEC.md) §8).

## Tester avant de proposer

### 1. Cœur Rust (`crates/perimeter-core`)

```sh
cd crates/perimeter-core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --features ed25519 --all-targets -- -D warnings
cargo test
cargo test --features ed25519
cargo run -- example
cargo run -- exchange
cargo run -- audit
cargo run -- vectors
cargo run --features ed25519 -- place-keygen-from-seed 0909090909090909090909090909090909090909090909090909090909090909
```

### 2. SDK Web (`sdk-web`)

```sh
node --check sdk-web/honour.js
node sdk-web/honour.test.js
node --test sdk-web/test/sdk.test.mjs
```

### 3. Scripts CI locaux (parité, specs, liens, Web)

Depuis la racine du dépôt :

```sh
python3 .github/scripts/check_spec.py
python3 .github/scripts/check_links.py
node .github/scripts/check_web.mjs
node .github/scripts/check_parity.mjs
```

### 4. Démo et site (sans build)

```sh
cd apps/demo && python3 -m http.server 8000   # http://localhost:8000
cd apps/site && python3 -m http.server 8001   # http://localhost:8001
```

La CI GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml))
exécute automatiquement les 4 jobs (`rust`, `web-sdk`, `parity`,
`docs-and-web-checks`) sur chaque `push` et `pull_request`.

## Proposer un changement de spec

1. **Ouvrir une issue d'abord** : décrire le problème
   concret (un cas réel, pas une fonctionnalité abstraite),
   et pourquoi la spec actuelle ne suffit pas.
2. Attendre un retour avant de coder : un changement de
   spec accepté est petit, rétro-compatible quand c'est
   possible, et accompagné d'un test dans `perimeter-core`
   et d'un vecteur d'or si le format filaire est touché.
3. **Proposer en pull request** : modifier la spec
   ([`docs/specs/SPEC.md`](docs/specs/SPEC.md) /
   [`docs/specs/SPEC-V2.md`](docs/specs/SPEC-V2.md) /
   [`docs/specs/SPEC-GATT.md`](docs/specs/SPEC-GATT.md) /
   [`docs/specs/SPEC-OPENXR.md`](docs/specs/SPEC-OPENXR.md)),
   le code de référence (`perimeter-core` + `sdk-web`) et les
   tests ensemble — jamais la spec seule, jamais le code seul.
   Mettre à jour [`CHANGELOG.md`](CHANGELOG.md).
4. Compatibilité : un émetteur PERIMETER-1 doit rester compris
   par les versions ultérieures (les champs inconnus sont ignorés,
   les 4 drapeaux sont toujours respectés).

## Style

- **Français par défaut** dans la spec et les docs (sauf
  `SPEC-OPENXR.md`, rédigé en anglais pour le groupe OpenXR) ;
  code et commentaires en français ou en anglais, mais cohérents
  dans un même fichier.
- **Rust :** formaté avec `cargo fmt` et sans avertissement
  `cargo clippy -- -D warnings` (avec et sans `--features ed25519`).
- **Pas de données personnelles dans les tests :** sujets
  éphémères fictifs (`ephemeral-abc123`), lieux fictifs
  (`cafe-lexemple`), graines de test fixes, jamais de vraie
  clé secrète, jamais de chemin local personnel.
- Tout fichier texte doit être encodé en UTF-8.

## Code de conduite

Soyez respectueux, précis, et honnête sur ce qui est réel
et ce qui ne l'est pas. Pas de harcèlement, pas de données
personnelles, pas de publicité déguisée. Les discussions
techniques se font en public (issues / pull requests), pas
en message privé.

## Signaler une vulnérabilité

Voir [`SECURITY.md`](SECURITY.md) §5. Ne pas publier les détails
d'une faille sensible en clair : ouvrir une issue avec un titre
générique et attendre un contact.
