# Documentation PERIMETER

Index central de la documentation du protocole PERIMETER (« ne me capte pas », lisible par les machines).
Chaque document distingue explicitement ce qui est **réel** (testé en local), **simulé / câblé non testé** (sans matériel physique), et **hors périmètre / brouillon**.

Retour à la racine : [`README.md`](../README.md) · [`CHANGELOG.md`](../CHANGELOG.md) · [`SECURITY.md`](../SECURITY.md) · [`PRIVACY.md`](../PRIVACY.md) · [`CONTRIBUTING.md`](../CONTRIBUTING.md)

---

## 1. Spécifications (`docs/specs/`)

| Document | Contenu | Statut |
|---|---|---|
| [`SPEC.md`](specs/SPEC.md) | Spécification **PERIMETER-1** : transports (BLE, `.well-known`, QR/NFC), 4 drapeaux (`no-face`, `no-voice`, `no-identify`, `no-retain`), exceptions `allow`, signature HMAC-SHA-256, limites juridiques (§8) | Implémenté et testé (`perimeter-core` + `sdk-web`) |
| [`SPEC-V2.md`](specs/SPEC-V2.md) | Spécification **PERIMETER-2** : annonce BLE exacte de 10 octets, Ed25519 en option, rotation des clés (30 j), reçu v2 et signature du lieu (§5.1) | Implémenté et testé en Rust (`--features ed25519`) ; radio non testée sur appareils réels |
| [`SPEC-GATT.md`](specs/SPEC-GATT.md) | Lecture **GATT** du signal complet : service `...0001`, caractéristiques `...0002` (signal) et `...0003` (reçu), 770 octets max (JSON ≤ 768), session ≤ 5 s, repli floutage par prudence | Format + machine à états sans-I/O testés en Rust ; radio GATT non testée sur appareils réels |
| [`SPEC-OPENXR.md`](specs/SPEC-OPENXR.md) | **PERIMETER × OpenXR** mapping draft (EN) : où le signal vit dans un runtime XR (passthrough, capture, reçu, indicateur) — KhronosGroup/OpenXR-Docs issue #216 | Brouillon de discussion (aucun accord Khronos / fabricant) ; moteur de politique simulé en Rust |
| [`SPEC-WASM.md`](specs/SPEC-WASM.md) | Interface binaire **WebAssembly** (`perimeter-wasm` v0.7) : ABI mémoire linéaire brute sans `wasm-bindgen`, 11 exports, convention `u64` `(ptr << 32) \| len`, exécution déterministe en bac à sable | Implémenté et testé (`wasm32-unknown-unknown` + `--features ed25519` en CI) ; n'accorde aucun accès BLE périphérique |
| [`SPEC-TRANSPARENCY.md`](specs/SPEC-TRANSPARENCY.md) | Couche de **transparence cryptographique sans PII** (v0.7) : `ReceiptChain`, arbre de Merkle SHA-256 ($O(\log N)$), engagements de présence salés (`PERIMETER-COMMIT-V1\0`), nullifiers 15 min (`PERIMETER-NULLIFIER-V1\0`), `VenueAuditBundle` | Implémenté et testé (`perimeter-core`, `perimeter-wasm`, `sdk-web`) ; simulation multi-caméras locale sans matériel physique |
| [`SPEC-PLACE-POLICY.md`](specs/SPEC-PLACE-POLICY.md) | Politique de lieu signée (`PERIMETER-PLACE-1`, plancher protocolaire : `warn-only` n'est jamais conforme), révocation signée, non-honneur déclaré (`PERIMETER-NON-HONOUR-1`), `allow` durci (scopes opaques, ≤ 15 min, exemption sous politique signée) | Implémenté et testé en Rust (`perimeter-core`, `--features ed25519`) ; parité SDK web à faire, aucun lieu adoptant |
| [`GLASSES.md`](specs/GLASSES.md) | Spécification **lunettes connectées** (Ray-Ban Meta, Vision Pro, Android XR) et test en 5 étapes sans fabricant | Brouillon technique (aucun accord, aucun partenariat) |
| [`EUDI.md`](specs/EUDI.md) | Note de design **EUDI Wallet** : comment le portefeuille d'identité européen pourrait porter le signal un jour | Note de design uniquement — non intégré |

## 2. Guides pratiques (`docs/guides/`)

| Document | Contenu | Statut |
|---|---|---|
| [`PLACE.md`](guides/PLACE.md) | Guide pour un lieu qui respecte PERIMETER (`.well-known/perimeter` du lieu, page publique `apps/site/place.html`, panneau, génération de clé et signature des reçus) | Prêt pour un premier lieu |
| [`PILOT.md`](guides/PILOT.md) | Kit pilote 1 jour pour le premier lieu (panneau, fiche de comptage, formulaire d'avis — page imprimable [`apps/site/pilot.html`](../apps/site/pilot.html)) | Prêt — aucun pilote réalisé à ce jour |
| [`VERIFY.md`](guides/VERIFY.md) | Vérifier un reçu PERIMETER : 5 contrôles + 6e contrôle (signature Ed25519 du lieu), ce qu'un reçu prouve et ce qu'il ne prouve **pas** | Implémenté en CLI Rust, `perimeter-wasm`, `sdk-web` et démo Web |
| [`TEST-PHONE.md`](guides/TEST-PHONE.md) | Tester la démo PWA sur un vrai téléphone + protocole de test avec 3 personnes extérieures | Guide prêt — test physique à réaliser par Amadou |
| [`STORE.md`](guides/STORE.md) | Checklist de publication boutiques (App Store, Google Play, Microsoft Store) | Préparation seulement — rien publié |
| [`VIDEO-60S.md`](guides/VIDEO-60S.md) | Script complet et storyboard de la vidéo de 60 secondes (2 téléphones, un café) | Script prêt — vidéo réelle à tourner (voir aussi [`video/README.md`](../video/README.md)) |

## 3. Vision & Feuille de route (`docs/vision/`)

| Document | Contenu | Statut |
|---|---|---|
| [`ROADMAP.md`](vision/ROADMAP.md) | Feuille de route vers la **v1.0** : 6 preuves concrètes sur appareils et lieux réels, ordre de travail recommandé | 0 / 6 preuves terrain cochées (le code seul ne suffit pas pour la v1.0) |
| [`RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md`](vision/RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md) | Recherche protection par personne (sémantique v2+) : problème d'appariement signal↔visage, approches candidates et verdicts, critères d'évidence avant toute spec | **Recherche ouverte — ni spec, ni promesse, ni date** ; la v1 reste le mode scène |
| [`VISION.md`](vision/VISION.md) | Vision à 10 ans : monde visé, 7 lignes rouges immuables, métrique nord (personnes protégées) | Référence directrice |
| [`ANALYSIS.md`](vision/ANALYSIS.md) | Analyse stratégique honnête : marché, leçon de *Do Not Track*, SWOT, 8 risques mortels, critères de succès et d'échec | Référence stratégique |
| [`VERSIONS.md`](vision/VERSIONS.md) | Trajectoire long terme **v1.0 → v3.0** : périmètre, conditions d'entrée et hors-périmètre de chaque palier | Référence produit |
| [`PLAN-LONG-TERME.md`](vision/PLAN-LONG-TERME.md) | Plan opérationnel sur 12 mois par trimestre, puis années 2 à 5, coûts et critères d'arrêt | Référence exécution |
| [`PLAN.md`](vision/PLAN.md) | Feuille de route solo initiale (8 semaines) et journal des itérations v0.1 → v0.7 | Journal de progression |
| [`PROJECT.md`](vision/PROJECT.md) | Suivi de projet : jalons, décisions d'architecture, historique des synchronisations GitHub | Suivi interne |

## 4. Outreach & Presse (`docs/outreach/`)

| Document | Contenu | Statut |
|---|---|---|
| [`PRESS.md`](outreach/PRESS.md) | Kit presse FR + EN : résumés 1 phrase / 30 s, chiffres sourcés, citations d'Amadou, liens | Prêt — aucune couverture presse à ce jour |
| [`OUTREACH.md`](outreach/OUTREACH.md) | Stratégie de prise de contact des premiers lieux en France (10 types de lieux, pitch, message 95 mots, suivi) | Outreach envoyé depuis le 2026-12-07 ; aucun lieu n'a accepté, aucun pilote (sections historiques datées 2026-12-07) |
| [`PARIS.md`](outreach/PARIS.md) | Sélection de 5 premiers lieux vérifiés à **Paris** (salle de sport, coworking, maison de quartier, café, escalade) | Ville choisie (Paris), outreach envoyé ; aucun lieu n'a accepté (suivi historique daté 2026-12-07) |
| [`CONTACTS-MONDE.md`](outreach/CONTACTS-MONDE.md) | 16 organisations publiques vérifiées (CNIL, EDPB, W3C, IETF, C2PA, Khronos/OpenXR, plateformes, EUDI, ONG) en 3 vagues | Première vague envoyée depuis le 2026-12-07, réponses partielles (voir `README.fr.md` / `ROADMAP.md`) ; le fichier garde son état de préparation daté |

## 5. Composants techniques

- **Cœur Rust :** [`crates/perimeter-core/README.md`](../crates/perimeter-core/README.md) — bibliothèque de référence, CLI (`exchange`, `audit`, `vectors`, `gatt-sim`, `openxr-sim`, `chain-sim`, `mesh-sim`, `commitment-sim`), tests et vecteurs d'or.
- **Moteur WebAssembly :** [`crates/perimeter-wasm/`](../crates/perimeter-wasm/) — compilation `wasm32-unknown-unknown` sans `wasm-bindgen`, ABI mémoire linéaire brute + Ed25519 réel en navigateur / Node.js / Edge ([`SPEC-WASM.md`](specs/SPEC-WASM.md)).
- **SDK Web :** [`sdk-web/README.md`](../sdk-web/README.md) — SDK caméras JavaScript/TypeScript (signaux, BLE, GATT, Ed25519, rédaction, Merkle & engagements).
- **Laboratoire Spatial 3D AR :** [`apps/site/spatial.html`](../apps/site/spatial.html) — simulateur spatial 3D interactif multi-caméras / passthrough OpenXR dans le navigateur (simulation visuelle reliée aux primitives réelles, sans casque XR physique).
- **Démo PWA :** [`apps/demo/README.md`](../apps/demo/README.md) — démo locale deux téléphones + vérificateur de reçu.
- **Apps natives & pont UniFFI :** [`apps-native/APPS.md`](../apps-native/APPS.md) · [`apps-native/BRIDGE.md`](../apps-native/BRIDGE.md) · [`apps-native/DESIGN.md`](../apps-native/DESIGN.md).
- **Vidéo :** [`video/README.md`](../video/README.md) — note sur le teaser concept et le script de la vraie vidéo.

## 6. Fusion v0.5 + v0.7 (arbre unifié, 2026-12-14, poussé sur GitHub : commit `dd42e433`, voir [`CHANGELOG.md`](../CHANGELOG.md) ; l'arbre local peut être en avance)

- [`MERGE.md`](../MERGE.md) — inventaire de fusion : ce qui vient d'où,
  doublons, décisions UDL / métadonnées / `validate_signal`, contenu
  exact d'un futur push.
- [`PORT-V07-REPORT.md`](../PORT-V07-REPORT.md) — portage du pont UniFFI
  sur la base v0.7.0, résultats de tests réels.
- [`crates/perimeter-uniffi/README.md`](../crates/perimeter-uniffi/README.md)
  — contrat du pont : `perimeter.udl` canonique dans cette crate,
  23 fonctions, 5 métadonnées, sémantique `validate_signal`.
- [`wave-v05-docs/README.md`](../wave-v05-docs/README.md) — archive
  rangée des documents v0.5 importés (unique / doublons identiques /
  fusionnés dans les guides / fusion en attente pour specs, vision,
  outreach). La documentation vivante reste ce dossier `docs/`.
