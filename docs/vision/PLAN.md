# PLAN — Feuille de route solo, 8 semaines

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Projet :** PERIMETER — couche « ne me capte pas » lisible par
les machines. **Développeur :** Amadou, solo (Rust + TypeScript).
**Début :** semaine du 7 décembre 2026. **Objectif v0.1 :**
une spec publiée, une crate Rust qui compile et passe ses tests,
une démo qui montre la magie en 60 secondes, et un premier lieu
qui respecte PERIMETER.

> Règle d'or : ne pas construire une app, une base de données,
> un assistant, un chat ou un paiement. Le jour où PERIMETER
> devient une app à ouvrir, il perd ce qui fait gagner une couche :
> invisibilité, coût marginal nul, confiance.

**Vision long terme (2026-12-07) :** ce plan de 8 semaines est
le début d'un plan plus long — **`VISION.md`** (10 ans, lignes
rouges, métrique nord), **`ANALYSIS.md`** (analyse honnête,
leçon de Do Not Track, risques mortels), **`VERSIONS.md`**
(v1.0 → v3.0) et **`PLAN-LONG-TERME.md`** (12 mois par
trimestre, puis années 2–5, critères d'arrêt à chaque étape).

---

## Semaines 1–2 — Spec + « pourquoi »

- [x] Spec PERIMETER-1 rédigée (`SPEC.md`) : transports, 4 drapeaux,
      `allow` avec expiration, signature, limites explicites.
- [x] README en une page avec les chiffres sourcés (CNIL, Meta).
- [ ] Relire la spec à voix haute : un inconnu doit la comprendre
      en 3 minutes. Corriger tout jargon.
- [ ] Publier la spec en lecture seule (page du site, pas encore
      de dépôt public — décision à prendre en semaine 8).
- [ ] Liste de 10 lieux à contacter (école, salle de sport,
      hôpital, coworking) — avec un contact nommé par lieu.

**Livrable :** `SPEC.md` + `README.md` (fait).

## Semaines 3–6 — Cœur Rust + démo

- [x] Crate `perimeter-core` : parse/validation, signature
      HMAC-SHA-256, floutage de référence, reçu.
- [x] 13 tests unitaires, `cargo test` vert.
- [x] CLI `perimeter example / verify / blur / receipt`.
- [x] Démo PWA deux téléphones (`apps/demo/`) : signal, floutage
      **simulé** en direct sur canvas, reçu, JSON affiché.
- [x] Préparer le test de la démo sur un vrai téléphone
      (2026-12-07) : correctifs mobiles dans `apps/demo/index.html`,
      guide `TEST-PHONE.md`. Le vrai test sur téléphone reste à
      faire par Amadou.
- [x] Préparer le test avec 3 personnes extérieures (2026-12-07) :
      checklist dans `TEST-PHONE.md` §3. Les 3 tests restent à
      faire par Amadou.
- [x] Site statique (`apps/site/`) en ligne en local, liens vérifiés.

**Livrable :** crate + démo + site (fait, à tester sur mobile).

## Semaines 6–8 — Vidéo + premier lieu

- [x] **Script vidéo 60 secondes** (2026-12-07) : `VIDEO-60S.md`
  complet (0–10 / 10–30 / 30–50 / 50–60 s, voix off exacte,
  storyboard, checklist). Teaser concept IA :
  `video/perimeter-teaser-10s.mp4` (maquette animée, pas un
  enregistrement — voir `video/README.md`).
  **À tourner par Amadou** avec deux téléphones, lumière du jour,
  aucun visage réel non consentant à l'image.
- [x] Liste des 10 lieux à contacter (2026-12-07) : `OUTREACH.md`
  (types de lieux, pitch d'une page, message de 95 mots, tableau
  de suivi). Aucun lieu réel contacté, aucun nom inventé.
- [x] Ville choisie (**Paris**) et 5 premiers lieux vérifiés
      (commit `5aa5919` — [`../outreach/PARIS.md`](../outreach/PARIS.md) :
      salle de sport, coworking, maison de quartier, café, escalade).
      **Aucun lieu encore contacté.**
- [ ] Contacter les premiers lieux à Paris : proposer le badge
      « Nos caméras respectent PERIMETER » + une page
      `.well-known/perimeter` pour le lieu. **À faire par Amadou
      (choisir les 3 premiers dans `PARIS.md` et envoyer/appeler).**
- [ ] **Premier lieu qui respecte** : un lieu accepte d'afficher
      le panneau et de publier sa politique. C'est le lancement,
      pas les plateformes.
- [ ] Soumettre la spec à la conversation CNIL / CEPD et à la
      discussion sur les attributs EUDI Wallet — non comme un
      pitch commercial, mais comme une réponse publique et
      implémentable à une question que les régulateurs ont
      déjà posée. Ne rien affirmer sur le plan juridique sans
      avis juridique (voir SPEC.md §8).

**Livrable :** vidéo + 1 lieu. **Reste à faire sur le terrain.**

## v0.2 — PERIMETER-2 (construite le 2026-12-07, non poussée sur GitHub)

- [x] Spec PERIMETER-2 (`SPEC-V2.md`) : format BLE exact (10
      octets, UUID provisoire, rotation 15 min), Ed25519 en option
      (format réel, crypto à venir), rotation des clés 30 jours,
      reçu v2.
- [x] Cœur Rust 0.2.0 : BLE encode/decode, types Ed25519,
      canonique v2, `ReceiptV2` — 22 tests verts.
- [x] Modules BLE câblés sur iOS / Android / macOS / Windows —
      **non testés sur appareil réel** (TODO dans chaque fichier).
- [x] CI (`.github/workflows/ci.yml` + `check_spec.py`, vérifié
      en local), `PRIVACY.md`, `STORE.md`.
- [x] Démo Web v0.2 : mode caméra réelle optionnel, local,
      cadre entier flouté, aucun visage reconnu — JS vérifié,
      HTTP 200.
- [ ] Pousser la v0.2 sur GitHub (décision d'Amadou).
- [ ] Tester le BLE sur de vrais appareils (2 téléphones, 2–3 m).
- [ ] Brancher la vraie crypto Ed25519 (`ed25519-dalek`,
      feature flag) — v0.2.1 / v0.3, jamais de fausse signature.

**Réel vs simulé en v0.2 :** réel — parse/validation, HMAC,
format BLE, format Ed25519, reçu v2, CI, démo HTTP 200.
Câblé non testé — diffusion BLE sur les 4 OS, mode caméra
réelle (cadre flouté, pas de reconnaissance faciale). Pas encore
implémenté — cryptographie Ed25519, lecture GATT du signal
complet, intégration EUDI Wallet, révocation centralisée.

## v0.3 — Ed25519 réel + reçu vérifiable + lieu + pont + FaceDetector (construite le 2026-12-07, non poussée sur GitHub)

- [x] Vraie crypto Ed25519 (`ed25519-dalek` 2.x, feature flag
      `ed25519`, désactivé par défaut) — cœur Rust 0.3.0 :
      24 tests verts sans le flag, 25 avec (`cargo test
      --features ed25519`).
- [x] Vérification de reçu (`VERIFY.md` + CLI
      `verify-receipt` + section dans la démo Web) : 5 contrôles,
      locaux, avec la limite honnête — un reçu vérifié n'est
      pas une preuve qu'une caméra n'a pas menti.
- [x] Guide lieu (`PLACE.md`) + page lieu statique
      (`apps/site/place.html`, sans backend).
- [x] Design du pont `perimeter-core` mobile
      (`apps-native/BRIDGE.md` : UniFFI, XCFramework, `.so`
      Android) — **design seulement, non implémenté**.
- [x] Démo Web v0.3 : FaceDetector du navigateur quand il
      existe (locale, sans modèle téléchargé, repli cadre
      entier flouté) + vérificateur de reçu local.
- [x] Kit presse (`PRESS.md`, FR + EN, aucune couverture
      inventée). SPEC-V2.md §4.5 mis à jour.
- [ ] Pousser la v0.3 sur GitHub (décision d'Amadou).
- [ ] Tester FaceDetector et le BLE sur de vrais appareils
      (2 téléphones, 2–3 m).
- [ ] Implémenter le pont UniFFI (v0.4), puis discussion
      EUDI Wallet.

**Réel vs simulé en v0.3 :** réel — parse/validation, HMAC,
Ed25519 (avec le flag), format BLE, reçu v2 et sa vérification,
FaceDetector quand le navigateur le propose. Câblé non testé —
diffusion BLE sur les 4 OS, caméra réelle de la démo.
Non implémenté — pont Rust mobile, signature Ed25519 des
reçus par les lieux, intégration EUDI Wallet, révocation
centralisée.

## v0.4 — Reçus signés par le lieu + GATT + sécurité + maturité open source (construite le 2026-12-07, non poussée sur GitHub)

- [x] Reçus signés par le lieu (`SPEC-V2.md` §5.1, `VERIFY.md`
      6e contrôle, `PLACE.md` §4) : paire de clés Ed25519 du
      lieu (`place-keygen`, `place-keygen-from-seed`),
      signature du reçu (`place-sign-receipt`,
      `ReceiptV2::sign_with_place_key`), vérification signée
      (`verify_receipt_v2_signed`, CLI `verify-receipt` avec
      4e argument) — vérifiée de bout en bout : « REÇU
      VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓ », reçu falsifié rejeté.
- [x] Lecture GATT du signal complet (`SPEC-GATT.md` :
      service et caractéristiques, charge 512 octets max,
      flux en 7 étapes, session 5 s) + encode/decode Rust
      testés (`encode_gatt_signal`, `decode_gatt_signal`,
      `encode_gatt_receipt`, `decode_gatt_receipt`).
- [x] Sécurité (`SECURITY.md`) : modèle de menaces,
      mitigations, risques ouverts, signalement de
      vulnérabilité — aucun audit externe, dit honnêtement.
- [x] Maturité open source : `CHANGELOG.md` (v0.1 → v0.4),
      `CONTRIBUTING.md`, note de design EUDI (`EUDI.md`,
      non intégré).
- [x] Interface UniFFI écrite
      (`crates/perimeter-core/src/perimeter.udl`) —
      **définition seulement, liaisons non générées** ;
      `BRIDGE.md` mis à jour.
- [x] Site FR / EN (`apps/site/index.html`, bascule FR/EN,
      sans ressource externe, JS vérifié, pages HTTP 200).
- [x] Cœur Rust 0.4.0 : 30 tests verts sans le flag,
      31 avec (`cargo test --features ed25519`).
- [ ] Pousser la v0.4 sur GitHub (décision d'Amadou).
- [ ] Tester le GATT et le BLE sur de vrais appareils
      (2 téléphones, 2–3 m).
- [ ] Générer les liaisons UniFFI (v0.5) et valider la
      syntaxe UDL avec `uniffi-bindgen`.

**Réel vs simulé en v0.4 :** réel — parse/validation, HMAC,
Ed25519 (avec le flag), format BLE, format GATT, reçu v2,
sa vérification et sa signature par le lieu (CLI vérifiée
de bout en bout), FaceDetector quand le navigateur le
propose. Câblé non testé — diffusion BLE sur les 4 OS,
lecture GATT entre deux appareils réels, caméra réelle de
la démo. Non implémenté — pont Rust mobile (interface
écrite, liaisons non générées), intégration EUDI Wallet,
révocation centralisée.

## v0.5 — SDK Web + échange simulé + kit pilote + lunettes + feuille de route v1.0 (construite le 2026-12-07, non poussée sur GitHub)

- [x] SDK Web pour caméras (`sdk-web/honour.js`, zéro
      dépendance, zéro build) : parse, expiration, décision de
      floutage, reçu, vérification — SHA-256 pur JS, mêmes
      règles que `perimeter-core` (chaîne canonique et hash
      vérifiés identiques à la crate Rust). 19 tests Node
      (`node honour.test.js`, aucun framework) + page de test
      navigateur (`honour.test.html`). Pas de détection de
      visage, pas de signature Ed25519, pas de BLE dans le SDK.
- [x] Échange complet simulé de bout en bout
      (`tests/e2e_exchange.rs` + CLI `perimeter exchange`) :
      personne → annonce BLE → lecture GATT → floutage →
      reçu (signé par le lieu avec le flag) → vérification ;
      cas négatifs inclus (signal expiré, reçu falsifié).
      Cœur Rust 0.5.0 : 32 tests verts sans le flag, 34 avec
      (`cargo test --features ed25519`).
- [x] Kit pilote 1 jour (`PILOT.md` + page imprimable
      `apps/site/pilot.html`, 3 pages A4 : panneau, fiche de
      comptage, formulaire d'avis — QR à générer, aucun
      chiffre inventé).
- [x] Spec lunettes connectées (`GLASSES.md`) : Ray-Ban Meta,
      Vision Pro, Android XR — aucun accord, aucun partenariat
      inventé, test en 5 étapes sans fabricant.
- [x] Feuille de route vers la v1.0 (`ROADMAP.md`) : 6 éléments,
      statut honnête par élément (aucun coché), ordre de
      travail, ce qu'il faut d'Amadou.
- [x] Pousser la v0.5 sur GitHub (commit `290c3e3`).
- [ ] Tester le BLE et le GATT sur de vrais appareils
      (2 téléphones, 2–3 m).
- [ ] Utiliser le SDK Web dans une vraie caméra.

**Réel vs simulé en v0.5 :** réel — parse/validation, HMAC,
Ed25519 (avec le flag), format BLE, format GATT, reçu v2,
sa vérification et sa signature par le lieu, FaceDetector
quand le navigateur le propose, SDK Web (hash identique à
la crate Rust), échange simulé (test d'intégration + CLI).
Câblé non testé — diffusion BLE sur les 4 OS, lecture GATT
entre deux appareils réels, caméra réelle de la démo.
Non implémenté — pont Rust mobile (interface écrite,
liaisons non générées), intégration EUDI Wallet, révocation
centralisée.

## v0.6 — Durcissement sécurité, restructuration `docs/`, SDK Web v0.6, OpenXR & CI complète (2026-12-08)

- [x] Validation de `perimeter.udl` avec `uniffi 0.28.3`
      (commit `e6a6a55`, parse OK) et ajout des annotations
      `[Throws]` en v0.6 — **liaisons Swift/Kotlin non encore
      générées ni intégrées**.
- [x] Brouillon de mapping PERIMETER × OpenXR
      (commit `932c20c`, [`../specs/SPEC-OPENXR.md`](../specs/SPEC-OPENXR.md),
      discussion `KhronosGroup/OpenXR-Docs` #216 — aucun accord
      fabricant) + moteur de politique `evaluate_openxr_frame` en Rust.
- [x] Restructuration `docs/{specs,guides,vision,outreach}/` +
      hub [`../README.md`](../README.md), diagramme Mermaid et
      nettoyage des chemins locaux.
- [x] Durcissement sécurité `perimeter-core` 0.6.0 (parseur JSON
      RFC 8259, anti-injection de délimiteurs, bornes `u32`,
      `verify_strict` Ed25519 + zéroïsation mémoire, correctif
      `place-keygen` `/dev/urandom`, `KeyRing`, `ReceiptChain` /
      Merkle, `GattSession` + ATT MTU, vecteurs d'or, nouvelles
      commandes CLI `audit`, `vectors`, `gatt-sim`, `openxr-sim`,
      `chain-sim`).
- [x] SDK Web v0.6.0 (UMD + ESM + TypeScript, BLE/GATT/Ed25519/
      rédaction/Web Bluetooth), refonte `apps/site` & `apps/demo`
      (Simulateur de terrain, QR SVG hors-ligne, PWA/SW corrigés),
      correctifs apps natives, CI GitHub Actions 4 jobs (incluant
      parité Rust ↔ JS).
- [ ] Tester le BLE et le GATT sur de vrais appareils physiques.
- [ ] Contacter les premiers lieux parisiens (`PARIS.md`) et
      exécuter le pilote 1 jour (`PILOT.md`).
- [ ] Tourner la vraie vidéo 60 secondes (`VIDEO-60S.md`).
- [ ] Générer les liaisons UniFFI (XCFramework / `.so`).

## Après la v0.6 — vers la v1.0 (voir [`ROADMAP.md`](ROADMAP.md))

- La v1.0 exige 6 preuves terrain (BLE réel, GATT réel, premier
  lieu à Paris, pont UniFFI généré, boutiques, vague 1 de
  l'outreach) — **0 / 6 cochées en v0.6.0**. Ordre de travail :
  test sur appareils réels → premier lieu à Paris (pilote 1 jour)
  → pont UniFFI → outreach vague 1 → boutiques → vidéo 60 s.
- Deuxième spec de la même famille (KNOCK, puis ME-FILE) — même
  transport, polarité opposée — seulement après que PERIMETER
  a prouvé qu'une diffusion personnelle peut être respectée.
- Ne pas ajouter : assistant, chat, paiement, score de vérité,
  base centrale de visages.

## Risques et tueurs — avec mitigations

| Risque | Ce qui se passe si… | Mitigation |
|---|---|---|
| **Les géants ignorent PERIMETER** | Meta / Google / Apple ne respectent pas le signal ; le protocole meurt. | Commencer là où la loi mord déjà : écoles, hôpitaux, lieux de travail, espace public européen — et là où *respecter* est un argument de vente, pas un coût. Ne pas attendre les plateformes. |
| **Usurpation / abus** | Quelqu'un diffuse « ne me capte pas » pour échapper à une caméra de sécurité légitime. | Les drapeaux sont des *demandes*, pas des droits sur la sécurité / CCTV — la spec le dit explicitement. `no-identify` ≠ invisible pour la sécurité. |
| **Fatigue des bannières** | PERIMETER devient un pop-up à chaque coin de rue, ignoré comme les cookies. | Réglé une fois, silencieux par défaut, vérifiable par le reçu — jamais un pop-up. |
| **Détournement de l'appariement** | Un appariement signal↔visage servirait à identifier justement ceux qui ont refusé. | **Aucun appariement en sémantique v1** (mode scène, décision du 2026-12-14) : présence ⇒ toute la scène protégée, aucune identité retenue, code ouvert et auditable. Par personne = v2+ seulement. |
| **Un régulateur impose un standard incompatible** | La CNIL / le CEPD exige un autre format. | Garder la spec minuscule et mappable sur ce que le CEPD / la CNIL exigeront éventuellement. |
| **La démo est prise pour du vrai** | Quelqu'un croit que la démo PWA reconnaît vraiment des visages. | Étiqueter partout « démo simulée » : aucun visage réel reconnu, aucun modèle, aucune photo envoyée (fait dans `apps/demo/`). |

## Critères d'arrêt / de pivot

- Si, après les 10 lieux contactés, **aucun** n'accepte même
  d'afficher le panneau : ne pas coder plus. Revenir à la spec,
  demander aux lieux pourquoi, et pivoter vers KNOCK (même
  transport, autre besoin) plutôt que d'ajouter des fonctionnalités.
- Si la démo n'est pas comprise en 10 secondes par 3 personnes
  extérieures : simplifier la démo, pas la spec.

## Sources des chiffres

Voir `README.md` et `SPEC.md` §11. Aucun chiffre nouveau
n'est inventé dans ce plan : les prévisions (ex. TrendForce)
sont étiquetées comme prévisions, pas comme faits.
