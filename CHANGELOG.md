# CHANGELOG — PERIMETER

Historique des versions **v0.1.0 → v0.7.0** (2026-12-07 → 2026-12-08),
plus une entrée **non publiée** (arbre unifié et durcissement du
2026-12-14). Les entrées disent ce qui est réel, ce qui est simulé et ce
qui reste à tester sur matériel physique — pas de marketing.

## Non publié — arbre unifié et durcissement (2026-12-14)

**Passe d'attaque sécurité (2026-12-14, rapport
[`security/ATTACK-PASS-2026-12-14.md`](security/ATTACK-PASS-2026-12-14.md)) :**
`allow` forgé corrigé (exemption = signature Ed25519 vérifiée +
empreinte du lieu), annonce BLE expirant en 2106 rejetée, liaison
annonce ↔ signal et reçu ↔ signal en GATT, différentiels de parseur
Rust/JS alignés, rate-limit GATT implémenté (1/min/pair + 30/min
global), fuzzing rejouable déterministe (200 000 itérations release
sans panic), coût CPU parse+vérification mesuré localement. Restent
assumés : faux signal = déni visuel borné, relais/rejeu dans la
fenêtre, énumération de présence à portée radio. Aucun audit externe.

**Réel :**

- **Fusion des deux arbres divergents** en un arbre unifié : base
  v0.7.0 (`070c380`) + pont UniFFI intégré + travail de la vague du
  2026-12-14 + documents v0.5 archivés rangés. **Push effectué le
  2026-12-14** sur `hakille/PERIMETER` (`main`, commit `dd42e433`,
  134 fichiers texte) ; restent hors push les binaires et le doublon
  `crates/perimeter-core/src/perimeter.udl`, à supprimer manuellement
  sur GitHub.
- **Sémantique v1 actée le 2026-12-14 : mode scène / protection par
  présence** — un signal valide entendu protège toute la scène (tous
  les visages détectés floutés, aucune identité retenue) ; protection
  par personne = feuille de route v2+, jamais promesse v1.
  Raisonnement : [`docs/vision/DECISION-SEMANTIQUE.md`](docs/vision/DECISION-SEMANTIQUE.md).
- **Spec durcie (rupture assumée : les signatures d'avant le
  durcissement sont invalides)** : rotation des identifiants toutes
  les 15 minutes (plus d'identifiant stable), forme canonique signée
  v3, parseur JSON strict, `allow` authentifié, durée du signal
  bornée à 1 s–1 h.
- **Pont UniFFI `crates/perimeter-uniffi`** (crate séparée, le cœur
  garde `forbid(unsafe_code)`) : 23 fonctions, 17 erreurs, compilé et
  testé côté Rust ; liaisons Swift/Kotlin générées dans
  `apps-native/bindings/`, **non compilées côté natif, non intégrées
  aux apps**, pas de XCFramework ni de `.so`.
- **Décisions tranchées le 2026-12-14** : `perimeter.udl` canonique
  dans `crates/perimeter-uniffi/src/` (copie du cœur = doublon à
  supprimer) ; métadonnées du contrat = 5 (les 4 supplémentaires de
  `apps-native/BRIDGE.md` restent hors contrat) ; `validate_signal`
  ne rend que `Ok(true)` ou lève `PerimeterError`, jamais `Ok(false)`.
- **Android BLE branché** : annonce de 31 octets conforme (charge
  utile 10 octets), 117 vérifications JVM vertes et rejouables
  (wrapper Gradle 8.9) ; APK debug/release construits et vérifiés
  hors appareil le 2026-12-14 (debug 9 512 767 o, reproductible
  bit à bit), **jamais installés, aucun test téléphone/BLE réel.**
- **Tests : `cargo test --workspace` = 104 verts** au 2026-12-14
  (passe d'attaque + vecteurs parseur + tolérance horloge ±120 s) ;
  SDK web : 14 checks + 32 tests verts, parité Rust/JS épinglée par
  vecteurs d'or ; exemples SDK exécutés par la suite de tests ;
  type-check TypeScript strict disponible (`npm run typecheck`).
- **Documentation contributeur (anglais)** : README, CONTRIBUTING,
  CODE_OF_CONDUCT, SECURITY, ROADMAP, architecture, guide build/test,
  templates d'issues et de PR ; le README français est conservé en
  `README.fr.md`.

**Toujours pas fait :** compilation native des liaisons UniFFI,
intégration aux apps, APK, test BLE/GATT réel entre deux appareils,
lieu pilote (zéro adoptant), boutiques, audit de sécurité externe.

## v0.7.0 — 2026-12-08

**Réel (v0.7.0) :**

- **Moteur WebAssembly `crates/perimeter-wasm` (cible `wasm32-unknown-unknown`) :**
  - ABI mémoire linéaire brute **sans `wasm-bindgen`** : 11 exports (`perimeter_alloc`, `perimeter_dealloc`, `perimeter_wasm_info`, `perimeter_wasm_audit`, `perimeter_wasm_vectors`, `perimeter_wasm_verify_signal`, `perimeter_wasm_verify_receipt`, `perimeter_wasm_encode_ble`, `perimeter_wasm_decode_ble`, `perimeter_wasm_openxr_eval`, `perimeter_wasm_commitment_create`) avec convention `u64` empaquetée `(ptr << 32) | len` UTF-8 JSON.
  - Exécution déterministe en bac à sable (zéro réseau, zéro système de fichiers, zéro horloge ambiante — `now_unix` fourni par l'appelant) avec Ed25519 réel `verify_strict` derrière `--features ed25519`, wrapper ESM `crates/perimeter-wasm/pkg/perimeter_wasm.mjs` et test de fumée `crates/perimeter-wasm/tests/wasm_smoke.mjs`.
- **Couche de transparence cryptographique sans PII (`perimeter-core` + `sdk-web` + `perimeter-wasm`) :**
  - Engagements de présence salés non corrélables (`PERIMETER-COMMIT-V1\0`) + nullifiers d'époque 15 minutes (`PERIMETER-NULLIFIER-V1\0`) permettant la divulgation sélective *post-hoc* sans identifiant ni corrélation inter-visites.
  - Journal d'audit multi-caméras (`VenueAuditBundle`) combinant `ReceiptChain`, racine et preuves d'inclusion Merkle $O(\log N)$ et signatures Ed25519 du lieu (zéro donnée biométrique, zéro GPS, zéro identifiant permanent).
  - Nouvelles commandes CLI : `perimeter mesh-sim` et `perimeter commitment-sim`.
- **Spécifications protocolaires v0.7.0 :**
  - [`docs/specs/SPEC-WASM.md`](docs/specs/SPEC-WASM.md) (ABI mémoire linéaire, bac à sable, périmètre honnête).
  - [`docs/specs/SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md) (`ReceiptChain`, Merkle binaire SHA-256, engagements salés, nullifiers 15 min, `VenueAuditBundle`).
- **Laboratoire Spatial 3D AR (`apps/site/spatial.html`) :**
  - Page interactive dans le navigateur visualisant un maillage multi-caméras / passthrough OpenXR relié aux primitives PERIMETER et au module WASM.
- **CI/CD GitHub Actions corrigée et étendue (5 jobs parallèles) :**
  - Correctif du job `rust` : `perimeter verify "$(cat .well-known/perimeter)" --now 1798761600` (horodatage statique `issued_at: 1798761600` = 2027-01-01), checks `--workspace` (`fmt`, `clippy`, `test` avec et sans `--features ed25519`) et smoke tests CLI complets (`mesh-sim`, `commitment-sim`).
  - Ajout du 5e job parallèle `wasm` (compilation `wasm32-unknown-unknown --release --features ed25519`, vérification de l'artefact `.wasm` et exécution de `wasm_smoke.mjs`).
  - Mise à jour des scripts CI (`check_web.mjs`, `check_links.py`, `check_parity.mjs` avec parité vecteurs Merkle / engagement de présence).

**Simulé / non testé sur matériel physique :**

- Laboratoire Spatial 3D AR (`apps/site/spatial.html`) : simulateur visuel navigateur (aucun casque AR/XR ni lunettes connectées physiques).
- WebAssembly (`perimeter-wasm`) : exécute la vraie cryptographie Rust/Ed25519 en navigateur/Node/Edge, mais n'accorde **aucun accès BLE périphérique** (annonce ou serveur GATT).
- Simulations CLI (`exchange`, `gatt-sim`, `openxr-sim`, `chain-sim`, `mesh-sim`, `commitment-sim`) : exécution locale en mémoire, sans radio ni caméras physiques.
- Diffusion BLE et lecture GATT sur appareils réels (iOS, Android, macOS, Windows), pont UniFFI compilé, premier lieu pilote à Paris, vidéo 60 secondes réelle et audit de sécurité externe indépendant : toujours à réaliser.

## v0.6.0 — 2026-12-08

**Jalons intermédiaires intégrés (entre v0.5.0 et v0.6.0) :**

- `5aa5919` — Vision long terme et préparation terrain Paris :
  `docs/vision/VISION.md`, `ANALYSIS.md`, `VERSIONS.md`,
  `PLAN-LONG-TERME.md` et `docs/outreach/PARIS.md` (5 premiers lieux
  vérifiés à Paris, personne encore contacté).
- `932c20c` — Brouillon de mapping PERIMETER × OpenXR
  (`docs/specs/SPEC-OPENXR.md`, discussion KhronosGroup/OpenXR-Docs #216,
  aucun accord fabricant).
- `e6a6a55` — Validation de `crates/perimeter-core/src/perimeter.udl`
  avec `uniffi 0.28.3` (parse OK ; liaisons mobiles non encore générées).

**Réel (v0.6.0) :**

- **Restructuration documentaire (`docs/`) :** organisation de toute la
  documentation en 4 catégories (`docs/specs/`, `docs/guides/`,
  `docs/vision/`, `docs/outreach/`) + hub central `docs/README.md`
  (incluant `SPEC-OPENXR.md`), mise à jour de tous les liens racine,
  diagramme d'architecture Mermaid dans `README.md`, suppression des
  chemins locaux personnels résiduels.
- **Modularisation et durcissement sécurité de `perimeter-core` 0.6.0 :**
  - Correctif `place-keygen` : lecture bornée sur `/dev/urandom`
    (`read_exact` 32 octets) au lieu de `fs::read` sur flux infini.
  - Parseur JSON strict conforme RFC 8259 pour bloquer la contrebande
    de champs (*field smuggling*) et les clés dupliquées ou ambiguës.
  - Protection contre l'injection de délimiteurs (`|`, `:`, `,`) dans
    les champs canoniques (`subject`, `allow[].scope`).
  - Correctif débordement/wraparound `u32` sur les compteurs de reçus.
  - Durcissement Ed25519 (`--features ed25519`) : vérification stricte
    (`verify_strict` contre la malléabilité) et zéroïsation mémoire de
    `Ed25519SecretKey` (`Drop`).
  - Rotation de clés (`KeyRing`) avec preuves de rotation signées.
  - Chaîne de reçus (`ReceiptChain`) + preuves d'inclusion Merkle
    vérifiables localement.
  - Machine à états GATT sans-I/O (`GattSession`, repli floutage par
    prudence) + découpage/réassemblage ATT MTU.
  - Moteur de politique OpenXR (`evaluate_openxr_frame`) implémentant la
    logique de `SPEC-OPENXR.md` en Rust.
  - Vecteurs d'or inter-langages et déclarations `[Throws]` complétées
    dans `perimeter.udl`.
  - Nouvelles commandes CLI : `perimeter audit`, `perimeter vectors`,
    `perimeter gatt-sim`, `perimeter openxr-sim`, `perimeter chain-sim`.
  - **62 tests verts** (`cargo test`), **65 tests verts** (`cargo test --features ed25519`), 0 warning `clippy -D warnings`.
- **SDK Web `sdk-web` v0.6.0 :** double diffusion UMD (`honour.js`) +
  modules ESM + définitions TypeScript (78 symboles), ajout des modules
  BLE, GATT, Ed25519, rédaction (floutage) et adaptateur Web Bluetooth,
  **36 tests Node** (`14` dans `honour.test.js` + `22` dans `test/sdk.test.mjs`).
- **Refonte `apps/site` & `apps/demo` :** design « Obsidian Optical
  Precision », Simulateur de terrain interactif sur le site, génération
  QR SVG 100 % hors-ligne, icônes PWA réelles (`icon-192.png`,
  `icon-512.png`) et Service Worker corrigé (`apps/demo/sw.js`).
- **Correctifs apps natives (`apps-native/`) :** chemins/build/UI Tauri
  Windows, budget BLE 31 octets et configuration Gradle Android,
  tranches `Data` Swift et compatibilité macOS.
- **CI/CD GitHub Actions complète (`.github/workflows/ci.yml`) :**
  4 jobs parallèles (`rust` avec `fmt`/`clippy`/`test` défaut +
  `ed25519` + smoke tests CLI, `web-sdk`, `parity` Rust ↔ JS via
  `check_parity.mjs`, `docs-and-web-checks` via `check_spec.py`,
  `check_links.py`, `check_web.mjs`).

**Simulé / non testé sur matériel physique :**

- Diffusion BLE et lecture GATT sur appareils réels (iOS, Android,
  macOS, Windows) : modules corrigés et câblés, jamais compilés ni
  testés sur deux téléphones physiques.
- Simulations CLI (`exchange`, `gatt-sim`, `openxr-sim`, `chain-sim`) :
  exécution locale en mémoire, sans radio ni casque XR réel.
- Pont UniFFI mobile : `.udl` validé et enrichi (`[Throws]`), mais
  XCFramework / `.so` non encore générés ni intégrés.
- Terrain & régulateurs : aucun lieu parisien encore contacté, aucun
  pilote 1 jour exécuté, aucune vidéo 60 secondes réelle tournée,
  vague 1 de l'outreach non envoyée, aucun audit de sécurité externe.

## v0.5.0 — 2026-12-07

**Réel :**

- SDK Web pour caméras (`sdk-web/honour.js`) : bibliothèque
  zéro-dépendance, zéro build — parse, expiration, décision
  de floutage, reçu, vérification (SHA-256 pur JS). **19 tests
  Node verts** (`node honour.test.js`, aucun framework) ;
  chaîne canonique et hash du signal d'exemple vérifiés
  identiques à `perimeter-core` (`signal_hash()`).
  Page de test navigateur (`honour.test.html`).
- Échange complet simulé de bout en bout :
  `tests/e2e_exchange.rs` (personne → annonce BLE → lecture
  GATT → floutage → reçu signé par le lieu → vérification ;
  cas négatifs : signal expiré, reçu falsifié) + CLI
  `perimeter exchange` (vérifiée sans et avec le flag :
  « REÇU VÉRIFIÉ ✓ » / « REÇU VÉRIFIÉ ET SIGNÉ PAR LE
  LIEU ✓ »).
- Kit pilote 1 jour : `PILOT.md` + page imprimable
  `apps/site/pilot.html` (panneau, fiche de comptage,
  formulaire d'avis — 3 pages A4, QR à générer, aucun
  chiffre inventé).
- Spec lunettes connectées (`GLASSES.md`) : Ray-Ban Meta,
  Vision Pro, Android XR — aucun accord, aucun partenariat
  inventé ; test en 5 étapes sans fabricant.
- Feuille de route vers la v1.0 (`ROADMAP.md`) : 6 éléments,
  statut honnête par élément (aucun coché), ordre de travail.
- Cœur Rust 0.5.0 : **32 tests verts** (`cargo test`),
  **34 tests verts** (`cargo test --features ed25519`).

**Simulé / non testé :**

- Échange de bout en bout : simulé, sans radio — le BLE et
  le GATT n'ont jamais été testés entre deux appareils réels.
- SDK Web : jamais utilisé par une vraie caméra (pas de
  détection de visage, pas de signature Ed25519, pas de BLE
  dans le SDK — c'est dit dans `sdk-web/README.md`).
- Pont UniFFI : toujours définition seulement, liaisons non
  générées.

## v0.4.0 — 2026-12-07

**Réel :**

- Reçus signés par le lieu : un lieu génère une paire de
  clés Ed25519 (`place-keygen`, `place-keygen-from-seed`),
  signe ses reçus (`place-sign-receipt`,
  `ReceiptV2::sign_with_place_key`) et publie sa clé
  publique ; `verify_receipt_v2_signed` vérifie les 5
  contrôles + la signature du lieu. CLI vérifiée de bout
  en bout : « REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓ ».
- Lecture GATT du signal complet : `SPEC-GATT.md` (service
  et caractéristiques, charge de 512 octets max, flux en
  7 étapes, délai de session 5 s) + `encode_gatt_signal` /
  `decode_gatt_signal` et `encode_gatt_receipt` /
  `decode_gatt_receipt` en Rust, testés.
- `SECURITY.md` : modèle de menaces, mitigations, risques
  ouverts, procédure de signalement (aucun audit externe).
- `CHANGELOG.md` (ce fichier), `CONTRIBUTING.md`, `EUDI.md`
  (note de design : attribut EUDI possible, non intégré).
- Interface UniFFI : `crates/perimeter-core/src/perimeter.udl`
  (parse, validation, signature, BLE, reçu, GATT) —
  définition d'interface seulement, liaisons non générées.
- Site : bascule de langue FR / EN (`apps/site/index.html`),
  français par défaut, sans ressource externe.
- Cœur Rust 0.4.0 : **30 tests verts** (`cargo test`),
  **31 tests verts** (`cargo test --features ed25519`).

**Simulé / non testé :**

- Lecture GATT entre deux appareils réels : format testé
  en Rust, radio jamais testée.
- Pont UniFFI : définition seulement, pas de XCFramework
  ni de `.so` générés, pas d'intégration dans les apps.

## v0.3.0 — 2026-12-07

**Réel :**

- Cryptographie Ed25519 réelle : `ed25519-dalek` 2.x
  derrière le feature flag `ed25519` (désactivé par défaut) ;
  `sign_ed25519` / `verify_ed25519` signent et vérifient
  vraiment ; sans le flag, refus explicite.
- Vérification de reçu : `VERIFY.md` (5 contrôles) + CLI
  `verify-receipt` (code 0 = vérifié, 1 = non vérifié) +
  section de vérification dans la démo Web (SHA-256 via
  `crypto.subtle`, local).
- Guide lieu `PLACE.md` + page lieu statique
  (`apps/site/place.html`, sans backend).
- Design du pont Rust mobile (`apps-native/BRIDGE.md` :
  UniFFI, XCFramework, `.so` Android) — design seulement.
- Démo Web : détection de visage FaceDetector quand le
  navigateur la propose (locale, sans modèle téléchargé),
  repli cadre entier flouté sinon.
- Kit presse `PRESS.md` (FR + EN, aucune couverture
  inventée). SPEC-V2.md §4.5 mis à jour.
- Cœur Rust 0.3.0 : 24 tests verts, 25 avec le flag.

**Simulé / non testé :**

- FaceDetector absent sur la plupart des navigateurs
  (Safari / Firefox) → repli cadre entier flouté.
- BLE : câblé, jamais testé sur appareil réel.
- Pont UniFFI : design seulement.

## v0.2.0 — 2026-12-07

**Réel :**

- Spec PERIMETER-2 (`SPEC-V2.md`) : format BLE exact
  (10 octets, UUID provisoire, rotation 15 min), Ed25519
  en option (format réel, crypto à venir), rotation des
  clés 30 jours, reçu v2.
- Cœur Rust 0.2.0 : `BleAdvertisement` (encode/decode,
  exemple de la spec vérifié), types Ed25519 (format
  validé), chaîne canonique v2, `ReceiptV2`, rotation des
  clés — 22 tests verts.
- Modules BLE câblés : iOS, macOS, Android, Windows.
- CI (`.github/workflows/ci.yml` + `check_spec.py`,
  vérifié en local), `PRIVACY.md`, `STORE.md`.
- Démo Web : mode caméra réelle optionnel (`getUserMedia`,
  local, cadre entier flouté).

**Simulé / non testé :**

- Cryptographie Ed25519 : format seulement, `sign_ed25519`
  / `verify_ed25519` refusaient explicitement.
- BLE sur les 4 OS : câblé, jamais testé sur appareil réel.

## v0.1.0 — 2026-12-07

**Réel :**

- Spec PERIMETER-1 (`SPEC.md`) : 4 drapeaux, `allow` avec
  expiration, transports BLE / `.well-known` / QR / NFC,
  signature HMAC-SHA-256, reçu v1.
- Crate Rust `perimeter-core` 0.1.0 : parse / validation,
  HMAC-SHA-256 (SHA-256 implémenté dans la crate),
  floutage de référence (box blur), reçu — 13 tests verts.
- CLI `perimeter example / verify / blur / receipt`.
- Démo PWA deux téléphones (`apps/demo/`) : floutage
  **simulé** en direct sur canvas, reçu, JSON affiché.
- Site statique (`apps/site/`), plan 8 semaines (`PLAN.md`),
  suivi (`PROJECT.md`), vidéo 60 s (script + teaser IA),
  outreach lieux (`OUTREACH.md`) et mondial
  (`CONTACTS-MONDE.md`, 16 organisations, rien envoyé).

**Simulé :**

- Démo : aucun vrai modèle de reconnaissance faciale,
  canvas + formes, étiquetée « démo simulée ».
