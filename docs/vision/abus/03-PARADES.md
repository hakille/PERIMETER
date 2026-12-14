# PARADES AUX ABUS — conception et jugement

**Date :** 2026-12-14
**Statut : note de conception. Ni spec, ni promesse, ni décision.**
Ce document ne modifie ni la sémantique v1 (mode scène,
[`../DECISION-SEMANTIQUE.md`](../DECISION-SEMANTIQUE.md)), ni aucun
format de fil. Il juge des mécanismes candidats contre les abus du
signal ; ceux marqués « retenir » sont des recommandations de
conception, pas des comportements implémentés ni mesurés. État
honnête inchangé : adoption zéro, aucun test radio entre deux
appareils réels, aucun pilote. Aucun coût ci-dessous n'est mesuré ;
« complexité » est une estimation d'ingénierie et de gouvernance.

**Base jugée :** signal anonyme rotatif 15 min, durée de vie max
1 h, `allow` authentifié par signature de clé de lieu (exemption de
scène entière seulement, si toutes les sources actives exemptent),
rate-limit GATT, caméra respectueuse = floute **tous** les visages
détectés de la scène dès qu'un signal valide est entendu.

---

## 0. La thèse, avant le catalogue

Aucune parade ne peut distinguer un refus légitime d'un refus
abusif sans juger **qui** émet ou **pourquoi** — c'est-à-dire sans
détruire l'anonymat ou créer une autorité qui décide qui mérite de
ne pas être capté. Un manifestant, un enfant, une victime qui se
cache, un délinquant qui se cache et un farceur qui veut ruiner une
photo émettent exactement le même signal, et c'est le principe.

Donc les parades honnêtes ne filtrent pas l'émetteur. Elles
**bornent l'effet** :

1. **Portée** — où, combien de temps, quelle surface de scène.
2. **Réversibilité** — un flou d'affichage est un désagrément
   réversible ; une non-rétention est une destruction irréversible
   de preuve. Ce ne sont pas le même risque et ils ne doivent pas
   recevoir la même réponse.
3. **Déclaration** — qui honore, qui n'honore pas, qui honore
   partiellement doit le dire publiquement et dans le reçu, au lieu
   de mentir en silence.
4. **Choix du lieu et du capteur** — PERIMETER est une demande
   volontaire ; un lieu peut ne pas honorer, mais pas prétendre
   honorer.

Toute parade qui, au contraire, conditionne la protection de base à
un seuil, une réputation, une catégorie de capteur, un coût ou une
attestation crée mécaniquement une classe de personnes non
protégées — presque toujours les plus vulnérables : la personne
seule, sans téléphone récent, sans compte, sans majorité pour elle.
C'est le critère de tri principal de ce document.

### 0.1 Abus visés (vocabulaire)

| Abus | Description |
|---|---|
| Déni visuel | Faux signal gratuit pour flouter la scène d'autrui (farce, sabotage d'un tournage, d'un événement) |
| Bouclier | Émettre pour empêcher l'identification pendant un acte répréhensible, ou détruire une preuve via `no-retain` |
| Censure | Utiliser le signal — ou une parade — pour empêcher le journalisme, la documentation d'abus de pouvoir, la preuve d'une manifestation |
| Relais / amplification | Rejouer le signal d'un autre ailleurs ou plus fort, dans sa fenêtre de validité |
| Inondation | Émissions en masse : churn GATT, CPU, épuisement des caches, faux signaux en masse |
| Écrasement de la minorité | Une parade qui exige un quorum, une majorité ou une réputation laisse la personne seule sans protection |
| Coercition | Forcer quelqu'un à émettre, à ne pas émettre, ou à signer un `allow` (employeur, école, proche, autorité) |
| Capteur menteur | Prétendre honorer (ou honorer partiellement en silence) tout en retenant l'image nette |
| Suivi de présence | Exploiter le signal, les reçus ou les journaux pour savoir qui était où |

### 0.2 Cinq tests appliqués à chaque parade

1. **Anonymat :** crée-t-elle une donnée par personne, un
   identifiant stable, un compte, un historique ?
2. **Minorité :** une seule personne, seule dans la scène, reste-
   t-elle protégée ?
3. **Pouvoir :** crée-t-elle un acteur qui peut éteindre, filtrer
   ou dé-flouter — donc censurer ou surveiller ?
4. **Sens de l'erreur :** quand elle se trompe, fuit-elle (personne
   nette) ou sur-floute-t-elle (désagrément) ?
5. **Testabilité :** un tiers peut-il vérifier le comportement de
   l'extérieur, sans identifier personne ?

Verdicts : **RETENIR** (conception v1 / garde-fou dès maintenant),
**ROADMAP** (recherche ou profil séparé, jamais promis),
**REJETER**, **HORS PROTOCOLE** (social, juridique, fabricant).

---

## 1. Réponses graduées — borner l'effet, pas l'émetteur

### 1.1 Politique de lieu signée (floutage total / avertissement seul / zones)

**Mécanisme.** Le lieu publie une politique signée par sa clé
(déjà l'ancre de l'`allow` authentifié) : mode d'honneur
(`blur-all`, `warn-only`, `zones`), version, date d'effet,
périmètre des capteurs concernés. Le reçu cite le hash de la
politique appliquée. Le téléphone de l'émetteur peut afficher
« ce lieu n'honore que par avertissement » avant qu'il n'entre.

**Ce que ça règle.** Le faux semblant : un lieu qui ne veut pas
flouter (sécurité, obligation légale) le déclare au lieu de
prétendre honorer. Les zones fixes répondent au vrai cas d'usage
des lieux à devoir de vigilance : vestiaires, sanitaires, salles
d'examen, zones enfants — là, le flou peut même être permanent,
signal ou non.

**Ce que ça casse.** « Avertissement seul » vendu comme honneur
est un mensonge d'étiquette : avertir le porteur ne protège
personne si le porteur ignore. Une politique de lieu faible
devient un instrument de pression : l'employeur ou l'école
« choisit » `warn-only` et la protection disparaît là où les gens
sont captifs. Les zones dynamiques (définies par la position des
personnes) réintroduisent l'association signal↔personne rejetée
en v1.

**Coût anonymat.** Nul si la politique est publique et identique
pour tous. Élevé si la politique varie par visiteur (elle devient
un profil).

**Complexité.** Moyenne : format de politique, signature,
distribution (`.well-known`, QR à l'entrée, balise du lieu),
affichage côté émetteur, citation dans le reçu.

**Verdict : RETENIR, avec garde-fous stricts.**
- Le plancher sémantique est fixé par le protocole : `warn-only`
  n'est **pas** honorer et ne doit jamais porter l'étiquette de
  conformité ni un reçu disant « honoré » ; le reçu dit
  `warned`, pas `blurred`.
- Un lieu peut toujours faire **plus** protecteur que le plancher
  (flou permanent en zone sensible), jamais moins en gardant
  l'étiquette.
- Zones **fixes et déclarées** uniquement ; zones dynamiques
  par personne : rejetées (c'est la protection par personne
  déguisée, avec ses fuites).
- Politique publique, versionnée, datée ; un changement qui
  affaiblit la protection doit être visible avant d'entrer, pas
  découvert après (voir §6.2, journal de transparence des
  politiques).

### 1.2 Graduation par drapeau et par usage (la parade centrale)

**Mécanisme.** Ne pas traiter les quatre drapeaux comme un bloc.
Graduer selon l'irréversibilité et l'usage de la capture :

- `no-identify` : absolu, aucune graduation. Identifier est
  l'acte que le protocole existe pour empêcher ; aucun contexte
  (presse, sécurité, particulier) ne le rend anodin, et il ne
  produit aucun bénéfice d'usage pour le porteur honnête.
- `no-face` en **vue directe / passthrough** : flou immédiat dès
  l'indice BLE non signé. Désagrément réversible, erreur dans le
  bon sens.
- `no-face` en **enregistrement** : flou avant stockage, idem.
- `no-retain` : c'est le drapeau qui peut détruire une preuve.
  Réponse graduée : ne rien retenir **de façon exploitable**,
  mais distinguer « ne pas stocker l'image nette » (absolu) de
  « ne garder aucune trace qu'une capture a eu lieu » (le reçu
  hashé, §5.2, peut exister sans contenu).
- **Publication** : un délai d'embargo avant publication
  (§5.3) est une graduation temporelle qui protège sans détruire.

**Ce que ça règle.** L'essentiel du bouclier et de la censure
vient de `no-retain`, pas du flou. En refusant de confondre
« flouter » (réversible, faible enjeu) et « détruire » (irré-
versible, enjeu de preuve), on peut rester maximaliste sur le
flou — donc protéger la minorité d'une personne — tout en
traitant la preuve comme un sujet séparé et déclaré (§5).

**Ce que ça casse.** Une sémantique plus riche est plus facile à
mal implémenter et à mal raconter (« on honore » alors qu'on
n'honore qu'un drapeau). Exige des reçus par drapeau, pas un
booléen global.

**Coût anonymat.** Nul : la graduation porte sur l'acte du
capteur, pas sur l'émetteur.

**Complexité.** Moyenne : reçus et politiques par drapeau,
tests de conformité par drapeau.

**Verdict : RETENIR.** C'est la parade qui rend les autres moins
nécessaires. Règle de discours associée : ne jamais dire
« honoré » sans dire quel drapeau, quel usage.

### 1.3 Graduation côté émetteur (profils, portée, durée choisie)

**Mécanisme.** L'émetteur choisit son empreinte : puissance
d'émission faible par défaut (portée courte), profils
(toujours / lieux inconnus seulement / manuel / bouton
temporaire), expiration courte renouvelée silencieusement
plutôt qu'un signal d'une heure, coupure automatique dans les
lieux `allow`. Un mode « temporaire 10 minutes » pour traverser
une zone filmée.

**Ce que ça règle.** Une partie du déni visuel involontaire et du
sur-floutage : beaucoup de signaux permanents à pleine puissance
sont un défaut d'ergonomie, pas une intention. Réduit aussi la
surface de relais (fenêtre plus courte) et la présence révélée.

**Ce que ça casse.** Rien de structurel, mais attention à
l'inverse : pousser les gens à émettre moins, plus faiblement,
plus rarement, c'est transférer la charge sur la personne qui se
protège. Le défaut doit rester protecteur ; les profils sont une
liberté, pas une obligation morale.

**Coût anonymat.** Négatif (améliore) : moins de présence
diffusée. Sauf profils liés à des lieux nommés stockés dans un
cloud — à garder localement.

**Complexité.** Faible à moyenne (UX, contrôle de puissance BLE
selon plateforme — à vérifier sur matériel réel).

**Verdict : RETENIR.** Défaut : portée courte, renouvellement
silencieux, aucune honte à émettre en permanence.

### 1.4 Flou par défaut chez le fabricant, signal en renfort

**Mécanisme.** La caméra floute tous les visages par défaut
(hors contacts consentants appariés) ; PERIMETER ajoute
`no-identify`, `no-retain`, l'`allow` de lieu et le reçu.

**Ce que ça règle.** Le stigmate et l'identification par
élimination : si tout le monde est flouté par défaut, émettre ne
désigne plus personne. C'est aussi la seule réponse au fait que
la plupart des gens n'émettront jamais de signal.

**Ce que ça casse.** Ce n'est pas un protocole d'opt-out, c'est
un choix de fabricant, avec ses propres abus (qui décide des
exceptions ?). Ne doit pas être vendu comme PERIMETER.

**Coût anonymat.** Négatif (améliore), si le flou est local.

**Complexité.** Hors protocole ; énorme en produit.

**Verdict : HORS PROTOCOLE, bienvenu.** PERIMETER doit le dire
comme complément, jamais s'en attribuer le mérite ni en dépendre.

---

## 2. Seuils, distance, temps — les parades qui écrasent la minorité

### 2.1 Seuil de quorum (N signaux avant de flouter)

**Mécanisme.** N'éteindre/flouter qu'à partir de N émetteurs
distincts entendus (N = 2, 3, 5…), pour qu'un farceur seul ne
puisse pas dénier la scène.

**Ce que ça règle.** Le déni visuel par un individu isolé, dans
les lieux où le quorum est rarement atteint par abus mais
souvent par refus réel. En apparence seulement (voir Sybil).

**Ce que ça casse.** Tout le reste :
- **Minorité écrasée, par construction.** La personne seule —
  l'enfant seul dans le champ, la victime qui suit son agresseur
  du regard, la seule personne voilée, malade, en deuil, en
  danger — est précisément celle qui a besoin du signal et
  celle que le quorum abandonne. Le quorum transforme un droit
  de refus individuel en vote, et un vote se perd.
- **Sybil trivial.** Un seul appareil peut annoncer N
  `ephemeral_id` distincts ; l'annonce BLE de 10 octets ne coûte
  rien à multiplier. Le quorum ne filtre que les honnêtes : le
  farceur motivé émet N fois, la personne vulnérable émet une
  fois. Le seuil sélectionne exactement à l'envers.
- **Comptage = suivi.** Compter des émetteurs « distincts »
  exige de retenir et comparer des identifiants, de décider ce
  qui est distinct (MAC ? `ephemeral_id` ? clé de fenêtre ?),
  donc de créer la donnée par personne que le mode scène évite,
  et un oracle de présence (« il y a exactement 2 refusers »).
- **Effet de seuil pervers.** En dessous de N, rien ; à N, tout.
  Un groupe coordonné peut donc aussi *empêcher* le quorum en
  intimidant le N-ième émetteur, et un lieu peut afficher le
  compteur pour faire pression (« il ne manque qu'une personne
  pour tout flouter » désigne les refusers par élimination).

**Coût anonymat.** Élevé : comptage distinct, rétention
d'identifiants pendant la fenêtre, fuite du compte exact.

**Complexité.** Faible en code, élevée en conséquences.

**Verdict : REJETER comme condition de protection, à tout N > 1.**
Seule forme admissible : un indicateur d'interface plafonné
(« protection active », au plus « 2+ ») qui ne conditionne
**aucune** décision — déjà la règle v1. Variante « 1 signal
floute, N signaux arrêtent l'enregistrement » : rejetée aussi,
même Sybil, même minorité, et elle rend `no-retain` achetable
par un seul appareil bavard.

### 2.2 Vote / consentement de la scène

**Mécanisme.** Les consentants présents peuvent voter ou
consentir collectivement à lever le flou.

**Ce que ça règle.** Rien que l'`allow` authentifié ne règle
déjà dans le seul cas légitime (toutes les sources exemptent).

**Ce que ça casse.** Le consentement des uns ne renonce pas au
refus des autres. Un vote de scène est un quorum avec de
meilleures relations publiques, plus une machine à pression
sociale en direct.

**Coût anonymat.** Élevé (qui a voté quoi, devant qui).

**Complexité.** Moyenne.

**Verdict : REJETER.** La règle existante — le refus d'une seule
source bloque l'exemption — est la bonne et ne se négocie pas.

### 2.3 Atténuation par distance / RSSI (« flouter seulement la zone proche »)

**Mécanisme.** Estimer la distance de l'émetteur par la
puissance reçue ; ignorer les signaux faibles/lointains, ou
flouter seulement la partie proche de l'image, ou graduer
l'intensité du flou avec le RSSI.

**Ce que ça règle.** En théorie, le flou inutile quand
l'émetteur est derrière un mur ou à l'autre bout de la place,
et une partie du relais amplifié.

**Ce que ça casse.**
- **Le RSSI ne contient pas l'information.** En intérieur,
  multitrajet, orientation, corps et poche font varier la
  mesure de plusieurs dB à position fixe ; l'erreur de distance
  dépasse l'écart entre deux personnes. C'est déjà la raison du
  rejet du RSSI comme appariement
  ([`../RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md`](../RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md)
  §3.1) ; l'utiliser pour *dé-flouter* transforme une mesure
  bruitée en fuite : téléphone en poche = signal faible =
  personne nette. L'erreur va dans le mauvais sens.
- **Discriminant.** Les téléphones d'entrée de gamme, les
  badges simples, les appareils en sac émettent plus faiblement
  ou sont plus atténués : la protection devient proportionnelle
  au prix de l'appareil et à la façon de le porter.
- **Falsifiable dans les deux sens.** L'attaquant amplifie pour
  paraître proche (déni) ; le capteur malveillant prétend le
  signal faible pour ne pas flouter (fuite), et c'est
  invérifiable de l'extérieur — la testabilité binaire du mode
  scène disparaît.
- **Séries de présence.** Mesurer et lisser du RSSI par
  identifiant crée une donnée de présence fine, corrélable
  entre capteurs.

**Coût anonymat.** Élevé dès qu'on conserve ou compare des
séries par identifiant ; moyen même en instantané (donnée de
distance relative).

**Complexité.** Faible à coder, impossible à calibrer
honnêtement sans mesures sur matériel réel — qui n'existent pas.

**Verdict : REJETER comme critère de dé-floutage ou de
graduation.** Admissible seulement comme indice grossier
d'hystérésis (éviter le clignotement à la sortie), jamais pour
décider qu'un signal entendu ne compte pas. La bonne réponse à
« trop loin » est côté émetteur (§1.3 : puissance faible) et
côté lieu (zones fixes, §1.1), pas une estimation de distance
côté capteur. Une « zone proche de l'image » exigerait en plus
de savoir *où* dans l'image est l'émetteur : c'est
l'appariement v2+, pas une parade v1.

### 2.4 Graduation temporelle : délai avant floutage, fenêtre d'objection

**Mécanisme.** Attendre T secondes après le premier signal
avant de flouter, ou ouvrir une fenêtre pendant laquelle le
porteur/lieu peut objecter (« je filme un événement public »),
le flou ne s'appliquant qu'après.

**Ce que ça règle.** Le flou déclenché par un passant qui
traverse le champ en deux secondes, et le sentiment d'impuissance
du porteur.

**Ce que ça casse.**
- **Fuite par construction.** Pendant le délai, la personne est
  nette, enregistrée, identifiable. Un délai avant protection
  est une fenêtre d'exposition offerte à quiconque filme vite.
  Pour la rétention, c'est irrécupérable : on ne dé-stocke pas
  une image déjà livrée à une application ou envoyée.
- **L'objection est un veto.** Qui objecte ? Le porteur, le
  lieu, la majorité ? Dans tous les cas, quelqu'un d'autre que
  la personne qui refuse décide que son refus ne compte pas,
  en direct, sous pression sociale. C'est un pouvoir de censure
  à l'échelle de la scène, et il s'exercera contre les refus
  impopulaires, pas contre les farceurs.
- **Inversion de la charge.** La personne protégée doit attendre
  et espérer ; le capteur n'a qu'à objecter par réflexe — un
  bouton « objecter » deviendra un geste automatique, puis un
  réglage par défaut, puis la norme.

**Coût anonymat.** Moyen : l'objection désigne un moment et un
lieu de refus, et invite à identifier qui refuse pour négocier.

**Complexité.** Faible.

**Verdict : REJETER le délai avant flou et la fenêtre
d'objection à la protection.** Deux formes temporelles, elles,
sont à retenir :
- **Quarantaine de tampon** : flou immédiat en affichage, et
  les images des dernières secondes avant activation sont
  purgées ou floutées rétroactivement avant tout stockage —
  le temps joue pour la protection, pas contre.
- **Objection à l'exemption, pas à la protection** : une
  fenêtre pour contester un `allow` ou une politique de lieu
  faible, jamais un refus.
- **Hystérésis de sortie** (déjà prévue) : garder le flou un
  court moment après la perte du signal distingue un départ
  d'une perte radio ; c'est un délai *après*, protecteur.

### 2.5 Persistance / confirmation avant escalade

**Mécanisme.** Flou immédiat dès l'indice, mais n'appliquer les
effets les plus destructeurs (arrêt d'enregistrement,
`no-retain` strict) qu'après un signal persistant (vu plusieurs
fois sur quelques secondes, ou signal complet signé lu par
GATT).

**Ce que ça règle.** Une partie de l'abus par annonce fugace ou
relais éclair contre la rétention, sans retarder le flou.

**Ce que ça casse.** Si la confirmation exige une connexion
GATT, elle exige un émetteur interactif : le badge passif et
l'appareil éteint perdent la protection forte. Et pendant la
confirmation, que fait-on des images ? Sans quarantaine de
tampon (§2.4), elles sont stockées nettes puis « protégées »
trop tard.

**Coût anonymat.** Faible si la persistance est un simple
compteur de session sans identifiant conservé.

**Complexité.** Moyenne (tampon, états).

**Verdict : ROADMAP, forme étroite seulement.** Flou et
non-identification immédiats et inconditionnels ; persistance
uniquement comme condition d'escalade vers l'arrêt
d'enregistrement, avec quarantaine de tampon obligatoire, et
jamais comme condition du flou. À ne spécifier qu'avec des
mesures de latence réelles.

### 2.6 Expiration courte et révocation par le silence

**Mécanisme.** Déjà en place : vie max 1 h, rotation 15 min,
révocation = cesser d'émettre. Renforcement candidat : aligner
la vie max sur la fenêtre de rotation (15 min) avec
renouvellement silencieux, tolérance d'horloge plafonnée
(120 s, déjà fait), rejet des annonces expirant au-delà de la
borne (déjà fait).

**Ce que ça règle.** La durée de tout abus par rejeu/relais et
la persistance d'un signal oublié (téléphone laissé dans une
salle qui floute pendant une heure).

**Ce que ça casse.** Renouvellements plus fréquents = plus
d'occasions de corréler les rotations par timing ; consommation
et churn GATT si chaque renouvellement rouvre une session.
Une liste de révocation centrale, elle, serait un registre des
émetteurs : rejetée (voir §6.4).

**Coût anonymat.** Faible à moyen (corrélation de timing des
renouvellements, à mesurer).

**Complexité.** Faible.

**Verdict : RETENIR l'existant ; ROADMAP le raccourcissement à
15 min**, à décider sur mesures (batterie, corrélation), pas
sur intuition. Aucune liste de révocation, aucun identifiant
révocable à distance : on ne révoque pas l'anonymat des autres.


---

## 3. Preuve de présence et coût d'émission — contre les faux signaux en masse

Le problème réel ici n'est pas le farceur unique (un flou
inutile, borné) mais la masse : inondation GATT/CPU, Sybil,
relais industriel. Les parades ci-dessous se jugent donc sur
l'inondation, pas sur le refus individuel — et aucune ne doit
devenir une condition du flou de base.

### 3.1 Rate-limit côté capteur (existant, à étendre)

**Mécanisme.** Déjà implémenté : 1 session GATT/min/pair,
30 débuts de session/min global, table bornée, refus propre
avec `retry_after`, et — point essentiel — sous refus, le flou
d'annonce continue. Extensions : plafond de vérifications
Ed25519 par minute, plafond de signaux complets traités,
éviction du `ReplayCache` qui ne rouvre jamais une exemption.

**Ce que ça règle.** L'inondation de connexions et l'amplifi-
cation CPU ; borne le coût qu'un attaquant peut imposer à un
capteur qui honore, donc protège l'incitation à honorer.

**Ce que ça casse.** Un attaquant peut saturer le quota global
pour empêcher les lectures légitimes (reçus, `allow`) : c'est
acceptable **parce que** le repli est le flou, jamais la fuite.
Si un jour le rate-limit conditionnait le flou lui-même, il
deviendrait une arme de dé-protection.

**Coût anonymat.** Faible : clés de pair oubliées après la
fenêtre, aucun identifiant stable retenu (à garder comme
exigence).

**Complexité.** Faible ; déjà fait dans le cœur et le SDK,
reste à câbler et mesurer sur les apps natives et la radio
réelle.

**Verdict : RETENIR et étendre.** Règle invariante : le
rate-limit ne refuse que des lectures et des exemptions,
jamais la protection.

### 3.2 Preuve de travail légère (PoW) par signal

**Mécanisme.** Exiger de l'émetteur un calcul coûteux (hash
avec difficulté) lié à la fenêtre, vérifiable en un hash par
le capteur, pour rendre l'émission en masse chère.

**Ce que ça règle.** En théorie, le coût marginal du Sybil et
de l'inondation, sans identité.

**Ce que ça casse.**
- **Asymétrie inversée.** L'attaquant a un GPU, un parc de
  machines ou du temps ; la personne protégée a un téléphone
  d'entrée de gamme, un badge à quelques euros sans capacité
  de calcul, une batterie à préserver. La PoW taxe les pauvres
  en matériel et subventionne les riches en calcul.
- **Pré-calcul et relais.** Dans une fenêtre de 15 min à 1 h,
  la preuve peut être calculée à l'avance, ailleurs, par un
  autre, puis relayée : elle prouve un effort, pas une
  présence, pas une personne.
- **Calibration impossible.** Trop faible : inutile contre la
  masse. Trop forte : exclusion, chaleur, batterie, latence
  avant protection — donc fuite pendant le calcul, ou flou en
  attendant la preuve, ce qui rend la preuve décorative.
- **Coût environnemental** pour un bénéfice douteux, à
  l'échelle de tous les émetteurs en permanence.

**Coût anonymat.** Faible en soi (pas d'identité), mais la
difficulté adaptée par appareil devient une empreinte de
matériel.

**Complexité.** Moyenne (difficulté, liaison à la fenêtre,
anti-pré-calcul) pour un gain non démontré.

**Verdict : REJETER comme condition du signal ou du flou.**
Tout au plus, piste de recherche pour prioriser des lectures
GATT sous inondation extrême (file d'attente, pas porte) —
et seulement si le rate-limit (§3.1) se révèle insuffisant sur
mesures réelles, ce qui n'est pas établi.

### 3.3 Identité éphémère coûteuse (compte, numéro, SIM, captcha, dépôt)

**Mécanisme.** Rendre l'émission coûteuse en identité ou en
argent : compte vérifié, numéro de téléphone, captcha « je
suis humain », caution remboursable, signal payant.

**Ce que ça règle.** Le Sybil, efficacement — en supprimant
l'anonymat, qui est le produit.

**Ce que ça casse.** Tout : registre des personnes qui
refusent d'être captées (la liste la plus sensible qui soit),
exclusion des enfants, des personnes sans papiers, sans
compte, sans argent, sans smartphone ; coercition facilitée
(on peut exiger le compte, vérifier l'absence de signal) ;
pouvoir de censure chez l'émetteur de comptes. Le captcha
ajoute une surveillance comportementale et une barrière
d'accessibilité. Le dépôt ajoute une barrière économique à un
refus qui doit être gratuit.

**Coût anonymat.** Total. C'est la parade qui détruit ce
qu'elle prétend protéger.

**Complexité.** Élevée (comptes, paiement, support, conformité).

**Verdict : REJETER, sans exception pour la protection de
base.** À signaler comme ligne rouge dans tout discours :
PERIMETER ne demandera jamais qui tu es pour te flouter.

### 3.4 Attestation matérielle et identifiants anonymes à quota

**Mécanisme.** Prouver « un appareil réel, un signal par
fenêtre » sans dire lequel : attestation de clé matérielle
(élément sécurisé), ou mieux, jetons anonymes à quota
(style Privacy Pass, signatures de groupe, preuves à
divulgation nulle avec nullifieur par époque) : l'émetteur
prouve qu'il détient un droit d'émission non encore utilisé
pour cette fenêtre, sans identifiant stable.

**Ce que ça règle.** Le vrai Sybil de masse : un appareil ne
peut plus simuler mille émetteurs, ce qui rendrait un quorum
moins absurde et l'inondation plus chère — sans nommer
personne, si la cryptographie est bien faite.

**Ce que ça casse.**
- **Gardien.** Qui émet les droits ? Un fabricant, une
  plateforme, une autorité ? Celui qui émet peut refuser,
  révoquer, compter, et devient un pouvoir de censure sur le
  refus lui-même. L'attestation naïve (certificat d'appareil)
  est un identifiant stable déguisé, corrélable entre lieux.
- **Deux classes de personnes.** Badge simple, téléphone
  ancien, appareil sans élément sécurisé : pas d'attestation,
  donc pas de protection forte. La protection devient un
  privilège du matériel récent.
- **Nullifieur = piste.** Un nullifieur par lieu et par époque
  est un identifiant de présence réutilisable dans sa fenêtre ;
  mal scopé, il relie les visites.
- **Complexité d'audit.** Ces schémas sont faciles à mal
  implémenter de façon invisible ; le projet, minuscule par
  design, hériterait d'une surface cryptographique énorme.

**Coût anonymat.** Faible si schéma anonyme bien conçu et
émetteur de droits aveugle ; élevé et caché sinon. C'est
précisément le danger : l'anonymat devient une promesse
cryptographique invérifiable par l'utilisateur.

**Complexité.** Très élevée.

**Verdict : ROADMAP de recherche, jamais condition du flou de
base.** Usage admissible un jour : priorisation sous
inondation, ou preuve pour l'escalade (§2.5), avec repli
toujours protecteur pour les non-attestés. Conditions avant
toute spécification : émetteur de droits sans pouvoir de
refus individuel, fonctionnement sur badge simple, analyse
publique de corrélation. À défaut, c'est §3.3 avec de
meilleures mathématiques.

### 3.5 Preuve de proximité / anti-relais (challenge-réponse, distance-bounding, UWB)

**Mécanisme.** Le capteur envoie un nonce, l'émetteur signe une
réponse liée à la session ; ou mesure de temps de vol
(distance-bounding, UWB) pour prouver que l'émetteur est
physiquement là, pas relayé depuis ailleurs.

**Ce que ça règle.** Le relais/wormhole dans la fenêtre et le
rejeu lointain — surtout précieux pour l'`allow` et le reçu,
où un faux « je suis là et je consens » lève une protection.

**Ce que ça casse.** Émetteur interactif obligatoire : badge
passif, appareil en veille profonde, émission purement
diffusée exclus. Session par capteur = présence révélée à
chaque capteur, consommation, latence. L'UWB est haut de
gamme seulement (voir note v2+ §3.3) : deux classes de
personnes si c'est une condition.

**Coût anonymat.** Moyen : interaction par capteur, mesures de
distance ; faible si la réponse est un simple nonce signé par
la clé de fenêtre déjà présentée.

**Complexité.** Élevée (protocole interactif, matériel).

**Verdict : ROADMAP, scopée à l'exemption et au reçu, jamais
au flou.** Le flou doit rester déclenchable par la seule
annonce diffusée : le pire cas est un flou inutile. En
revanche, lever une protection (`allow`) ou attester une
présence (reçu fort) peut légitimement exiger une preuve de
proximité un jour. Asymétrie à graver : **protéger est
gratuit et anonyme ; dé-protéger peut coûter une preuve.**

### 3.6 Anti-amplification et liaison annonce↔signal (existant)

**Mécanisme.** Déjà en place : le signal lu par GATT doit
correspondre à l'annonce qui a déclenché la session
(drapeaux, expiration), signature invalide = repli sur le
flou, reçu lié au hash du signal et à sa fenêtre,
`ReplayCache` par fenêtre.

**Ce que ça règle.** Le bait-and-switch (annoncer un refus,
servir une exemption), le reçu étranger, une partie du rejeu.

**Ce que ça casse.** Peu ; le pré-empoisonnement du cache par
l'`ephemeral_id` d'autrui reste possible, au pire en flou sans
reçu — jamais en fuite.

**Coût anonymat.** Faible.

**Complexité.** Faible ; fait, à tester sur radio réelle.

**Verdict : RETENIR.** Modèle de la bonne parade : elle ne
juge pas l'émetteur, elle empêche de transformer un refus en
consentement.

---

## 4. L'`allow` authentifié — étendre sans créer de brèche

Rappel de l'existant, durci le 2026-12-14 : exemption de scène
entière seulement, si **toutes** les sources actives portent un
`allow` authentifié pour ce lieu (empreinte de sa clé) **et**
une signature Ed25519 de fenêtre vérifiée ; une annonce BLE
seule bloque l'exemption ; `no-identify`/`no-retain` ne sont
jamais levés. La faille historique — `allow` forgé dans un
signal non signé — est corrigée et testée.

### 4.1 Durcissements à retenir

- **Portée minimale** : `allow` par drapeau, par lieu, par
  usage, expiration en minutes plutôt qu'en heure, jamais
  d'`allow` global « partout, toujours ».
- **Consentement explicite et visible** : l'`allow` se crée
  par un geste clair, s'affiche tant qu'il est actif, se
  révoque en un geste. Un `allow` silencieux ou hérité d'un
  réglage ancien est un consentement fabriqué.
- **Anti-coercition** : aucun `allow` ne doit pouvoir être
  exigé comme condition d'entrée, de travail ou de soin sans
  que ce soit dit comme tel ; le protocole ne peut pas
  empêcher la coercition sociale, mais il peut refuser de la
  rendre invisible : journal local, côté émetteur, des
  `allow` actifs et de leur origine.
- **Discrétion du `scope`** : un scope lisible (« doctor »)
  révèle un contexte de santé à tout lecteur GATT. Préférer
  des scopes opaques ou la seule empreinte de lieu, et avertir
  l'émetteur du coût avant émission.
- **Preuve de proximité pour l'exemption** (§3.5, roadmap) :
  dé-protéger peut coûter une preuve, protéger non.

**Ce que ça règle.** Les exemptions accidentelles, héritées,
sur-larges, et une partie de la coercition invisible.

**Ce que ça casse.** De l'ergonomie : plus de gestes, plus
d'expirations à renouveler chez le médecin ou au travail.
C'est le bon côté du curseur.

**Coût anonymat.** Faible si scopes opaques ; moyen sinon
(contexte révélé).

**Complexité.** Faible à moyenne.

**Verdict : RETENIR.**

### 4.2 Ce que l'`allow` ne doit jamais devenir

- **Un outil anti-abus.** L'`allow` exprime le consentement de
  son émetteur ; il ne peut pas annuler le refus d'un autre.
  Toute extension « allow majoritaire », « allow du lieu qui
  prime sur les signaux », « allow d'autorité » est un pouvoir
  de dé-floutage, donc de censure inversée et de surveillance.
  **REJETER.**
- **Un dé-floutage par personne en v1.** Impossible
  honnêtement sans appariement (décision sémantique §2.5) ;
  le promettre rouvrirait la fuite par mauvaise affectation.
  **REJETER en v1, recherche v2+ seulement.**
- **Une condition d'accès déguisée.** Si un lieu exige un
  `allow` pour entrer, il n'honore pas PERIMETER, il le
  neutralise ; sa politique signée (§1.1) doit le déclarer,
  et l'étiquette de conformité doit lui être refusée.
  **RETENIR comme règle d'étiquette.**

### 4.3 Consentants nets, refusants floutés (inversion en lieu coopérant)

**Mécanisme.** En lieu fermé et coopérant (plateau, classe
équipée, événement avec badges), flouter tout le monde par
défaut et ne dé-flouter que les consentants appariés
explicitement.

**Ce que ça règle.** L'erreur redevient protectrice, et le
sur-floutage cesse d'être vécu comme un déni : c'est le régime
annoncé du lieu.

**Ce que ça casse.** Charge déplacée sur les consentants ;
appariement du consentement = donnée par personne ; ne
généralise pas à la rue ni aux lunettes d'un passant.

**Coût anonymat.** Moyen (association du consentement,
consentie et de session).

**Complexité.** Élevée.

**Verdict : ROADMAP comme profil de lieu coopérant, étiqueté
comme tel.** Pas une parade générale, pas la protection par
personne.

### 4.4 Alternatives physiques et sociales (badge, cordon, signalétique)

**Mécanisme.** Cordon ou badge « ne pas photographier »,
zones sans photo, annonce par l'organisateur, médiateur
humain.

**Ce que ça règle.** Les personnes sans téléphone, les
enfants, les contextes où la radio ne passe pas ; rend le
refus socialement lisible et négociable entre humains.

**Ce que ça casse.** Désignation visible : le badge désigne
exactement la personne qui refuse, à l'œil de tous, y compris
des capteurs qui n'honorent rien. Stigmate possible.

**Coût anonymat.** Élevé en visibilité, nul en données.

**Complexité.** Faible.

**Verdict : RETENIR comme complément de lieu, jamais comme
substitut imposé.** Le choix entre refus discret (radio) et
refus visible (badge) appartient à la personne.

---

## 5. Journalisation scellée, séquestre, preuve — le débat honnête

### 5.1 Séquestre chiffré (image nette conservée sous scellés, accès sur décision de justice)

**Mécanisme.** Le capteur floute l'image livrée et publiée,
mais conserve l'original net chiffré, pour une durée courte,
sous clés partagées (seuil : lieu + tiers de confiance +
éventuellement autorité judiciaire), déchiffrable seulement
sur décision de justice ou procédure définie, avec journal
d'accès.

**L'argument pour, dit franchement.** Il répond à l'objection
la plus forte contre PERIMETER : le bouclier. Un agresseur qui
émet pour détruire la preuve de son acte, un pouvoir qui émet
pour empêcher la documentation de ses abus — le séquestre
promet « flouté pour tous, sauf pour la justice ». Il peut
rendre le protocole acceptable dans des lieux qui, sinon, ne
l'honoreront jamais (transport, commerce, voirie), et protéger
aussi les personnes filmées contre les fausses accusations.
Techniquement, le chiffrement à seuil, les clés par incident,
l'effacement automatique et le journal d'accès sont des
briques connues.

**L'argument contre, dit aussi franchement.**
- **Il détruit la promesse `no-retain`.** « Rien n'est retenu »
  devient « tout est retenu, mais promis sous scellés ». La
  personne qui émet `no-retain` — souvent parce qu'elle craint
  précisément une autorité, un employeur, un proche, un État —
  reçoit l'inverse de ce qu'elle a demandé. Étiqueter cela
  « honorer » serait un mensonge.
- **Le coffre devient la cible.** Une archive d'images nettes
  de personnes ayant demandé à ne pas être captées est, en
  cas de fuite, de réquisition large ou de changement de
  régime juridique, la pire base de données imaginable : la
  liste visuelle des refusers, avec lieux et heures.
- **La fonction déborde.** Aujourd'hui la décision de justice,
  demain l'enquête interne, l'assurance, la « sécurité », la
  reconnaissance faciale rétrospective sur le coffre. Chaque
  extension sera présentée comme raisonnable. Le journal
  d'accès constate l'abus, il ne l'empêche pas.
- **Qui tient les clés tient le pouvoir.** Le tiers de
  confiance, le juge, le lieu : le séquestre crée exactement
  l'acteur de dé-floutage que le protocole refuse ailleurs
  (§4.2), avec une légitimité qui le rend plus difficile à
  contester.
- **Effet glaçant.** Savoir que l'image nette existe quelque
  part change le comportement des manifestants, des victimes,
  des témoins — même si le coffre n'est jamais ouvert. La
  protection perçue s'effondre, et avec elle l'usage.
- **Juridictions.** « Décision de justice » ne veut pas dire
  la même chose partout, ni pour toutes les personnes ; un
  protocole mondial ne peut pas promettre un standard
  judiciaire qu'il ne contrôle pas.

**Ce que ça casse, en une phrase.** La confiance qui fait
émettre le signal ; et un protocole dont le signal n'est plus
émis par les personnes vulnérables ne protège plus que les
farceurs.

**Coût anonymat.** Maximal en risque, même si nul en usage
nominal : l'image nette de la scène existe, datée, localisée.

**Complexité.** Très élevée : cryptographie à seuil, gestion
de clés, procédure d'accès, rétention, effacement prouvable,
audit, conformité multi-juridictions.

**Verdict : REJETER dans le cœur du protocole et dans toute
étiquette de conformité `no-retain`.** Forme seule admissible,
en **ROADMAP comme profil séparé et nommé autrement**
(« capture scellée déclarée », jamais « PERIMETER honoré »),
pour les seuls capteurs déjà légalement tenus d'enregistrer,
avec conditions cumulatives : déclaration publique et dans le
reçu (`stored = escrow`, jamais `stored = 0`), rétention
courte avec effacement automatique, clés à seuil dont aucun
acteur seul ne peut ouvrir, interdiction de recherche et de
reconnaissance faciale dans le coffre, journal d'accès public
en agrégat, et interdiction d'appliquer ce profil à un signal
`no-retain` sans le dire comme un non-honneur. Si ces
conditions semblent lourdes, c'est le point : le séquestre
n'est pas une parade bon marché, c'est un autre régime.

### 5.2 Journal hashé sans contenu (preuve qu'une capture a eu lieu)

**Mécanisme.** Le capteur conserve seulement des engagements
salés : hash de l'image floutée livrée, compteurs, politique
appliquée, horodatage, chaîne de reçus signée — aucun pixel
net, aucun visage.

**Ce que ça règle.** La responsabilité du capteur (prouver ce
qu'il a livré et quelle politique il appliquait) et la
contestation d'une fausse accusation de censure ou de fuite,
sans créer d'archive d'images.

**Ce que ça casse.** Un hash peut confirmer une image devinée
ou obtenue ailleurs ; les métadonnées (heure, lieu, compteurs)
restent une donnée de présence. D'où salage, agrégation,
rétention courte.

**Coût anonymat.** Faible à moyen selon les métadonnées.

**Complexité.** Faible à moyenne ; prolonge le reçu existant.

**Verdict : RETENIR.** C'est la forme de journalisation
compatible avec le protocole : prouver le comportement, pas
conserver les personnes.

### 5.3 Embargo de publication plutôt que destruction

**Mécanisme.** Pour les contextes de documentation (presse,
témoins), capturer flouté, publier flouté ; toute version
moins floutée attend un délai et une revue éditoriale/juridique
humaine, hors protocole.

**Ce que ça règle.** La précipitation qui expose une victime,
sans détruire la valeur documentaire.

**Ce que ça casse.** Suppose un original conservé quelque
part : on retombe sur §5.1 si l'original est net. L'embargo
n'est honnête que si ce qui attend est déjà flouté, ou si la
conservation nette est déclarée comme hors PERIMETER.

**Coût anonymat.** Faible si flouté d'emblée ; élevé sinon.

**Complexité.** Organisationnelle, pas protocolaire.

**Verdict : HORS PROTOCOLE, pratique recommandée** pour la
presse et les témoins ; ne pas en faire une fonction du signal.

### 5.4 Provenance de l'image floutée (signature de contenu)

**Mécanisme.** Signer l'image floutée livrée (type C2PA) :
« floutée par tel capteur, telle politique, tel reçu »,
original non retenu.

**Ce que ça règle.** La contestation « l'image a été trafiquée
pour cacher quelqu'un » : le flou devient un fait attesté et
attribuable, pas une retouche suspecte. Aide le journalisme
autant que la personne protégée.

**Ce que ça casse.** La signature peut identifier le capteur
et son porteur ; à scoper au lieu/runtime, pas à la personne,
quand c'est possible.

**Coût anonymat.** Faible pour les personnes filmées ; moyen
pour le porteur.

**Complexité.** Moyenne (dépend d'écosystèmes externes).

**Verdict : ROADMAP complémentaire.** Utile contre l'accusation
de censure, à condition de ne jamais exiger l'original pour
« prouver » le flou.


---

## 6. Transparence — rendre le capteur et le lieu vérifiables

### 6.1 Indicateur visible : la caméra dit qu'elle floute, et pourquoi

**Mécanisme.** Témoin sur le capteur (voyant, icône dans le
passthrough, mention dans le viseur et sur l'image livrée) :
« protection PERIMETER active — visages floutés », sans compte
exact, sans désigner personne. Signalétique équivalente à
l'entrée des lieux équipés.

**Ce que ça règle.** Le déni visuel devient attribuable et
discutable entre humains (« quelqu'un ici ne veut pas être
filmé ») au lieu d'être un mystère technique ; le porteur
comprend pourquoi son image est floue et peut choisir de
s'éloigner ou d'arrêter, plutôt que de contourner. Dissuade
aussi le capteur menteur : annoncer le flou sans le faire est
une faute visible.

**Ce que ça casse.** En petit groupe, l'indicateur révèle
qu'une des personnes présentes refuse — identification par
élimination, déjà un coût assumé du signal lui-même. Un
indicateur trop spectaculaire (alarme sonore, projecteur)
devient une punition sociale du refus et dissuadera les plus
vulnérables d'émettre.

**Coût anonymat.** Moyen en petit groupe ; nul en foule. À
minimiser : état binaire, pas de compte, pas de direction,
pas de moment précis d'activation affiché publiquement.

**Complexité.** Faible.

**Verdict : RETENIR, sobre.** Indicateur obligatoire pour
l'étiquette de conformité, conçu comme une information, jamais
comme une alerte contre la personne qui refuse.

### 6.2 Reçus et journal public — agrégés et différés, jamais en direct

**Mécanisme.** Reçu privé à l'émetteur via GATT (existant :
atteste le signal entendu et déclare le comportement, rend une
fausse déclaration attribuable sans prouver le flou physique).
Côté public : statistiques agrégées et différées par lieu
(nombre de scènes protégées par jour, politique appliquée),
journal de transparence append-only des **politiques de lieu**
et des versions de firmware/runtime déclarées.

**Ce que ça règle.** La vérifiabilité du lieu dans le temps :
un affaiblissement de politique, un capteur qui cesse
d'honorer, deviennent des faits publics datés. Donne aux
émetteurs une raison de croire, et aux lieux honnêtes une
preuve à montrer.

**Ce que ça casse.** Un flux public en temps réel serait un
oracle de présence (« un refus vient d'avoir lieu ici »),
corrélable avec des caméras tierces. Des agrégats trop fins
(petit lieu, faible trafic) ré-identifient par les chiffres.

**Coût anonymat.** Faible si agrégation + délai + seuils
minimaux ; élevé si temps réel ou petits nombres.

**Complexité.** Moyenne (journal, agrégation, seuils).

**Verdict : RETENIR la forme agrégée/différée et le journal
des politiques ; REJETER tout reçu ou compteur public en
temps réel.**

### 6.3 Balise de déclaration du capteur / du lieu

**Mécanisme.** Le lieu ou le capteur diffuse une déclaration
signée et courte : identité de lieu (clé), politique en
vigueur, mode d'honneur — lisible par le téléphone de
l'émetteur avant ou pendant la présence, sans connexion ni
compte.

**Ce que ça règle.** L'asymétrie d'information : aujourd'hui
l'émetteur crie dans le vide ; avec la déclaration, il sait si
le lieu honore, avertit seulement, ou n'honore pas, et peut
décider d'entrer, de partir, ou d'émettre plus fort
(métaphoriquement).

**Ce que ça casse.** Une fausse balise peut prétendre honorer
pour attirer ou rassurer ; la signature lie la déclaration à
une clé, pas à la vérité du comportement. Et écouter les
balises ne doit pas devenir un historique de lieux visités
côté téléphone : traitement local, aucun envoi.

**Coût anonymat.** Faible si lecture passive et locale.

**Complexité.** Moyenne.

**Verdict : ROADMAP.** Utile, à condition de ne jamais
présenter la déclaration comme une preuve de comportement.

### 6.4 Listes de blocage (signaux, émetteurs ou lieux « abusifs »)

**Mécanisme.** Liste — centrale ou locale — d'identifiants à
ignorer, ou de lieux à ne pas croire.

**Ce que ça règle.** En apparence, l'abus répété par un même
acteur.

**Ce que ça casse.** Les identifiants tournent en 15 minutes :
bloquer un `ephemeral_id` ne bloque personne, sauf à suivre
l'émetteur entre rotations — c'est-à-dire construire le suivi
que le protocole interdit. Une liste centrale d'émetteurs
bloqués est un registre de refusers et un pouvoir de censure
sur le refus. Une liste locale de lieu (« on ignore les
signaux ici ») n'est qu'un non-honneur qui doit se déclarer
comme tel (§1.1), pas se cacher derrière une liste.

**Coût anonymat.** Élevé dès qu'elle fonctionne, inutile
sinon : c'est le signe d'une mauvaise parade.

**Complexité.** Faible en code, élevée en gouvernance.

**Verdict : REJETER** les listes d'émetteurs, centrales ou
locales. Admissible : une liste publique de **politiques de
lieu** non conformes à l'étiquette (§6.2), qui juge des
déclarations, pas des personnes.

### 6.5 Audit, tests de conformité, certification

**Mécanisme.** Suite de tests publique et rejouable (« signal
présent ⇒ visages détectés floutés, rien retenu, indicateur,
reçu par drapeau »), code de référence ouvert, auto-déclaration
signée, audits indépendants volontaires.

**Ce que ça règle.** Le capteur menteur et l'honneur de façade,
dans la limite honnête du reçu : on rend la fausse déclaration
attribuable et testable, on ne prouve pas qu'une caméra n'a
pas menti hors test.

**Ce que ça casse.** Un certificateur unique devient un
gardien du marché et de la définition ; une certification
payante exclut les petits lieux et les implémentations libres.

**Coût anonymat.** Nul.

**Complexité.** Moyenne, surtout en gouvernance.

**Verdict : RETENIR les tests ouverts et l'auto-déclaration ;
ROADMAP prudente pour toute certification**, plurielle et
non exclusive, jamais condition pour émettre ou pour flouter.

---

## 7. Gouvernance, catégories, pouvoir — là où les parades deviennent dangereuses

### 7.1 Politiques par défaut : qui décide du plancher ?

**Mécanisme.** Le protocole fixe un plancher sémantique pour
l'étiquette « honore PERIMETER » (flou de scène, non-identifi-
cation, non-rétention selon drapeaux, indicateur, reçu par
drapeau). Les lieux et fabricants peuvent faire plus
protecteur, ou ne pas honorer en le déclarant. Les évolutions
du plancher sont versionnées, publiques, datées, discutées
avant adoption.

**Ce que ça règle.** La course vers le bas (« on honore, mais
en mode avertissement, sans indicateur, avec rétention ») et
les définitions privées incompatibles.

**Ce que ça casse.** Un plancher trop rigide peut empêcher des
usages légitimes (lieu de soin, plateau) ; un plancher
modifiable par un comité opaque devient un pouvoir. D'où :
plancher minimal, profils nommés au-dessus, jamais d'exception
silencieuse en dessous.

**Coût anonymat.** Nul.

**Complexité.** Gouvernance, pas code.

**Verdict : RETENIR.** Règle associée : aucun acteur — ni le
projet, ni un fabricant, ni un lieu — ne peut affaiblir le
plancher à distance, en silence, ou rétroactivement pour des
captures passées.

### 7.2 Interrupteur d'urgence / dérogation d'autorité (« kill switch »)

**Mécanisme.** Un acteur (État, lieu, fabricant) peut suspendre
l'honneur globalement ou localement : manifestation, enquête,
événement, « sécurité ».

**Ce que ça règle.** En apparence, les situations où le flou
gêne une fonction légitime.

**Ce que ça casse.** C'est, mot pour mot, un pouvoir de
censure et de surveillance : l'interrupteur servira d'abord
là où la documentation dérange. Secret, il détruit la
confiance ; public, il désigne les moments et lieux où les
personnes sont exposées. Et il est inutile : les caméras de
sécurité légitimes et les obligations légales ne sont déjà
pas liées par le signal, qui est une demande volontaire. Ce
que l'interrupteur ajoute, ce n'est pas une capacité légitime,
c'est la possibilité de faire semblant d'honorer puis de ne
plus honorer.

**Coût anonymat.** Élevé en confiance et en exposition ciblée.

**Complexité.** Faible techniquement, maximale politiquement.

**Verdict : REJETER.** La forme honnête existe déjà : un
capteur ou un lieu qui ne peut pas honorer le déclare
(§1.1) ; il ne reçoit pas un bouton pour trahir en silence.

### 7.3 Distinguer les types de capteurs (journalisme, sécurité, particulier)

**Mécanisme.** Des droits différents selon la catégorie
déclarée ou certifiée du porteur : la presse pourrait filmer
net, la sécurité retenir, le particulier flouter.

**Ce que ça règle.** En apparence, le conflit avec la liberté
de la presse et la sécurité publique, en exemptant leurs
porteurs.

**Ce que ça casse.**
- **Qui certifie ?** Carte de presse, employeur, État,
  plateforme ? Chaque certificateur devient un pouvoir de
  décider qui peut voir les visages des autres — et donc qui
  peut documenter, et qui ne le peut pas. Les journalistes
  indépendants, les témoins, les citoyens qui filment un abus
  sont précisément ceux sans carte.
- **Auto-déclaration = usurpation.** Si la catégorie se
  déclare, tout farceur et tout agresseur se déclare presse
  ou sécurité. Si elle se certifie, on retombe sur le
  certificateur et sur un identifiant de porteur présenté à
  chaque scène : le capteur s'identifie, les personnes
  filmées perdent.
- **L'exception avale la règle.** « Sécurité » est le mot
  sous lequel on range presque tout ; une catégorie privilégiée
  large rend le signal décoratif là où il compte le plus
  (manifestations, contrôles, lieux de pouvoir).
- **Discrimination des personnes filmées.** La même personne,
  dans la même rue, serait protégée face à un passant et
  exposée face à un porteur certifié, sans l'avoir choisi ni
  le savoir.

**Coût anonymat.** Élevé : identité ou catégorie du porteur
présentée et journalisée ; perte de protection des filmés.

**Complexité.** Élevée (certification, révocation, litiges).

**Verdict : REJETER les catégories de capteurs privilégiées
dans le protocole.** À la place, distinguer par **fonction et
déclaration**, jamais par statut du porteur : capteur fixe ou
mobile, vue directe ou rétention, politique de lieu publiée,
profil « capture scellée déclarée » (§5.1) pour qui est
légalement tenu d'enregistrer. Les arbitrages presse/vie
privée existent déjà dans le droit et l'éthique éditoriale
(§5.3) ; le protocole ne doit ni les remplacer ni créer une
caste de capteurs au-dessus du refus.

### 7.4 Zones géographiques imposées (géorepérage de non-flou ou de flou)

**Mécanisme.** Le signal est ignoré dans certaines zones
(voirie, bâtiments publics, périmètres d'événements) ou forcé
dans d'autres, selon une carte tenue par une autorité ou un
fabricant.

**Ce que ça règle.** En apparence, l'équilibre local entre
sécurité et vie privée.

**Ce que ça casse.** Une carte des zones où le refus ne compte
pas est une carte des zones de surveillance assumée, modifiable
sans débat par qui tient la carte ; elle exige en outre de
localiser émetteurs et capteurs, donc un suivi. Le flou forcé
par zone, lui, peut servir à empêcher la documentation d'un
lieu de pouvoir.

**Coût anonymat.** Élevé (localisation, historique).

**Complexité.** Moyenne à élevée.

**Verdict : REJETER les zones imposées par une autorité ou un
fabricant dans le protocole.** Admissible : le choix local et
déclaré d'un lieu (§1.1) et les profils personnels de
l'émetteur, stockés localement (§1.3) — des décisions
réversibles par ceux qu'elles concernent, pas une carte
d'en haut.

### 7.5 Réputation et mécanismes sociaux sans identité

**Mécanisme.** Score de réputation d'émetteur, parrainage par
la communauté, toile de confiance, « émetteurs connus du
lieu » — sans nom, mais avec un historique pseudonyme.

**Ce que ça règle.** En apparence, distinguer le refuser
habituel du farceur de passage.

**Ce que ça casse.**
- Une réputation exige un pseudonyme persistant, donc un
  historique de présence et de refus : c'est un identifiant
  stable avec un autre nom, corrélable entre lieux et entre
  rotations.
- Elle punit les nouveaux, les de passage, les isolés — et
  récompense les installés. La personne qui refuse pour la
  première fois, dans un lieu où elle est étrangère, est
  exactement celle qu'il faut protéger.
- Elle est gameable (fermes de réputation, parrainages de
  complaisance) et devient un jugement moral sur qui mérite
  de ne pas être capté.

**Coût anonymat.** Élevé : pseudonyme persistant = suivi.

**Complexité.** Élevée.

**Verdict : REJETER la réputation comme condition ou
graduation de la protection.** Seule parente admissible : le
jeton anonyme à quota (§3.4), qui borne un débit sans juger
une personne — et encore, en roadmap, jamais en condition du
flou. En revanche, **RETENIR les mécanismes sociaux non
techniques** : signalétique, normes de lieu, médiation
humaine, étiquette du tournage (« je filme, dites-moi si ça
vous gêne »). La plupart des conflits réels se règlent entre
humains quand l'indicateur (§6.1) rend le refus lisible.

### 7.6 Signalement et recours — contre le lieu, jamais contre l'émetteur

**Mécanisme.** Une personne filmée peut signaler un lieu ou un
capteur qui prétend honorer et ne le fait pas ; un porteur
gêné par un déni visuel peut signaler un lieu, un événement,
un contexte — sans jamais pouvoir identifier ni faire
sanctionner un émetteur.

**Ce que ça règle.** La responsabilité des acteurs déclarés
(lieux, fabricants), qui sont identifiables sans danger.

**Ce que ça casse.** Si le recours exige d'identifier
l'émetteur, il devient une machine à démasquer les refusers.
La frontière doit être écrite : on juge des déclarations et
des comportements de capteurs, pas des refus.

**Coût anonymat.** Faible si la frontière tient.

**Complexité.** Moyenne (processus, pas code).

**Verdict : RETENIR, avec la frontière en toutes lettres.**

### 7.7 Droit et responsabilité (hors protocole)

**Mécanisme.** Clarifier, dans la documentation, l'articulation
avec le droit existant : droit à l'image, RGPD (statut du
signal non établi à ce jour), liberté de la presse, obligations
de sécurité et de rétention, responsabilité du lieu qui
déclare honorer.

**Ce que ça règle.** Les peurs et les promesses excessives :
PERIMETER n'est ni un droit d'extinction des caméras, ni un
permis de filmer, ni une immunité pour qui émet pendant un
acte répréhensible. Le dire protège le projet des usages qu'on
lui prête.

**Ce que ça casse.** Rien, si c'est dit comme information et
non comme avis juridique — aucun avis juridique n'existe à ce
jour dans le projet.

**Coût anonymat.** Nul.

**Complexité.** Faible en rédaction, élevée en exactitude
multi-juridictions.

**Verdict : HORS PROTOCOLE, RETENIR en documentation**, avec
les limites écrites noir sur blanc.

---

## 8. Parades complémentaires et idées écartées

### 8.1 Force du flou et remplacement (masque plein, silhouette, avatar)

**Mécanisme.** Masque plein plutôt que pixelisation
(réversible par attaques connues), ou remplacement par
silhouette/avatar préservant la lisibilité de la scène.

**Ce que ça règle.** La pixelisation faible donne une fausse
protection ; l'avatar rend le sur-floutage moins coûteux en
usage (on voit qu'il y a des gens, leurs gestes, pas leurs
visages).

**Ce que ça casse.** Corps, vêtements, démarche, voix et
contexte identifient encore ; un avatar fidèle au corps peut
fuir presque autant qu'un visage. Et plus le remplacement est
« joli », plus on oublie qu'il doit être irréversible.

**Coût anonymat.** Négatif si masque plein ; moyen si avatar
fidèle.

**Complexité.** Moyenne.

**Verdict : RETENIR le masque irréversible comme plancher ;
ROADMAP l'avatar**, jugé sur la fuite réelle (corps, démarche),
pas sur l'esthétique.

### 8.2 Étendre la protection au-delà du visage (corps, voix, métadonnées)

**Mécanisme.** `no-voice` de scène (existant), flou de corps
en contexte sensible, suppression des métadonnées de capture,
traitement local sans cloud, tampon éphémère chiffré purgé à
l'activation.

**Ce que ça règle.** L'identification par contournement :
flouter le visage en gardant voix, corps, lieu et heure
précis protège mal.

**Ce que ça casse.** Chaque extension augmente le coût
d'usage et donc la tentation de ne pas honorer ; à graduer
par drapeau (§1.2), pas à imposer en bloc.

**Coût anonymat.** Négatif (améliore).

**Complexité.** Moyenne.

**Verdict : RETENIR par drapeau, traitement local et purge de
tampon comme exigences de conformité.**

### 8.3 Normalisation et anti-coercition par le défaut

**Mécanisme.** Émission activée par défaut dans les appareils
grand public, ou flou par défaut chez les fabricants (§1.4),
pour qu'émettre ne soit pas un aveu ; profils discrets ;
aucun historique d'émission consultable par un tiers
(employeur, proche) sur l'appareil.

**Ce que ça règle.** L'identification par élimination et la
coercition (« montre-moi que tu n'émets pas ») : si tout le
monde émet, personne ne se désigne.

**Ce que ça casse.** Un défaut d'émission généralisé sans
flou par défaut chez les capteurs produirait un déni visuel
partout, donc un rejet du protocole. La normalisation doit
venir du côté capteur (flouter par défaut) autant que du côté
émetteur. Les signaux leurres (émettre de faux refus pour
brouiller) sont rejetés : c'est l'abus lui-même, en uniforme.

**Coût anonymat.** Négatif (améliore).

**Complexité.** Produit et écosystème, pas protocole.

**Verdict : ROADMAP / HORS PROTOCOLE comme objectif
d'écosystème ; REJETER les leurres.**

### 8.4 Accessibilité et émetteurs sans téléphone

**Mécanisme.** Badge simple et bon marché, émission par
montre, prêt de badge par le lieu, alternative physique
(§4.4), interface sans compte ni lecture fine.

**Ce que ça règle.** L'exclusion des enfants, des personnes
sans smartphone récent, sans batterie, sans aisance technique
— souvent les plus exposées.

**Ce que ça casse.** Tout mécanisme qui exige calcul (PoW),
attestation matérielle, interaction (challenge-réponse) ou
compte exclut ces émetteurs : c'est un argument de rejet
supplémentaire contre §3.2–3.5 comme conditions du flou.

**Coût anonymat.** Faible.

**Complexité.** Moyenne (matériel, distribution).

**Verdict : RETENIR comme critère de tri permanent** : toute
parade qui ne fonctionne pas avec un badge simple ne peut pas
conditionner la protection de base.

### 8.5 Cohérence multi-capteurs d'un lieu

**Mécanisme.** Un lieu qui déclare honorer applique la même
politique à tous ses capteurs ; un capteur non conforme fait
perdre l'étiquette au lieu, pas seulement à lui-même.

**Ce que ça règle.** Le lieu vitrine : trois caméras floutent,
la quatrième, discrète, retient tout.

**Ce que ça casse.** Charge d'inventaire pour les lieux ;
à proportionner (déclaration de périmètre, §1.1).

**Coût anonymat.** Nul.

**Complexité.** Faible à moyenne.

**Verdict : RETENIR comme règle d'étiquette.**

### 8.6 Honneur probabiliste, enchères, priorité payante

**Mécanisme.** Flouter avec une probabilité, ou laisser le
porteur payer/surenchérir pour filmer net.

**Ce que ça règle.** Rien d'honnête : une protection à la
loterie n'est pas une protection, et un refus rachetable par
le plus offrant est un marché de l'exposition des autres.

**Ce que ça casse.** Confiance, minorité, égalité devant le
refus.

**Coût anonymat.** Moyen (paiement, comptes).

**Complexité.** Faible.

**Verdict : REJETER, mentionnés pour être écartés en toutes
lettres.**

---

## 9. Tableau de synthèse

| # | Parade | Verdict | Coût anonymat | Complexité | Raison en une ligne |
|---|---|---|---|---|---|
| 1.1 | Politique de lieu signée (total / avertissement / zones fixes) | **RETENIR** (garde-fous) | Nul | Moyenne | Déclarer plutôt que mentir ; `warn-only` ≠ honorer |
| 1.2 | Graduation par drapeau et par usage | **RETENIR** | Nul | Moyenne | Flou réversible ≠ destruction de preuve |
| 1.3 | Graduation côté émetteur (portée, profils, durée) | **RETENIR** | Améliore | Faible | Réduire l'empreinte sans taxer le refus |
| 1.4 | Flou par défaut chez le fabricant | Hors protocole | Améliore | Produit | Complément bienvenu, pas PERIMETER |
| 2.1 | Seuil de quorum N signaux | **REJETER** | Élevé | Faible | Minorité écrasée + Sybil trivial |
| 2.2 | Vote / consentement de la scène | **REJETER** | Élevé | Moyenne | Le consentement des uns n'annule pas le refus des autres |
| 2.3 | Atténuation RSSI / distance | **REJETER** (dé-floutage) | Élevé | Non calibrable | Mesure bruitée transformée en fuite, discriminant |
| 2.4 | Délai avant flou / fenêtre d'objection | **REJETER** | Moyen | Faible | Fuite par construction ; objection = veto |
| 2.4′ | Quarantaine de tampon, hystérésis de sortie | **RETENIR** | Faible | Moyenne | Le temps au service de la protection |
| 2.5 | Persistance avant escalade (pas avant flou) | ROADMAP étroite | Faible | Moyenne | Seulement pour l'arrêt d'enregistrement, avec tampon |
| 2.6 | Expiration courte, révocation par le silence | **RETENIR** / roadmap 15 min | Faible | Faible | Borne rejeu et relais ; pas de liste de révocation |
| 3.1 | Rate-limit capteur (lectures, pas protection) | **RETENIR**, étendre | Faible | Faible | Repli toujours protecteur |
| 3.2 | Preuve de travail légère | **REJETER** (condition) | Faible | Moyenne | Taxe les appareils pauvres, prouve un effort, pas une présence |
| 3.3 | Identité coûteuse (compte, SIM, captcha, dépôt) | **REJETER** | Total | Élevée | Registre des refusers ; détruit le produit |
| 3.4 | Attestation matérielle / jetons anonymes à quota | ROADMAP recherche | Faible si parfait, caché sinon | Très élevée | Gardien + deux classes de personnes |
| 3.5 | Preuve de proximité / anti-relais | ROADMAP (exemption/reçu) | Moyen | Élevée | Dé-protéger peut coûter une preuve, protéger non |
| 3.6 | Liaison annonce↔signal, anti-rejeu | **RETENIR** (existant) | Faible | Faible | Empêche de transformer un refus en consentement |
| 4.1 | Durcissement de l'`allow` (portée, geste, scopes opaques) | **RETENIR** | Faible | Faible | Consentement explicite, minimal, révocable |
| 4.2 | `allow` majoritaire / d'autorité / par personne en v1 | **REJETER** | Élevé | — | Pouvoir de dé-floutage = censure/surveillance |
| 4.3 | Consentants nets en lieu coopérant | ROADMAP profil | Moyen | Élevée | Erreur protectrice, mais ne généralise pas |
| 4.4 | Badge / signalétique / médiation | **RETENIR** complément | Visible | Faible | Choix de la personne, jamais substitut imposé |
| 5.1 | Séquestre chiffré (image nette sous scellés) | **REJETER** au cœur ; roadmap profil séparé déclaré | Maximal en risque | Très élevée | Détruit `no-retain`, coffre-cible, effet glaçant |
| 5.2 | Journal hashé sans contenu | **RETENIR** | Faible | Faible | Prouver le comportement, pas conserver les personnes |
| 5.3 | Embargo de publication | Hors protocole | Faible si flouté | Organisation | Pratique presse/témoins, pas fonction du signal |
| 5.4 | Provenance signée de l'image floutée | ROADMAP | Faible | Moyenne | Le flou attesté contre l'accusation de censure |
| 6.1 | Indicateur visible sobre | **RETENIR** | Moyen en petit groupe | Faible | Rendre le refus lisible, pas punissable |
| 6.2 | Reçus publics agrégés/différés, journal des politiques | **RETENIR** ; temps réel **REJETER** | Faible / élevé | Moyenne | Vérifiabilité sans oracle de présence |
| 6.3 | Balise de déclaration du lieu | ROADMAP | Faible | Moyenne | Informer l'émetteur, sans prétendre prouver |
| 6.4 | Listes de blocage d'émetteurs | **REJETER** | Élevé | Gouvernance | Inutile sans suivi, dangereuse avec |
| 6.5 | Tests de conformité ouverts, auto-déclaration | **RETENIR** | Nul | Moyenne | Testabilité sans gardien unique |
| 7.1 | Plancher sémantique + profils nommés | **RETENIR** | Nul | Gouvernance | Empêcher la course vers le bas silencieuse |
| 7.2 | Interrupteur d'urgence / dérogation | **REJETER** | Élevé | Politique | Pouvoir de censure ; le non-honneur déclaré suffit |
| 7.3 | Catégories de capteurs privilégiées (presse/sécurité) | **REJETER** | Élevé | Élevée | Certificateur = pouvoir ; l'exception avale la règle |
| 7.4 | Zones géographiques imposées | **REJETER** | Élevé | Moyenne | Carte de surveillance + localisation |
| 7.5 | Réputation / parrainage | **REJETER** | Élevé | Élevée | Pseudonyme persistant = suivi ; punit les isolés |
| 7.5′ | Normes sociales, médiation humaine | **RETENIR** | Nul | Faible | La plupart des conflits sont humains |
| 7.6 | Recours contre lieux/capteurs, jamais émetteurs | **RETENIR** | Faible | Moyenne | Juger des déclarations, pas des refus |
| 7.7 | Clarification juridique | Hors protocole, retenir en doc | Nul | Rédaction | Ni droit d'extinction, ni immunité |
| 8.1 | Masque irréversible ; avatar | **RETENIR** / roadmap | Améliore / moyen | Moyenne | Juger sur la fuite réelle, pas l'esthétique |
| 8.2 | Corps/voix/métadonnées, traitement local | **RETENIR** par drapeau | Améliore | Moyenne | Fermer les contournements sans tout imposer |
| 8.3 | Normalisation par le défaut ; leurres | Roadmap écosystème ; leurres **REJETER** | Améliore | Produit | Émettre ne doit pas être un aveu |
| 8.4 | Badge simple, accessibilité | **RETENIR** (critère de tri) | Faible | Moyenne | Ce qui exclut le badge ne conditionne pas le flou |
| 8.5 | Cohérence multi-capteurs du lieu | **RETENIR** (étiquette) | Nul | Faible | Pas de caméra vitrine |
| 8.6 | Probabiliste, enchères, priorité payante | **REJETER** | Moyen | Faible | Le refus ne se rachète pas |

---

## 10. Le paquet cohérent — ce qu'on retient, ensemble

Les parades retenues forment un système, pas une liste :

1. **Un signal suffit, toujours.** Aucun quorum, aucun vote,
   aucune réputation, aucun coût, aucune attestation ne
   conditionne le flou ni la non-identification. C'est la
   protection de la minorité d'une personne, et c'est non
   négociable sans changer de projet.
2. **On borne l'effet, pas l'émetteur.** Portée courte et
   profils côté émetteur, expiration courte, zones fixes et
   politique signée côté lieu, graduation par drapeau et par
   usage côté capteur.
3. **L'asymétrie protectrice.** Protéger est gratuit, anonyme
   et immédiat (annonce non signée suffit). Dé-protéger coûte :
   `allow` authentifié, toutes sources exemptées, geste
   explicite, un jour preuve de proximité. Tout doute se
   résout en flou.
4. **Déclarer plutôt que mentir.** `warn-only`, non-honneur,
   capture scellée : tout régime plus faible que le plancher
   porte un autre nom, une politique publique versionnée, et
   un reçu qui dit la vérité par drapeau.
5. **Transparence sans oracle.** Indicateur sobre, reçus
   privés, agrégats différés, journal des politiques, tests
   ouverts — vérifier les lieux et les capteurs, jamais
   suivre les émetteurs.
6. **Aucun acteur de dé-floutage.** Ni interrupteur, ni
   catégorie privilégiée, ni liste de blocage, ni coffre au
   cœur du protocole. Le séquestre, s'il existe un jour, est
   un régime séparé, déclaré, pour des capteurs déjà tenus
   d'enregistrer — et il ne s'appellera pas « honorer
   `no-retain` ».

Ce que ce paquet ne règle pas, en toute honnêteté : un farceur
à portée floutera une scène ; un délinquant émettra comme une
victime ; un capteur menteur ne sera qu'attribuable, pas
empêché ; un lieu peut refuser d'honorer. Ces limites sont le
prix d'un refus anonyme, gratuit et individuel. Les parades
qui les « régleraient » — identité, quorum, réputation,
catégories, coffre, interrupteur — règlent le problème en
supprimant la protection pour ceux qui en ont le plus besoin,
ou en créant le pouvoir que le protocole existe pour refuser.
Le choix de conception est donc de borner, déclarer et rendre
attribuable — et de dire le reste comme une limite, pas comme
un bug en attente d'une parade.

---

## English summary

**Design note, not a spec, not a promise, no date.** v1 scene
mode stands: one valid signal blurs all detected faces, no
identity retained. This note judges countermeasures against
abuse of that signal — visual denial of service, shielding
wrongdoing, censorship of documentation, relay, flooding,
coercion, lying sensors, presence tracking.

**Thesis:** no countermeasure can distinguish a legitimate
refusal from an abusive one without judging who emits or why —
destroying anonymity or creating an authority over who may
refuse. Honest countermeasures therefore bound the *effect*
(scope, duration, reversibility, declaration, venue choice),
never filter the emitter. Any gate on basic protection —
quorum, reputation, sensor category, cost, attestation —
mechanically creates a class of unprotected people, usually
the most vulnerable: the lone person, the cheap device, the
badge without a phone.

**Retained:** signed venue policies with a protocol floor
(`warn-only` is not honouring and must not carry the label;
fixed declared zones only); graduation by flag and use (blur
is reversible, non-retention destroys evidence — treat them
differently; `no-identify` absolute); emitter-side scope and
profiles; buffer quarantine and exit hysteresis; short expiry
and revocation by silence; sensor rate-limiting that only ever
refuses reads and exemptions, never protection;
advertisement↔signal binding; hardened `allow` (minimal scope,
explicit gesture, opaque scopes, all-sources rule kept);
physical/social complements by the person's choice; hashed
content-free journaling; sober visible indicator; aggregated,
delayed public statistics and a transparency log of venue
policies; open conformance tests; a semantic floor with named
profiles above it; recourse against venues and sensors, never
emitters; irreversible masking; per-flag body/voice/metadata
protection with local processing; cheap-badge accessibility as
a permanent triage criterion; multi-sensor venue consistency.

**Rejected:** quorum thresholds (minority crushed, Sybil
trivial — one device announces N IDs, counting distinct
emitters is tracking); scene votes; RSSI/distance attenuation
as an un-blur criterion (noisy measurement turned into
leakage, discriminates by device and pocket); delay before
blurring and objection windows (leakage by construction,
objection is a veto); light proof-of-work as a condition
(taxes poor hardware, proves effort not presence, precomputable
and relayable); costly identity in all forms (account, SIM,
captcha, deposit — a registry of refusers); emitter blocklists
(useless without tracking, dangerous with it); emergency kill
switches and authority overrides (a censorship power; declared
non-honouring already covers legitimate cases); privileged
sensor categories for press/security/private (whoever certifies
holds the power, self-declaration is spoofable, the exception
swallows the rule — distinguish by function and declaration,
not holder status); imposed geographic zones; reputation and
vouching (persistent pseudonym = tracking, punishes newcomers
and the isolated); decoy signals; probabilistic or paid
honouring.

**Roadmap only, never a condition of basic blur:** anonymous
quota tokens / hardware attestation (gatekeeper and two-class
risks), proximity proof for exemptions and strong receipts
(protecting is free and anonymous; un-protecting may cost a
proof), persistence before escalation to recording stop,
consenters-sharp cooperating venues, venue declaration beacons,
signed provenance of blurred images, avatar replacement judged
on real leakage.

**Sealed escrow** (sharp original encrypted, court-ordered
access) is debated honestly and rejected inside the protocol
core and any `no-retain` label: it destroys the non-retention
promise, creates a target archive of refusers' scenes, invites
function creep, installs a key-holder with un-blurring power,
and chills exactly the people who most need the signal. At
most it could exist as a separately named, publicly declared
profile for sensors already legally required to record, with
`stored = escrow` in the receipt — never called honouring
`no-retain`.

**Honest remainder:** a prankster in range will blur a scene;
a wrongdoer emits exactly like a victim; a lying sensor is
attributable, not prevented; a venue may decline to honour.
That is the price of an anonymous, free, individual refusal.
The countermeasures that would "fix" it fix it by removing
protection from those who need it most, or by creating the
power the protocol exists to refuse.
