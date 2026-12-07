# PROJECT — Suivi PERIMETER

**Projet unique :** PERIMETER
**Statut :** 🟢 En cours
**Version :** v0.5 construite (PERIMETER-2, 2026-12-07)
**Développeur :** Amadou, solo — Rust + TypeScript
**Démarré :** 2026-12-07
**Dépôt :** `~/workspace/projects/perimeter/` + dépôt public GitHub
`hakille/PERIMETER` (https://github.com/hakille/PERIMETER) —
créé par Amadou le 2026-12-07, v0.4 poussée sur `main` (commit
`ad7f1dfde3caae02b932076248a094a31166d812`, 71 fichiers). Icônes PNG,
vidéo et `.github/workflows/ci.yml` à ajouter ensuite par un
`git push` classique (voir « GitHub — snapshot » ci-dessous).
**La v0.5 n'a pas été poussée sur GitHub** (consigne : ne pas
pousser) — fichiers en local seulement, prêts pour un prochain push.

## Vision long terme

La direction à 10 ans est écrite dans **`VISION.md`** (le monde
quand PERIMETER marche, 7 lignes rouges, métrique nord :
personnes protégées), **`ANALYSIS.md`** (marché, leçon de
Do Not Track, SWOT, 8 risques mortels, preuves de succès et
d'échec), **`VERSIONS.md`** (v1.0 → v3.0, conditions d'entrée
et hors-périmètre de chaque version) et **`PLAN-LONG-TERME.md`**
(12 mois par trimestre, puis années 2–5, jalons, propriétaires,
coûts, critères d'arrêt). La v1.0 ci-dessous est le premier pas
de ce plan — pas le plan entier.

## L'idée en une phrase

Un « ne me capte pas » lisible par les machines : tu règles une
fois que tu ne veux pas être enregistré / identifié / retenu, et
les caméras, lunettes et robots qui te croisent te floutent en
direct et te donnent un reçu.

## Étapes

- [x] Choisir le projet unique (PERIMETER, après deux recherches
      poussées ; REAL mis de côté)
- [x] Vision en une page (`README.md`)
- [x] Spec PERIMETER-1 (`SPEC.md`)
- [x] Crate Rust `perimeter-core` — compile, 13 tests verts
- [x] CLI `perimeter example / verify / blur / receipt`
- [x] Démo PWA deux téléphones (`apps/demo/`) — floutage simulé
- [x] Site statique (`apps/site/`)
- [x] Feuille de route 8 semaines (`PLAN.md`)
- [x] Préparer le test de la démo sur un vrai téléphone
      (2026-12-07) — correctifs mobiles appliqués dans
      `apps/demo/index.html` (cibles tactiles 44 px, pas de
      débordement, repli `roundRect`, démo autonome), JS vérifié
      (`node --check` OK), démo servie en local HTTP 200.
      Guide complet : `TEST-PHONE.md`.
      **Reste à faire par Amadou : le vrai test sur son téléphone
      (façon A, 30 secondes).**
- [x] Préparer le test avec 3 personnes extérieures (2026-12-07)
      — checklist dans `TEST-PHONE.md` §3 (comprise en 10 secondes,
      sans explication ? + mots exacts). **Tests à faire par Amadou.**
- [x] Vidéo 60 secondes — script + storyboard complets
      (2026-12-07) : `VIDEO-60S.md` (4 plans 0–10 / 10–30 / 30–50 /
      50–60 s, voix off exacte, checklist de tournage).
      Teaser concept généré par IA : `video/perimeter-teaser-10s.mp4`
      (~10 s) + `video/perimeter-teaser-still.webp`, avec
      `video/README.md` qui dit honnêtement que c'est une maquette
      animée, pas un enregistrement de la vraie démo.
      **Reste à faire par Amadou : tourner la vraie vidéo avec
      2 téléphones dans un café.**
- [x] Préparer le premier lieu qui respecte PERIMETER (2026-12-07)
      — `OUTREACH.md` : 10 types de lieux en France par ordre de
      priorité, pitch d'une page en français, message court
      (95 mots) prêt à envoyer, tableau de suivi.
      Aucun lieu réel contacté, aucun nom inventé, aucun accord.
      **Reste à faire par Amadou : choisir sa ville / son quartier
      et contacter les 5 premiers lieux (salle de sport, coworking,
      maison de quartier, café, escalade).**
- [x] Rendre la démo vraiment utilisable sur mobile (2026-12-07)
      — icônes PWA 192/512 PNG, manifeste complet, interrupteurs
      56 × 34 px, audit viewport 14/14 OK, tous les assets HTTP 200.
      Détails : `TEST-PHONE.md` §5.
- [x] Préparer les contacts des 10 premiers lieux (2026-12-07) —
      `OUTREACH.md` : liste, pitch, message de 95 mots, tableau de
      suivi. **Personne contacté. En attente de la ville d'Amadou
      pour personnaliser et envoyer.**
- [x] Préparer l'outreach mondial (2026-12-07) —
      `CONTACTS-MONDE.md` : 16 organisations vérifiées (CNIL, EDPB,
      W3C, IETF, C2PA, Khronos/OpenXR, Google, Meta, Apple,
      Microsoft, EUDI Wallet, EFF, Access Now, Privacy
      International, noyb, EPIC), canaux publics uniquement, pitch
      FR (111 mots) et EN (109 mots), post public (163 car.),
      ordre d'envoi en 3 vagues, tableau de suivi.
      **Statut : prêt à envoyer, en attente de validation d'Amadou.
      Rien n'a été envoyé, personne contacté.**
- [x] v0.2 — PERIMETER-2 (2026-12-07) — `SPEC-V2.md` : format BLE
      exact (10 octets, UUID provisoire, rotation 15 min), Ed25519
      en option (format réel, crypto à venir via `ed25519-dalek`),
      rotation des clés 30 jours, reçu v2.
      Cœur Rust 0.2.0 : `BleAdvertisement` (encode/decode testé,
      exemple de la spec vérifié), types Ed25519 (32/64 octets,
      format validé), chaîne canonique v2, `ReceiptV2`, rotation
      des clés — **22 tests verts** (`cargo test`, 13 v0.1 + 9 v0.2).
      Modules BLE câblés : iOS (`PerimeterBle.swift`, CoreBluetooth),
      macOS (`PerimeterBleMac.swift`), Android (`PerimeterBle.kt`,
      `BluetoothLeAdvertiser`), Windows (`ble.rs` + commandes Tauri,
      statut honnête) — **non testés sur appareil réel**.
      CI : `.github/workflows/ci.yml` (tests Rust + script
      `check_spec.py`, vérifié en local). `PRIVACY.md` (« aucune
      donnée collectée », FR + EN), `STORE.md` (checklist boutiques,
      rien publié, aucun compte créé). Démo Web v0.2 : mode caméra
      réelle optionnel (`getUserMedia`, local uniquement, cadre
      entier flouté, aucun visage reconnu, repli simulé) — JS vérifié
      (`node --check`), démo servie HTTP 200.
      **Poussée sur GitHub le 2026-12-07** (commit
      `0ad82b12`, 60 fichiers). Reste à faire : tester le BLE
      et les apps sur de vrais appareils.
- [x] v0.3 — Ed25519 réel + vérification de reçu + lieu + pont
      + FaceDetector + kit presse (2026-12-07) — `perimeter-core`
      0.3.0 : `ed25519-dalek` 2.x derrière le feature flag
      `ed25519` (désactivé par défaut, zéro-dépendance sans lui) ;
      `sign_ed25519` / `verify_ed25519` réels avec le flag, refus
      explicite sans lui. `cargo test` : **24 tests verts**,
      `cargo test --features ed25519` : **25 tests verts**
      (aller-retour, signal modifié / mauvaise clé / signature
      modifiée rejetés, graine de test fixe). CLI
      `verify-receipt` : reçu valide → code 0, reçu falsifié
      (stored=1) → code 1, vérifié. `VERIFY.md` (5 contrôles,
      ce que ça prouve et ne prouve pas), `PLACE.md` + page lieu
      statique `apps/site/place.html` (HTTP 200), design du pont
      Rust mobile `apps-native/BRIDGE.md` (UniFFI/XCFramework,
      **design seulement, non implémenté**), démo Web v0.3 :
      FaceDetector quand le navigateur le propose (locale, sans
      modèle téléchargé, repli cadre entier flouté — API absente
      sur la plupart des navigateurs) + vérificateur de reçu
      local (SHA-256 via `crypto.subtle`, JS vérifié
      `node --check`, démo HTTP 200), `PRESS.md` (FR + EN,
      aucune couverture inventée). SPEC-V2.md §4.5 mis à jour.
      **Poussée sur GitHub le 2026-12-07** (commit
      `9022157a`, 65 fichiers). Reste à faire : tester le BLE
      et FaceDetector sur de vrais appareils.
- [x] v0.4 — Reçus signés par le lieu + GATT + sécurité + maturité
      open source + UniFFI + site FR/EN (2026-12-07) —
      `perimeter-core` 0.4.0 : `ReceiptV2::sign_with_place_key`
      et `verify_receipt_v2_signed` (Ed25519 réel avec le flag,
      refus explicite sans lui) ; CLI `place-keygen`,
      `place-keygen-from-seed`, `place-sign-receipt` et
      `verify-receipt` avec 4e argument (clé publique du lieu),
      vérifiées de bout en bout : « REÇU VÉRIFIÉ ET SIGNÉ PAR
      LE LIEU ✓ » (code 0), reçu falsifié rejeté (signature
      invalide + `stored: 1`). `SPEC-GATT.md` (service et
      caractéristiques, charge 512 octets max, flux en 7 étapes,
      session 5 s) + `encode_gatt_signal` / `decode_gatt_signal`
      et `encode_gatt_receipt` / `decode_gatt_receipt` testés.
      `SECURITY.md` (modèle de menaces, risques ouverts, aucun
      audit externe), `CHANGELOG.md`, `CONTRIBUTING.md`,
      `EUDI.md` (note de design, non intégré), interface UniFFI
      `crates/perimeter-core/src/perimeter.udl` (**définition
      seulement, liaisons non générées**), site FR/EN
      (`apps/site/index.html`, bascule FR/EN, JS vérifié
      `node --check`, pages HTTP 200). `cargo test` :
      **30 tests verts**, `cargo test --features ed25519` :
      **31 tests verts**. VERIFY.md (6e contrôle), SPEC-V2.md
      §5.1, PLACE.md §4 (clé publique du lieu) mis à jour.
      **Poussée sur GitHub le 2026-12-07** (commit
      `ad7f1dfde3caae02b932076248a094a31166d812`, 71 fichiers).
      Reste à faire : tester le GATT et le BLE sur de vrais
      appareils, générer les liaisons UniFFI (v0.5).
- [x] v0.5 — SDK Web pour caméras + échange simulé de bout en
      bout + kit pilote + lunettes + feuille de route v1.0
      (2026-12-07) — `sdk-web/honour.js` : bibliothèque
      zéro-dépendance pour caméras (parse, expiration,
      décision de floutage, reçu, vérification — SHA-256 pur
      JS), **19 tests Node verts** (`node honour.test.js`),
      hash du signal d'exemple vérifié identique à
      `signal_hash()` en Rust ; page de test navigateur
      (`honour.test.html`). Cœur Rust 0.5.0 :
      `tests/e2e_exchange.rs` (personne → annonce BLE →
      lecture GATT → floutage → reçu signé par le lieu →
      vérification, cas négatifs inclus) + CLI
      `perimeter exchange` (vérifiée sans et avec le flag :
      « REÇU VÉRIFIÉ ✓ » / « REÇU VÉRIFIÉ ET SIGNÉ PAR LE
      LIEU ✓ ») — **32 tests verts** (`cargo test`),
      **34 avec** (`cargo test --features ed25519`).
      `PILOT.md` + page imprimable `apps/site/pilot.html`
      (panneau, fiche de comptage, formulaire d'avis — 3 pages
      A4, QR à générer, aucun chiffre inventé). `GLASSES.md`
      (spec lunettes : Ray-Ban Meta, Vision Pro, Android XR —
      aucun accord, aucun partenariat inventé). `ROADMAP.md`
      (v1.0 = 6 éléments, aucun coché, ordre de travail).
      **Reste à faire : pousser la v0.5 sur GitHub (consigne :
      non poussée), tester le BLE et le GATT sur de vrais
      appareils, utiliser le SDK dans une vraie caméra.**
- [ ] GitHub : dépôt public `hakille/PERIMETER` créé par Amadou le
      2026-12-07 ; v0.4 poussée sur `main` (commit
      `ad7f1dfde3caae02b932076248a094a31166d812`, 71 fichiers).
      Reste : ajouter les icônes PNG (`apps/demo/icon-192.png`,
      `icon-512.png`), la vidéo et `.github/workflows/ci.yml`
      par un `git push` classique, puis pousser la v0.5.
- [ ] Soumettre la spec à la conversation CNIL / CEPD et aux
      attributs EUDI Wallet — **préparé** : voir `CONTACTS-MONDE.md`
      (vague 1 : CNIL, EDPB, W3C/IETF). En attente de la validation
      d'Amadou pour envoyer le premier lot.

## Outils utilisés

- Rust (cargo 1.100.1, édition 2021) — `perimeter-core`, zéro
  dépendance externe par défaut ; `ed25519-dalek` 2.x en option
  (feature flag `ed25519`, v0.3)
- TypeScript / JavaScript vanilla + HTML / CSS — démo PWA et site
  (aucun framework, aucun build, aucune donnée envoyée)
- Python 3 (`http.server`) — pour servir la démo et le site en local
- Recherche : rapport `universal-never-seen-idea-20261207-1025`

## Décisions prises

1. **Projet unique : PERIMETER.** Abandon des projets dispersés
   (Hakille, Aulomi, etc.) pour se concentrer sur un seul.
2. **Un protocole, pas une app.** Comme `robots.txt` : spec +
   bibliothèque de référence. L'utilisateur n'ouvre jamais
   PERIMETER.
3. **Local d'abord, sans compte, sans cloud par défaut.**
   Aucun visage uploadé, appariement local et éphémère.
4. **Signature v0.1 en HMAC-SHA-256** (secret d'appareil),
   Ed25519 via EUDI Wallet prévue en v0.2 — sans prétendre
   être une identité d'État en v0.1.
5. **Démo simulée, étiquetée honnêtement.** Aucun vrai modèle
   de reconnaissance faciale : canvas + formes, avec la mention
   « démo simulée » visible.
6. **Lieux d'abord, pas plateformes.** Premier adoptant visé :
   un lieu avec un devoir de vigilance (école, hôpital, salle
   de sport), pas Meta / Google / Apple.
7. **Ce que PERIMETER ne fera pas :** assistant, chat, paiement,
   score de vérité, base centrale de visages, app à ouvrir.
8. **v0.2 — honnêteté Ed25519 :** le format est réel et testé,
   la cryptographie ne l'est pas. `sign_ed25519` /
   `verify_ed25519` refusent explicitement
   (`Ed25519NotAvailable`) — jamais de fausse signature.
9. **v0.3 — Ed25519 réel :** `ed25519-dalek` 2.x derrière le
   feature flag `ed25519` (désactivé par défaut). Avec le flag,
   signature et vérification réelles, testées (25 tests) ;
   sans le flag, refus explicite, zéro dépendance (24 tests).
   La clé secrète est fournie par l'appelant et vit dans le
   trousseau de l'OS sur un vrai appareil — jamais dans un
   fichier, un log ou un reçu.
10. **v0.3 — reçu vérifiable, pas preuve absolue :** un reçu
    vérifié prouve que le reçu parle de ce signal et affirme
    que rien n'a été stocké — pas qu'une caméra n'a pas menti.
    Voir `VERIFY.md`. C'est dit partout où un reçu apparaît.
9. **v0.2 — BLE :** annonce = indice non signé (10 octets),
   signal complet signé via GATT / `.well-known`. En cas de
   doute, la caméra floute. Pas de connexion persistante,
   pas d'appairage, radio arrêtée quand PERIMETER est désactivé.

## Risques suivis

Voir `PLAN.md` : géants qui ignorent, usurpation, fatigue des
bannières, détournement de l'appariement, standard régulateur
incompatible. Mitigations dans le plan.

## GitHub — snapshots poussés (2026-12-07)

- **Poussé (5e fois) :** v0.4, 71 fichiers UTF-8 — commit
  `ad7f1dfde3caae02b932076248a094a31166d812` sur `main`
  (reçus signés par le lieu, GATT, SECURITY, CHANGELOG,
  CONTRIBUTING, EUDI, UniFFI `.udl`, site FR/EN).
- **Poussé (4e fois) :** v0.3, 65 fichiers UTF-8 — commit
  `9022157a962e7558498170edf1f35999b59e9cd3` sur `main`
  (Ed25519 réel, VERIFY, PLACE, BRIDGE, FaceDetector, PRESS).
- **Poussé (3e fois) :** v0.2, 60 fichiers UTF-8 — commit
  `0ad82b1223d8e2fe2ca14063306cdefa23551373` sur `main`
  (SPEC-V2, BLE, CI script, PRIVACY, STORE, démo caméra réelle).
  `.github/workflows/ci.yml` n'a pas pu passer par cette
  intégration (403, scope workflows) : il reste en local.
- **Poussé (2e fois) :** 52 fichiers UTF-8 — commit
  `2a4902bc0a257340eeff854d5cc47793d1f60c2f` sur `main`
  (apps natives, `CONTACTS-MONDE.md`, démo, vidéo README).
- **Poussé (1re fois) :** 20 fichiers UTF-8, 115,2 Ko au total — commit
  `aba05b3a4a86573a1d8adafb9fbbca5ccfebad73` sur `main`
  (après le commit initial du dépôt `ecda614c661131e2ea87354a2331dc66adf8a55c`).
  Enregistrement de synchro :
  `~/workspace/projects/perimeter.muse-github-snapshot-sync.json`.
- **Non poussée :** la v0.5 (SDK Web `honour.js`, échange simulé
  de bout en bout, kit pilote, spec lunettes, feuille de route
  v1.0) — en local seulement, en attente d'une décision
  d'Amadou pour le prochain push.
- **Manifeste utilisé pour le push :** `/tmp/perimeter-push-manifest.bin`
  (NUL-delimited, hors du dossier source, vérifié le 2026-12-07).
  Commande utilisée :
  `github push-files --owner hakille --repo PERIMETER --branch main
  --message "PERIMETER-1 v0.1 : spec, crate Rust, démo, site"
  --source-dir ~/workspace/projects/perimeter
  --paths-file /tmp/perimeter-push-manifest.bin`.
- **Exclus du snapshot (raison technique) :** `apps/demo/icon-192.png`
  et `icon-512.png` (PNG binaire — `push-files` exige du contenu
  UTF-8 et rejetterait tout le snapshot) et tout `video/`
  (`perimeter-teaser-10s.mp4`, `.webp`, métadonnées temporaires).
  À ajouter ensuite par un `git push` classique depuis la machine
  d'Amadou. Le manifeste de la démo les référence : en leur absence
  ils répondent 404 sans casser la démo (l'icône SVG reste).

## Outreach mondial — CONTACTS-MONDE.md

**Statut :** 🟡 **prêt à envoyer, en attente de validation d'Amadou**
**Fichier :** `CONTACTS-MONDE.md` (2026-12-07)

- **16 organisations, canaux publics vérifiés uniquement** (recherche
  web, 2026-12-07 ; aucune adresse devinée, aucune adresse
  personnelle) : CNIL, EDPB, W3C, IETF, C2PA, Khronos/OpenXR,
  Google (Android XR), Meta (Reality Labs), Apple (Vision Pro),
  Microsoft, EUDI Wallet, EFF, Access Now, Privacy International,
  noyb, EPIC.
- **Brouillons prêts :** pitch français CNIL/EDPB (111 mots),
  pitch anglais Google/Meta/Apple/W3C/IETF (109 mots), post public
  (163 caractères sans le lien, 200 avec) + variante française
  (198 / 235). Aucun ne prétend à un droit légal.
- **Ordre d'envoi en 3 vagues :** vague 1 = CNIL, EDPB, W3C/IETF
  (légitimité et discussion publique d'abord) ; vague 2 = Google,
  Meta, Apple ; vague 3 = Microsoft, EUDI, ONG, C2PA, Khronos.
  Succès = une réponse, un commentaire, un aiguillage — pas un
  oui/non. Post public après la vague 1.
- **Rien n'a été envoyé.** Aucun e-mail, formulaire, message ni
  post soumis ; personne contacté. Le tableau de suivi est dans
  `CONTACTS-MONDE.md` §4.
- **Première décision attendue d'Amadou :** valider l'envoi du
  premier lot (CNIL + EDPB + W3C/IETF).

## Comment lancer

```sh
cd ~/workspace/projects/perimeter/crates/perimeter-core
cargo test
cargo run -- example

cd ~/workspace/projects/perimeter/apps/demo
python3 -m http.server 8000
# http://localhost:8000

cd ~/workspace/projects/perimeter/apps/site
python3 -m http.server 8001
# http://localhost:8001
```
