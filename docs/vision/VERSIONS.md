# VERSIONS — PERIMETER, de la v1.0 à la v3.0

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Date :** 2026-12-07
**Statut :** plan de versions, pas une promesse. Chaque version
a un but, un périmètre, des conditions d'entrée (ce qui doit
être vrai avant de la commencer) et un hors-périmètre explicite.
Aucun partenariat, aucune approbation, aucune couverture de
presse n'est inventée ici. Les coûts connus sont ceux de
`STORE.md` ; tout le reste est étiqueté « inconnu ».

État de départ (2026-12-07, v0.5) : cœur Rust 0.5.0
(32 tests verts, 34 avec le flag Ed25519), SDK Web
`honour.js` (19 tests Node), spec PERIMETER-1 + PERIMETER-2
+ GATT, apps natives iOS / Android / macOS / Windows
(jamais compilées ni testées sur appareil réel), kit pilote,
spec lunettes, contacts mondiaux (16 organisations, premier
courriel W3C envoyé, le reste à envoyer). **Aucun élément de
la v1.0 n'est coché** (`ROADMAP.md`).

---

## v1.0 — « Ça marche pour de vrai »

**But en une phrase :** une personne réelle, dans un lieu
réel, avec des appareils réels — pas seulement en simulation.

**Périmètre :**

- Test BLE réel entre 2 téléphones (annonce de 10 octets
  reçue à 2–3 m, rotation de l'`ephemeral_id` toutes les
  15 min, floutage de toute la scène — mode scène, sémantique
  v1 — déclenché par l'annonce). **Non fait à ce jour.**
- Lecture GATT réelle entre 2 téléphones (signal complet
  signé lu en ≤ 5 s, vérification Ed25519 côté caméra,
  déconnexion immédiate).
- Premier lieu qui respecte PERIMETER : panneau affiché,
  `.well-known/perimeter` publié, reçus émis pendant 1 jour
  (kit pilote `PILOT.md`), bilan publié (total du jour +
  3 problèmes, sans donnée par personne).
- Pont UniFFI généré : liaisons Swift + Kotlin générées
  depuis `perimeter.udl`, intégrées dans les apps iOS et
  Android, tests de parité en CI (même vecteur vérifié par
  la CLI Rust, iOS et Android).
- Apps iOS et Android soumises (TestFlight / bêta fermée
  d'abord), avec la politique `PRIVACY.md` au périmètre honnête
  (`PRIVACY.md`).
- Vague 1 de l'outreach mondial : au moins une réponse,
  un commentaire ou un aiguillage de la CNIL, du CEPD,
  du W3C ou de l'IETF.

**Ce qui doit être vrai avant de commencer la v1.0 :**

- La v0.5 est poussée sur GitHub (elle ne l'est pas encore
  au 2026-12-07).
- Amadou a testé la démo sur son téléphone + 3 personnes
  extérieures (`TEST-PHONE.md`).
- Les 5 premiers lieux parisiens sont choisis (`PARIS.md`).
- La vidéo de 60 secondes est tournée (`VIDEO-60S.md`).

**Hors périmètre (explicitement non fait en v1.0) :**

- Intégration EUDI Wallet (note de design seulement, `EUDI.md`).
- Révocation centralisée (rotation et expiration courte
  restent les seules mitigations).
- Deuxième spec de la même famille (KNOCK, ME-FILE).
- Robots (voir v2.0) et lunettes natives (voir v1.5).
- Audit de sécurité externe formel — un audit léger est
  souhaitable avant la v1.0, mais la v1.0 n'en dépend pas :
  elle dépend des 6 preuves de `ROADMAP.md`.

**Critère de sortie :** les 6 éléments de `ROADMAP.md` sont
cochés. Un seul manquant = pas de v1.0.

---

## v1.5 — « Les lunettes et les lieux, à l'échelle d'une ville »

**But en une phrase :** PERIMETER sort du premier lieu et
entre dans une ville : plusieurs lieux, des lunettes qui
respectent en bêta, et un premier retour de fabricant.

**Périmètre :**

- **Lunettes natives (bêta).** Un fabricant ou un développeur
  tiers honore le signal dans une paire de lunettes ou un
  casque en bêta, selon `GLASSES.md` : floutage dans le
  viseur avant stockage, indicateur visible, reçu. Si aucun
  fabricant ne le fait, la v1.5 utilise la démo Web et les
  apps natives comme substitut — et le dit honnêtement.
- **25 lieux à Paris.** Le premier lieu en attire d'autres :
  25 lieux qui affichent le panneau, dont au moins 3 types
  différents (salle de sport, coworking, café, maison de
  quartier, escalade). Chaque lieu publie sa page et signe
  ses reçus avec sa clé de lieu (v0.4).
- **Une ville pilote.** Un quartier ou une ville accepte
  d'être « ville pilote PERIMETER » : les lieux publics
  municipaux (médiathèque, maison de quartier) affichent le
  panneau. Aucun accord inventé : c'est une démarche à faire,
  pas un fait.
- **Audit de sécurité externe (léger).** Une revue de code
  par un tiers (universitaire, ONG, ou développeur
  indépendant) du cœur Rust et du SDK Web, avec un rapport
  public. Sans audit, pas de v2.0.
- **Communauté.** Au moins 3 contributeurs extérieurs ont
  fait une contribution acceptée (code, doc, traduction,
  test sur appareil). `CONTRIBUTING.md` est vivant, pas
  décoratif.
- **Site en 3 langues.** FR / EN + une troisième langue
  (à choisir selon les retours de la vague 1 — par
  exemple l'allemand si l'EDPB répond en allemand, ou
  l'espagnol si un lieu espagnol se manifeste).

**Ce qui doit être vrai avant de commencer la v1.5 :**

- La v1.0 est déclarée (6 éléments cochés).
- Le pilote du premier lieu a produit un bilan public
  (total du jour + 3 problèmes + avis).
- Au moins une réponse de la vague 1 (régulateur ou
  standardisateur).

**Hors périmètre :**

- EUDI Wallet intégré (voir v2.0).
- Révocation centralisée (voir v2.0, et seulement si un
  besoin est démontré par un lieu réel).
- Robots (voir v2.0).
- Monétisation d'aucune sorte (voir `VISION.md` §2.2).

---

## v2.0 — « Le signal vérifiable par un tiers, partout »

**But en une phrase :** PERIMETER devient vérifiable par
n'importe qui, sans faire confiance à PERIMETER : identité
portée par le portefeuille européen, révocation sans serveur
central, et un standard en discussion publique.

**Périmètre :**

- **Intégration EUDI Wallet (prototype, puis production).**
  La clé publique Ed25519 du signal devient une clé du
  portefeuille (`EUDI.md` §2), sans aucun attribut
  d'identité dans le signal. Prototype hors production
  d'abord (clé de test, vérifiée par la CLI Rust), puis
  intégration réelle après retour des régulateurs.
  Les 5 questions de `EUDI.md` §4 doivent avoir une réponse
  écrite avant de coder l'intégration.
- **Révocation sans serveur central.** Un mécanisme de
  révocation d'une clé compromise qui ne crée pas de base
  centrale : par exemple, une liste de révocation signée
  et distribuée par les lieux eux-mêmes, ou une expiration
  encore plus courte pour les clés à risque. Le mécanisme
  exact est à concevoir en v2.0 — il n'est pas décidé ici,
  et il ne sera mis en place que si un lieu réel en a
  démontré le besoin (SPEC-V2 §7).
- **Standard en discussion publique.** Un Community Group
  W3C proposé et accepté, ou un Internet-Draft IETF déposé
  et discuté sur `dispatch@ietf.org` (voir `CONTACTS-MONDE.md`).
  La spec PERIMETER-3 est rédigée dans ce cadre, avec les
  retours de la discussion — pas seule.
- **Robots.** La spec s'étend aux robots mobiles (livraison,
  nettoyage, surveillance) : un robot qui entend un signal
  protège toute la scène dans son flux (tous les visages
  détectés floutés, mode scène) et donne un reçu, comme une
  caméra. Le périmètre est le même que pour les
  lunettes (`GLASSES.md` adapté), avec un test en 5 étapes
  sans accord d'aucun fabricant.
- **SDK multi-langages.** En plus du SDK Web (`honour.js`)
  et du cœur Rust : un SDK Python (pour les caméras
  embarquées et les tests) et un SDK Swift/Kotlin via le
  pont UniFFI (v1.0), avec les mêmes vecteurs de test dans
  les trois langages.
- **100 lieux, 10 000 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection).**
  Voir `VISION.md` §4 : ce sont des projections de travail,
  pas des engagements.

**Ce qui doit être vrai avant de commencer la v2.0 :**

- La v1.5 est déclarée (25 lieux, audit léger, communauté).
- Un retour écrit d'un régulateur (CNIL / EDPB) existe.
- L'audit de sécurité léger de la v1.5 n'a pas trouvé de
  faille bloquante non corrigée.

**Hors périmètre :**

- Toute centralisation (base de visages, serveur de suivi,
  liste de révocation centrale tenue par PERIMETER).
- Toute affirmation juridique nouvelle sans avis juridique.
- Deuxième spec de la même famille (KNOCK, ME-FILE) —
  seulement après la v2.0, et seulement si PERIMETER a
  prouvé qu'une diffusion personnelle peut être respectée.

---

## v3.0 — « La couche universelle »

**But en une phrase :** PERIMETER est une couche que personne
ne remarque et que tout le monde respecte — comme `robots.txt`
pour le web.

**Périmètre :**

- **Standard publié.** PERIMETER-3 est publié comme
  recommandation ou RFC (W3C ou IETF, selon le groupe qui
  l'a porté). Le numéro de version n'est pas figé ici :
  c'est le groupe de travail qui décide.
- **Respect au niveau du système.** Au moins un système
  d'exploitation ou un runtime XR honore le signal au niveau
  du système (pas seulement dans une app) : Android XR,
  visionOS, ou OpenXR. Aucun accord inventé : c'est l'objectif
  à atteindre, pas un fait.
- **1 000 lieux, 100 000 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection).**
  Voir `VISION.md` §4.
- **Gouvernance ouverte.** Le projet n'est plus un projet
  solo : une gouvernance écrite (qui décide de la spec, comment
  on propose un changement, comment on tranche un désaccord),
  un comité de pilotage incluant des lieux, des développeurs
  et, si possible, un régulateur observateur. Amadou reste
  fondateur, pas propriétaire.
- **Deuxième spec de la famille, si le besoin est démontré.**
  KNOCK (le signal « frapper avant d'interrompre ») ou
  ME-FILE (le profil d'interface portable) — seulement si
  les lieux et les utilisateurs l'ont demandé, et seulement
  avec le même transport, la même philosophie, les mêmes
  lignes rouges (`VISION.md` §2.2).
- **Financement durable sans vente de données.** Le projet
  est financé par des dons, des subventions publiques
  (recherche, vie privée), ou du mécénat — jamais par la
  publicité, jamais par les données. Le modèle exact est à
  définir en v2.0, pas avant : en v1.0 et v1.5, le projet
  reste solo et sans financement.

**Ce qui doit être vrai avant de commencer la v3.0 :**

- La v2.0 est déclarée (EUDI intégré, standard en discussion,
  robots, 100 lieux).
- La gouvernance est écrite et acceptée par les contributeurs.
- Le financement durable est défini — ou la v3.0 n'est pas
  commencée.

**Hors périmètre — pour toujours :**

- Base centrale de visages, suivi, publicité, vente de données,
  droit revendiqué, app à ouvrir, assistant, chat, paiement,
  score de vérité, identité obligatoire, pop-up
  (`VISION.md` §2.2). Ces lignes rouges ne bougent pas,
  même en v3.0. Si la standardisation exige de les franchir,
  PERIMETER ne se standardise pas sous ce nom.

---

## Tableau récapitulatif

| Version | But | Preuve de sortie |
|---|---|---|
| **v1.0** | Ça marche pour de vrai | 6 éléments de `ROADMAP.md` cochés (BLE réel, GATT réel, 1er lieu, pont UniFFI, boutiques, vague 1 répondue) |
| **v1.5** | Une ville, des lunettes en bêta | 25 lieux à Paris, audit léger, 3 contributeurs extérieurs, 1 ville pilote |
| **v2.0** | Vérifiable par un tiers, partout | EUDI intégré, révocation sans serveur, standard en discussion publique, robots, 100 lieux |
| **v3.0** | La couche universelle | Standard publié, respect au niveau du système, gouvernance ouverte, financement durable sans données |

**Protection par personne : feuille de route sémantique v2+,**
sans date et sans promesse — elle exige un mécanisme
d'association sans identification, une évaluation adversariale,
des mesures sur appareils réels et une nouvelle décision datée
(voir `DECISION-SEMANTIQUE.md` §7). Elle ne fait partie d'aucune
version ci-dessus tant que ces conditions ne sont pas remplies.

## English summary

Versions far ahead. v1.0 "it really works": real BLE/GATT tests, first venue, generated UniFFI bridge, store submissions, wave-1 replies — 6 proofs, all required. v1.5 "one city, glasses in beta": 25 Paris venues, a pilot city, light external security audit, 3 outside contributors. v2.0 "verifiable by any third party": EUDI Wallet integration, revocation without a central server, public standards track (W3C/IETF), robots, multi-language SDKs. v3.0 "the universal layer": published standard, system-level honouring, open governance, sustainable funding without data sales. Each version lists entry conditions and explicit out-of-scope items; the seven red lines from VISION.md never move, even in v3.0.
