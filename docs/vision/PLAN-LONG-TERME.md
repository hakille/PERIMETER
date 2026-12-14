# PLAN LONG TERME — PERIMETER, 12 mois puis années 2 à 5

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Date :** 2026-12-07
**Statut :** plan de travail, pas une promesse. Les jalons
sont datés à partir de décembre 2026. Les coûts connus sont
ceux de `STORE.md` (Apple 99 $/an, Google Play 25 $ une fois) ;
tout le reste est étiqueté « inconnu » ou « temps d'Amadou ».
Aucun partenariat, aucune approbation, aucune couverture de
presse n'est inventée ici. Les envois d'outreach sont suivis
dans `CONTACTS-MONDE.md` et `PARIS.md` (au 2026-12-07 :
premier courriel W3C envoyé, le reste à envoyer).

Voir aussi : `VISION.md` (10 ans), `ANALYSIS.md` (analyse),
`VERSIONS.md` (v1.0 → v3.0), `ROADMAP.md` (v1.0, 6 éléments),
`PLAN.md` (8 semaines, v0.1 → v0.5).

---

## 1. Les 12 prochains mois — par trimestre

### Trimestre 1 (déc. 2026 – fév. 2027) — Preuve sur appareil réel

**Objectif :** prouver que le protocole marche hors de cette
machine. C'est le trimestre le plus important : sans lui, les
suivants n'ont pas de sens.

| Jalon | Propriétaire | Fait quand… |
|---|---|---|
| Démo testée sur le téléphone d'Amadou + 3 personnes extérieures | Amadou | 3 personnes comprennent en 10 s sans explication (`TEST-PHONE.md`) |
| BLE réel entre 2 téléphones (2–3 m, rotation 15 min, floutage de toute la scène déclenché — mode scène v1 ; **non fait à ce jour**) | Amadou | Annonce de 10 octets reçue et floutage observé, noté dans `PROJECT.md` |
| GATT réel entre 2 téléphones (signal signé lu en ≤ 5 s, vérifié, déconnexion) | Amadou | Lecture + vérification Ed25519 observées, notées |
| v0.5 poussée sur GitHub + icônes PNG et vidéo ajoutées par `git push` classique | Amadou / Muse | Dépôt à jour, 80 fichiers + binaires |
| Vidéo 60 secondes tournée (2 téléphones, un café) | Amadou | Vidéo réelle, pas le teaser IA (`VIDEO-60S.md`) |
| Envois d'outreach terminés (vague 1 + Paris, validés le 2026-12-07) | Amadou / Muse | Tableau de suivi rempli dans `CONTACTS-MONDE.md` et `PARIS.md` |

**Coûts du trimestre :** 0 € (que du temps). Comptes boutiques :
non créés ce trimestre (attendre les éléments 1–4 de la v1.0).

**Critère d'arrêt du trimestre :** si la démo n'est pas comprise
en 10 secondes par 3 personnes extérieures, deux fois de suite
→ simplifier la démo, pas la spec (`PLAN.md`). Si le BLE ne
marche pas entre deux téléphones après deux tentatives
documentées → noter le problème, demander de l'aide
(issue GitHub, communauté), ne pas passer au trimestre 2
en prétendant que ça marche.

### Trimestre 2 (mars – mai 2027) — Premier lieu

**Objectif :** un lieu réel qui respecte PERIMETER pendant
1 jour, puis décide de continuer.

| Jalon | Propriétaire | Fait quand… |
|---|---|---|
| 5 premiers lieux parisiens contactés (`PARIS.md`) | Amadou | 5 messages envoyés, réponses notées |
| Pilote 1 jour dans le premier lieu (`PILOT.md`) | Amadou + lieu | Panneau affiché, `.well-known/perimeter` publié, reçus émis, bilan public (total + 3 problèmes) |
| Pont UniFFI généré et intégré (iOS puis Android) | Amadou / Muse / communauté | Liaisons Swift + Kotlin générées depuis `perimeter.udl`, tests de parité en CI |
| Première réponse de la vague 1 (CNIL, EDPB, W3C ou IETF) | Régulateur / standardisateur | Une réponse, un commentaire ou un aiguillage — noté dans `CONTACTS-MONDE.md` |
| Site : page du premier lieu publiée avec ses vrais chiffres | Lieu + Amadou | `place.html` du lieu en ligne, chiffres réels |

**Coûts du trimestre :** 0 € (panneau et page web du lieu :
à la charge du lieu, coût nul — voir `OUTREACH.md`).
UniFFI : temps de développement, pas d'argent.

**Critère d'arrêt du trimestre :** si, après les 10 lieux
contactés (5 de Paris + 5 autres types, `OUTREACH.md`),
**aucun** n'accepte même le panneau → ne pas coder plus.
Demander aux lieux pourquoi, et pivoter vers KNOCK
(`PLAN.md`, critères d'arrêt).

### Trimestre 3 (juin – août 2027) — Boutiques et vague 2

**Objectif :** les apps existent hors du dépôt GitHub, et les
plateformes ont été contactées avec un retour de la vague 1
en main.

| Jalon | Propriétaire | Fait quand… |
|---|---|---|
| Comptes développeurs créés (Apple, Google Play) | Amadou | Comptes créés, frais payés (voir coûts ci-dessous) |
| Apps iOS et Android en TestFlight / bêta fermée | Amadou | Bêta fermée avec au moins 5 testeurs extérieurs |
| Vague 2 envoyée (Google, Meta, Apple) avec le retour de la vague 1 | Amadou / Muse | Messages envoyés, tableau de suivi rempli |
| SDK Web utilisé par une vraie caméra (même en test) | Développeur tiers / Amadou | Une caméra (même un prototype) appelle `honour.js` et floute tous les visages détectés de la scène quand un signal est présent |
| v1.0 déclarée si les 6 éléments sont cochés | Amadou | `ROADMAP.md` mis à jour, annonce dans `CHANGELOG.md` |

**Coûts du trimestre :** connus — Apple 99 $/an, Google Play
25 $ une fois (voir `STORE.md`). Total connu : **124 $ la
première année, puis 99 $/an**. Tout autre coût : inconnu.

**Critère d'arrêt du trimestre :** si la bêta fermée montre
que les apps ne sont pas comprises en 10 secondes → simplifier
les apps, pas la spec. Si aucun retour de la vague 1 après
2 relances (2 semaines d'intervalle, `CONTACTS-MONDE.md` §5)
→ envoyer quand même la vague 2, en disant honnêtement
qu'aucun régulateur n'a répondu.

### Trimestre 4 (sept. – nov. 2027) — Bilan de l'année 1

**Objectif :** faire le bilan honnête de l'année 1, et décider
de l'année 2 — continuer, corriger, ou pivoter.

| Jalon | Propriétaire | Fait quand… |
|---|---|---|
| Bilan public de l'année 1 (lieux, reçus, réponses, échecs) | Amadou | Un document public (dans `PROJECT.md` + `CHANGELOG.md`) : ce qui a marché, ce qui n'a pas marché, ce qu'on change |
| 5 lieux à Paris (projection, voir `VISION.md` §4) | Amadou + lieux | 5 lieux affichent le panneau et émettent des reçus |
| 100 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection) | — | 100 personnes ont reçu au moins un reçu vérifié dans le mois (comptage agrégé et anonyme, voir `VISION.md` §4) |
| Décision année 2 : v1.5 ou pivot | Amadou | Décision écrite dans `PROJECT.md`, avec les raisons |

**Coûts du trimestre :** 0 € (que du temps).

**Critère d'arrêt de l'année 1 :** si, à la fin de l'année 1,
il n'y a **aucun lieu** qui respecte PERIMETER et **aucune
réponse** de la vague 1 → le projet est en échec (voir
`ANALYSIS.md` §6). Publier ce qui a été appris, archiver
proprement, pivoter vers KNOCK. Ne pas prolonger d'une
année en espérant.

---

## 2. Années 2 à 5 — par année

### Année 2 (déc. 2027 – nov. 2028) — Une ville

**But :** PERIMETER sort du premier lieu et entre dans une
ville (v1.5, voir `VERSIONS.md`).

- 25 lieux à Paris, dont au moins 3 types différents.
- Une ville pilote (quartier ou ville : lieux publics
  municipaux affichent le panneau).
- Audit de sécurité externe léger (revue de code par un
  tiers, rapport public).
- 3 contributeurs extérieurs ont fait une contribution acceptée.
- Site en 3 langues (FR / EN + une troisième selon les
  retours de la vague 1).
- 1 000 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection).

**Propriétaires :** Amadou (lieux, outreach), communauté
(code, traductions, tests), un auditeur tiers (audit).
**Coûts :** connus — Apple 99 $/an. Audit : coût inconnu
(à chercher : universitaire, ONG, mécénat — jamais payé
avec des données). Tout autre coût : inconnu.
**Critère d'arrêt :** si l'audit trouve une faille bloquante
(suivi possible via le signal, faux reçus à grande échelle)
→ corriger avant toute extension ; si la faille n'est pas
corrigeable sans centralisation → ne pas l'étendre, et le dire.

### Année 3 (déc. 2028 – nov. 2029) — Vérifiable par un tiers

**But :** PERIMETER devient vérifiable par n'importe qui,
sans faire confiance à PERIMETER (v2.0).

- Intégration EUDI Wallet (prototype puis production),
  après les 5 réponses de `EUDI.md` §4.
- Révocation sans serveur central (mécanisme conçu en v2.0,
  seulement si un lieu réel en a démontré le besoin).
- Standard en discussion publique (Community Group W3C ou
  Internet-Draft IETF déposé et discuté).
- Robots : la spec s'étend aux robots mobiles, test en
  5 étapes sans accord d'aucun fabricant.
- SDK multi-langages : Python en plus de Rust et du SDK Web,
  mêmes vecteurs de test.
- 100 lieux, 10 000 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection).

**Propriétaires :** Amadou (EUDI, standard), communauté
(SDK, robots), Commission européenne / États membres
(EUDI — interlocuteurs, pas partenaires).
**Coûts :** connus — Apple 99 $/an. Standardisation (W3C /
IETF) : coût inconnu (adhésion éventuelle, déplacements —
à évaluer en année 3, pas avant). Tout autre coût : inconnu.
**Critère d'arrêt :** si l'EUDI Wallet ne permet pas de
signer un message arbitraire avec une clé tournante sans
révéler d'identité → ne pas forcer l'intégration ; PERIMETER
reste sur ses clés d'appareil (`EUDI.md` §3).

### Année 4 (déc. 2029 – nov. 2030) — Consolidation

**But :** consolider ce qui marche, ne pas étendre pour étendre.

- Les 100 lieux de l'année 3 sont toujours là (rétention,
  pas seulement acquisition : un lieu qui retire son panneau
  est un signal, noté et compris).
- Le standard est discuté activement (commentaires,
  implémentations, retours de fabricants).
- Au moins un fabricant ou un développeur de caméras honore
  le signal en bêta, selon `GLASSES.md`.
- Gouvernance écrite : qui décide de la spec, comment on
  propose un changement, comment on tranche un désaccord.
- Financement durable défini (dons, subventions, mécénat —
  jamais publicité, jamais données), ou la v3.0 n'est pas
  commencée (`VERSIONS.md`).

**Propriétaires :** Amadou + communauté + lieux (gouvernance).
**Coûts :** connus — Apple 99 $/an. Financement : à définir
cette année-là.
**Critère d'arrêt :** si la rétention des lieux est faible
(la moitié retire son panneau en un an) → comprendre
pourquoi avant d'en recruter d'autres. Recruter pour
remplacer des départs, c'est courir après son ombre.

### Année 5 (déc. 2030 – nov. 2031) — La couche universelle

**But :** PERIMETER devient une couche que personne ne
remarque et que tout le monde respecte (v3.0).

- Standard publié (recommandation ou RFC).
- Respect au niveau du système par au moins un OS ou
  runtime XR.
- 1 000 lieux, 100 000 personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie) (projection).
- Gouvernance ouverte en place, avec des lieux, des
  développeurs et, si possible, un régulateur observateur.
- Deuxième spec de la famille (KNOCK ou ME-FILE) seulement
  si les lieux et les utilisateurs l'ont demandé.

**Propriétaires :** gouvernance ouverte (plus un projet solo).
**Coûts :** connus — Apple 99 $/an. Le reste dépend du
financement défini en année 4.
**Critère d'arrêt :** si la standardisation exige de
franchir une ligne rouge (`VISION.md` §2.2) → PERIMETER
ne se standardise pas sous ce nom. La couche vaut moins
que les principes.

---

## 3. Qui fait quoi — propriétaires

| Rôle | Qui | Ce qu'il fait | Ce qu'il ne fait pas |
|---|---|---|---|
| **Fondateur / développeur** | Amadou | Spec, code, démo, lieux, outreach, décisions | Ne fait pas de droit (avis juridique externe), ne fait pas d'audit (tiers), ne prétend pas parler au nom d'un régulateur |
| **Muse** | Assistant d'Amadou | Recherche, rédaction, code, préparation des envois, suivi | Ne contacte personne sans validation d'Amadou, ne publie rien en son nom, ne crée pas de compte |
| **Lieux** | Cafés, salles de sport, coworkings, maisons de quartier… | Affichent le panneau, publient `.well-known/perimeter`, émettent des reçus, donnent leur bilan | Ne modifient pas la spec, ne collectent pas de données par personne |
| **Communauté** | Développeurs, traducteurs, testeurs | Code, doc, traductions, tests sur appareils, relectures | Ne décide pas de la spec seule (gouvernance, v3.0) |
| **Régulateurs** | CNIL, EDPB, autres autorités | Avis, lignes directrices, aiguillage | N'adoptent pas le protocole, ne donnent pas d'avis juridique sur mesure |
| **Standardisateurs** | W3C, IETF | Discussion publique, groupe de travail, standard | Ne décident pas pour PERIMETER avant la discussion |
| **Fabricants** | Meta, Apple, Google, autres | Peuvent honorer le signal dans leurs appareils | Ne sont pas partenaires tant qu'ils ne l'ont pas dit publiquement |

---

## 4. Coûts — connus et inconnus

### Connus (chiffrés, `STORE.md`)

| Coût | Montant | Fréquence |
|---|---|---|
| Compte développeur Apple | 99 $/an | Chaque année, dès la v1.0 (trimestre 3, année 1) |
| Compte Google Play | 25 $ | Une fois |
| **Total connu, année 1** | **124 $** | — |
| **Total connu, années suivantes** | **99 $/an** | — |

### Inconnus (à évaluer quand le moment vient)

| Coût | Quand on l'évaluera | Ordre de grandeur |
|---|---|---|
| Audit de sécurité externe léger | Année 2 | Inconnu — à chercher (universitaire, ONG, mécénat) |
| Adhésion W3C / IETF / Khronos | Année 3 | Inconnu — certains groupes sont gratuits (Community Group W3C), d'autres payants |
| Déplacements (lieux, conférences) | Année 1–2 | Inconnu — Paris d'abord, puis selon les lieux |
| Hébergement du site / de la démo | Année 1 | Proche de zéro (statique, GitHub Pages possible — à décider) |
| Temps d'Amadou | Tout le temps | Le vrai coût du projet — non chiffré, et c'est pour ça que le plan est en jalons, pas en heures |

**Règle :** aucun coût inconnu n'est engagé avant son trimestre.
On n'achète pas un compte boutique avant que les éléments 1–4
de la v1.0 soient faits ; on ne paie pas un audit avant que
25 lieux existent ; on ne finance rien avec des données —
jamais.

---

## 5. Critères d'arrêt / de pivot — à chaque étape

| Étape | Critère d'arrêt | Pivot |
|---|---|---|
| Fin trimestre 1, année 1 | Démo non comprise en 10 s, deux fois de suite | Simplifier la démo, pas la spec |
| Fin trimestre 2, année 1 | 0 lieu après 10 contacts | Demander pourquoi, pivoter vers KNOCK |
| Fin année 1 | 0 lieu + 0 réponse de la vague 1 | Archiver proprement, publier ce qui a été appris |
| Fin année 2 | Audit : faille bloquante non corrigeable sans centralisation | Ne pas étendre, le dire |
| Fin année 3 | EUDI ne permet pas de signer sans révéler d'identité | Rester sur les clés d'appareil |
| Fin année 4 | La moitié des lieux retire son panneau en un an | Comprendre pourquoi avant de recruter |
| Fin année 5 | Standardisation exige de franchir une ligne rouge | Ne pas se standardiser sous ce nom |

**Règle générale :** un critère d'arrêt n'est pas un échec
personnel — c'est une décision écrite à l'avance, pour
qu'on ne la déplace pas après. L'échec reconnu vite vaut
mieux qu'un projet fantôme (`VISION.md` §5, futur C).

---

## 6. English summary

Concrete long-term plan. Year 1 in quarters: Q1 real-device
proof (demo, BLE, GATT, video, outreach sent), Q2 first venue
(1-day pilot, UniFFI bridge, first regulator reply), Q3 stores
and wave 2 (TestFlight/closed beta, Apple $99/yr + Play $25
once), Q4 honest year-1 review and go/no-go for year 2.
Years 2–5: year 2 one city (25 Paris venues, light external
audit, 3 outside contributors), year 3 verifiable by third
parties (EUDI integration, revocation without a central server,
public standards track, robots), year 4 consolidation
(retention over acquisition, written governance, sustainable
funding), year 5 universal layer (published standard,
system-level honouring, open governance). Known costs: $124
first year, $99/yr after. Stop/pivot criteria at every stage.
