# Contribuer à PERIMETER

Merci de vouloir contribuer. PERIMETER est un petit projet
solo (Amadou) devenu public : les contributions sont
bienvenues, mais la spec reste minuscule par choix. Une
contribution qui complique le protocole sera refusée — pas
par méchanceté, par design (voir `PLAN.md` : « le jour où
PERIMETER devient une app à ouvrir, il perd ce qui fait
gagner une couche »).

## Ce qui est bienvenu

- Corrections de bugs dans `perimeter-core`, la démo, le site
  ou les apps natives — avec un test qui reproduit le bug.
- Clarifications de la spec (une phrase ambiguë, un exemple
  qui ne correspond pas au code).
- Traductions (le site est FR / EN ; la spec est en français,
  une version anglaise est bienvenue).
- Tests sur de vrais appareils (BLE entre deux téléphones,
  FaceDetector sur Android, apps natives sur iPhone) — avec
  le modèle d'appareil et le résultat observé.
- Retours de lieux qui respectent PERIMETER (voir `PLACE.md`).

## Ce qui est refusé par principe

- Ajouter un compte, un cloud, une base centrale de visages,
  un assistant, un chat, un paiement ou un score de vérité.
- Ajouter une dépendance à `perimeter-core` sans raison forte
  (zéro dépendance par défaut, une seule avec le flag
  `ed25519` — voir `SECURITY.md` §4).
- « Simuler » une signature ou une vérification : sans vraie
  cryptographie, on refuse explicitement, jamais on ne fait
  semblant (SPEC-V2.md §4.5).
- Affirmer un droit légal ou une approbation d'un régulateur
  ou d'une entreprise sans preuve (SPEC.md §8).

## Tester avant de proposer

```sh
cd crates/perimeter-core
cargo test                       # 30 tests, zéro dépendance
cargo test --features ed25519    # 31 tests, Ed25519 réel
cargo run -- example
cargo run --features ed25519 -- place-keygen-from-seed 0909090909090909090909090909090909090909090909090909090909090909
```

Démo et site (aucun build, aucune installation) :

```sh
cd apps/demo && python3 -m http.server 8000   # http://localhost:8000
cd apps/site && python3 -m http.server 8001   # http://localhost:8001
```

Vérifier que le JS de la démo passe `node --check`
(`apps/demo/index.html` : extraire le `<script>` ou
vérifier à la main) et que les pages répondent HTTP 200.

La CI (`.github/workflows/ci.yml`) lance `cargo test` et le
script `check_spec.py` (cohérence des exemples de spec).
Le fichier `ci.yml` ne peut pas être poussé par
l'intégration GitHub actuelle (403, scope workflows) : il
est en local et doit être ajouté directement sur GitHub.

## Proposer un changement de spec

1. **Ouvrir une issue d'abord** : décrire le problème
   concret (un cas réel, pas une fonctionnalité abstraite),
   et pourquoi la spec actuelle ne suffit pas.
2. Attendre un retour avant de coder : un changement de
   spec accepté est petit, rétro-compatible quand c'est
   possible, et accompagné d'un test dans `perimeter-core`.
3. **Proposer en pull request** : modifier la spec (`SPEC.md`
   / `SPEC-V2.md` / `SPEC-GATT.md`), le code de référence
   et les tests ensemble — jamais la spec seule, jamais le
   code seul. Mettre à jour `CHANGELOG.md`.
4. Compatibilité : un émetteur v0.1 doit rester compris par
   une caméra v0.4 (les champs inconnus sont ignorés, les
   4 drapeaux sont toujours respectés).

## Style

- **Français par défaut** dans la spec et les docs ; code et
  commentaires en français ou en anglais, mais cohérents
  dans un même fichier.
- Rust : style `cargo fmt` (non vérifié automatiquement ici
  — `rustfmt` n'est pas installé sur la machine de
  développement — relire à la main).
- Pas de données personnelles dans les tests : sujets
  éphémères fictifs (`ephemeral-abc123`), lieux fictifs
  (`cafe-lexemple`), graines de test fixes, jamais de vraie
  clé secrète.
- Tout nouveau fichier doit être UTF-8 (le push GitHub par
  snapshot n'accepte que l'UTF-8).

## Code de conduite

Soyez respectueux, précis, et honnête sur ce qui est réel
et ce qui ne l'est pas. Pas de harcèlement, pas de données
personnelles, pas de publicité déguisée. Les discussions
techniques se font en public (issues / pull requests), pas
en message privé.

## Signaler une vulnérabilité

Voir `SECURITY.md` §5. Ne pas publier les détails d'une
faille sensible en clair : ouvrir une issue avec un titre
générique et attendre un contact.
