# CHANGELOG — PERIMETER

Toutes les versions sont datées du **2026-12-07** (projet
construit en une journée, en itérations v0.1 → v0.5). Les
entrées disent ce qui est réel, ce qui est simulé et ce qui
reste à tester — pas de marketing.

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
