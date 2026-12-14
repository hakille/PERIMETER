# Feuille de route — vers PERIMETER v1.0 (v0.6)

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Définition de la v1.0 :** PERIMETER est utilisable par une
personne réelle, dans un lieu réel, avec des appareils réels —
pas seulement en simulation. La sémantique à prouver est la
**sémantique v1 « mode scène »** (décision du 2026-12-14) :
signal entendu ⇒ tous les visages détectés floutés, aucune
identité retenue. La protection par personne n'est pas un
critère v1.0 : c'est une feuille de route v2+. La v1.0 n'est pas « plus de
fonctionnalités » : c'est la preuve que le protocole marche
hors de cette machine.

**Statut au 2026-12-08 (v0.6.0) :** aucun élément de la v1.0
n'est encore coché (**0 / 6**). Tout ce qui est « fait » en v0.6.0
est du code durci/testé en local/CI et de la documentation — pas
une preuve sur appareil physique ni dans un lieu réel. Ce fichier
dit honnêtement où en est chaque élément, et qui doit agir
(Amadou, un lieu, un fabricant, un régulateur).

## 0. Vision long terme

Cette feuille de route vers la v1.0 est le premier pas d'un
plan plus long, écrit comme si PERIMETER était notre propre
projet :

- **[`VISION.md`](VISION.md)** — la vision à 10 ans : le monde quand
  PERIMETER marche partout, ce qu'il ne deviendra jamais
  (7 lignes rouges), les principes qui ne changent jamais,
  et la métrique nord (personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie), pas utilisateurs).
- **[`ANALYSIS.md`](ANALYSIS.md)** — l'analyse honnête : marché et timing,
  ce qui existe déjà (dont la leçon de Do Not Track), SWOT,
  les 8 risques qui peuvent tuer PERIMETER, et ce qui
  prouverait que ça marche ou que ça a échoué.
- **[`VERSIONS.md`](VERSIONS.md)** — les versions loin devant : v1.0, v1.5,
  v2.0, v3.0, chacune avec son but, son périmètre, ses
  conditions d'entrée et son hors-périmètre.
- **[`PLAN-LONG-TERME.md`](PLAN-LONG-TERME.md)** — le plan concret : les 12
  prochains mois par trimestre, puis les années 2 à 5,
  avec jalons, propriétaires, coûts connus et inconnus,
  et critères d'arrêt à chaque étape.

## 1. Ce que la v1.0 exige (6 éléments)

| # | Élément v1.0 | Statut (2026-12-08, mis à jour 2026-12-14 ; référence actuelle : [`ROADMAP.md`](../../ROADMAP.md) à la racine) | Ce qui manque |
|---|---|---|---|
| 1 | **Test BLE réel entre 2 téléphones** : annonce de 10 octets reçue à 2–3 m, rotation de l'`ephemeral_id` toutes les 15 min, floutage de toute la scène (tous les visages détectés) déclenché par l'annonce | 🔴 Non fait | 2 téléphones + les apps natives (`apps-native/`, modules BLE corrigés en v0.6, jamais testés sur matériel). À faire par Amadou (voir [`../guides/TEST-PHONE.md`](../guides/TEST-PHONE.md)). |
| 2 | **Lecture GATT réelle entre 2 téléphones** : signal complet signé lu en ≤ 5 s, vérification Ed25519 côté caméra, déconnexion immédiate | 🔴 Non fait | Même chose : 2 téléphones + apps natives. Format, `GattSession` et découpage ATT MTU testés en Rust seulement (v0.6). |
| 3 | **Premier lieu qui respecte PERIMETER** : un lieu réel affiche le panneau, publie `.well-known/perimeter`, émet des reçus pendant 1 jour (kit pilote [`../guides/PILOT.md`](../guides/PILOT.md)) | 🔴 Non fait | Ville choisie (**Paris**, 5 lieux vérifiés dans [`../outreach/PARIS.md`](../outreach/PARIS.md)), outreach envoyé depuis le 2026-12-07, mais **aucun lieu n'a accepté** et aucun pilote 1 jour réalisé. |
| 4 | **Pont UniFFI généré** : liaisons Swift + Kotlin générées depuis `perimeter.udl`, intégrées dans les apps iOS et Android, tests de parité en CI (même vecteur vérifié par la CLI Rust, iOS et Android) | 🟡 Pont intégré et testé côté Rust (2026-12-14), liaisons Swift/Kotlin **générées mais non compilées côté natif** | Contrat canonique `crates/perimeter-uniffi/src/perimeter.udl` (23 fonctions, 17 erreurs) ; il reste à compiler/intégrer les liaisons (XCFramework / `.so`), les tests de parité en CI et les tests sur appareils réels (voir [`../../apps-native/BRIDGE.md`](../../apps-native/BRIDGE.md)). |
| 5 | **Soumissions aux boutiques** : apps iOS et Android soumises (TestFlight / bêta fermée d'abord), avec la politique `PRIVACY.md` au périmètre honnête ([`../../PRIVACY.md`](../../PRIVACY.md)) | 🔴 Non fait | Comptes développeurs (Apple 99 $/an, Google Play 25 $ une fois — non créés), captures d'écran en français, tests sur appareils réels. Voir [`../guides/STORE.md`](../guides/STORE.md). |
| 6 | **Vague 1 de l'outreach mondial : réponses** : au moins une réponse, un commentaire ou un aiguillage de la CNIL, du CEPD, du W3C ou de l'IETF — pas un oui/non, mais une discussion engagée | 🟡 Discussion engagée, pas de revue substantielle | Vague 1 envoyée depuis le 2026-12-07 ; réponses partielles reçues et fil OpenXR ouvert (`KhronosGroup/OpenXR-Docs` #216, [`../specs/SPEC-OPENXR.md`](../specs/SPEC-OPENXR.md)). Manque : un retour technique substantiel ou une revue, pas seulement des accusés de réception (voir [`ROADMAP.md`](../../ROADMAP.md) racine, critère 6). |

**Règle :** la v1.0 n'est déclarée que quand les 6 éléments
sont cochés. Un seul élément manquant = pas de v1.0. Aucun
raccourci (« la v1.0, c'est quand le code est beau ») n'est
accepté — voir [`PLAN.md`](PLAN.md), critères d'arrêt.

## 2. Ce qui est déjà fait en v0.6 (et ne compte pas pour la v1.0)

- Specs PERIMETER-1 + PERIMETER-2 + GATT + brouillon OpenXR :
  complètes, testées en Rust et vérifiées en CI, mais jamais
  adoptées par un standardisateur.
- Cœur Rust 0.6.0 : architecture modulaire, durcissements sécurité
  (parseur JSON RFC 8259, anti-injection de délimiteurs, `verify_strict`
  Ed25519 + zéroïsation, `KeyRing`, `ReceiptChain` / Merkle,
  `GattSession` + ATT MTU, `evaluate_openxr_frame`, vecteurs d'or,
  `perimeter.udl` validé avec `uniffi 0.28.3`).
- SDK Web v0.6.0 (`sdk-web/`) : UMD + ESM + TypeScript, BLE/GATT/
  Ed25519/rédaction, parité vérifiée en CI contre `perimeter-core` —
  mais jamais déployé dans une vraie caméra de lieu.
- Site & démo Web (`apps/site/`, `apps/demo/`) : refonte complète,
  Simulateur de terrain, QR SVG hors-ligne, PWA corrigée — mais pas
  encore validés sur téléphones réels par 3 testeurs extérieurs.
- Apps natives iOS / Android / macOS / Windows : correctifs v0.6
  appliqués, jamais compilées ni testées sur matériel physique.
- Kit pilote, sélection Paris (5 lieux), spec lunettes, kit presse,
  contacts mondiaux : prêts, jamais exécutés sur le terrain.

Tout cela est du travail réel — mais ce n'est pas une preuve.
La v1.0 est la preuve.

## 3. Ordre de travail recommandé (après la v0.6)

1. **Test sur appareils réels (Amadou, 1 journée)** : démo sur
   son téléphone + 3 personnes extérieures ([`../guides/TEST-PHONE.md`](../guides/TEST-PHONE.md)),
   puis BLE/GATT entre 2 téléphones (éléments 1–2). C'est le
   premier pas — sans lui, rien d'autre n'a de sens.
2. **Premier lieu à Paris (Amadou + 1 lieu, 1 journée)** : choisir
   les 3 premiers lieux dans [`../outreach/PARIS.md`](../outreach/PARIS.md),
   contacter, puis exécuter le pilote 1 jour ([`../guides/PILOT.md`](../guides/PILOT.md))
   et faire le bilan (élément 3). Si le pilote échoue, on corrige —
   on n'étend pas (voir [`PLAN.md`](PLAN.md), critères d'arrêt).
3. **Pont UniFFI (développeur, 1 semaine)** : générer les
   liaisons depuis `perimeter.udl`, intégrer iOS puis Android,
   tests de parité (élément 4).
4. **Outreach vague 1 (Amadou, validation puis envoi)** :
   CNIL + EDPB + W3C/IETF ([`../outreach/CONTACTS-MONDE.md`](../outreach/CONTACTS-MONDE.md)),
   puis attendre les réponses (élément 6). Le post public vient
   après la vague 1.
5. **Boutiques (Amadou, quand 1–4 sont faits)** : comptes,
   TestFlight / bêta fermée, puis soumission (élément 5).
6. **Vidéo 60 secondes (Amadou, 2 téléphones, un café)** :
   [`../guides/VIDEO-60S.md`](../guides/VIDEO-60S.md) — la vraie vidéo,
   pas le teaser IA.

## 4. Après la v1.0 — ce qu'on ne fera pas avant

- Deuxième spec de la même famille (KNOCK, puis ME-FILE) :
  seulement après que PERIMETER a prouvé qu'une diffusion
  personnelle peut être respectée (voir [`PLAN.md`](PLAN.md)).
- Intégration EUDI Wallet : seulement après retour des
  régulateurs (voir [`../specs/EUDI.md`](../specs/EUDI.md)).
- Révocation centralisée : hors scope tant qu'il n'y a pas
  de besoin démontré par un lieu réel (voir [`../specs/SPEC-V2.md`](../specs/SPEC-V2.md) §7).
- Ne jamais ajouter : assistant, chat, paiement, score de
  vérité, base centrale de visages (voir [`PROJECT.md`](PROJECT.md),
  décision n° 7).

## 5. Ce qu'il faut d'Amadou (récapitulatif)

1. Tester la démo sur son vrai téléphone + 3 personnes
   extérieures ([`../guides/TEST-PHONE.md`](../guides/TEST-PHONE.md)).
2. Tester le BLE et le GATT entre 2 téléphones à 2–3 m.
3. Choisir les 3 premiers lieux à **Paris** dans
   [`../outreach/PARIS.md`](../outreach/PARIS.md) et les contacter.
4. Valider l'envoi du premier lot mondial (CNIL + EDPB +
   W3C/IETF, [`../outreach/CONTACTS-MONDE.md`](../outreach/CONTACTS-MONDE.md)).
5. Tourner la vraie vidéo de 60 secondes ([`../guides/VIDEO-60S.md`](../guides/VIDEO-60S.md)).
6. Décider des comptes boutiques (Apple 99 $/an, Google
   Play 25 $ une fois) quand les éléments 1–4 sont faits
   ([`../guides/STORE.md`](../guides/STORE.md)).

Sans ces 6 décisions / actions, la v1.0 ne peut pas être
atteinte — le code seul ne suffit pas.
