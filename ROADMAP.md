# Feuille de route — vers PERIMETER v1.0 (v0.5)

**Définition de la v1.0 :** PERIMETER est utilisable par une
personne réelle, dans un lieu réel, avec des appareils réels —
pas seulement en simulation. La v1.0 n'est pas « plus de
fonctionnalités » : c'est la preuve que le protocole marche
hors de cette machine.

**Statut au 2026-12-07 (v0.5) :** aucun élément de la v1.0
n'est encore coché. Tout ce qui est « fait » en v0.5 est du
code testé en local et de la documentation — pas une preuve
sur appareil réel. Ce fichier dit honnêtement où en est chaque
élément, et qui doit agir (Amadou, un lieu, un fabricant, un
régulateur).

## 0. Vision long terme (2026-12-07)

Cette feuille de route vers la v1.0 est le premier pas d'un
plan plus long, écrit comme si PERIMETER était notre propre
projet :

- **`VISION.md`** — la vision à 10 ans : le monde quand
  PERIMETER marche partout, ce qu'il ne deviendra jamais
  (7 lignes rouges), les principes qui ne changent jamais,
  et la métrique nord (personnes protégées, pas utilisateurs).
- **`ANALYSIS.md`** — l'analyse honnête : marché et timing,
  ce qui existe déjà (dont la leçon de Do Not Track), SWOT,
  les 8 risques qui peuvent tuer PERIMETER, et ce qui
  prouverait que ça marche ou que ça a échoué.
- **`VERSIONS.md`** — les versions loin devant : v1.0, v1.5,
  v2.0, v3.0, chacune avec son but, son périmètre, ses
  conditions d'entrée et son hors-périmètre.
- **`PLAN-LONG-TERME.md`** — le plan concret : les 12
  prochains mois par trimestre, puis les années 2 à 5,
  avec jalons, propriétaires, coûts connus et inconnus,
  et critères d'arrêt à chaque étape.

## 1. Ce que la v1.0 exige (6 éléments)

| # | Élément v1.0 | Statut (2026-12-07) | Ce qui manque |
|---|---|---|---|
| 1 | **Test BLE réel entre 2 téléphones** : annonce de 10 octets reçue à 2–3 m, rotation de l'`ephemeral_id` toutes les 15 min, floutage déclenché par l'annonce | 🔴 Non fait | 2 téléphones + les apps natives (`apps-native/`, modules BLE câblés en v0.2, jamais testés). À faire par Amadou (voir `TEST-PHONE.md`). |
| 2 | **Lecture GATT réelle entre 2 téléphones** : signal complet signé lu en ≤ 5 s, vérification Ed25519 côté caméra, déconnexion immédiate | 🔴 Non fait | Même chose : 2 téléphones + apps natives. Format testé en Rust seulement (v0.4, 31 tests). |
| 3 | **Premier lieu qui respecte PERIMETER** : un lieu réel affiche le panneau, publie `.well-known/perimeter`, émet des reçus pendant 1 jour (kit pilote `PILOT.md`) | 🔴 Non fait | La ville d'Amadou + le choix des 5 premiers lieux (`OUTREACH.md`) + le pilote 1 jour (`PILOT.md`). Aucun lieu contacté, aucun accord. |
| 4 | **Pont UniFFI généré** : liaisons Swift + Kotlin générées depuis `perimeter.udl`, intégrées dans les apps iOS et Android, tests de parité en CI (même vecteur vérifié par la CLI Rust, iOS et Android) | 🟡 Interface écrite, liaisons non générées | Générer les liaisons avec `uniffi-bindgen` (v0.4 : définition seulement), intégrer le XCFramework / les `.so`, tester sur appareils réels (voir `apps-native/BRIDGE.md` §6). |
| 5 | **Soumissions aux boutiques** : apps iOS et Android soumises (TestFlight / bêta fermée d'abord), avec la politique « aucune donnée collectée » (`PRIVACY.md`) | 🔴 Non fait | Comptes développeurs (Apple 99 $/an, Google Play 25 $ une fois — non créés), icônes, captures d'écran en français, tests sur appareils réels. Voir `STORE.md`. |
| 6 | **Vague 1 de l'outreach mondial : réponses** : au moins une réponse, un commentaire ou un aiguillage de la CNIL, du CEPD, du W3C ou de l'IETF — pas un oui/non, mais une discussion engagée | 🔴 Non fait | Validation d'Amadou pour envoyer le premier lot (`CONTACTS-MONDE.md`, vague 1). Rien n'a été envoyé. |

**Règle :** la v1.0 n'est déclarée que quand les 6 éléments
sont cochés. Un seul élément manquant = pas de v1.0. Aucun
raccourci (« la v1.0, c'est quand le code est beau ») n'est
accepté — voir `PLAN.md`, critères d'arrêt.

## 2. Ce qui est déjà fait en v0.5 (et ne compte pas pour la v1.0)

- Spec PERIMETER-1 + PERIMETER-2 + GATT : complètes, testées
  en Rust, mais jamais validées par un standardisateur.
- Cœur Rust 0.5.0 : 32 tests verts (34 avec le flag Ed25519),
  échange complet simulé de bout en bout (v0.5).
- SDK Web `honour.js` : 19 tests, hash vérifié contre la crate
  Rust — mais jamais utilisé par une vraie caméra.
- Apps natives iOS / Android / macOS / Windows : construites,
  jamais compilées sur cette machine (pas de Xcode / Android
  Studio), jamais testées sur appareil réel.
- Kit pilote, spec lunettes, kit presse, contacts mondiaux :
  prêts, jamais utilisés avec un lieu ou un régulateur réel.

Tout cela est du travail réel — mais ce n'est pas une preuve.
La v1.0 est la preuve.

## 3. Ordre de travail recommandé (après la v0.5)

1. **Test sur appareils réels (Amadou, 1 journée)** : démo sur
   son téléphone + 3 personnes extérieures (`TEST-PHONE.md`),
   puis BLE entre 2 téléphones (éléments 1–2). C'est le
   premier pas — sans lui, rien d'autre n'a de sens.
2. **Premier lieu (Amadou + 1 lieu, 1 journée)** : pilote
   1 jour (`PILOT.md`), puis bilan (élément 3). Si le pilote
   échoue, on corrige — on n'étend pas (voir `PLAN.md`,
   critères d'arrêt).
3. **Pont UniFFI (développeur, 1 semaine)** : générer les
   liaisons, intégrer iOS puis Android, tests de parité
   (élément 4).
4. **Outreach vague 1 (Amadou, validation puis envoi)** :
   CNIL + EDPB + W3C/IETF (`CONTACTS-MONDE.md`), puis
   attendre les réponses (élément 6). Le post public vient
   après la vague 1.
5. **Boutiques (Amadou, quand 1–4 sont faits)** : comptes,
   TestFlight / bêta fermée, puis soumission (élément 5).
6. **Vidéo 60 secondes (Amadou, 2 téléphones, un café)** :
   `VIDEO-60S.md` — la vraie vidéo, pas le teaser IA.

## 4. Après la v1.0 — ce qu'on ne fera pas avant

- Deuxième spec de la même famille (KNOCK, puis ME-FILE) :
  seulement après que PERIMETER a prouvé qu'une diffusion
  personnelle peut être respectée (voir `PLAN.md`).
- Intégration EUDI Wallet : seulement après retour des
  régulateurs (voir `EUDI.md`).
- Révocation centralisée : hors scope tant qu'il n'y a pas
  de besoin démontré par un lieu réel (voir SPEC-V2.md §7).
- Ne jamais ajouter : assistant, chat, paiement, score de
  vérité, base centrale de visages (voir `PROJECT.md`,
  décision n° 7).

## 5. Ce qu'il faut d'Amadou (récapitulatif)

1. Tester la démo sur son vrai téléphone + 3 personnes
   extérieures (`TEST-PHONE.md`).
2. Tester le BLE et le GATT entre 2 téléphones à 2–3 m.
3. Donner sa ville / son quartier et choisir les 5 premiers
   lieux (`OUTREACH.md`).
4. Valider l'envoi du premier lot mondial (CNIL + EDPB +
   W3C/IETF, `CONTACTS-MONDE.md`).
5. Tourner la vraie vidéo de 60 secondes (`VIDEO-60S.md`).
6. Décider des comptes boutiques (Apple 99 $/an, Google
   Play 25 $ une fois) quand les éléments 1–4 sont faits
   (`STORE.md`).

Sans ces 6 décisions / actions, la v1.0 ne peut pas être
atteinte — le code seul ne suffit pas.
