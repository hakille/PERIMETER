# OUTREACH — Trouver le premier lieu qui respecte PERIMETER

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](../vision/DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

> **Mise à jour 2026-12-14 :** l'outreach a été envoyé depuis le
> 2026-12-07 (lieux parisiens et organisations, voir `README.fr.md`
> et `ROADMAP.md`) ; **aucun lieu n'a accepté, aucun pilote n'a eu
> lieu**. Les mentions « personne n'a été contacté » ci-dessous
> décrivent l'état de préparation au 2026-12-07, pas l'état actuel.
>
> **✅ Ville choisie : Paris (2026-12-07).**
> Les 5 premiers lieux parisiens sont prêts dans `PARIS.md`
> (salle de sport, coworking, maison de quartier, café,
> escalade — adresses et contacts vérifiés, messages
> personnalisés). **Personne n'a été contacté** : Amadou
> choisit les 3 premiers lieux, et seulement ensuite on envoie.

**Date :** 2026-12-07 — **Objectif v0.1 :** 1 lieu qui affiche
« Nos caméras respectent PERIMETER » et publie sa politique
`.well-known/perimeter`.
**Règle :** aucun lieu réel n'a été contacté, aucun nom
d'établissement, adresse ou téléphone n'est inventé ici, et
aucun lieu n'a accepté quoi que ce soit. Les 10 types ci-dessous
sont des **types de lieux à chercher à [Ville / quartier d'Amadou
— à compléter]**, pas une liste de contacts.
**Honnêteté :** PERIMETER est un **signal technique volontaire**,
pas un droit. Un lieu ne peut pas promettre d'éteindre ses
caméras de sécurité obligatoires, et ne peut pas forcer les
lunettes de ses visiteurs. Ce qu'il promet : **ses propres
caméras concernées** sont configurées pour protéger toute la
scène (v1, mode scène) quand un signal est présent, il
l'affiche avec ses exceptions (sécurité exclue), et sa
politique publiée rend l'engagement attribuable — sans prouver
l'honnêteté. Voir `SPEC.md` §8 et §10.

---

## 0. Paris — les 5 premiers lieux (2026-12-07)

Amadou est à Paris. Les 5 premiers lieux réels sont dans
**`PARIS.md`** : L'Usine Opéra (salle de sport, Paris 2e),
Espace Cadet (coworking, Paris 9e), Centre Social Maison du
Bas Belleville (maison de quartier, Paris 20e), Café d'Auteur
(café, Paris 6e), Vertical World (escalade, Paris 14e) —
adresses et contacts publics vérifiés, un message personnalisé
de moins de 120 mots par lieu, tableau de suivi. **Rien n'a
été envoyé, personne contacté** : Amadou valide les 3 premiers.

## 1. Les 10 types de lieux à contacter (par ordre de priorité)

| # | Type de lieu | Pourquoi c'est un bon premier adoptant | Qui décider ? | Difficulté |
|---|---|---|---|---|
| 1 | **Salle de sport / fitness** | Vestiaires et miroirs : la vie privée y est sensible ; un panneau visible à l'entrée est un argument commercial ; un gérant décide seul, en une conversation. | Gérant / propriétaire | Facile |
| 2 | **Espace de coworking** | Professionnels qui tiennent à la confidentialité (appels, écrans) ; le badge est un argument pour attirer des membres ; décision rapide, culture tech. | Responsable du lieu / fondateur | Facile |
| 3 | **Médiathèque / bibliothèque municipale** | Lieu public, mineurs présents, mission d'accueil ; la mairie / la direction aime les démarches exemplaires ; panneau visible, coût nul. | Directeur / directrice, élu culture | Moyenne |
| 4 | **École / collège / lycée** | Protection des mineurs : l'argument le plus fort auprès des parents ; la CNIL s'intéresse déjà aux capteurs près des enfants. Décision plus lente (direction + rectorat). | Chef d'établissement | Moyenne |
| 5 | **Hôpital / clinique — salle d'attente** | Patients vulnérables, secret médical, devoir de vigilance maximal ; un service pilote (une salle d'attente) suffit pour démarrer. Décision lente, mais l'impact est énorme. | Direction / cadre de santé du service | Difficile |
| 6 | **Maison de quartier / centre social / MJC** | Confiance locale, public varié, pas de pression commerciale ; un directeur associatif peut dire oui en une réunion. | Directeur / directrice | Facile |
| 7 | **Restaurant / café avec terrasse** | Clients filmés par d'autres clients (lunettes, téléphones) ; un café qui protège ses clients se distingue ; le patron décide seul. | Patron / gérant | Facile |
| 8 | **Salle d'escalade / club de sport** | Comme la salle de sport, avec une communauté soudée et des mineurs ; vestiaires + zones communes filmées. | Président du club / gérant | Facile |
| 9 | **Hôtel / auberge de jeunesse** | Clients en séjour, espaces communs, chambres : la confiance est le produit ; un hôtelier indépendant décide seul. | Hôtelier / réception | Moyenne |
| 10 | **Salle communale / lieu de culte** | Recueillement et vie privée ; une communauté qui se fait confiance est le meilleur terrain pour une norme volontaire ; décision collective, plus lente. | Responsable du lieu / conseil | Moyenne |

**Ordre conseillé :** commencer par les n° 1, 2, 6, 7, 8 (un
décideur, une conversation). Les n° 3, 4, 5, 9, 10 ensuite,
quand le premier panneau existe et sert de preuve.

**À personnaliser :** remplacer `[Ville / quartier]` par la ville
d'Amadou, puis noter pour chaque type 1 à 2 lieux réels proches
de chez lui (nom + comment y aller, pas d'adresse inventée ici).

---

## 2. Pitch d'une page — à montrer ou à envoyer au lieu

### PERIMETER : « Nos caméras respectent les gens »

**Le problème (30 secondes)**
Aujourd'hui, dans un lieu public, n'importe qui peut être filmé
par des lunettes, un téléphone ou une caméra — sans être prévenu
et sans pouvoir dire non. Selon la CNIL (janvier 2026, enquête
n = 2 128), 67 % des gens disent que les lunettes connectées
posent un risque pour la vie privée, et 81 % jugent ce risque
plus élevé qu'avec un smartphone. Vos visiteurs le ressentent
déjà, même s'ils ne le disent pas.

**Ce que c'est (30 secondes)**
PERIMETER est un petit protocole ouvert en discussion, comme
le `robots.txt` du web : une personne règle une fois « ne pas
enregistrer mon visage, ne pas m'identifier, ne rien retenir
de moi ». En v1, la présence du signal déclencherait la
protection de toute la scène (mode scène) sur les caméras
concernées d'un lieu adoptant, avec un reçu déclaratif. Aucun
lieu ni fabricant ne l'a encore adopté ; la protection ciblée
par personne est v2+.

**Ce que votre lieu fait (3 gestes, un après-midi)**
1. Vous affichez à l'entrée : « Nos caméras respectent
   PERIMETER. »
2. Vous publiez une page `.well-known/perimeter` avec votre
   politique et la liste de vos caméras (on vous la fournit).
3. Vous briefez votre équipe en 10 minutes : ce que le
   panneau veut dire, et quoi répondre si un visiteur demande.

**Ce que vous y gagnez**
La confiance de vos visiteurs et un argument visible. La CNIL
a appelé à la vigilance et le CEPD a encouragé transparence et
minimisation ; ils n'ont ni approuvé ni demandé PERIMETER.
Licence du protocole gratuite ; mise en œuvre (configuration,
tests, panneau, droits) à la charge du lieu.

**Ce que ce n'est pas**
Ce n'est pas un droit opposable à vos caméras de sécurité
obligatoires, et ça ne force pas les lunettes de vos visiteurs :
c'est un engagement volontaire de **vos** caméras, affiché et
vérifiable. Le statut juridique du signal n'est pas établi —
nous ne prétendons pas le contraire, et c'est écrit dans la spec.

**Et ensuite ?**
On teste la démo ensemble en 10 secondes (deux téléphones),
on affiche le panneau, et on vous cite comme premier lieu
qui respecte PERIMETER. Si ça ne vous convient pas, vous
retirez le panneau — il n'y a aucun contrat, aucun engagement
de durée.

---

## 3. Message court à envoyer (WhatsApp / e-mail, < 100 mots)

> Bonjour [Prénom],
> Je m'appelle Amadou, je construis PERIMETER, un petit standard
> ouvert qui permet à chacun de dire « ne me filmez pas » aux
> caméras et aux lunettes — comme un `robots.txt` pour les gens.
> Je cherche un premier lieu à [Ville / quartier] qui afficherait
> « Nos caméras respectent PERIMETER ». Pour vous : un panneau
> à l'entrée et une page web, zéro euro, aucun contrat.
> Je peux vous montrer la démo en 10 secondes, sur place ou
> en vidéo. Ça vous dirait qu'on en parle 5 minutes cette
> semaine ? Merci, Amadou

(95 mots. Adapter `[Prénom]` et `[Ville / quartier]` à chaque
lieu. Ne pas joindre de pièce jointe la première fois : proposer
la démo, ne pas l'imposer.)

---

## 4. Suivi des contacts (à remplir)

| # | Type de lieu | Lieu (nom réel, à compléter) | Ville / quartier | Contact (prénom, comment trouvé) | Date d'envoi | Réponse |
|---|---|---|---|---|---|---|
| 1 | Salle de sport | | [Ville] | | | |
| 2 | Coworking | | [Ville] | | | |
| 3 | Médiathèque | | [Ville] | | | |
| 4 | École / collège | | [Ville] | | | |
| 5 | Hôpital / clinique | | [Ville] | | | |
| 6 | Maison de quartier | | [Ville] | | | |
| 7 | Café / restaurant | | [Ville] | | | |
| 8 | Salle d'escalade | | [Ville] | | | |
| 9 | Hôtel / auberge | | [Ville] | | | |
| 10 | Salle communale | | [Ville] | | | |

**Critère d'arrêt (voir `PLAN.md`) :** si, après les 10 lieux
contactés, **aucun** n'accepte même d'afficher le panneau :
ne pas coder plus. Demander aux lieux pourquoi, et pivoter
vers KNOCK plutôt que d'ajouter des fonctionnalités.
