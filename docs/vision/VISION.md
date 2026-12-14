# VISION — PERIMETER, 10 ans

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Date :** 2026-12-07
**Statut :** vision de long terme, pas une promesse. Ce document
dit où PERIMETER veut aller et ce qu'il refuse de devenir.
Aucun partenariat, aucune approbation, aucune couverture de
presse n'est inventée ici. Les chiffres cités sont ceux du
projet (`README.md`, `SPEC.md`) ; les projections sont
étiquetées comme des projections.

> **En une phrase :** dans dix ans, dire « ne me capte pas »
> doit être aussi normal, aussi silencieux et aussi respecté
> que de fermer sa porte — partout, pour tout le monde, sans
> avoir à le répéter.

---

## 1. Le monde quand PERIMETER marche

### 1.1 Une journée ordinaire, en 2036

Tu sors de chez toi à Paris. Tu as réglé PERIMETER une fois,
il y a des années : *ne pas enregistrer mon visage, ne pas
m'identifier, ne rien retenir de moi*. Tu n'y penses plus.

- Dans le métro, dès que ton signal est entendu, les caméras qui
  honorent PERIMETER protègent toute la scène : tous les visages
  détectés sont floutés dans leurs enregistrements de routine —
  elles gardent leur fonction de sécurité, elles ne gardent
  aucun visage, et elles ne savent pas lequel était le tien.
- Dans un café, la caméra du lieu floute tous les visages
  détectés dès qu'un signal est présent. Le
  soir, ton téléphone te dit : « 14 capteurs vus aujourd'hui,
  14 ont respecté, 0 image stockée. » Tu n'as rien fait, tu
  n'as rien ouvert, tu n'as rien accepté.
- Un ami porte des lunettes connectées. Quand ton signal est
  entendu, tous les visages détectés sont floutés dans son champ
  de vision — le tien comme les autres, sans que les lunettes
  sachent qui a signalé. Il le sait — une petite icône
  « protection active » le lui dit — et ça ne le gêne pas :
  c'est devenu normal, comme de ne pas photographier
  quelqu'un qui te le demande.
- Un robot de livraison te croise sur le trottoir. Ton signal
  entendu, il protège la scène et contourne sans enregistrer
  aucun visage. Son reçu rejoint les autres.
- Chez ton médecin, une exception de 1 heure (`allow: doctor`)
  ne dé-floute jamais sélectivement une personne en sémantique
  v1 (mode scène) : ce raffinement relève de la feuille de
  route v2+, si un mécanisme d'association sans identification
  existe un jour. En v1, le refus protège la scène, point.

Rien de tout cela n'a demandé d'effort. C'est le point :
**PERIMETER ne se remarque que quand il manque.** Comme
l'eau courante, comme `robots.txt` sur le web : une couche
invisible, dont on ne parle plus parce qu'elle marche.

### 1.2 Ce qui a changé, et ce qui n'a pas changé

| Ce qui a changé | Ce qui n'a pas changé |
|---|---|
| Une personne peut refuser la captation dans une forme qu'une machine comprend | Les caméras de sécurité légitimes existent toujours — PERIMETER ne les éteint pas |
| Un lieu affiche « Nos caméras respectent PERIMETER » comme il affiche « CB acceptée » | La loi (RGPD, vidéosurveillance) fait toujours son travail — PERIMETER ne la remplace pas |
| Un reçu vérifiable existe pour chaque scène protégée | Personne n'a de compte PERIMETER, il n'y a pas de serveur central, pas de base de données |
| Les lunettes et les robots floutent par défaut quand on le leur demande | Personne n'a eu à ouvrir une app, à accepter un pop-up, à créer un profil |

### 1.3 Le test des 10 secondes, à l'échelle du monde

Le test qui a guidé le projet depuis la v0.1 reste le même :
**une personne étrangère comprend PERIMETER en 10 secondes,
sans explication.** Si, dans dix ans, il faut un manuel, un
compte, un abonnement ou une formation pour refuser d'être
filmé, PERIMETER aura échoué — même s'il est partout.

---

## 2. Ce que PERIMETER est — et ce qu'il ne deviendra jamais

### 2.1 Ce que PERIMETER est

- **Une couche, pas une destination.** Un protocole + une
  bibliothèque de référence, comme `robots.txt` ou le DNS :
  invisible après adoption. L'utilisateur n'ouvre jamais
  PERIMETER.
- **Un signal technique volontaire.** Une demande, pas un
  droit opposable. Le statut juridique d'une diffusion
  « ne me capte pas » sous le RGPD n'est pas établi
  (voir `SPEC.md` §8) — PERIMETER ne prétend pas le contraire,
  et un avis juridique reste nécessaire avant toute
  affirmation en ce sens.
- **Local d'abord, mode scène.** Aucun appariement entre un
  signal et un visage : la présence du signal protège toute la
  scène (sémantique v1, décision du 2026-12-14) ; le signal ne
  contient ni nom, ni photo, ni empreinte ;
  l'identifiant est éphémère et tourne toutes les 15 minutes
  (SPEC-V2 §2.4) ; les clés Ed25519 tournent tous les 30 jours
  (SPEC-V2 §4.3).
- **Vérifiable.** Le reçu prouve quel signal a été respecté
  (hash, horodatage, signature du lieu en v0.4) — et il dit
  honnêtement ce qu'il ne prouve pas : un reçu vérifié n'est
  pas une preuve qu'une caméra n'a pas menti (voir `VERIFY.md`).

### 2.2 Ce que PERIMETER ne deviendra jamais

Ce sont des lignes rouges, pas des préférences. Si un jour
une de ces lignes doit être franchie pour « grandir », c'est
le projet qui doit s'arrêter ou se scinder — pas la ligne
qui doit bouger.

1. **Jamais une base centrale de visages.** Aucun visage
   n'est uploadé, jamais. Aucun serveur central ne collecte
   qui a refusé, où, quand. Un appariement facial centralisé
   serait la négation du projet.
2. **Jamais un système de suivi.** Pas de traçage des
   personnes protégées, pas de corrélation entre deux
   rotations d'identifiant, pas de journal de visites.
   La rotation de 15 minutes et l'adresse MAC tournante
   existent pour ça — elles ne seront pas « optimisées ».
3. **Jamais de publicité, jamais de vente de données.**
   PERIMETER ne gagne pas d'argent sur l'attention ni sur
   les données des personnes protégées. Il n'y a rien à
   vendre : il n'y a pas de données.
4. **Jamais un droit revendiqué.** PERIMETER ne dira jamais
   « la loi vous donne ce droit » tant qu'un avis juridique
   et une autorité ne l'ont pas établi. C'est un signal
   technique ; le jour où un régulateur lui donne une
   portée juridique, ce sera le régulateur qui le dira.
5. **Jamais une app à ouvrir, un assistant, un chat, un
   paiement, un score de vérité.** (Décision n° 7, `PROJECT.md`.)
   PERIMETER ne décide pas pour la personne, ne lui parle
   pas, ne la note pas.
6. **Jamais une identité obligatoire.** Le signal reste un
   pseudonyme tournant. Brancher l'EUDI Wallet (voir
   `EUDI.md`) ne doit jamais transformer PERIMETER en
   système d'identification : aucun attribut d'identité
   n'entre dans le signal, jamais.
7. **Jamais un pop-up.** Réglé une fois, silencieux par
   défaut, vérifiable par le reçu. Si PERIMETER devient une
   bannière à chaque coin de rue, il sera ignoré comme les
   bannières de cookies — et il l'aura mérité.

---

## 3. Principes qui ne changent jamais

Ces principes sont valables de la v0.1 à la v3.0. Ils sont
le test de toute décision future : si une fonctionnalité les
viole, elle n'entre pas dans PERIMETER.

1. **Petit.** La spec tient en quelques pages. Un protocole
   que personne ne peut lire en entier est un protocole que
   personne ne respectera. Toute extension doit se justifier
   en une phrase.
2. **Gratuit à respecter.** Respecter PERIMETER ne doit
   coûter ni argent, ni licence, ni compte. Le jour où
   respecter coûte, seuls les riches respecteront — et les
   autres seront filmés.
3. **Utile aux deux côtés.** Comme `robots.txt` : les
   moteurs de recherche y gagnaient (moins de charge, des
   règles claires), les sites y gagnaient (du contrôle).
   PERIMETER doit être utile aux lieux (confiance, panneau
   visible, argument commercial) autant qu'aux personnes —
   sinon les lieux ne l'adopteront pas.
4. **En cas de doute, le plus protecteur gagne.** (Règle
   d'or, SPEC.md §4.) Une annonce non vérifiée suffit à
   flouter toute la scène. Un drapeau incompris vaut
   `no-retain: true`.
   Le pire cas est un flou inutile — jamais une fuite.
5. **Vérifiable, pas cru sur parole.** Le reçu, la clé
   publique du lieu, le code ouvert et auditable : tout
   ce qui est affirmé doit pouvoir être vérifié localement,
   sans faire confiance à PERIMETER lui-même.
6. **Le lieu d'abord, la plateforme ensuite.** Les premiers
   adoptants sont les lieux avec un devoir de vigilance
   (école, hôpital, salle de sport, maison de quartier) —
   pas les plateformes. Un panneau dans un café prouve plus
   qu'une promesse dans un communiqué.
7. **Honnêteté sur l'état réel.** Réel vs simulé, testé vs
   non testé, ce qui est prouvé vs ce qui est espéré — dit
   à chaque version (`CHANGELOG.md`). La confiance est le
   seul actif du projet ; un mensonge la détruirait
   définitivement.

---

## 4. La mesure qui compte (north star)

**La métrique nord : le nombre de personnes protégées —
pas le nombre d'utilisateurs, pas le nombre de téléchargements,
pas le chiffre d'affaires.**

Concrètement, on compte :

- **Personnes protégées** : des personnes qui ont activé
  PERIMETER et qui ont reçu au moins un reçu vérifié dans
  le mois. On ne les compte jamais nominativement : on
  compte des reçus agrégés et anonymes, déclarés par les
  lieux (voir `PILOT.md` §3 : un total du jour, pas une
  liste). Si on ne peut pas compter sans traquer, on ne
  compte pas.
- **Lieux qui respectent** : des lieux réels qui affichent
  le panneau, publient `.well-known/perimeter` et émettent
  des reçus. C'est la preuve physique que le protocole
  vit hors du dépôt GitHub.
- **Reçus vérifiés** : des reçus dont le hash et, quand il
  existe, la signature du lieu ont été vérifiés localement.
  Un reçu non vérifié ne compte pas.

**Ce qu'on ne mesure jamais :** qui a refusé, où, quand,
combien de fois — aucune donnée par personne, aucun suivi,
aucun tableau de bord individuel. Le jour où la mesure exige
de traquer, la mesure est abandonnée.

**Objectifs indicatifs (projections, pas des promesses) :**

| Horizon | Personnes protégées (projection) | Lieux qui respectent (projection) |
|---|---|---|
| Fin année 1 | 100 (les testeurs et les premiers lieux) | 5 à Paris |
| Année 2 | 1 000 | 25, dont 1 ville pilote |
| Année 3 | 10 000 | 100, dont 1 fabricant qui honore le signal en bêta |
| Année 5 | 100 000 | 1 000, dont 1 standard en discussion (W3C / IETF) |
| Année 10 | 1 million | Le signal est une évidence : on ne le compte plus, on le suppose |

Ces chiffres sont des **projections de travail**, pas des
faits et pas des engagements. Ils servent à calibrer
l'effort : si à la fin de l'année 1 on n'a pas 5 lieux à
Paris, on ne passe pas à l'année 2 — on corrige (voir
`PLAN-LONG-TERME.md`, critères d'arrêt).

---

## 5. Les trois futurs possibles

### Futur A — la couche universelle (le but)

PERIMETER devient ce que `robots.txt` est pour le web : une
couche que personne ne remarque, que tout le monde respecte,
discutée dans un groupe de travail ouvert (W3C / IETF), avec
une implémentation de référence en Rust et un SDK Web que les
fabricants de caméras intègrent sans y penser. Les régulateurs
s'y réfèrent dans leurs lignes directrices. Une personne qui
veut ne pas être filmée n'a plus à le demander à voix haute.

### Futur B — la niche utile (acceptable)

PERIMETER ne devient jamais universel, mais il devient la
norme dans les lieux qui tiennent à la confiance : écoles,
hôpitaux, salles de sport, maisons de quartier, coworkings.
Des milliers de lieux l'affichent, des centaines de milliers
de personnes l'utilisent. Les plateformes ne l'ont jamais
adopté — mais les lieux, si. C'est un succès, plus petit :
PERIMETER a rendu des lieux concrets plus respectueux, et
c'est déjà beaucoup.

### Futur C — l'échec honnête (à reconnaître vite)

Personne ne l'adopte : les lieux ne voient pas l'intérêt,
les fabricants ignorent le signal, les régulateurs choisissent
un autre format. Dans ce cas, on ne persiste pas par orgueil :
on publie ce qui a été appris, on archive le dépôt
proprement, et on pivote vers le besoin voisin que les lieux
ont exprimé (par exemple KNOCK — voir `PLAN.md`, critères
d'arrêt). Un échec reconnu vite vaut mieux qu'un projet
fantôme entretenu pendant des années.

**La vision n'est pas de réussir à tout prix : c'est de
rendre le refus de la captation possible, ou de prouver
proprement que ce n'était pas la bonne façon de le faire.**

---

## 6. English summary

PERIMETER's 10-year vision (semantics v1, decided 2026-12-14:
scene mode — a valid signal heard nearby protects the whole
scene, all detected faces blurred, no identity retained;
per-person protection is v2+ research, never a v1 promise):
saying "do not sense me" becomes
as normal, silent and respected as closing a door — everywhere,
for everyone, without repeating it. A tiny open protocol, local
first, no central database, no tracking, no ads, no data sales,
no claimed legal right. The north-star metric is people
protected (counted only in anonymous aggregates), not users or
revenue. Seven red lines never crossed: no central face
database, no tracking, no ads/data sales, no claimed legal
right, no app/assistant/chat/payment/truth score, no mandatory
identity, no pop-ups. Three futures: universal layer (goal),
useful niche (acceptable), honest failure (recognised fast,
then pivot).
