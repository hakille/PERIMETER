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

### 1. Workspace Rust (`crates/perimeter-core` + `crates/perimeter-wasm` + `crates/perimeter-uniffi`)

Depuis la racine du dépôt :

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --features ed25519 --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --features ed25519
cargo test -p perimeter-uniffi --features ed25519  # pont UniFFI seul
cargo run -p perimeter-core -- example
cargo run -p perimeter-core -- exchange
cargo run -p perimeter-core -- audit
cargo run -p perimeter-core -- vectors
cargo run -p perimeter-core -- mesh-sim
cargo run -p perimeter-core -- commitment-sim
cargo run -p perimeter-core -- verify "$(cat .well-known/perimeter)" --now 1798761600
cargo run -p perimeter-core --features ed25519 -- place-keygen-from-seed 0909090909090909090909090909090909090909090909090909090909090909
```

### 2. WebAssembly (`crates/perimeter-wasm`)

```sh
rustup target add wasm32-unknown-unknown
cargo build -p perimeter-wasm --target wasm32-unknown-unknown --release --features ed25519
mkdir -p crates/perimeter-wasm/pkg
cp target/wasm32-unknown-unknown/release/perimeter_wasm.wasm crates/perimeter-wasm/pkg/perimeter_wasm.wasm
node --check crates/perimeter-wasm/pkg/perimeter_wasm.mjs
node crates/perimeter-wasm/tests/wasm_smoke.mjs
```

### 3. SDK Web (`sdk-web`)

```sh
node --check sdk-web/honour.js
node sdk-web/honour.test.js
node --test sdk-web/test/sdk.test.mjs
```

### 4. Scripts CI locaux (parité, specs, liens, Web)

Depuis la racine du dépôt :

```sh
python3 .github/scripts/check_spec.py
python3 .github/scripts/check_links.py
node .github/scripts/check_web.mjs
node .github/scripts/check_parity.mjs
```

### 5. Démo, site et Spatial 3D AR Lab (sans build)

```sh
python3 -m http.server 8000 --directory apps/demo   # http://localhost:8000
python3 -m http.server 8001 --directory apps/site   # http://localhost:8001 et /spatial.html
```

La CI GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml))
exécute automatiquement les **5 jobs parallèles** (`rust`, `wasm`,
`web-sdk`, `parity`, `docs-and-web-checks`) sur chaque `push` et
`pull_request`.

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
   [`docs/specs/SPEC-OPENXR.md`](docs/specs/SPEC-OPENXR.md) /
   [`docs/specs/SPEC-WASM.md`](docs/specs/SPEC-WASM.md) /
   [`docs/specs/SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md)),
   le code de référence (`perimeter-core` + `perimeter-wasm` +
   `sdk-web`) et les tests ensemble — jamais la spec seule,
   jamais le code seul. Mettre à jour [`CHANGELOG.md`](CHANGELOG.md).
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
- Contrat UniFFI : la source de vérité unique est
  `crates/perimeter-uniffi/src/perimeter.udl` (voir le `README.md`
  de cette crate et `MERGE.md`) ; toute modification exige de
  régénérer les liaisons Swift/Kotlin et de le dire dans la PR.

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
