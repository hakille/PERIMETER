# Push CI fix — réparation des 3 jobs rouges du commit 539612c (2026-12-14 soir)

Base GitHub : `539612c` sur hakille/PERIMETER main (CI rouge, notification
18:25 CET : Cross-Language Parity et Web SDK verts ; Specs/Links/Web,
Rust Workspace et Rust WebAssembly rouges).
**Rien n'a été poussé.** Ce push attend le oui explicite d'Amadou.
Avant envoi : différencier contre `539612c`, séquentiel avec pauses
(429 déjà vu), scan secrets sur le delta réel.

Message de commit proposé :
`PERIMETER: fix red CI — rustfmt, clippy, backstage-aware link check, WASM smoke aligned with authenticated-allow doctrine`

## Causes diagnostiquées (reproduites localement, logs Actions non accessibles via le connecteur)

1. **Rust Workspace (11 s)** : `cargo fmt --all -- --check`, première étape,
   échouait — diffs de formatage dans `crates/perimeter-core/src/`
   (ble, gatt, lib, main, mesh, policy, receipt, signal, vectors),
   `crates/perimeter-wasm/src/lib.rs`, tests et exemple. Derrière, deux
   autres échecs attendaient : `clippy -D warnings` (contains, clone de
   `Copy`, doc, `is_multiple_of`, `from_ref`, import inutilisé, code
   généré UniFFI linté) et `cargo test --features ed25519` (test UniFFI
   figé sur une `camera_signature` d'avant la canonique PERIMETER-3).
2. **Specs/Links/Web (6 s)** : `check_spec.py` passe ; `check_links.py`
   échouait sur l'arbre publié à cause d'un lien public vers les
   coulisses non publiées : `docs/README.md -> ../wave-v05-docs/README.md`
   (cible absente de GitHub). Localement, le script signalait en plus
   31 problèmes dans les dossiers coulisses non poussés, qui masquaient
   la vraie cause.
3. **Rust WebAssembly (18 s)** : le build passe ; le smoke
   `wasm_smoke.mjs` échouait ligne 109 — il attendait qu'un `allow`
   authentifié par la seule clé du lieu lève `no-voice`, alors que la
   passe d'attaque a durci la doctrine : l'exemption exige un signal
   Ed25519 vérifié (l'empreinte du lieu est publique, injectable par un
   relais). Le signal doré, signé HMAC seulement, ne lève donc plus rien.
   Le test était périmé, pas le protocole.

## Corrections (aucun changement de sémantique du protocole)

- `cargo fmt --all` sur tout le workspace.
- Clippy propre des deux côtés (défaut + `ed25519`) : corrections
  mécaniques ; `#![allow(clippy::all)]` documenté dans
  `crates/perimeter-uniffi/src/lib.rs` pour le seul scaffolding généré
  (le code manuel reste linté).
- Test UniFFI : parité pont ↔ cœur vérifiée dynamiquement au lieu d'une
  signature figée qui périme à chaque évolution de canonique.
- `docs/README.md` : lien vers l'archive coulisses remplacé par du texte
  (« archive locale, non publiée »).
- `.github/scripts/check_links.py` : liste `BACKSTAGE_DIRS` explicite et
  documentée (contributeurs, outreach-prep, ready-to-send,
  wave-v05-docs, port-staging, social, .local-signing) ignorée comme
  source ; un lien public vers ces dossiers devient au contraire une
  erreur détectée localement (test négatif vérifié).
- `crates/perimeter-wasm/tests/wasm_smoke.mjs` : couvre maintenant les
  trois cas — mot de scope seul, clé du lieu sans signature Ed25519
  (rien ne se lève), signal doré signé Ed25519 + clé du lieu
  (face/voix levés, identify/retain jamais).

## Vérifications locales (rejeu des 5 jobs de ci.yml, toolchain locale)

- Rust : `fmt --check` propre ; clippy workspace défaut + `ed25519`
  `-D warnings` verts ; `cargo test --workspace` et `--features ed25519`
  verts (119 tests) ; 11 smoke CLI verts (dont `verify` sur
  `.well-known/perimeter`).
- WASM : build release `wasm32-unknown-unknown` + `ed25519`, artefact
  stagé, `node --check` du `.mjs`, smoke 8/8 vert.
- Specs/Links/Web : `check_spec.py`, `check_links.py` (arbre local
  complet ET simulation de l'arbre publié sans coulisses),
  `check_web.mjs` verts.
- Web SDK : `honour.test.js` 14/14, `sdk.test.mjs` 36/36, typecheck
  strict vert (rejoué dans une copie, `npm install` hors arbre).
- Parité : `check_parity.mjs` vert.
- Non rejoué : l'environnement exact GitHub (Node 22 contre 24 local,
  Python 3.12, cache Actions) — aucun écart connu qui changerait le
  résultat ; les logs du run rouge n'ont pas pu être lus (le connecteur
  GitHub n'expose pas Actions), causes établies par reproduction.

## Fichiers texte à pousser : 21 (ce manifeste inclus)

- `.github/scripts/check_links.py`
- `PUSH-MANIFEST-CI-FIX-2026-12-14.md` (ce fichier)
- `crates/perimeter-core/examples/bench_latency.rs`
- `crates/perimeter-core/src/ble.rs`
- `crates/perimeter-core/src/gatt.rs`
- `crates/perimeter-core/src/lib.rs`
- `crates/perimeter-core/src/main.rs`
- `crates/perimeter-core/src/mesh.rs`
- `crates/perimeter-core/src/policy.rs`
- `crates/perimeter-core/src/receipt.rs`
- `crates/perimeter-core/src/signal.rs`
- `crates/perimeter-core/src/vectors.rs`
- `crates/perimeter-core/tests/fuzz_replay.rs`
- `crates/perimeter-core/tests/parser_vectors_and_clock.rs`
- `crates/perimeter-core/tests/security_and_advanced.rs`
- `crates/perimeter-core/tests/spec_hardening.rs`
- `crates/perimeter-uniffi/src/lib.rs`
- `crates/perimeter-uniffi/src/uniffi_api.rs`
- `crates/perimeter-wasm/src/lib.rs`
- `crates/perimeter-wasm/tests/wasm_smoke.mjs`
- `docs/README.md`

## Exclus de ce push

- `crates/perimeter-wasm/pkg/perimeter_wasm.wasm` — binaire reconstruit
  localement pour le smoke ; la CI le reconstruit, git classique
  uniquement si on veut rafraîchir l'artefact publié.
- Coulisses locales (contributeurs/, outreach-prep/, ready-to-send/,
  wave-v05-docs/, port-staging/, social/), `.local-signing/` (signature
  debug locale, jamais poussée), `target/`, workflows
  `.github/workflows/` (inchangés ici de toute façon).

## Décision restante

Le oui d'Amadou pour pousser ces 21 fichiers texte sur
hakille/PERIMETER main, puis vérifier la CI du nouveau commit.
