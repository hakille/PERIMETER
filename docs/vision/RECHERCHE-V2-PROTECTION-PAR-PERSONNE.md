# RECHERCHE — Protection par personne (sémantique v2+) sans identifier personne

**Date :** 2026-12-14
**Statut : RECHERCHE OUVERTE. Ni spec, ni promesse, ni date.**
Ce document ne modifie ni la sémantique v1 (mode scène,
[`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md)), ni `SPEC.md`,
ni `SPEC-V2.md`, ni aucun format de fil. Le champ `pairing` des
reçus vaut `"scene"` en v1 et toute autre valeur est rejetée par
les parseurs de référence ; rien ici ne change cela.
**Origine :** issue de recherche « per-person protection (v2+)
without identifying anyone » (préparée localement dans
`contributeurs/issues/14-spec-v2-per-person-research.md`, non créée
sur GitHub à la date de rédaction). Ce document en est la note de
recherche demandée ; il ne vaut ni envoi ni publication.

> **En une phrase :** flouter seulement la personne qui signale
> exige d'associer un signal radio éphémère à un visage précis —
> c'est-à-dire de créer, au moins un instant, exactement la donnée
> que PERIMETER promet de ne jamais créer. Aucun mécanisme connu
> aujourd'hui ne fait cette association de façon à la fois fiable
> en foule, non identifiante, non traçable entre rotations et
> disponible sur le matériel réel. Ce document passe les candidats
> en revue, dit pourquoi chacun casse ou tient, et fixe les
> critères d'évidence à remplir avant que le sujet puisse passer
> de « recherche » à « spec ».

**État honnête du projet (rappel, 2026-12-14) :** adoption zéro,
aucun pilote, aucun test BLE/GATT entre deux appareils réels,
aucun APK, liaisons UniFFI générées mais non compilées côté natif.
Tout ce qui suit est donc une analyse de mécanismes et de
littérature, pas un résultat mesuré par ce projet. Aucun chiffre
de précision ci-dessous n'a été mesuré par PERIMETER ; les ordres
de grandeur cités viennent des sources en fin de document et
devront être re-mesurés avant tout usage normatif.

---

## 1. Le problème d'appariement, posé proprement

Un capteur qui honore PERIMETER observe deux mondes qui ne se
parlent pas :

- **Côté radio :** une annonce BLE de 10 octets (drapeaux,
  `expires_at`, `ephemeral_id` 32 bits, rotation 15 min) et,
  éventuellement, un signal complet lu par GATT. Elle dit :
  « *quelqu'un* à portée refuse d'être capté ». Elle ne dit ni
  où exactement, ni dans quelle direction, ni combien de
  personnes signalent (plusieurs annonces peuvent venir d'une
  même personne ou de plusieurs).
- **Côté image :** un ensemble de régions de visages détectées
  localement, sans nom. Le détecteur peut rater un visage
  (profil, masque, petit, mal éclairé) ; « tous les visages
  détectés » n'est déjà pas « tous les visages ».

La protection par personne demande une fonction d'appariement :

```text
(signaux entendus, régions détectées, contexte) -> sous-ensemble de régions à protéger
```

avec quatre contraintes simultanées, qui sont les lignes rouges
du projet :

1. **Non-identification.** L'appariement ne doit créer aucune
   donnée qui désigne une personne : ni nom, ni gabarit facial,
   ni identifiant stable, ni trajectoire conservée. Or toute
   association signal↔visage, même éphémère et locale, *est* une
   désignation pendant sa durée de vie. La question de recherche
   n'est donc pas « comment identifier sans le dire », mais :
   existe-t-il une association dont la durée, la portée et
   l'auditabilité la rendent acceptable au regard de
   `no-identify` — et qui le décide, avec quelles preuves ?
2. **Pas d'identifiant stable.** Tout ce qui est présenté tourne
   en 15 minutes (MAC, `ephemeral_id`, `subject`, clé de fenêtre).
   Un mécanisme qui exige un enrôlement, un compte ou une clé
   longue durée présentée au capteur est hors périmètre.
3. **L'erreur doit aller dans le sens protecteur.** En mode
   scène, l'erreur typique est le sur-floutage (coût d'usage).
   En mode par personne, l'erreur typique devient la **fuite** :
   flouter la mauvaise personne laisse la bonne nette. Un
   mécanisme dont le taux de fuite n'est pas mesuré, borné et
   très faible est pire que le mode scène, pas meilleur.
4. **Repli obligatoire.** Dès que l'association est incertaine
   (foule, signaux multiples, mesure dégradée), le comportement
   conforme doit redevenir le mode scène — ou ne pas enregistrer.
   Un mode par personne qui « devine » est non conforme par
   construction.

Deux difficultés structurelles, indépendantes de la technologie :

- **Le téléphone n'est pas le visage.** Le signal vient d'un
  appareil (poche, sac, main, table) décalé du visage de
  quelques dizaines de centimètres à plus d'un mètre, parfois
  porté par quelqu'un d'autre, parfois posé. Toute localisation
  radio localise l'appareil, pas la personne ; l'écart
  appareil↔visage est du même ordre que l'écart entre deux
  personnes proches.
- **La foule rend l'association combinatoire.** Avec *n* signaux
  et *m* visages, il faut résoudre une affectation sous
  incertitude de mesure. Quand les intervalles de confiance se
  recouvrent — le cas normal dès que des personnes se tiennent à
  moins d'un mètre les unes des autres — il n'existe pas
  d'affectation unique honnête ; il ne reste que le repli scène.

## 2. Critères d'évaluation (appliqués à chaque candidat)

Chaque approche du §3 est jugée sur les mêmes axes :

- **Donnée créée :** qu'est-ce qui existe, où, combien de temps,
  qui peut le lire ou le réquisitionner ?
- **Foule :** comportement à 2, 5, 20 personnes, signaux
  multiples, personnes sans signal mélangées.
- **Abus :** usurpation (signaler pour autrui / faire flouter
  autrui), relais (rejouer le signal d'un autre ailleurs),
  coercition (forcer quelqu'un à s'apparier ou à se désapparier),
  suivi entre rotations, identification par élimination.
- **Latence :** temps entre l'arrivée dans le champ et la
  protection effective, images intermédiaires incluses.
- **Matériel :** disponibilité réelle sur téléphones, lunettes,
  badges — pas seulement dans une norme.
- **Mode d'échec :** fuite (mauvaise personne nette) ou
  sur-floutage (scène protégée) ? Le second est acceptable, le
  premier doit être quasi impossible et mesuré.

## 3. Approches candidates

### 3.1 Proximité RSSI (force du signal BLE)

**Mécanisme.** Estimer une distance depuis la puissance reçue,
associer le signal au visage le plus proche du capteur, ou
pondérer par distance estimée.

**Pourquoi ça casse.** Le RSSI en intérieur varie de plusieurs
dB à position fixe (multitrajet, orientation du téléphone,
corps humain entre l'antenne et le capteur, poche vs main).
L'erreur de distance résultante est de l'ordre du mètre ou plus
— plus grande que l'écart entre deux personnes côte à côte.
Deux personnes à distances voisines sont indiscernables ; une
personne proche avec un téléphone en poche peut paraître plus
loin qu'une personne éloignée téléphone à la main. En foule,
l'affectation devient un tirage. De plus, mesurer et conserver
des séries RSSI par `ephemeral_id` crée une donnée de présence
fine, exactement ce que le mode scène évite.

**Verdict : rejeté comme mécanisme d'appariement.** Le RSSI peut
tout au plus servir d'indice grossier de présence (déjà le rôle
de l'annonce en v1). Aucune amélioration d'algorithme ne corrige
une grandeur physique qui ne contient pas l'information.

### 3.2 Direction d'arrivée BLE (AoA/AoD, Bluetooth 5.1+)

**Mécanisme.** Le capteur, équipé d'un réseau d'antennes, mesure
l'angle d'arrivée de l'annonce (AoA) grâce à l'extension à
tonalité constante (CTE) ; ou l'émetteur réseau permet au
récepteur de calculer l'angle de départ (AoD). On associe le
signal au visage situé dans le cône angulaire mesuré.

**Ce qui tient.** C'est une vraie mesure géométrique, pas une
heuristique : la norme existe depuis Bluetooth 5.1. La
littérature expérimentale rapporte une localisation
sous-métrique dans des conditions favorables, avec des limites
sévères : secteur angulaire restreint, précision centimétrique
difficile, sensibilité au multitrajet — et une vulnérabilité
démontrée à la falsification de l'angle mesuré par un émetteur
malveillant qui altère la structure du paquet [1].

**Pourquoi ça ne suffit pas.** (a) Il faut un réseau d'antennes
calibré côté capteur : les téléphones et lunettes grand public
n'exposent pas l'AoA BLE aux applications ; c'est un matériel de
localisateur fixe, pas de caméra portée. (b) Un angle seul donne
un cône, pas une personne : deux visages alignés dans le cône
sont indiscernables sans distance fiable. (c) L'angle mesuré est
celui du téléphone, pas du visage (§1). (d) La falsification
d'angle [1] permet à un tiers de faire pointer l'association
ailleurs — donc de créer une fuite ciblée.

**Verdict : conditionnel, matériel absent.** À réévaluer si des
capteurs grand public exposent un AoA calibré ; même alors, il
faudrait le combiner à une distance et prouver le taux de fuite
en foule. Ne pas en faire une promesse.

### 3.3 Télémétrie UWB (IEEE 802.15.4z) et Wi-Fi RTT (802.11mc/az)

**Mécanisme.** Mesurer un temps de vol radio : UWB (impulsions
très courtes, précision rapportée de l'ordre de la dizaine de
centimètres en visée directe, plus un vecteur de direction sur
les téléphones équipés d'un réseau d'antennes) ou Wi-Fi RTT/FTM
(précision rapportée de 1–2 m avec des points d'accès coopérants
[2]). Associer le signal au visage dont la position image
correspond à la distance/direction mesurée.

**Ce qui tient.** L'UWB est la seule radio grand public dont la
précision est du même ordre que l'écart entre personnes. La
norme 802.15.4z prévoit une séquence d'horodatage brouillée (STS)
qui protège la mesure contre certaines falsifications. Des API
existent côté téléphone (Nearby Interaction sur iOS, API UWB sur
Android).

**Pourquoi ça ne suffit pas.** (a) **Disponibilité inégale :**
l'UWB équipe surtout les téléphones haut de gamme, pas les
badges à ~2 €, pas toutes les lunettes, et l'accès applicatif
est encadré par les plateformes (permissions de localisation,
sessions par pair). Un protocole qui ne protège que les
téléphones premium crée deux classes de personnes. (b) La mesure
exige une session active par pair (échanges de télémétrie), pas
une annonce passive : consommation, latence d'établissement, et
une interaction par capteur — on s'éloigne de « réglé une fois,
silencieux ». (c) Visée directe requise pour la précision
annoncée ; corps, sacs et murs dégradent. (d) Le Wi-Fi RTT, lui,
reste métrique [2] : insuffisant pour départager des personnes
proches, et dépend de points d'accès coopérants. (e) Même
parfaite, la télémétrie localise le téléphone (§1) et crée une
donnée de position relative précise de la personne qui refuse —
à traiter comme une donnée identifiante pendant sa vie.

**Verdict : candidat de recherche le plus sérieux côté radio,
mais non déployable comme base unique.** Une piste honnête serait
« UWB quand disponible + repli scène sinon », à condition de
prouver que le repli n'est pas le cas majoritaire déguisé et que
la donnée de position ne survit pas à la session.

### 3.4 Corrélation temporelle et suivi de trajectoires

**Mécanisme.** Observer quand un signal apparaît/disparaît et
quel visage entre/sort du champ au même instant ; suivre les
régions détectées image par image (tracking-by-detection) et
maintenir l'association.

**Pourquoi ça casse.** C'est de l'identification par le
comportement : la trajectoire d'une personne dans une scène est
une donnée personnelle, et la corrélation entrée/sortie désigne
précisément celle qui signale. En foule, les croisements de
trajectoires produisent des échanges d'identité silencieux —
donc des fuites. Le suivi exige de conserver un état par
personne pendant toute la présence, à l'opposé de « oublier
vite ». Enfin, un tiers peut déclencher des annonces
synchronisées avec ses propres mouvements pour voler
l'association.

**Verdict : rejeté.** Fragile, identifiante, et son mode
d'échec est la fuite silencieuse.

### 3.5 Appariement explicite et consenti (geste, code, contact)

**Mécanisme.** La personne se désigne elle-même, une fois par
rencontre ou par lieu : scanner un QR éphémère affiché par le
capteur, approcher son téléphone (NFC), taper un code court,
pointer son téléphone vers la caméra, ou valider sur son
téléphone « c'est moi, dans ce cadre » sur une vignette de la
scène. L'association naît d'un acte, pas d'une inférence.

**Ce qui tient.** C'est le seul mécanisme où l'association est
**consentie et vérifiable par la personne** : elle sait qu'elle
s'est désignée, pour quel capteur, et peut révoquer. Il ne
demande ni gabarit facial ni localisation précise ; un jeton
éphémère de session suffit. C'est le candidat principal retenu
par la décision v1 (§7 de `DECISION-SEMANTIQUE.md`).

**Pourquoi ça ne suffit pas (encore).** (a) Il casse « réglé une
fois, silencieux par défaut » : une interaction par rencontre
avec chaque caméra est irréaliste face à des lunettes de
passants ; il ne couvre bien que les lieux et les capteurs
coopérants identifiés. (b) La désignation doit lier le geste à
**une région d'image** sans montrer la scène à tout le monde :
afficher la vignette sur le téléphone de la personne expose les
autres personnes présentes à son appareil (problème symétrique).
(c) Coercition : un employeur ou un proche peut exiger
l'appariement — ou son absence. (d) Accessibilité : enfants,
personnes sans téléphone, personnes ne pouvant pas faire le
geste. (e) Rien de tout cela n'est conçu, prototypé ni testé
dans ce projet.

**Verdict : candidat principal pour les lieux coopérants,
pas une réponse générale.** À prototyper comme recherche, avec
le repli scène partout où le geste n'a pas eu lieu.

### 3.6 Preuve sans identité (cryptographie : engagements, preuves à divulgation nulle, enclave)

**Mécanisme.** Remplacer l'association par une preuve : le
téléphone prouve au capteur « je détiens un signal valide et je
suis la personne dans cette région » sans révéler d'identifiant
stable — par exemple engagement salé (déjà présent dans la
couche transparence, `SPEC-TRANSPARENCY.md`), preuve à
divulgation nulle de connaissance (ZK) sur un énoncé de
position, ou calcul confiné dans une enclave matérielle
(TEE/élément sécurisé) du capteur qui reçoit les mesures,
calcule l'association et ne rend que les régions à flouter,
avec attestation du code exécuté.

**Ce qui tient.** La cryptographie sait prouver la possession
d'un secret sans le révéler, et l'enclave sait confiner un
calcul. Ces briques répondent à « qui peut voir la donnée
d'association ? » : idéalement, personne, pas même l'opérateur
du capteur.

**Pourquoi ça ne suffit pas.** La cryptographie ne crée pas le
lien physique manquant : prouver « je suis dans cette région »
exige toujours une mesure (radio, optique, geste) qui établit
le fait à prouver — on retombe sur §3.1–3.5 pour l'entrée. Une
preuve ZK d'un énoncé faux ou mesuré de travers reste une
preuve valide d'un énoncé sans valeur. L'enclave, elle, déplace
la confiance vers le fabricant du capteur et son attestation :
qui audite le code confiné, que se passe-t-il sans enclave, et
comment la personne vérifie-t-elle l'attestation sans compte ni
serveur ? Enfin, ces briques ajoutent une complexité
d'implémentation et d'audit considérable à un protocole dont la
force est d'être minuscule.

**Verdict : brique de confinement utile *si* un mécanisme de
mesure tient un jour ; pas un mécanisme d'appariement à elle
seule.** Toute proposition « ZK/enclave » qui ne nomme pas sa
mesure d'entrée doit être rejetée comme incomplète.

### 3.7 Gabarit facial enrôlé (« reconnais-moi pour me flouter »)

**Mécanisme.** La personne enrôle son visage (localement ou chez
un tiers) pour que les capteurs la reconnaissent comme « à
protéger ».

**Pourquoi ça casse.** C'est une base de visages des personnes
qui refusent d'être captées : la négation du projet et une ligne
rouge explicite. Même « local », un gabarit présenté aux
capteurs est un identifiant biométrique stable, révocable
difficilement (on ne change pas de visage), et réutilisable hors
contexte. Les faux rejets exposent la personne ; les fausses
acceptations floutent autrui.

**Verdict : rejeté définitivement, pas seulement pour la v1.**

### 3.8 Marqueur coopératif visible ou optique

**Mécanisme.** L'appareil de la personne émet un signal optique
codé (LED infrarouge, motif affiché, lumière modulée) que la
caméra détecte dans l'image et associe à la région voisine.

**Ce qui tient.** L'association se fait dans le même référentiel
que l'image : pas de conversion radio→géométrie, latence faible,
matériel simple côté émetteur.

**Pourquoi ça ne suffit pas.** Le marqueur doit être visible par
la caméra, donc potentiellement par tous : il désigne la
personne qui refuse, à l'œil nu ou pour tout capteur, y compris
ceux qui n'honorent pas PERIMETER. Il suppose l'appareil tenu
visible et orienté, échoue en poche, et un tiers peut copier ou
rejouer le motif pour faire flouter quelqu'un d'autre. En foule,
plusieurs marqueurs se recouvrent.

**Verdict : rejeté comme mécanisme général** (désignation
publique contraire à l'esprit du protocole) ; éventuellement
étudiable pour des contextes fermés et consentis (plateau,
salle de classe équipée), étiqueté comme tel.

### 3.9 Inverser le problème : ne laisser nets que les consentants

**Mécanisme.** Flouter tout le monde par défaut et ne dé-flouter
que les personnes ayant explicitement consenti à être nettes
(appariement du consentement, symétrique de §3.5).

**Ce qui tient.** L'erreur redevient protectrice : rater un
consentement laisse un flou, pas une fuite. C'est, en fait, une
variante du mode scène avec exemption individuelle consentie.

**Pourquoi ça ne suffit pas.** Il déplace la charge sur les
consentants et suppose que tout capteur adopte le flou par
défaut — ce qui est un choix de fabricant, pas un protocole
d'opt-out. L'appariement du consentement a les mêmes difficultés
que §3.5, et désigner les consentants crée aussi une donnée par
personne.

**Verdict : bienvenu chez les fabricants, complémentaire ; ce
n'est pas la protection par personne de PERIMETER** et ne doit
pas être vendu comme telle.

### 3.10 Synthèse

| Approche | Donnée créée | Foule | Abus principal | Matériel réel | Verdict |
|---|---|---|---|---|---|
| RSSI (§3.1) | Séries de présence fines | Affectation aléatoire | Usurpation facile | Partout | **Rejeté** |
| AoA/AoD BLE (§3.2) | Angle par signal | Cônes qui se recouvrent | Angle falsifiable [1] | Réseaux d'antennes fixes, pas les caméras portées | Conditionnel, matériel absent |
| UWB (§3.3) | Position relative précise | Tenable si visée directe | Relais, session par pair | Haut de gamme seulement | Recherche sérieuse, base unique non déployable |
| Wi-Fi RTT (§3.3) | Distance métrique | Insuffisant [2] | Points d'accès coopérants requis | Fragmenté | Insuffisant seul |
| Temporel/trajectoires (§3.4) | Trajectoires par personne | Échanges d'identité | Vol d'association | Logiciel seul | **Rejeté** |
| Geste consenti (§3.5) | Association de session consentie | Une interaction par rencontre | Coercition, vignette exposant autrui | QR/NFC partout | **Candidat principal (lieux)** |
| Preuve/enclave (§3.6) | Confinée si bien faite | Dépend de la mesure d'entrée | Confiance fabricant | Enclaves inégales | Brique, pas un mécanisme |
| Gabarit facial (§3.7) | Biométrie stable | Faux rejets = fuites | Réutilisation hors contexte | Partout | **Rejeté définitivement** |
| Marqueur optique (§3.8) | Désignation visible | Recouvrements | Copie/rejeu du motif | Simple | Rejeté en général |
| Consentants nets (§3.9) | Association du consentement | Erreur protectrice | Charge déplacée | Choix fabricant | Complémentaire, autre sujet |

Aucune ligne ne coche toutes les cases. Les deux pistes qui
méritent de la recherche — geste consenti pour les lieux (§3.5)
et UWB avec repli scène (§3.3), éventuellement confinées par
enclave (§3.6) — couvrent des contextes différents et laissent
le cas général (lunettes d'un passant, foule, téléphones
ordinaires) sans réponse. C'est exactement pour cela que la v1
est le mode scène.

## 4. Ce qu'il faudrait prouver : critères recherche → spec

Le passage de cette note à un texte de spec v2+ exige **toutes**
les évidences suivantes, publiées et reproductibles. Tant qu'une
case est vide, la protection par personne reste de la recherche
et aucun texte public ne doit la promettre, la dater ou la
sous-entendre (« bientôt par personne » est interdit au même
titre que la promettre, `DECISION-SEMANTIQUE.md` §7).

1. **Mécanisme nommé, mesure d'entrée nommée.** Pas de « l'IA
   associera », pas de preuve cryptographique sans fait mesuré.
   Le mécanisme doit dire quelle grandeur physique ou quel acte
   crée le lien, et quelle donnée existe, où, combien de temps.
2. **Taux de fuite mesuré sur appareils réels**, pas simulé :
   proportion de scènes où la personne qui signale reste nette
   (mauvaise affectation, détection ratée, latence d'entrée),
   en foule (au moins : 2, 5 et 20 personnes, signaux multiples,
   personnes sans signal, téléphones en poche/sac/main, intérieur
   et extérieur). Le seuil acceptable doit être fixé **avant**
   la mesure, discuté publiquement, et comparé au taux de fuite
   du mode scène dans les mêmes scènes. Un mécanisme plus
   « précis » mais qui fuit plus que le mode scène est un échec.
3. **Évaluation adversariale publiée :** usurpation, relais,
   falsification de mesure, coercition, identification par
   élimination en petit groupe, suivi entre deux rotations de
   15 minutes, corrélation entre capteurs. Chaque attaque doit
   avoir un résultat mesuré ou une impossibilité argumentée —
   pas une phrase rassurante.
4. **Non-identification démontrée, pas affirmée :** aucune
   donnée conservée au-delà de la session, aucun identifiant
   stable présenté, aucune trajectoire, aucun compte exact de
   personnes protégées exposé ; et une analyse de ce qu'un
   opérateur de capteur malveillant peut quand même apprendre.
5. **Repli scène obligatoire et testé :** incertitude, foule
   dense, mesure dégradée, matériel absent ⇒ mode scène ou pas
   d'enregistrement. Le repli doit être le comportement par
   défaut du code de référence, pas une option.
6. **Disponibilité matérielle honnête :** sur quels téléphones,
   lunettes et badges réels le mécanisme fonctionne-t-il, avec
   quelles permissions plateforme ? Que se passe-t-il pour les
   personnes sans ce matériel (enfants, badge simple, téléphone
   d'entrée de gamme) ? Une protection réservée au haut de gamme
   doit être dite comme telle et pesée éthiquement.
7. **Accessibilité et consentement :** le mécanisme doit
   fonctionner sans geste impossible pour certaines personnes,
   sans compte, et résister à la coercition (employeur, école,
   proche) au moins aussi bien que le mode scène.
8. **Auditabilité :** code de référence ouvert, vecteurs de test,
   protocole de mesure reproductible par un tiers, et revue
   indépendante (sécurité + vie privée) avant toute promesse.
9. **Nouvelle décision écrite et datée** remplaçant explicitement
   `DECISION-SEMANTIQUE.md`, avec le vocabulaire public mis à
   jour partout en même temps (README, specs, reçus : le champ
   `pairing` ne changerait que là, avec rupture assumée et
   documentée comme celle du durcissement du 2026-12-14).

## 5. Une expérience qui pourrait réfuter la piste principale

Pour que la recherche avance sans promesse, voici le plus petit
test capable de **réfuter** la piste « geste consenti en lieu
coopérant » (§3.5), à mener avant tout code de spec :

- **Dispositif :** un lieu simulé (une caméra fixe coopérante),
  5 volontaires consentants, dont 1 à 3 signalent ; appariement
  par QR éphémère affiché par la caméra puis validation sur le
  téléphone de la personne. Aucune donnée personnelle conservée ;
  sujets fictifs dans les journaux.
- **Mesures :** temps d'appariement par personne, taux d'échec
  d'appariement, fuites (personne signalante nette) et
  sur-floutages, comportement quand une deuxième personne
  signalante entre sans s'apparier (le repli scène doit se
  déclencher), et ce que la vignette de validation expose des
  autres personnes.
- **Critère de réfutation, fixé à l'avance :** si l'appariement
  prend plus de quelques secondes par personne, échoue dans plus
  d'une minorité significative des essais, ou si le repli scène
  ne se déclenche pas de façon fiable à l'entrée d'une personne
  non appariée, la piste est abandonnée ou restreinte — et le
  résultat négatif est publié dans ce document.

Le même protocole, adapté, servirait à mesurer la piste UWB
(§3.3) si du matériel réel devient disponible : mêmes scènes,
même taux de fuite, comparaison directe au mode scène.

## 6. Ce que cette note ne change pas

- La sémantique v1 reste le mode scène ; c'est la seule promesse
  autorisée, dans tous les textes, démos et reçus (`pairing:
  "scene"`).
- Aucun format de fil ne change : annonce 10 octets, GATT
  770 octets, rotation 15 minutes, `allow` authentifié de scène
  entière (SPEC.md §5) — l'exemption `allow` ne dé-floute jamais
  une personne désignée, en v1 comme dans cette recherche.
- Aucune date, aucun « bientôt », aucune feuille de route
  calendaire pour la v2+. La recherche avance quand des preuves
  arrivent, pas quand un calendrier l'exige.
- Les approches rejetées (§3.1, §3.4, §3.7, §3.8 en général) ne
  doivent pas réapparaître sous un autre nom dans une démo ou un
  discours commercial sans répondre aux raisons du rejet.

## Sources

Internes : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md)
(décision v1 et conditions v2+ §7), [`SPEC.md`](../specs/SPEC.md)
§5/§7.1, [`SPEC-V2.md`](../specs/SPEC-V2.md) §2,
[`SPEC-GATT.md`](../specs/SPEC-GATT.md),
[`SPEC-TRANSPARENCY.md`](../specs/SPEC-TRANSPARENCY.md),
[`SECURITY.md`](../../SECURITY.md) (modèle de menaces),
`spec-hardening/THREAT-MODEL.md` et `spec-hardening/SPEC-ISSUES.md`
(I-01) dans l'arbre local.

Externes (ordres de grandeur et limites, à re-mesurer avant tout
usage normatif) :

[1] « Dead on Arrival: An Empirical Study of the Bluetooth 5.1
Positioning System » — évaluation expérimentale de l'AoA
Bluetooth 5.1 : détection angulaire limitée à un secteur
restreint, localisation sous-métrique possible, précision
centimétrique difficile, et falsification de l'angle mesuré par
altération du paquet. http://arxiv.org/pdf/1909.08063

[2] « Indoor Localization Using Uncooperative Wi-Fi Access
Points » (Sensors, 2022) — le Wi-Fi RTT/FTM coopérant
(IEEE 802.11mc) atteint typiquement 1–2 m ; la pénétration des
points d'accès compatibles est lente, et les variantes sans
coopération sont moins précises.
https://pmc.ncbi.nlm.nih.gov/articles/PMC9026139/

Les affirmations sur l'UWB (IEEE 802.15.4z, STS, précision de
l'ordre de la dizaine de centimètres en visée directe,
disponibilité surtout haut de gamme, API Nearby Interaction /
Android UWB) et sur le Bluetooth direction finding (CTE, AoA/AoD
depuis Bluetooth 5.1) décrivent l'état des normes et des
plateformes à la date de rédaction ; elles devront être
sourcées et re-vérifiées au moment de toute proposition de spec,
conformément au critère 8 du §4.

---

## English summary

**Research note, not a spec, not a promise, no date.** v1
semantics remain scene mode (`DECISION-SEMANTIQUE.md`): a valid
signal protects the whole scene, receipts carry
`pairing: "scene"`, and per-person protection is semantics v2+
research only.

Per-person blurring requires matching an ephemeral radio signal
to one detected face — creating, at least briefly, exactly the
data PERIMETER promises never to create. The phone is not the
face, crowds make assignment combinatorial, and the typical
error flips from over-blurring (scene mode) to leakage (the
signalling person left sharp). Candidate mechanisms are reviewed
against data created, crowd behaviour, abuse (spoofing, relay,
coercion, tracking across 15-minute rotations), latency, real
hardware availability, and failure mode. Rejected: RSSI
proximity, timing/trajectory correlation, enrolled face
templates (definitively), and visible optical markers in
general. Conditional: Bluetooth AoA/AoD (antenna arrays absent
from consumer cameras; measured angle can be falsified [1]),
UWB ranging (the only consumer radio with person-scale
precision, but high-end-only, session-based, and it locates the
phone), Wi-Fi RTT (metre-level [2], insufficient alone),
zero-knowledge/enclave confinement (a container, not a
measurement). The main candidate is explicit consented pairing
(gesture/QR/NFC) in cooperating venues — consented and
revocable, but an interaction per encounter and undesigned,
unprototyped, untested here. Blurring everyone except
consenters is a manufacturer choice, complementary, not
PERIMETER per-person protection.

Before any v2+ spec text could claim per-person protection, all
of the following must be published and reproducible: a named
mechanism with a named physical measurement; leakage rate
measured on real devices in crowds against a pre-registered
threshold and against scene mode; adversarial evaluation;
demonstrated non-identification and non-retention; mandatory,
tested fallback to scene mode on uncertainty; honest hardware
availability including people without that hardware;
accessibility and coercion resistance; open reference code,
test vectors and independent review; and a new dated decision
superseding the scene-mode decision. A small falsifiable
experiment for the consented-pairing track is proposed. Until
then, any sentence implying that only the signalling person's
face is blurred is false for v1 and must be rewritten.
