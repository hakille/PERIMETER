# PERIMETER — Cartographie des abus du mode scène

**Date :** 2026-12-14
**Mission :** Mission 1 — cartographie des abus crédibles de la sémantique v1
(mode scène), à la demande d'Amadou : « des fois ça peut être abusif, les gens
peuvent abuser du truc ».
**Documents de contexte lus :** `../DECISION-SEMANTIQUE.md` (sémantique v1 :
un signal valide entendu à proximité ⇒ tous les visages détectés de la scène
sont floutés, aucune identification, `no-voice` coupe transcription et
rétention audio de la scène, `no-retain` ne retient rien, union des drapeaux,
le plus protecteur gagne, annonce BLE non signée suffisante pour flouter,
exception `allow` seulement de scène entière et authentifiée) et
`../../../security/ATTACK-PASS-2026-12-14.md` (faux signal = déni visuel
borné déjà documenté ; relais/rejeu dans la fenêtre ≤ 1 h ; énumération de
présence dans la fenêtre de rotation de 15 min).
**Statut du projet au moment d'écrire :** zéro adoptant, aucun test radio
entre appareils réels, aucun pilote. Tout ce qui suit est donc une analyse
**conditionnelle** : « si des appareils et des lieux honorent réellement
PERIMETER, voici comment on peut en abuser ». Ce n'est ni une prédiction
qu'ils le feront, ni un avis juridique.

---

## 0. Résumé honnête, en une page

Amadou a raison, et il faut le dire sans adoucir : **le mode scène est, par
construction, un droit de veto visuel anonyme, gratuit, non attribuable, qui
s'exerce sur des tiers consentants.** Une personne — ou un boîtier de quelques
euros laissé dans une poche, un sac, une plante verte — peut rendre flous
tous les visages détectés par tout appareil qui honore le signal à portée
radio, couper la transcription et la rétention audio de la scène
(`no-voice`), voire empêcher toute rétention (`no-retain`). Il n'existe en v1
aucun contre-signal de consentement individuel : l'exception `allow` ne
dé-floute jamais une personne désignée, et elle est bloquée par le refus
d'une seule autre source présente. Le consentement de 9 999 personnes ne
pèse rien contre le refus — sincère ou forgé — d'une seule.

Ce n'est pas un bug qu'un correctif fermera. C'est le prix exact de la
propriété qui rend le protocole défendable : ne jamais identifier qui refuse.
Toute authentification de l'émetteur réintroduirait une identité, un compte,
un registre des personnes qui refusent — la négation du projet. La passe
d'attaque l'a déjà établi pour le faux signal : « aucune signature ne
distingue un refus légitime d'un refus forgé sans créer d'identité ».

Mais l'honnêteté exige aussi l'autre moitié, sans laquelle ce rapport
deviendrait du catastrophisme :

1. **PERIMETER ne floute que les appareils qui choisissent de l'honorer.**
   Il n'éteint aucune caméra, ne brouille aucune onde, ne lie ni les caméras
   de sécurité légitimes ni les obligations légales de rétention. Un lieu
   qui a une raison sérieuse de filmer (sécurité, preuve, obligation) peut
   simplement ne pas honorer, ou honorer seulement dans certaines zones.
   L'abus suppose donc toujours un adoptant qui a accepté le veto.
2. **La portée est courte et l'effet est borné dans le temps.** Signal
   ≤ 1 h, rotation 15 min, portée radio visée courte (non mesurée entre
   appareils réels). Flouter « un stade entier » depuis les gradins suppose
   soit des émetteurs près de chaque caméra qui compte, soit une
   amplification (relais, balises multiples, botnet BLE) — possible, mais
   ce n'est plus « un téléphone dans une poche ».
3. **Le flou n'est pas l'invisibilité.** Corps, vêtements, démarche, voix
   (si `no-voice` n'est pas émis ou pas honoré), contexte, plaques,
   tatouages, heure et lieu restent. Un agresseur flouté n'est pas un
   agresseur introuvable ; il est un agresseur dont on a perdu *un*
   identifiant, souvent le plus utile, mais pas le seul.
4. **Les criminels ont déjà des moyens plus simples** : masque, capuche,
   éviter les caméras, les détruire, filmer sans être filmé. PERIMETER
   n'invente pas l'anonymat du délinquant. Ce qu'il ajoute, et c'est réel,
   c'est une **couverture d'apparence légitime, préventive, sans geste
   visible, qui protège aussi les complices et les témoins, et qui peut
   empêcher la rétention elle-même** (`no-retain`) plutôt que seulement
   dégrader l'image. C'est un gain marginal pour le crime ordinaire, un
   gain potentiellement important pour des acteurs organisés, institutionnels
   ou étatiques qui veulent que *les caméras des autres* ne voient rien.
5. **Le risque dominant n'est pas le super-vilain, c'est la friction de
   masse.** Si l'adoption devient réelle sur des lunettes et téléphones
   grand public, l'abus le plus probable n'est pas le braquage flouté :
   c'est le déni visuel ordinaire — mariage, concert, match amateur,
   livestream, photo de famille — par farce, rancune, sabotage ou simple
   signal laissé activé par défaut. Et l'effet de second ordre le plus
   probable n'est pas l'impunité généralisée : c'est l'**inflation du
   signal** (tout le monde émet tout le temps ⇒ tout est flou ⇒ les
   fabricants et les lieux cessent d'honorer, ou offrent un bouton
   « ignorer ») — c'est-à-dire la mort du protocole par son propre succès,
   comme Do Not Track est mort d'être ignoré (voir §2.3).

**Les cinq abus les plus sérieux** (détail §4, classement §3) :

1. **Suppression de preuves et entrave à la documentation d'abus** —
   agressions, violences policières, abus institutionnels : le floutage de
   scène protège l'agresseur en même temps que la victime, et `no-retain`
   peut empêcher la preuve d'exister. Irréversible : un moment non retenu
   ne se reconstitue pas.
2. **Déni visuel d'événement et extorsion** — un émetteur près de la
   caméra qui compte ruine un mariage, un concert filmé, un match, un
   direct ; la menace de le faire devient monnayable (« paie, ou je
   floute »).
3. **Abus d'État et d'entreprise** — imposer ou planter des émetteurs pour
   aveugler les caméras des citoyens, des journalistes, des salariés,
   pendant que les caméras de l'institution, elles, n'honorent rien.
   Asymétrie parfaite : eux voient, vous ne prouvez rien.
4. **Dissimulation d'infraction organisée** — vol, agression, fraude
   préparés avec émetteurs placés près des caméras qui honorent ; gain
   surtout pour qui veut une anonymisation « propre », sans masque visible.
5. **Harcèlement ciblé et sabotage** — suivre un créateur, un journaliste,
   un commerçant, un ex-partenaire et flouter systématiquement ce qu'il
   filme ou ce qui le filme ; coût quasi nul, attribution quasi impossible.

À l'inverse, trois peurs doivent être **déflatées** honnêtement : non, un
seul téléphone ne floute pas « 10 000 personnes » au sens d'un stade entier
sans infrastructure d'amplification (§4.1, effet d'aubaine réel mais borné
par la portée) ; non, PERIMETER ne rend pas le crime invisible (§0.3–0.4) ;
et non, tout sur-floutage n'est pas un abus — un refus sincère qui floute
une photo de groupe est un coût légitime du design, pas une faute de
l'émetteur (§1.2). Confondre les trois affaiblirait le projet exactement là
où il doit être fort : dire vrai sur ses coûts.

---

## 1. Cadre d'analyse

### 1.1 Ce que le mode scène donne, exactement, à un abuseur

Cinq propriétés, toutes issues de la décision sémantique, composent la
surface d'abus. Chaque scénario du §4 exploite une combinaison de celles-ci.

| # | Propriété | Conséquence pour l'abus |
|---|---|---|
| P1 | **Émission anonyme et gratuite.** L'annonce BLE non signée suffit à flouter ; aucun compte, aucune identité, aucun coût marginal. | N'importe qui peut émettre, y compris un objet sans humain derrière (balise, relais, botnet). Aucune attribution, donc aucune dissuasion par la responsabilité. |
| P2 | **Effet de scène, pas de personne.** Tous les visages détectés sont floutés ; union des drapeaux, le plus protecteur gagne. | Le refus d'un seul s'impose à tous les consentants dans le champ. C'est un veto, structurellement identique au *heckler's veto* : un acteur unilatéral peut faire taire — ici, rendre flou — ce que d'autres voulaient montrer [S7]. |
| P3 | **Aucun contre-signal individuel.** `allow` ne dé-floute personne en v1 ; une seule source refusante bloque l'exemption de scène. | Le consentement n'a pas de canal. Même un événement 100 % consentant (mariage, plateau TV) ne peut pas « voter » contre un émetteur étranger présent. |
| P4 | **Effet avant rétention.** Flou avant stockage et avant livraison aux applications ; `no-retain` ⇒ rien n'est retenu, `stored = 0`. | L'abus ne dégrade pas seulement une image : il peut empêcher la preuve, le souvenir, l'enregistrement médical ou de sécurité d'exister. Perte irréversible, contrairement à un flou appliqué après coup qu'on pourrait contester. |
| P5 | **Présence révélée.** Émettre annonce « quelqu'un ici refuse », avec un pseudonyme stable 15 min, énumérable à portée radio. | Le signal lui-même devient une cible : suivi intra-fenêtre, identification par élimination en petit groupe, marquage social (« celui qui floute, c'est lui »), et retournement contre les personnes protégées (§4.14). |

Deux bornes, également structurelles, limitent chaque scénario et doivent
être rappelées à chaque fois qu'on serait tenté de les oublier :

- **B1 — Honneur volontaire.** Seuls les appareils et lieux qui choisissent
  d'honorer sont affectés. PERIMETER est une demande, pas un droit
  d'extinction ; un système de sécurité légitime peut l'ignorer, et la
  décision sémantique le dit explicitement.
- **B2 — Portée et durée.** Portée radio courte visée (non mesurée),
  signal ≤ 1 h, rotation 15 min, hystérésis courte à la sortie. L'effet
  cesse quand l'émetteur part ou se tait — sauf balise laissée sur place,
  relais ou réémission, qui sont des actes supplémentaires détectables en
  principe.

### 1.2 Trois catégories à ne pas confondre

Le mot « abus » recouvre trois choses différentes, qui appellent des
réponses différentes. Ce rapport les étiquette pour chaque scénario.

- **Abus du protocole** — exploitation des propriétés P1–P5 telles qu'elles
  sont spécifiées : faux signal, balise plantée, relais, extorsion par la
  menace du flou. Le protocole fonctionne comme prévu ; c'est l'usage qui
  est hostile. On ne peut le réduire qu'en changeant la sémantique, la
  portée, les drapeaux ou les conditions d'honneur — pas en « corrigeant
  un bug ».
- **Abus de l'adoption** — exploitation de la manière dont des institutions,
  des lieux, des employeurs, des États ou des fabricants déploient,
  imposent, vendent ou font semblant d'honorer le signal : émetteurs
  imposés aux salariés, zones floutées vendues à des criminels,
  *privacy-washing* (afficher le flou, retenir le brut), registre des
  émetteurs exigé au nom de l'anti-abus. Ici le protocole peut être
  innocent ; c'est la gouvernance qui est coupable. C'est souvent le plus
  grave, parce que l'acteur a du pouvoir et de la durée.
- **Désagrément / coût légitime** — sur-floutage causé par un refus sincère,
  signal oublié activé, personne protégée qui floute malgré elle la photo
  des autres. Ce n'est pas un abus et il ne faut pas le traiter comme tel :
  c'est le prix annoncé du mode scène (§4 de la décision sémantique). Le
  confondre avec l'abus conduirait à « protéger » le protocole contre ses
  propres utilisateurs légitimes — par exemple en exigeant une justification
  du refus, ce qui détruirait le principe.

Critère de tri utilisé dans tout le rapport : **intention + asymétrie +
irréversibilité**. Un refus sincère qui coûte une photo est un désagrément.
Un émetteur planté pour détruire une preuve, imposer un silence ou monnayer
un veto est un abus, même si le paquet BLE est identique au bit près. Le
protocole, lui, ne peut pas distinguer les deux — c'est précisément le
problème, et il faut l'assumer comme tel plutôt que prétendre le résoudre.

### 1.3 Échelle de gravité × probabilité

Chaque scénario est noté **G** (gravité si ça arrive, 1 = gêne passagère,
5 = atteinte grave aux droits, à la sécurité ou à la preuve, difficilement
réparable) et **P** (probabilité conditionnelle, 1 = exige un concours de
circonstances rare, 5 = quasi certain dès que l'adoption concernée existe).
Le produit G×P ordonne le classement du §3, la gravité départageant les
ex æquo.

Trois avertissements sur ces notes, pour ne pas leur faire dire plus
qu'elles ne valent :

1. **La probabilité est conditionnelle à un niveau d'adoption**, précisé
   pour chaque scénario : (a) adoption de niche par des lieux (écoles,
   hôpitaux, salles de sport — la stratégie « les lieux d'abord ») ;
   (b) adoption grand public par des lunettes/téléphones qui honorent par
   défaut ; (c) adoption institutionnelle ou imposée (employeur, État,
   plateforme). Aujourd'hui, à adoption zéro, toutes les probabilités
   réelles sont nulles. Les notes disent : *si* ce monde-là advient,
   à quel point faut-il s'attendre à cet abus.
2. **Ce ne sont pas des mesures.** Aucun pilote, aucun test terrain,
   aucune donnée d'usage n'existe. Les notes sont des jugements argumentés,
   appuyés sur des analogues documentés (§2), pas des fréquences observées.
3. **Gravité et probabilité sont corrélées à la valeur de l'image.**
   Plus une image vaut cher (preuve, direct, mariage, match, scoop), plus
   il devient rentable de la flouter — et plus les détenteurs de caméras
   auront de raisons de ne pas honorer, ou d'honorer seulement là où le
   flou ne coûte rien. Cette rétroaction borne certains abus et en
   déplace d'autres vers les contextes où l'honneur est « gratuit » pour
   l'adoptant mais coûteux pour des tiers. C'est un fil rouge du §4.

Pour chaque scénario, la fiche donne : **acteur, motivation, déroulé
concret, qui est lésé, ampleur, détectabilité, réversibilité**, plus la
catégorie (§1.2) et les notes G/P. Les mitigations ne sont pas l'objet de
cette mission (cartographie) ; quand une borne existante du design limite
déjà le scénario, elle est mentionnée, sans inventer de solution.

---

## 2. Ce que les analogues documentés nous apprennent

PERIMETER n'a aucun historique d'abus propre. En revanche, quatre familles
de systèmes voisins ont déjà été abusées en vrai, et elles disciplinent
l'imagination : elles montrent quels abus arrivent *effectivement* quand un
signal radio ou un opt-out volontaire rencontre le public.

### 2.1 Le spam BLE : l'annonce non authentifiée sera forgée, pour rire d'abord

Les annonces Bluetooth Low Energy ne sont pas authentifiées : un émetteur
programmable contrôle chaque champ. Depuis 2023, des applications de
« spam BLE » pour Flipper Zero et des montages Raspberry Pi diffusent de
fausses annonces d'appairage de proximité qui inondent les téléphones
voisins de pop-ups, jusqu'à les rendre quasi inutilisables — un déni de
service obtenu en utilisant le protocole exactement comme prévu, sans
exploit, sans appairage, sans connaître les victimes [S1][S2][S3]. La
littérature récente formalise ces attaques (spam, usurpation, inondation,
suivi) et note que les plateformes grand public ont abaissé la barrière au
point que la perturbation disproportionnée est à portée d'un appareil de
poche bon marché [S1][S2].

Leçon pour PERIMETER : dès qu'un effet visible et un peu drôle peut être
déclenché par une annonce forgée, **quelqu'un publiera l'outil, et l'usage
dominant initial sera la farce et la nuisance**, pas le crime organisé.
Un « mode flouter les lunettes des autres » dans un firmware alternatif
est un scénario de probabilité élevée dès qu'il existe des lunettes qui
honorent. La passe d'attaque a borné le faux signal (expiration ≤ 1 h,
annonce bornée des deux côtés, rate-limit GATT) ; elle n'a pas — et ne
peut pas — empêcher l'émission elle-même.

### 2.2 Les AirTags : un objet de protection détourné en outil de traque

Les traqueurs Bluetooth grand public, conçus pour retrouver des objets,
ont été massivement détournés en outils de surveillance de personnes :
rapports policiers de femmes suivies par un ex-partenaire, affaires
d'homicide où la localisation par traqueur a permis l'interception de la
victime, vols de véhicules préparés par pose de traqueur, et un contentieux
de masse contre le fabricant pour protections anti-traque jugées
insuffisantes [S4][S5]. Le point commun avec PERIMETER n'est pas la
fonction, c'est la forme : **petit émetteur BLE bon marché, anonyme en
pratique, effet sur des tiers qui n'ont rien demandé, et écart entre
l'usage promis et l'usage réel découvert après déploiement.**

Leçon : les abus interpersonnels (ex-partenaire, harceleur, collègue)
arrivent tôt, en nombre, et frappent des personnes précises plutôt que
« le public ». Toute cartographie qui ne parle que d'États et de braqueurs
rate l'abus le plus documenté des émetteurs BLE personnels.

### 2.3 Do Not Track et robots.txt : le signal volontaire meurt d'être ignoré — ou d'être partout

Do Not Track, signal d'opt-out volontaire du pistage web, a été largement
envoyé par les navigateurs et presque universellement ignoré par les sites :
le groupe de standardisation du W3C a fermé en 2019 sans norme
contraignante, et le signal est devenu un facteur d'empreinte
supplémentaire plutôt qu'une protection [S6]. Même logique pour
robots.txt face aux crawlers d'IA : la préférence est déclarative, sans
accusé de réception ni journal, et des éléments montrent que des opérateurs
l'ignorent [S12].

Leçon, dans les deux sens. D'un côté, l'abus par *non-honneur* (faire
semblant, ignorer, honorer seulement quand ça ne coûte rien) est le
destin statistique des signaux volontaires : c'est l'abus d'adoption le
plus probable de PERIMETER, avant tout abus du protocole. De l'autre, si
l'honneur devenait au contraire automatique et le signal émis par défaut
par tout le monde, le signal perdrait son sens — comme l'activation par
défaut de DNT dans Internet Explorer 10 a servi d'argument pour l'ignorer
[S6]. PERIMETER peut mourir des deux morts : ignoré, ou banalisé.

### 2.4 Filmer est aussi une protection : preuve, journalisme, redevabilité

Le camp d'en face n'est pas seulement « des gens qui veulent des photos
nettes ». En France, filmer les forces de l'ordre en intervention publique
relève de la liberté d'expression et d'information ; la circulaire du
ministère de l'Intérieur du 23 décembre 2008 rappelle que la liberté de
l'information prime le droit à l'image des agents dans ce cadre, qu'il est
exclu d'interpeller la personne qui filme ou de détruire son enregistrement,
et qu'aucune obligation légale n'impose le floutage des agents filmés
[S8][S9]. Le Conseil constitutionnel a censuré en 2021 la disposition de
la loi Sécurité globale qui visait la diffusion d'images de policiers,
jugée trop imprécise au regard des libertés fondamentales [S9]. Côté
preuve : les enquêteurs valorisent fortement les images de
vidéoprotection quand elles existent — dans une étude australienne, neuf
enquêteurs sur dix utilisaient les images disponibles, deux tiers
obtenaient des images du suspect — et les affaires où les images étaient
jugées utiles avaient plus de chances d'être résolues [S10]. Les caméras
piétonnes des policiers, elles, ont une valeur mieux établie comme preuve
dans les plaintes et devant les tribunaux que comme modificateur de
comportement [S11].

Leçon : chaque image que PERIMETER empêche de retenir peut être, selon le
contexte, une atteinte à la vie privée évitée *ou* une preuve, un scoop,
une redevabilité perdus. Le protocole ne sait pas distinguer. Une
cartographie honnête doit donc traiter la suppression de preuves comme un
abus central, pas comme un cas limite — tout en rappelant que la même
image nette peut aussi exposer un manifestant, une victime, un mineur.
Les deux sont vrais en même temps ; c'est exactement pour cela que le
mode scène est un choix politique autant que technique.

À l'inverse, le besoin auquel PERIMETER répond est lui aussi documenté :
des lunettes connectées d'apparence ordinaire ont été utilisées pour
filmer secrètement des femmes à des fins de contenu et de harcèlement, la
LED d'enregistrement étant mal comprise, facile à manquer et activement
contournée par une sous-culture d'utilisateurs [S13][S14]. Le statu quo
n'est pas neutre ; l'abus existe déjà dans l'autre sens. Cela ne rend
aucun abus de PERIMETER acceptable, mais cela interdit de comparer
PERIMETER à un monde imaginaire où personne ne filme personne.

### 2.5 Les outils d'anonymat sont à double usage, et l'abus y est minoritaire mais concentré

Pour Tor, la mesure publiée dans PNAS estime qu'environ 6,7 % des
utilisateurs quotidiens en moyenne recourent vraisemblablement à des
services cachés disproportionnellement illicites, avec une concentration
plus forte dans les pays libres [S15]. Transposé avec prudence : un outil
de protection utilisé par beaucoup de gens ordinaires sera aussi utilisé
par une minorité pour nuire, et cette minorité suffira à alimenter les
titres de presse et les demandes de régulation. La question utile n'est
pas « y aura-t-il des abus ? » (oui) mais « l'architecture concentre-t-elle
le pouvoir d'abuser entre peu de mains, ou le distribue-t-elle à tous,
y compris aux plus faibles ? ». Pour PERIMETER, la réponse est : à tous,
y compris aux plus faibles — ce qui protège la manifestante et arme le
farceur, le harceleur et l'institution qui plante des balises. Les trois
en même temps.

---

## 3. Classement synthétique (gravité × probabilité conditionnelle)

Lecture : G = gravité (1–5), P = probabilité *si* le niveau d'adoption
indiqué existe (1–5). « Adoption » : L = lieux de niche, Gp = grand public
(lunettes/téléphones honorant par défaut), I = institutionnel/imposé.
Le détail de chaque ligne est au §4, sous le même numéro.

| Rang | Scénario (§4) | Catégorie | Adoption | G | P | G×P |
|---|---|---|---|---|---|---|
| 1 | 4.4 Suppression de preuves ; entrave au journalisme et à la documentation d'abus (policiers, institutionnels, domestiques) | Protocole + adoption | L/Gp/I | 5 | 4 | **20** |
| 2 | 4.1 Déni visuel d'événement (mariage, concert, match, direct) et effet d'aubaine 1 → scène entière | Protocole | Gp/L | 4 | 5 | **20** |
| 3 | 4.6 Abus d'État / d'entreprise : émetteurs imposés ou plantés, asymétrie de vision | Adoption | I | 5 | 3 | **15** |
| 4 | 4.3 Dissimulation d'infraction (vol, agression, fraude) par émetteur préparé | Protocole | L/Gp | 5 | 3 | **15** |
| 5 | 4.7 Abus par les lieux : *privacy-washing*, couverture d'abus institutionnels, exclusion de la presse et des témoins | Adoption | L/I | 5 | 3 | **15** |
| 6 | 4.8 Harcèlement ciblé (créateur, journaliste, commerçant, ex-partenaire) | Protocole | Gp | 4 | 4 | **16** |
| 7 | 4.9 Balises plantées, relais, faux signaux en masse / botnet BLE | Protocole | Gp/L | 4 | 4 | **16** |
| 8 | 4.2 Sabotage concurrentiel et extorsion (« paie ou je floute ») | Protocole | Gp/L | 4 | 3 | **12** |
| 9 | 4.10 Revente de « zones floutées » et marché de l'anonymisation | Adoption | L | 4 | 3 | **12** |
| 10 | 4.11 Lieux où filmer est légitime ou obligatoire : sécurité, médecine, justice, examens, enfance | Adoption (mauvais déploiement) | L/I | 5 | 2 | **10** |
| 11 | 4.12 Accessibilité : langue des signes, lecture labiale, reconnaissance assistive | Adoption (mauvais déploiement) | Gp/L | 4 | 3 | **12** |
| 12 | 4.13 Coercition intra-familiale et communautaire ; contrôle des femmes et des mineurs | Adoption sociale | Gp/L | 4 | 3 | **12** |
| 13 | 4.14 Retournement contre les personnes protégées : traque du signal, marquage, stigmatisation | Protocole | Gp | 4 | 3 | **12** |
| 14 | 4.5 Perte de preuve à décharge et d'images de sécurité utiles à la victime | Protocole (effet collatéral) | L/Gp | 4 | 3 | **12** |
| 15 | 4.15 Inflation du signal et effondrement de la norme (tout flou ⇒ plus personne n'honore) | Second ordre | Gp | 3 | 4 | **12** |
| 16 | 4.16 Chilling effect inverse : autocensure des témoins, journalistes, créateurs | Second ordre | Gp/L | 3 | 4 | **12** |
| 17 | 4.17 Fausse sécurité : s'exposer en croyant être protégé | Adoption / discours | Gp/L | 4 | 3 | **12** |
| 18 | 4.18 Capture anti-abus : registre des émetteurs, identité exigée pour refuser | Adoption / régulation | I | 5 | 2 | **10** |
| 19 | 4.19 Discrimination et géographie de la protection (qui peut se payer le flou, qui y est soumis) | Second ordre | L/Gp | 3 | 3 | **9** |
| 20 | 4.20 Nuisance ordinaire, farces, signal oublié, conflits de voisinage visuel | Désagrément → abus si répété | Gp | 2 | 5 | **10** |

Deux lectures du tableau valent d'être explicitées. D'abord, les rangs 6–7
(G×P = 16) passent devant les rangs 3–5 (15) au produit brut ; ils sont
placés après parce que la gravité départage : une atteinte aux droits ou à
la preuve pèse plus, à produit comparable, qu'un harcèlement même
fréquent — tout en notant que pour la personne harcelée, cette hiérarchie
est abstraite. Ensuite, les probabilités les plus élevées (P = 5) sont
attachées aux abus les moins spectaculaires (déni visuel, nuisance) :
c'est cohérent avec les analogues du §2, où la farce et la nuisance
précèdent et dépassent en volume l'usage criminel organisé.

---

## 4. Scénarios détaillés

### 4.1 Déni visuel d'événement et effet d'aubaine — « une personne impose à 10 000 »

**Catégorie :** abus du protocole. **G = 4, P = 5** (adoption grand public
ou lieux événementiels qui honorent).

- **Acteur :** invité rancunier, ex-partenaire éconduit, farceur, militant
  hostile à l'événement, supporter adverse, simple passant avec un firmware
  de spam BLE. Aucune compétence requise au-delà d'un téléphone ou d'un
  boîtier grand public, sur le modèle du spam BLE documenté [S1][S2][S3].
- **Motivation :** gâcher, punir, se venger, faire rire, protester,
  empêcher la diffusion d'un moment (discours, cérémonie, performance).
- **Déroulé concret :** un mariage, un concert filmé par le public et par
  les caméras de la salle, un match amateur retransmis en direct, une
  conférence. L'acteur se place — ou laisse un émetteur — à portée radio
  des caméras qui comptent : près du vidéaste, de la caméra de diffusion,
  du téléphone qui streame. Tous les visages détectés deviennent flous ;
  avec `no-voice`, la transcription et l'audio retenu de la scène tombent
  aussi ; avec `no-retain`, l'appareil qui honore ne retient rien. Les
  mariés, l'artiste, les joueurs — 100 % consentants, parfois contractuellement
  engagés à être filmés — sont floutés comme les autres. Aucun contre-signal
  n'existe (P3) : même le couple qui a payé le vidéaste ne peut pas
  « dé-flouter » sa propre cérémonie tant que l'émetteur est présent et
  qu'une source refusante bloque l'exemption de scène.
- **Qui est lésé :** les personnes consentantes filmées (perte du souvenir,
  de la performance, du direct), l'organisateur (prestation ruinée,
  remboursements, réputation), le public distant (diffusion dégradée),
  les professionnels de l'image (travail détruit sans recours).
- **Ampleur — et honnêteté sur le « 10 000 » :** l'effet d'aubaine est
  réel mais il faut le mesurer correctement. Un émetteur ne floute pas
  10 000 visages ; il floute les visages *détectés par les appareils qui
  honorent à sa portée*. Dans une foule où chaque téléphone honore, un
  émetteur floute les images de quelques dizaines d'appareils voisins —
  déjà beaucoup pour une personne. Le levier « 1 → 10 000 » n'apparaît
  que lorsque l'image qui compte passe par peu de caméras : caméra de
  diffusion d'un stade, caméra officielle d'une cérémonie, téléphone unique
  d'un direct suivi par 10 000 personnes. Là, oui : un émetteur bien placé
  près de *la* caméra dégrade l'image pour tout le public distant. C'est
  un levier sur le goulot d'étranglement, pas sur la foule. Le présenter
  comme « un téléphone éteint un stade » serait faux ; le présenter comme
  « un téléphone peut ruiner la seule image qui compte » est exact.
- **Détectabilité :** l'effet est immédiatement visible (tout devient
  flou), la cause beaucoup moins : l'indicateur « protection active » dit
  qu'un signal est présent, pas qui l'émet — par design (P1, P5). Dans une
  foule, retrouver l'émetteur relève de la radiogoniométrie artisanale ou
  de l'élimination sociale (« qui a intérêt à flouter ? »), avec risque
  d'accuser un émetteur légitime. Une balise laissée dans un sac ou une
  décoration est pratiquement indétectable sans fouille.
- **Réversibilité :** faible à nulle pour le moment vécu. Un mariage ne se
  rejoue pas ; un direct flouté est flouté dans les archives ; un concert
  peut être refilmé une autre date, pas celui-ci. Si `no-retain` a empêché
  toute rétention par l'appareil officiel, il n'existe aucune copie nette
  à « dé-flouter » plus tard — le flou est appliqué avant stockage (P4).
  Seules les caméras qui n'honoraient pas (téléphones d'invités non
  conformes, caméra de secours) peuvent sauver une image, ce qui crée une
  incitation perverse : l'organisateur prudent prévoira une caméra qui
  ignore PERIMETER, et l'adoption reculera exactement là où l'image a de
  la valeur (voir §1.3, point 3).

### 4.2 Sabotage concurrentiel et extorsion

**Catégorie :** abus du protocole, monétisé. **G = 4, P = 3.**

- **Acteur :** concurrent (restaurant, salle, club, créateur, candidat),
  prestataire éconduit, racketteur opportuniste, « consultant en
  protection visuelle » véreux.
- **Motivation :** dégrader l'image ou le direct d'un rival ; obtenir de
  l'argent, un contrat, une concession, en échange de l'arrêt du flou.
- **Déroulé concret :** flouter systématiquement les directs d'un
  commerçant concurrent depuis le trottoir d'en face ; placer un émetteur
  près de la caméra d'un plateau de campagne adverse ; puis, forme
  extorsion : message anonyme à un organisateur de mariage, un festival,
  un streamer — « votre événement sera flou, sauf si… ». La menace est
  crédible parce que le coût d'exécution est quasi nul et l'attribution
  quasi impossible (P1). C'est la structure d'un rançongiciel sans
  chiffrement : on ne prend pas les données en otage, on prend la netteté
  des visages en otage, à l'avance.
- **Qui est lésé :** l'activité ciblée (revenus, audience, réputation),
  ses clients et publics ; à terme, tout le secteur si la pratique se
  normalise (course aux caméras non conformes, suspicion généralisée).
- **Ampleur :** locale par incident, mais répétable à volonté et
  industrialisable (un émetteur par cible, tournée des concurrents). Le
  sabotage politique (meeting, débat, dépouillement filmé) a une ampleur
  symbolique disproportionnée : flouter les visages d'un dépouillement ou
  d'une conférence de presse nourrit les récits de manipulation même si
  le fond n'a pas changé.
- **Détectabilité :** l'effet oui, l'auteur presque jamais. La répétition
  crée un motif (mêmes horaires, mêmes cibles) qui peut orienter une
  plainte, mais sans identité d'émetteur, la preuve reste circonstancielle.
- **Réversibilité :** les directs perdus le sont ; l'extorsion payée
  invite la suivante. La parade spontanée — caméra qui n'honore pas —
  est efficace mais détruit l'adoption dans le segment concerné.

### 4.3 Dissimulation d'infraction par émetteur préparé

**Catégorie :** abus du protocole. **G = 5, P = 3** (lieux qui honorent
dans des zones où des infractions sont préparées ; adoption grand public
pour les caméras de témoins).

- **Acteur :** voleur, agresseur, fraudeur, bande organisée, employé
  indélicat, auteur de dégradations ; en version préparée, un complice
  place les émetteurs, un autre agit.
- **Motivation :** ne pas être identifiable sur les images qui comptent,
  sans porter de masque visible qui attire l'attention avant l'acte et
  signe l'intention après.
- **Déroulé concret :** repérage des caméras qui honorent (salle de sport,
  commerce « privacy-friendly », résidence, lieu de culte, école — les
  lieux d'abord sont aussi des lieux où l'on vole et où l'on agresse).
  Émetteurs placés près des caméras d'entrée et de caisse, ou portés par
  l'auteur. Pendant l'acte, tous les visages détectés sont floutés, y
  compris ceux des victimes et des témoins ; avec `no-retain`, le lieu ne
  retient rien du tout. Après coup, l'enquête dispose des corps, des
  vêtements, des horaires, des plaques éventuelles — mais pas des visages,
  qui sont l'identifiant le plus directement exploitable et celui que les
  enquêteurs valorisent le plus quand il existe [S10].
- **Qui est lésé :** victimes (identification de l'auteur compromise),
  lieu (perte, assurance), témoins floutés malgré eux (leur propre image
  de victime disparaît aussi), enquête et justice.
- **Ampleur — sans catastrophisme :** ce scénario ne transforme pas le
  crime. Un masque fait déjà l'essentiel, gratuitement, sans dépendre de
  l'adoption de qui que ce soit. Le gain marginal de PERIMETER pour
  l'auteur est précis et limité : (a) pas de geste visible ni d'équipement
  compromettant avant/après ; (b) protection étendue aux complices et aux
  guetteurs dans le champ ; (c) avec `no-retain`, suppression de la
  rétention elle-même, pas seulement dégradation ; (d) couverture
  d'apparence légitime (« je ne fais qu'exercer mon droit de ne pas être
  filmé ») qui complique la lecture des intentions. Ce gain compte surtout
  pour des infractions où l'auteur doit paraître ordinaire avant et après
  (fraude en magasin, vol par employé, agression par connaissance,
  harcèlement) et pour des acteurs organisés qui préparent le terrain.
  Il compte peu pour le braquage à main armée, où le masque est déjà la
  norme et où les caméras de sécurité sérieuses n'honoreront pas (B1).
- **Détectabilité :** faible. Un émetteur porté est indiscernable d'un
  téléphone légitime ; une balise plantée peut être retrouvée après coup
  si on la cherche, ce qui suppose de comprendre ce qui s'est passé.
  Le reçu, quand il existe, atteste qu'un signal a été entendu ; il
  n'identifie personne.
- **Réversibilité :** nulle pour les images non retenues ou floutées avant
  stockage. L'enquête peut compenser par d'autres traces, mais la perte
  est définitive — c'est ce qui justifie G = 5 malgré une probabilité
  moyenne et un gain marginal honnêtement borné.

### 4.4 Suppression de preuves ; entrave au journalisme et à la documentation d'abus

**Catégorie :** abus du protocole, amplifié par l'adoption institutionnelle.
**G = 5, P = 4.** C'est, avec le déni visuel, le scénario le plus sérieux
du rapport — et le plus inconfortable, parce qu'il retourne la protection
contre les personnes qu'elle prétend servir.

- **Acteur :** agent des forces de l'ordre ou unité qui émet pendant une
  intervention ; agresseur (domestique, sexuel, en bande) qui émet avant
  d'agir ; institution (école, foyer, hôpital, entreprise) dont le
  personnel émet ou fait émettre ; manifestant violent ; employeur dont
  les cadres émettent pendant un incident. L'acteur n'a pas besoin d'être
  l'auteur de l'abus documenté : un tiers « bien intentionné » qui émet
  pour « protéger tout le monde » produit le même effet.
- **Motivation :** empêcher l'identification des auteurs, décourager la
  diffusion, créer un doute (« on ne voit pas qui fait quoi »), protéger
  l'institution d'un scandale, ou — motivation sincère mais effet
  identique — protéger les victimes et les manifestants.
- **Déroulé concret :** trois variantes. (1) *Intervention policière :*
  un émetteur porté par un agent, un véhicule ou un tiers à proximité
  floute tous les visages détectés par les téléphones et lunettes qui
  honorent autour — agents, personne interpellée, témoins. Or filmer les
  forces de l'ordre en public est un droit rattaché à la liberté
  d'information, la liberté de l'information prime le droit à l'image des
  agents dans ce cadre, et aucune obligation de floutage des agents
  n'existe [S8][S9]. PERIMETER introduirait, par la technique, un
  floutage que le droit a refusé d'imposer — y compris après la censure
  constitutionnelle de 2021 [S9]. Le visage de l'agent, son numéro RIO
  éventuellement hors champ, l'expression de la personne interpellée :
  tout devient flou, et avec `no-voice`/`no-retain`, la scène sonore et
  la rétention tombent aussi. (2) *Agression filmée par un témoin :* le
  téléphone du témoin honore, l'agresseur émet, la vidéo qui aurait
  identifié l'agresseur et corroboré la victime est floue ou non retenue.
  (3) *Abus institutionnel :* dans un foyer, une école, un service
  hospitalier qui honore « pour protéger les usagers », les images qui
  documenteraient des violences du personnel sont floutées par
  construction — la protection des usagers devient le bouclier de
  l'institution (voir aussi 4.7).
- **Qui est lésé :** victimes (preuve et corroboration perdues),
  journalistes et témoins (droit d'informer vidé de sa substance sans
  être formellement interdit), public (redevabilité), et paradoxalement
  les agents ou institutions innocents, privés d'images qui les auraient
  disculpés (voir 4.5).
- **Ampleur :** potentiellement systémique si l'émission devient un réflexe
  d'unité ou d'institution : chaque intervention, chaque incident devient
  visuellement anonyme pour les caméras conformes. La borne B1 joue ici
  en sens inverse de d'habitude : ce sont les caméras des citoyens et des
  journalistes qui honoreraient (grand public), pendant que les caméras
  piétonnes et de vidéoprotection de l'institution n'honoreraient pas.
  Asymétrie documentaire complète (voir 4.6). À l'inverse, il faut dire
  que le même flou protège réellement manifestants, victimes et mineurs
  contre l'identification par l'État ou par des tiers — c'est l'usage
  légitime, et il est indiscernable, paquet par paquet, de l'abus.
- **Détectabilité :** l'effet est visible sur les images ; l'intention
  est indémontrable. « Un signal était présent » ne dit ni qui, ni
  pourquoi. Une émission systématique et corrélée aux interventions
  finirait par se voir statistiquement, mais aucun individu ne serait
  attribuable.
- **Réversibilité :** nulle. Une preuve non retenue ne se reconstitue pas ;
  un visage flouté avant stockage ne se dé-floute pas. C'est la propriété
  P4 qui rend ce scénario plus grave qu'une simple demande de floutage
  après coup, laquelle peut être refusée, contestée, ou appliquée
  sélectivement (flouter la victime, pas l'agresseur). Le mode scène
  interdit précisément cette sélectivité.

### 4.5 Perte de preuve à décharge et d'images utiles à la victime

**Catégorie :** effet collatéral du protocole, parfois exploité.
**G = 4, P = 3.**

- **Acteur :** souvent personne — c'est un effet de bord. Parfois un
  accusateur de mauvaise foi qui émet pour empêcher l'image qui le
  contredirait.
- **Motivation :** (exploitée) empêcher la disculpation d'autrui ou la
  preuve de sa propre faute ; (collatérale) aucune.
- **Déroulé concret :** un conducteur dont la dashcam honore est accusé à
  tort ; un salarié accusé de vol ; un agent accusé de violence qu'il n'a
  pas commise ; une victime d'accident dont l'assurance conteste les
  faits. Les images qui auraient tranché sont floues ou absentes parce
  qu'un signal — peut-être celui d'un passant, peut-être celui de la
  partie adverse — était présent. La valeur probatoire des images,
  y compris pour disculper, est documentée pour la vidéoprotection et
  les caméras piétonnes [S10][S11] ; le mode scène la retire dans les
  deux sens, accusation et défense.
- **Qui est lésé :** personnes accusées à tort, victimes en litige
  d'assurance, salariés, agents — bref, quiconque aurait eu besoin que
  la scène soit nette.
- **Ampleur :** diffuse, rarement spectaculaire, mais cumulative : chaque
  scène floutée est une scène où la vérité des visages ne pourra pas être
  établie par l'image.
- **Détectabilité :** on constate l'absence, pas la cause.
- **Réversibilité :** nulle pour la scène concernée.

### 4.6 Abus d'État et d'entreprise : imposer le signal pour empêcher de filmer

**Catégorie :** abus de l'adoption, le plus grave en principe.
**G = 5, P = 3** (conditionnel à une adoption institutionnelle ou à une
obligation d'honneur sur les appareils grand public).

- **Acteur :** État, collectivité, police, armée ; entreprise, employeur,
  plateforme, organisateur d'événement, bailleur. Le trait commun : un
  acteur qui a du pouvoir sur un lieu ou sur des personnes, et ses propres
  caméras.
- **Motivation :** empêcher la documentation de ses propres actes
  (interventions, conditions de travail, accidents, expulsions, grèves),
  tout en conservant sa propre capacité de filmer ; ou, version douce,
  afficher une image « respectueuse de la vie privée » à bon compte.
- **Déroulé concret :** quatre mécanismes, du plus visible au plus
  insidieux. (1) *Balises plantées* dans un commissariat, un entrepôt, un
  chantier, un centre de rétention, un siège d'entreprise : tout téléphone
  ou lunettes qui honore y floute tous les visages ; les caméras de
  l'institution, elles, n'honorent pas (B1 à son profit). (2) *Émission
  imposée aux personnes* : badge, uniforme ou application d'entreprise qui
  émet en permanence ; le salarié, l'agent, l'élève « refuse » sans l'avoir
  choisi, et floute les caméras des autres — y compris celle du collègue
  qui documenterait un harcèlement ou un accident du travail. (3)
  *Condition d'accès* : entrer dans le lieu suppose d'émettre, ou de
  laisser son appareil honorer ; refuser = ne pas entrer, ne pas
  travailler, ne pas être soigné. (4) *Obligation d'honneur* : une
  réglementation impose aux fabricants d'honorer, sans imposer de limites
  à qui peut émettre ni où — l'État se donne alors, par balises
  interposées, un interrupteur de flou sur les caméras des citoyens,
  sans jamais avoir à interdire de filmer, ce qui serait
  constitutionnellement fragile [S9]. C'est le contournement technique
  d'une interdiction juridique refusée.
- **Qui est lésé :** citoyens, journalistes, salariés, syndicalistes,
  lanceurs d'alerte, usagers de services publics ; en dernier ressort,
  la redevabilité démocratique et la sécurité au travail documentée.
- **Ampleur :** la plus grande du rapport si le mécanisme (4) advient :
  systémique, durable, et légitimée par le vocabulaire de la vie privée.
  Les mécanismes (1)–(3) sont locaux mais peuvent couvrir exactement les
  lieux où la documentation compte le plus. Borne honnête : tout cela
  suppose que les appareils des citoyens honorent effectivement ; un
  marché d'appareils « qui n'honorent pas » ou un mode journaliste
  réapparaîtrait vite, au prix d'une course aux armements et d'une
  suspicion envers ceux qui l'utilisent (voir 4.16).
- **Détectabilité :** paradoxalement meilleure que pour l'abus individuel :
  des balises fixes émettent en permanence, un badge imposé se voit, une
  condition d'accès s'écrit. L'abus institutionnel laisse des traces
  administratives. Mais il se défend aussi mieux : « nous protégeons la
  vie privée de nos agents / salariés / usagers » est un argument réel,
  parfois sincère, toujours disponible.
- **Réversibilité :** les images perdues le sont définitivement ; le
  dispositif, lui, est réversible par décision politique ou judiciaire —
  à condition de le reconnaître comme ce qu'il est, et non comme une
  simple mesure de protection des données.

### 4.7 Abus par les lieux eux-mêmes : *privacy-washing* et couverture institutionnelle

**Catégorie :** abus de l'adoption. **G = 5, P = 3** (adoption par les
lieux — précisément la stratégie d'entrée du projet, ce qui rend ce
scénario prioritaire à regarder en face).

- **Acteur :** école, hôpital, foyer, salle de sport, résidence, commerce,
  lieu de culte, club — tout lieu qui affiche « ici, PERIMETER est honoré ».
- **Motivation :** attirer une clientèle soucieuse de vie privée ;
  réduire ses obligations et ses coûts de conformité ; se protéger des
  images gênantes (accident, altercation, faute du personnel) ; exclure
  presse et témoins sans avoir à les expulser.
- **Déroulé concret :** trois variantes. (1) *Faux honneur* : le lieu
  affiche le flou dans le viseur et les écrans publics, mais retient le
  flux brut en arrière-plan, ou honore seulement sur les caméras visibles.
  Le reçu, s'il existe, rend la fausse déclaration attribuable ; il ne
  prouve pas que le flou a physiquement eu lieu — limite déjà écrite dans
  la décision sémantique. C'est l'équivalent local du destin de Do Not
  Track : un signal honoré en façade, ignoré en substance [S6]. (2)
  *Honneur sincère, effet pervers* : le lieu honore vraiment, et devient
  de ce fait un endroit où les abus internes (violences, négligences,
  vols, harcèlement) ne laisseront pas d'images de visages. La protection
  des usagers et la protection de l'institution sont le même réglage.
  (3) *Honneur sélectif* : le lieu honore quand un signal l'arrange
  (visite d'inspection, incident) et « oublie » d'honorer quand les
  images l'arrangent (vol par un client, litige). Sans audit externe,
  rien ne distingue ces régimes de l'extérieur.
- **Qui est lésé :** usagers qui se croient protégés (variante 1, voir
  aussi 4.17), victimes d'abus internes (variante 2), clients et salariés
  en litige (variante 3), et le projet lui-même, dont le nom devient un
  label de façade.
- **Ampleur :** proportionnelle au succès de la stratégie « les lieux
  d'abord » : plus les lieux adoptent pour des raisons de réputation,
  plus la variante 1 devient rentable. Les lieux à devoir de vigilance
  (école, hôpital) sont à la fois ceux où le flou est une fonctionnalité
  et ceux où l'absence d'images peut couvrir le pire.
- **Détectabilité :** faible sans audit technique indépendant et accès
  aux flux retenus. Un test externe (« signal présent ⇒ visages floutés
  à l'écran ») ne détecte pas la rétention du brut.
- **Réversibilité :** la confiance perdue se reconstruit lentement ; les
  images d'abus non retenues ne se reconstruisent pas.

### 4.8 Harcèlement ciblé

**Catégorie :** abus du protocole, interpersonnel. **G = 4, P = 4**
(adoption grand public).

- **Acteur :** ex-partenaire, harceleur, voisin en conflit, concurrent
  de proximité, groupe qui cible un créateur, un journaliste local, un
  commerçant, un enseignant, une personne trans ou racisée filmant son
  quotidien — l'analogue AirTag montre que l'abus interpersonnel des
  émetteurs BLE est le premier à arriver et le plus volumineux [S4][S5].
- **Motivation :** nuire, contrôler, faire taire, ruiner un revenu
  (directs, contenus), forcer l'abandon d'une activité ou d'un lieu.
- **Déroulé concret :** suivre la cible à portée radio pendant ses
  directs, ses cours, ses permanences, ses trajets filmés ; émettre en
  continu pour que tout ce qu'elle filme — et tout ce qui la filme —
  soit flou. Variante domestique, la plus grave : l'agresseur émet dans
  le foyer pour que les caméras et téléphones qui honorent ne retiennent
  rien de identifiable des violences, pendant qu'il contrôle par ailleurs
  l'accès de la victime à ses propres appareils. Variante inverse :
  forcer la victime à émettre en permanence (téléphone réglé par
  l'agresseur), de sorte qu'elle floute elle-même les preuves et se
  signale comme « celle qui refuse » (voir 4.13, 4.14).
- **Qui est lésé :** la personne ciblée (revenu, expression, sécurité,
  preuve), son public, ses proches floutés avec elle.
- **Ampleur :** individuellement dévastatrice, collectivement diffuse.
  Le coût pour l'auteur est proche de zéro et la répétition ne laisse
  presque aucune trace attribuable, ce qui en fait un outil de
  harcèlement « propre » : aucun message, aucune menace écrite, aucun
  contact — juste du flou, partout où la cible va.
- **Détectabilité :** le motif spatio-temporel (flou corrélé à la présence
  d'une personne) peut être documenté par la victime, mais l'identité de
  l'émetteur reste à établir par d'autres moyens. En contexte domestique,
  la détectabilité par la victime peut même être dangereuse à manifester.
- **Réversibilité :** les contenus et preuves perdus le sont ; le
  harcèlement cesse si l'auteur cesse, sans qu'aucun mécanisme du
  protocole ne l'y contraigne.

### 4.9 Balises plantées, relais, faux signaux en masse / botnet BLE

**Catégorie :** abus du protocole, industrialisé. **G = 4, P = 4.**

- **Acteur :** farceur organisé, groupe militant, entreprise de
  « protection » ou de nuisance, acteur étatique ou para-étatique,
  réseau de téléphones compromis ou d'objets connectés détournés.
- **Motivation :** flouter un lieu durablement sans y être ; flouter
  beaucoup de lieux à la fois ; créer un événement (« la ville floue »),
  une protestation, une panique de réputation ; tester ou discréditer
  le protocole.
- **Déroulé concret :** (a) *Balise plantée* : émetteur autonome,
  batterie longue durée, caché dans un lieu (salle, rue commerçante,
  campus, lieu de culte adverse) qui réémet en continu des signaux
  valides renouvelés — la borne « ≤ 1 h » ne borne que chaque signal,
  pas la balise qui les enchaîne. (b) *Relais / wormhole* : capturer un
  signal légitime ici, le réémettre là-bas dans sa fenêtre de validité —
  déjà documenté dans la passe d'attaque comme assumé et borné par
  l'expiration, sans preuve de proximité en v1. (c) *Botnet BLE* :
  des centaines d'appareils compromis ou d'applications malveillantes
  émettent simultanément dans un quartier, un festival, un réseau de
  transport : toutes les caméras conformes de la zone floutent, en
  permanence, sans qu'aucun humain présent ait refusé quoi que ce soit.
  (d) *Amplification* : antennes directionnelles, répéteurs, drones
  émetteurs pour dépasser la portée courte visée et atteindre la caméra
  qui compte depuis l'extérieur du lieu.
- **Qui est lésé :** tout un lieu ou un événement, ses usagers et
  professionnels ; le projet, si l'épisode devient la vitrine publique
  du protocole.
- **Ampleur :** c'est le scénario qui transforme un veto individuel en
  déni visuel d'infrastructure. Il reste borné par B1 (seules les caméras
  conformes sont touchées) et par la physique radio, mais il supprime la
  borne implicite « un humain présent qui assume son refus ». Le spam BLE
  documenté montre que l'outillage grand public pour ce genre d'émission
  existe déjà et se diffuse vite [S1][S2][S3].
- **Détectabilité :** une balise fixe peut être localisée par
  radiogoniométrie si quelqu'un s'en donne les moyens ; un botnet
  distribué, beaucoup plus difficilement. L'effet de masse, lui, est
  immédiatement visible — ce qui peut être le but (protestation) ou la
  signature (sabotage).
- **Réversibilité :** l'effet cesse quand les émetteurs cessent ou sont
  retirés ; les images perdues pendant l'épisode ne reviennent pas.

### 4.10 Revente de « zones floutées » et marché de l'anonymisation

**Catégorie :** abus de l'adoption, marchand. **G = 4, P = 3.**

- **Acteur :** lieu, club, hôtel, organisateur, prestataire événementiel,
  intermédiaire criminel.
- **Motivation :** vendre de l'anonymat visuel comme un service premium —
  aux célébrités et aux fortunés d'abord, à des clients moins avouables
  ensuite.
- **Déroulé concret :** « soirée sans visages », restaurant, club privé,
  location, véhicule, événement où l'honneur PERIMETER est garanti,
  vérifié, et facturé. Version grise : espace de réunion d'affaires,
  négociation sensible, consultation — usages défendables. Version noire :
  lieu de rendez-vous criminel, de corruption, de trafic, où l'on paie
  précisément pour que les caméras conformes des tiers et du lieu ne
  retiennent aucun visage. Le lieu peut en outre vendre la garantie
  inverse aux autorités ou à un concurrent : les images brutes retenues
  malgré l'affichage (voir 4.7, variante 1) — double vente, double abus.
- **Qui est lésé :** le public et la justice quand la zone couvre des
  infractions ; les usagers ordinaires, si la protection devient un luxe
  (voir 4.19) ; les personnes présentes qui n'ont pas choisi la zone mais
  y sont floutées — ou, à l'inverse, filmées en brut malgré la promesse.
- **Ampleur :** un marché de niche plausible dès que des lieux honorent ;
  sa dangerosité dépend entièrement de la clientèle qu'il attire. Le
  précédent des espaces « sans caméras » vendus aux puissants existe déjà
  sans PERIMETER ; le protocole y ajouterait une garantie technique
  affichable et un vocabulaire de respectabilité.
- **Détectabilité :** l'offre commerciale est visible ; la clientèle et
  les usages ne le sont pas.
- **Réversibilité :** le marché peut être régulé ou fermé ; les actes
  couverts pendant son existence restent sans images.

### 4.11 Lieux où filmer est légitime, nécessaire ou obligatoire

**Catégorie :** mauvais déploiement / abus d'adoption par excès d'honneur.
**G = 5, P = 2** (probabilité faible si les déployeurs sont compétents,
gravité maximale quand ça arrive).

- **Acteur :** déployeur bien intentionné mais indifférencié (fabricant
  qui honore partout par défaut, lieu qui honore sans zonage), ou acteur
  hostile qui exploite un honneur existant dans un tel lieu.
- **Motivation :** conformité simplifiée, argument commercial « vie
  privée », ou exploitation opportuniste.
- **Déroulé concret, par domaine :**
  - *Sécurité des personnes et des biens* : vidéoprotection de lieux
    ouverts au public, encadrée en France par le code de la sécurité
    intérieure (autorisation préfectorale, finalités définies, durée de
    conservation proportionnée et plafonnée) [S16]. Honorer `no-retain`
    dans une zone de vidéoprotection autorisée reviendrait à vider le
    dispositif de sa finalité déclarée, sans que l'autorisation ait été
    pensée pour cela. Le signal est une demande, pas un droit
    d'extinction (B1) — mais un fabricant qui honore par défaut sur des
    caméras de sécurité créerait le conflit sans que personne l'ait décidé.
  - *Médecine* : identification du patient, télémédecine, enregistrement
    d'actes, formation, preuve en cas de litige, surveillance de
    patients à risque. Un signal émis dans un service — par un patient,
    un visiteur, une balise — qui floute tous les visages et coupe la
    rétention peut compromettre l'identification, la continuité des
    soins et la traçabilité. À l'inverse, le même flou protège la dignité
    des patients filmés par des tiers : les deux effets coexistent dans
    le même couloir.
  - *Justice et procédures* : auditions, confrontations, audiences
    filmées là où elles le sont, examens et concours surveillés,
    contrôles d'identité, dépouillements. Flouter les visages y détruit
    la fonction même de l'enregistrement : attribuer des propos et des
    actes à des personnes. Un candidat qui émet pendant un examen
    surveillé à distance, un témoin qui émet pendant une audition filmée,
    posent un problème qu'aucune bonne volonté ne résout après coup.
  - *Enfance et personnes vulnérables* : crèches, écoles, foyers —
    lieux où le flou protège les mineurs des caméras des tiers, mais où
    l'absence d'images peut aussi empêcher de documenter des violences
    entre enfants ou d'adultes, des disparitions, des accidents. Le
    zonage (flouter à l'entrée et dans les espaces de vie, retenir dans
    les zones de sécurité déclarées) est une décision de gouvernance,
    pas un réglage par défaut.
  - *Transport et industrie* : dashcams et caméras de cabine dont les
    images disculpent des conducteurs et documentent des accidents ;
    caméras de chantier et de processus dangereux. Un passager, un
    collègue ou une balise qui floute la scène retire la preuve au
    conducteur et à l'employeur, et peut masquer des pratiques
    dangereuses.
- **Qui est lésé :** patients, justiciables, enfants, salariés,
  conducteurs, et les institutions responsables de leur sécurité.
- **Ampleur :** ponctuelle mais potentiellement irréparable (erreur
  d'identification, preuve d'accident perdue). C'est le scénario où
  « honorer partout, toujours » est le plus dangereux, et où la réponse
  honnête est le zonage et l'exception assumée — ce que le mode scène,
  avec son `allow` seulement de scène entière, rend grossier : on ne
  peut pas dé-flouter le patient consentant sans dé-flouter tout le monde,
  et un seul refus bloque tout.
- **Détectabilité :** l'effet se voit ; la responsabilité du déploiement
  est traçable (qui a décidé d'honorer ici ?).
- **Réversibilité :** faible pour l'incident concerné.

### 4.12 Accessibilité : quand le visage flouté est l'information

**Catégorie :** mauvais déploiement / coût collatéral grave.
**G = 4, P = 3.**

- **Acteur :** souvent personne d'hostile ; parfois un émetteur qui sait
  exactement ce qu'il coupe.
- **Motivation :** aucune, ou exclusion délibérée.
- **Déroulé concret :** la langue des signes passe par le visage
  (expressions grammaticales, regard) autant que par les mains ; la
  lecture labiale exige une bouche nette ; les aides visuelles pour
  personnes malvoyantes ou prosopagnosiques identifient des proches et
  décrivent des expressions ; la télémédecine et l'enseignement à
  distance lisent des visages. Un signal présent dans la scène floute
  tout cela sur les appareils qui honorent, y compris l'appareil
  d'assistance de la personne qui en a besoin, et `no-voice` coupe en
  plus la transcription dont dépendent des personnes sourdes ou
  malentendantes. Le refus légitime d'un passant peut ainsi dégrader
  l'accessibilité d'un tiers qui n'a aucun recours : pas de
  contre-signal (P3), pas d'exception d'accessibilité dans la sémantique.
- **Qui est lésé :** personnes sourdes, malentendantes, malvoyantes,
  prosopagnosiques, et leurs interlocuteurs.
- **Ampleur :** limitée en nombre de personnes, élevée en intensité :
  pour les personnes concernées, ce n'est pas un désagrément esthétique,
  c'est la perte du canal de communication ou d'identification.
- **Détectabilité :** l'effet est visible par l'utilisateur de l'aide ;
  la cause lui est aussi opaque qu'à tout le monde.
- **Réversibilité :** l'instant de communication perdu l'est ; un réglage
  d'exception pour les technologies d'assistance serait une décision de
  design à prendre explicitement, avec ses propres risques d'abus
  (se déclarer « assistance » pour ne jamais flouter).

### 4.13 Coercition intra-familiale et communautaire

**Catégorie :** abus de l'adoption sociale. **G = 4, P = 3.**

- **Acteur :** conjoint ou parent contrôlant, famille, communauté
  religieuse ou culturelle, employeur de proximité, école confessionnelle.
- **Motivation :** contrôler l'image et la présence publique des femmes,
  des mineurs, des membres ; empêcher la documentation de pratiques
  internes ; imposer une norme de pudeur ou d'effacement.
- **Déroulé concret :** émission imposée ou fortement prescrite à
  certaines personnes (« dans cette famille / cette communauté, on émet »),
  téléphone des mineurs réglé par les parents, vérification sociale de
  l'activation. Effets : la personne coercée floute les scènes où elle
  apparaît — y compris celles qui documenteraient ce qu'elle subit — et
  devient identifiable par élimination comme « celle qui refuse »
  (P5). À l'inverse, interdire d'émettre à quelqu'un qui le souhaite
  (confiscation, réglage forcé) est l'abus symétrique, hors protocole
  mais facilité par la visibilité du réglage.
- **Qui est lésé :** femmes et mineurs sous contrôle, membres dissidents,
  victimes intrafamiliales.
- **Ampleur :** difficile à mesurer, potentiellement durable à l'échelle
  d'une vie. Le protocole ne crée pas la coercition ; il lui donne un
  instrument technique nouveau, propre et justifiable par le vocabulaire
  de la protection.
- **Détectabilité :** très faible de l'extérieur ; la contrainte est
  sociale, pas technique.
- **Réversibilité :** faible tant que la relation de contrôle dure.

### 4.14 Retournement contre les personnes protégées : traque, marquage, stigmatisation

**Catégorie :** abus du protocole contre ses bénéficiaires.
**G = 4, P = 3.**

- **Acteur :** harceleur, employeur, assureur, plateforme, État, foule
  hostile, simple curieux équipé d'un scanner BLE.
- **Motivation :** identifier qui refuse, suivre une personne, la
  stigmatiser (« qu'a-t-elle à cacher ? »), la discriminer, la faire
  taire en rendant le refus coûteux socialement.
- **Déroulé concret :** l'annonce diffuse en clair drapeaux, expiration
  et pseudonyme stable 15 min ; un observateur à portée peut énumérer
  « quelqu'un ici refuse », suivre le pseudonyme entre capteurs dans la
  fenêtre, corréler les rotations par timing et force du signal — limite
  déjà documentée dans la passe d'attaque. En petit groupe, l'élimination
  désigne la personne ; en manifestation, un réseau de capteurs passifs
  cartographie la présence des émetteurs ; au travail, un employeur
  repère qui émet pendant les réunions. Variantes actives : planter un
  émetteur sur la victime (sac, véhicule) pour la marquer comme
  « refuseuse », flouter les scènes où elle apparaît et la faire accuser
  des dénis visuels subis par les autres ; ou diffuser de faux signaux
  autour d'une personne pour la faire passer pour l'émettrice.
- **Qui est lésé :** précisément les personnes que PERIMETER veut
  protéger — manifestantes, victimes, mineurs, personnes exposées —
  avec un effet dissuasif sur l'usage légitime.
- **Ampleur :** bornée par la fenêtre de rotation et la portée, mais
  l'identification par élimination en petit groupe est immédiate et ne
  demande aucun équipement. Le marquage social peut durer bien au-delà
  des 15 minutes.
- **Détectabilité :** l'écoute passive est indétectable ; le marquage
  social se voit, mais trop tard.
- **Réversibilité :** la stigmatisation et les décisions prises sur la
  base du refus (embauche, assurance, suspicion) ne s'annulent pas avec
  l'expiration du signal.

### 4.15 Inflation du signal et effondrement de la norme

**Catégorie :** effet de second ordre. **G = 3, P = 4** (adoption grand
public).

- **Acteur :** tout le monde, sans coordination : utilisateurs qui
  activent par défaut « au cas où », fabricants qui émettent par défaut
  pour vendre de la vie privée, applications qui émettent en arrière-plan.
- **Motivation :** protection maximale à coût perçu nul — pour
  l'émetteur. Le coût est externalisé sur toutes les caméras voisines.
- **Déroulé concret :** si émettre est gratuit, sans inconvénient pour
  l'émetteur et socialement valorisé, l'équilibre rationnel individuel
  est d'émettre toujours. Dès qu'une fraction significative des personnes
  présentes émet, presque toute scène publique contient un signal, donc
  presque toute image conforme est floue. Les fabricants ajoutent alors
  un réglage « ignorer PERIMETER », les lieux cessent d'honorer ou
  honorent seulement en façade, les utilisateurs de caméras choisissent
  les appareils qui n'honorent pas. Le signal devient soit ignoré
  (mort Do Not Track [S6]), soit synonyme de « rien à voir », et les
  personnes qui avaient un vrai besoin de protection perdent l'outil.
  C'est la tragédie du veto commun : chaque refus est légitime, leur
  somme détruit la ressource — ici, la possibilité même d'une image nette
  consentie, puis, par réaction, la crédibilité du refus.
- **Qui est lésé :** les émetteurs légitimes en dernier ressort ;
  entre-temps, tous les usages consentis de l'image.
- **Ampleur :** systémique si l'adoption grand public advient sans
  friction à l'émission (durée, contexte, coût social, réglages par
  lieu). C'est un abus sans abuseur, ce qui le rend plus probable que
  la plupart des scénarios intentionnels.
- **Détectabilité :** visible dans les statistiques d'honneur et les
  réglages des fabricants, mais seulement après coup.
- **Réversibilité :** une norme effondrée se reconstruit difficilement ;
  la réputation « PERIMETER = tout flou » peut survivre au protocole.

### 4.16 Chilling effect inverse : autocensure des témoins et des créateurs

**Catégorie :** effet de second ordre. **G = 3, P = 4.**

- **Acteur :** témoins, journalistes, créateurs, enseignants, soignants
  qui renoncent d'eux-mêmes ; institutions qui interdisent par prudence.
- **Motivation :** éviter le conflit, la plainte, l'image ruinée, la
  suspicion ; ne pas être « celui qui filme malgré le refus ».
- **Déroulé concret :** la littérature sur l'effet de refroidissement
  montre que la conscience d'être observé ou enregistré modifie les
  comportements et inhibe des activités licites [S17]. Le mode scène
  crée l'effet miroir : la conscience qu'un refus anonyme peut être
  présent — et qu'honorer ou non devient un choix moral visible —
  inhibe l'acte de filmer, y compris quand il est licite et utile
  (documenter un abus, un accident, un événement public). Les rédactions
  floutent par précaution des visages qu'elles avaient le droit de
  montrer ; les témoins rangent leur téléphone ; les lieux interdisent
  les lunettes connectées en bloc, y compris leurs usages d'assistance.
  La norme sociale peut basculer de « filmer en public est ordinaire »
  à « filmer est suspect », ce qui protège la vie privée ordinaire et,
  simultanément, les auteurs d'abus qui comptaient sur l'absence de
  témoins.
- **Qui est lésé :** liberté d'information, documentation citoyenne,
  créateurs, et les victimes qui comptaient sur un témoin.
- **Ampleur :** lente, culturelle, difficile à attribuer — donc facile
  à nier et difficile à corriger.
- **Détectabilité :** faible ; on ne mesure pas les images qui n'ont
  pas été prises.
- **Réversibilité :** les normes sociales évoluent, mais sur des années.

### 4.17 Fausse sécurité : s'exposer en croyant être protégé

**Catégorie :** abus du discours / de l'adoption. **G = 4, P = 3.**

- **Acteur :** vendeur, lieu, influenceur, ou le projet lui-même si son
  discours dépasse ce que la technique tient.
- **Motivation :** vendre, rassurer, recruter des adoptants.
- **Déroulé concret :** une personne émet et se croit invisible : elle
  se rend dans un lieu sensible, participe à une action, tient des
  propos, se dénude, confie — en supposant que « les caméras floutent ».
  Or seules les caméras conformes floutent ; la détection rate des
  visages (profil, masque, petit, mal éclairé) ; le corps, la voix, le
  contexte identifient ; la latence d'entrée laisse les premières images
  nettes ; un lieu peut retenir le brut (4.7). La décision sémantique
  énonce toutes ces limites ; le risque est qu'elles disparaissent dans
  le marketing, comme la LED des lunettes connectées a été présentée
  comme une protection des tiers alors qu'elle est mal comprise et
  contournée [S13][S14].
- **Qui est lésé :** les personnes les plus exposées, qui prennent des
  risques réels sur la base d'une protection partielle.
- **Ampleur :** proportionnelle à l'écart entre promesse et réalité ;
  c'est l'abus que le projet contrôle le plus directement, par
  l'honnêteté de son discours.
- **Détectabilité :** après coup, quand l'image nette circule.
- **Réversibilité :** nulle pour l'exposition subie.

### 4.18 Capture anti-abus : le remède qui tue le patient

**Catégorie :** abus de l'adoption / de la régulation, en réaction aux
scénarios précédents. **G = 5, P = 2.**

- **Acteur :** régulateur, plateforme, fabricant, lieu, assureur —
  réagissant à un épisode d'abus médiatisé (4.1, 4.4, 4.9).
- **Motivation :** « empêcher les abus » en rendant l'émission
  attribuable : compte obligatoire, identité vérifiée, registre des
  émetteurs, autorisation préalable de refuser, journalisation des
  signaux par les appareils qui honorent.
- **Déroulé concret :** chaque mesure anti-abus qui exige de savoir qui
  émet recrée exactement ce que le protocole refuse : une base des
  personnes qui ne veulent pas être filmées, requêtable, fuible,
  réquisitionnable. Même sans registre central, une journalisation
  systématique des signaux par les lieux et les fabricants produit une
  cartographie des refus, donc des présences. L'histoire de Do Not Track
  montre en outre qu'un signal devenu facteur d'identification se
  retourne contre ses émetteurs [S6].
- **Qui est lésé :** toutes les personnes protégées, durablement ; le
  principe même du projet.
- **Ampleur :** systémique et difficilement réversible : une fois
  l'infrastructure d'attribution construite, elle sert à d'autres fins.
- **Détectabilité :** les mesures sont publiques ; leurs usages
  secondaires ne le sont pas.
- **Réversibilité :** très faible. C'est pourquoi ce scénario, bien que
  peu probable à adoption de niche, doit être nommé dès maintenant :
  la réponse aux abus du §4 ne doit pas être l'identité des émetteurs.

### 4.19 Discrimination et géographie de la protection

**Catégorie :** effet de second ordre. **G = 3, P = 3.**

- **Acteur :** marché, lieux, institutions — sans intention unique.
- **Motivation :** rentabilité, clientèle, gestion du risque.
- **Déroulé concret :** les lieux qui honorent seront d'abord ceux qui
  peuvent en faire un argument commercial ou qui y sont contraints ;
  les zones floutées vendues (4.10) protégeront ceux qui paient ;
  les quartiers, écoles et services qui n'honorent pas resteront
  filmés comme avant, pendant que les espaces des plus aisés
  deviendront visuellement privés. Symétriquement, l'obligation
  d'émettre ou d'honorer peut peser sur les salariés et usagers les
  moins puissants (4.6, 4.13) pendant que les décideurs conservent
  leurs caméras. La protection de l'image devient un bien positionnel,
  et son absence un marqueur social.
- **Qui est lésé :** personnes sans accès aux lieux et appareils qui
  honorent ; personnes soumises à l'émission imposée.
- **Ampleur :** graduelle, structurelle.
- **Détectabilité :** mesurable si quelqu'un cartographie l'adoption ;
  invisible sinon.
- **Réversibilité :** lente, affaire de politique publique autant que
  de protocole.

### 4.20 Nuisance ordinaire, farces et conflits de voisinage visuel

**Catégorie :** désagrément, devenant abus par répétition ou intention.
**G = 2, P = 5.**

- **Acteur :** adolescent, voisin, collègue, passant, utilisateur qui a
  oublié son émission activée.
- **Motivation :** rire, agacer, « tester », ou aucune.
- **Déroulé concret :** flouter les photos de la table voisine, la vidéo
  du collègue, le direct du petit créateur du quartier ; émettre en
  permanence dans un immeuble, une classe, un open space, jusqu'à ce que
  plus aucune image conforme n'y soit nette ; conflits d'escalier sur
  « qui floute qui », accusations croisées, représailles par émission
  réciproque. Le spam BLE montre que ce registre — nuisance de proximité
  par annonce forgée, pour le plaisir de l'effet visible — est celui qui
  se diffuse le premier et le plus largement [S1][S2][S3].
- **Qui est lésé :** voisins, collègues, petits créateurs, familles.
- **Ampleur :** faible par incident, élevée en volume ; c'est elle qui
  façonnera la réputation publique du protocole bien avant les scénarios
  graves.
- **Détectabilité :** effet visible, auteur rarement attribuable ;
  la répétition au même endroit finit par désigner un suspect, parfois
  à tort (voir 4.14, émetteur planté).
- **Réversibilité :** l'effet cesse avec l'émission ; les images et les
  relations abîmées, moins vite.

---

## 5. Interactions entre abus : là où le tout dépasse la somme

Quatre enchaînements méritent d'être vus comme des systèmes, pas comme
des incidents isolés.

1. **Abus → réaction → capture.** Un déni visuel spectaculaire (4.1) ou
   une suppression de preuve médiatisée (4.4) produit une demande
   politique de « responsabilisation des émetteurs », qui produit le
   registre (4.18), qui détruit la protection des personnes légitimes
   et rend le marquage (4.14) institutionnel. Le pire résultat pour le
   projet n'est pas qu'on abuse de PERIMETER ; c'est qu'on le « corrige »
   en identifiant ceux qui refusent.
2. **Abus → non-honneur → fausse sécurité.** Plus le déni visuel coûte
   cher aux détenteurs de caméras, plus ils cessent d'honorer ou honorent
   en façade (4.7, 4.15) ; plus l'honneur devient incertain, plus les
   personnes qui s'y fient sont exposées (4.17) ; plus un incident
   d'exposition est médiatisé, plus l'adoption recule — y compris dans
   les lieux où elle protégeait vraiment.
3. **Asymétrie institutionnelle auto-renforcée.** L'institution qui
   plante des balises et conserve ses propres caméras (4.6) obtient un
   avantage documentaire ; cet avantage rend la documentation citoyenne
   plus nécessaire et plus difficile ; la rareté des images citoyennes
   renforce le récit officiel ; le récit officiel justifie de nouvelles
   balises « pour la vie privée de nos agents ». Sans contre-pouvoir
   (presse équipée d'appareils qui n'honorent pas, droit effectif de
   filmer [S8][S9]), la boucle se referme.
4. **Protection des uns, exposition des autres, dans la même scène.**
   Le mode scène ne peut pas flouter la victime sans flouter l'agresseur,
   ni le manifestant sans l'agent, ni le mineur sans l'adulte qui le
   maltraite. Toute évaluation d'un déploiement qui ne compte que les
   personnes protégées, sans compter les preuves et les redevabilités
   perdues dans la même image, est une comptabilité truquée — dans un
   sens ou dans l'autre.

## 6. Ce qui n'est pas un abus — et pourquoi il faut le défendre aussi

Pour que cette cartographie ne devienne pas un réquisitoire contre le
refus lui-même, trois usages doivent être explicitement protégés dans le
discours du projet :

- **Le refus sincère qui coûte une image aux autres.** Une personne qui
  ne veut pas être filmée à un mariage, dans une salle de sport, dans un
  lieu de culte, et dont le signal floute la scène, exerce exactement ce
  que le protocole promet. Le coût pour les consentants est réel (§4.1
  le décrit quand l'intention est hostile) ; il ne devient un abus que
  par l'intention de nuire, la répétition ciblée ou l'extorsion — pas
  par le seul fait de refuser.
- **La protection collective de fait.** Qu'un seul signal protège aussi
  les enfants, les personnes sans téléphone et celles qui ignorent le
  protocole est, côté protection, une propriété et non un défaut : en
  manifestation, en foyer, en salle d'attente, c'est souvent la personne
  la moins exposée qui peut émettre pour toutes.
- **Le refus des puissants filmés dans l'exercice de leurs fonctions
  n'est pas symétrique du refus des faibles.** Le droit français traite
  déjà différemment l'image d'un agent en intervention publique et celle
  d'un particulier [S8][S9]. Un protocole qui ne distingue pas les deux
  — et le mode scène, par design, ne le peut pas — doit au moins nommer
  cette asymétrie au lieu de prétendre à une neutralité qu'il n'a pas.

## 7. Questions que cette cartographie laisse ouvertes

Cette mission cartographie ; elle ne conçoit pas les réponses. Les
questions suivantes sont celles que les scénarios ci-dessus rendent
inévitables pour la suite du travail, énoncées sans les trancher :

1. Le drapeau `no-retain` — empêcher la preuve d'exister — doit-il avoir
   le même statut que `no-face`, alors qu'il porte l'essentiel de la
   gravité des scénarios 4.3, 4.4 et 4.11 ?
2. L'honneur doit-il être zoné par défaut (lieux et contextes où le flou
   est une fonctionnalité) plutôt que généralisé aux appareils grand
   public, où le déni visuel et le harcèlement dominent (4.1, 4.8, 4.20) ?
3. Que vaut un indicateur « protection active » qui rend l'abus visible
   sans rendre l'auteur attribuable — dissuasion, ou simple constat
   d'impuissance pour la personne lésée ?
4. Comment un lieu prouve-t-il qu'il honore vraiment, y compris la
   non-rétention du brut, sans créer la journalisation qui marquerait
   les émetteurs (4.7 contre 4.18) ?
5. Quelles exceptions d'accessibilité et de sécurité (4.11, 4.12)
   peuvent exister sans devenir un passe-droit « je n'honore jamais »
   déguisé ?
6. Quelle friction à l'émission (durée, contexte, renouvellement)
   empêcherait l'inflation du signal (4.15) sans exiger de justification
   du refus ?
7. Le discours public du projet nomme-t-il les abus des §4.4 et 4.6 —
   suppression de preuves, asymétrie institutionnelle — avec la même
   netteté que les bénéfices, avant qu'un tiers ne les nomme contre lui ?

## 8. Conclusion

« Les gens peuvent abuser du truc » : oui, et de plus de façons que la
seule farce du mariage flouté. Le mode scène donne à quiconque — farceur,
harceleur, concurrent, agresseur, institution, État — un veto visuel
anonyme, gratuit et non attribuable sur les caméras qui acceptent de
l'honorer, avec la possibilité d'empêcher la rétention elle-même. Les
abus les plus probables sont ordinaires (déni visuel, nuisance,
harcèlement) ; les plus graves touchent à la preuve, au journalisme et
à l'asymétrie de vision entre institutions et citoyens. Aucun de ces
abus n'exige de casser le protocole : ils l'utilisent comme spécifié,
ce qui interdit de les traiter comme des bugs.

En face, les bornes sont réelles et doivent être dites avec la même
force : seuls les appareils et lieux qui choisissent d'honorer sont
affectés ; la portée est courte, l'effet temporaire ; le flou n'est pas
l'invisibilité ; les criminels ont déjà des masques ; et le statu quo —
filmer des tiers sans consentement, avec des lunettes d'apparence
ordinaire — est lui-même documenté comme abusif. PERIMETER ne choisit
pas entre un monde avec abus et un monde sans ; il déplace le pouvoir
de décider qui est visible, des détenteurs de caméras vers les personnes
filmées, en acceptant que ce pouvoir soit, comme tout pouvoir,
détournable.

La question pour le projet n'est donc pas « comment empêcher tout
abus » — impossible sans identifier les émetteurs, donc sans détruire
le principe — mais : **quels abus accepte-t-on, lesquels borne-t-on par
le zonage, les drapeaux et l'honnêteté du discours, et lesquels
refuse-t-on de faciliter même au prix de l'adoption ?** Cette
cartographie est la matière de cette décision. Elle ne la remplace pas.

---

## Sources

Contexte interne : `../DECISION-SEMANTIQUE.md` et
`../../../security/ATTACK-PASS-2026-12-14.md` (lus intégralement pour
cette mission). Sources externes consultées le 2026-12-14 ; les URL sont
celles retournées par la recherche, reproduites telles quelles.

- **[S1]** Rauf, Martinez, Mohsen — *Quantifying the Impact of Stealthy
  BLE Spam & Flooding Attacks on IoT Environments* (arXiv) :
  https://arxiv.org/pdf/2606.21016
- **[S2]** Martinez, Rauf, Mohsen — *Bluetooth Low Energy in the
  Crosshairs: An Open Advertising-Layer Dataset and Lessons Learned from
  Spam Attack Analysis* (arXiv) : https://arxiv.org/html/2612.15408v1
- **[S3]** TechCrunch — *Hacking device Flipper Zero can spam nearby
  iPhones with Bluetooth pop-ups* (2023) :
  https://techcrunch.com/2023/09/05/flipper-zero-hacking-iphone-flood-popups/
- **[S4]** Washington Journal of Law, Technology & Arts — *#iStalk*
  (AirTags et traque, rapports policiers, homicides) :
  https://wjlta.com/tag/istalk/
- **[S5]** *Hughes et al. v. Apple Inc.*, ordonnance du 15 mars 2024
  (N.D. Cal., 38 plaignants alléguant une traque par AirTag) :
  https://business.cch.com/plsd/HughesvAppleInc3-15-24.pdf
- **[S6]** Gizmodo — *'Do Not Track,' the Privacy Tool Used by Millions
  of People, Doesn't Do Anything* :
  https://gizmodo.com/do-not-track-the-privacy-tool-used-by-millions-of-peop-1828868324
- **[S7]** Freedom Forum — *Heckler's Veto: Definition, Examples and
  More* : https://www.freedomforum.org/hecklers-veto/
- **[S8]** Ligue des droits de l'Homme / Observatoire parisien des
  libertés publiques — *Point droit : filmer les forces de l'ordre*
  (circulaire du 23 décembre 2008, liberté de l'information) :
  https://www.ldh-france.org/wp-content/uploads/2019/04/Point-Droit-Filmer-les-FDO-et-diffusion-enregistrement.pdf
- **[S9]** Espace Avocats — *Peut-on filmer la police en France ?*
  (censure constitutionnelle de 2021, droit à l'image des agents) :
  https://espace-avocats.fr/2026/06/07/peut-on-filmer-la-police-en-france/
- **[S10]** Australian Institute of Criminology — *How do police use
  CCTV footage in criminal investigations?* (Trends & issues n° 575) :
  https://www.aic.gov.au/sites/default/files/2020-05/ti575_how_do_police_use_cctv_footage_in_criminal_investigations.pdf
- **[S11]** Council on Criminal Justice — *Body-Worn Cameras: Assessing
  the Evidence* :
  https://policing.counciloncj.org/assessing-the-evidence/x-body-worn-cameras
- **[S12]** Journal du Net — *Opt-out IA : la règle que Bruxelles n'a pas
  finie, quatre labs l'ont écrite en une ligne* (robots.txt comme
  préférence déclarative, sans vérification) :
  https://www.journaldunet.com/intelligence-artificielle/1557615-opt-out-ia-la-regle-que-bruxelles-n-a-pas-finie-quatre-labs-l-ont-ecrite-en-une-ligne/
- **[S13]** Tech Xplore / Université de Glasgow — *Smart glasses aren't
  doing enough to preserve privacy* (LED d'enregistrement mal comprise
  et contournée) : https://techxplore.com/news/2026-11-smart-glasses-privacy.pdf
- **[S14]** MediaNama — *Meta tightens AI glasses security as questions
  over bystander privacy persist* :
  https://www.medianama.com/2026/07/223-meta-tightens-ai-glasses-security-questions-bystander-privacy-persist/
- **[S15]** Jardine, Lindner, Owenson — *The potential harms of the Tor
  anonymity network cluster disproportionately in free countries*
  (PNAS, 2020) : https://www.pnas.org/doi/10.1073/pnas.2011893117
- **[S16]** W3CAM — *Législation vidéoprotection 2026 : CNIL, RGPD et
  préfecture* (code de la sécurité intérieure, autorisation préfectorale,
  conservation) : https://www.w3cam.fr/content/42-legislation-videoprotection
- **[S17]** *Dataveillance inhibits legitimate communication: causal
  evidence for chilling effects* (Journal of Communication, Oxford
  Academic) : https://academic.oup.com/joc/article/76/4/277/8667253?s

*Note d'honnêteté sur les sources :* [S9] et [S16] sont des synthèses
pratiques, pas des sources primaires de droit ; elles sont utilisées pour
l'état général du cadre (droit de filmer, censure de 2021, régime de
vidéoprotection), pas pour des conclusions juridiques fines, qui
exigeraient un avis d'avocat. Aucune source ne mesure l'abus de PERIMETER
lui-même : adoption zéro, aucun pilote — les probabilités du §3 sont des
jugements argumentés à partir des analogues du §2, pas des fréquences
observées.
