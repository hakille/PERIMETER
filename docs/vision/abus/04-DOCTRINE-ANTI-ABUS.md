# DOCTRINE ANTI-ABUS — position du projet PERIMETER

> **Document de référence, décidé le 2026-12-14** par le
> coordinateur-chef du projet, à la demande d'Amadou : « des fois
> ça peut être abusif, les gens peuvent abuser du truc ». Il
> tranche la position du projet après recherche. Il est cohérent
> avec [`../DECISION-SEMANTIQUE.md`](../DECISION-SEMANTIQUE.md)
> (mode scène v1) et le modèle de menaces
> (`security/ATTACK-PASS-2026-12-14.md`). En cas de contradiction
> future, ce document et la décision sémantique priment sur les
> notes de recherche du dossier `abus/`.
>
> Base de la réflexion, dans ce dossier :
> [`01-CARTOGRAPHIE-ABUS.md`](01-CARTOGRAPHIE-ABUS.md) (20
> scénarios classés), [`02-ETAT-DE-LART.md`](02-ETAT-DE-LART.md)
> (robots.txt, DNT, GPC, droit français, littérature),
> [`03-PARADES.md`](03-PARADES.md) (chaque mécanisme jugé).
> Aucun adoptant, aucun pilote, aucun avis juridique : cette
> doctrine est une position de conception, pas une preuve terrain.

## 1. Le fait, dit sans adoucir

Le mode scène est, par construction, un **veto visuel anonyme,
gratuit et non attribuable** : une personne qui émet un signal
fait flouter tous les visages détectés par les caméras qui
choisissent d'honorer, y compris ceux de personnes consentantes,
et `no-retain` peut empêcher une preuve d'exister. Ce n'est pas
un bug. C'est le prix exact d'un refus qui n'identifie personne.
Toute parade qui distinguerait un refus légitime d'un refus
abusif devrait juger **qui émet ou pourquoi** — donc identifier
les refusers, ou créer une autorité qui décide. PERIMETER refuse
les deux. La doctrine borne donc l'**effet** (portée, durée,
réversibilité, déclaration), jamais l'**émetteur**.

Trois peurs sont en revanche déflatées honnêtement : un
téléphone ne floute pas « 10 000 personnes » sans levier sur la
caméra-goulot ou amplification ; le flou n'est pas
l'invisibilité (corps, contexte, voix restent) ; et seules les
caméras qui **choisissent** d'honorer sont concernées — PERIMETER
est une demande, jamais une contrainte, jamais un brouilleur.

## 2. Les abus les plus sérieux, assumés en face

Classés gravité × probabilité conditionnelle à l'adoption
(détail : `01-CARTOGRAPHIE-ABUS.md`) :

1. **Suppression de preuves / entrave au journalisme et à la
   documentation d'abus** (G5×P4). Le flou protège l'agresseur
   avec la victime, l'agent avec l'interpellé. PERIMETER
   introduirait par la technique un floutage que le droit
   français a refusé d'imposer. Irréversible : le flou précède
   le stockage.
2. **Déni visuel d'événement + effet d'aubaine** (G4×P5).
   Mariage, concert, direct ruinés par un émetteur près de la
   caméra qui compte. L'abus le plus probable dès l'adoption
   grand public, sur le modèle documenté du spam Bluetooth.
3. **Abus d'État ou d'entreprise** (G5×P3). Balises plantées,
   émission imposée aux salariés, condition d'accès : asymétrie
   parfaite — leurs caméras n'honorent pas, les vôtres floutent.
4. **Dissimulation d'infraction préparée** (G5×P3) et **abus
   par les lieux** (G5×P3 : privacy-washing, honneur sélectif
   couvrant les abus internes) — ce dernier directement lié à
   notre stratégie « les lieux d'abord », donc à surveiller par
   nous-mêmes en premier.
5. **Harcèlement ciblé et balises plantées / relais / botnet
   BLE** (G4×P4) : l'abus interpersonnel arrive toujours en
   premier, comme avec les traqueurs.

Un refus sincère qui coûte une photo à quelqu'un n'est **pas**
un abus : c'est le fonctionnement. La doctrine distingue abus
du protocole, abus de l'adoption et désagrément légitime, et ne
traite que les deux premiers.

## 3. Ce que le protocole garantit

1. **Protéger est gratuit, anonyme et individuel.** Aucun
   compte, aucune identité, aucun quorum, aucun coût d'émission
   conditionnant le flou de base. Une seule personne suffit —
   c'est le point, pas le défaut.
2. **Aucune identification des émetteurs, jamais.** Pas de
   registre, pas de liste de blocage, pas de réputation, pas de
   pseudonyme persistant. Le remède qui tue le patient est
   refusé par avance.
3. **Graduation par drapeau et par usage.** Le flou réversible
   (`no-face`) n'a pas le même statut que `no-retain`, qui
   détruit de la preuve potentielle ; `no-identify` est absolu.
   Les reçus disent quel drapeau a été honoré, pas un vague
   « protégé ».
4. **Transparence de l'honneur.** Une caméra qui honore le
   déclare : indicateur visible sobre, reçu attribuable,
   politique de lieu signée et publique. Le non-honneur légitime
   (sécurité, justice, médecine, information) se **déclare**,
   il ne se cache pas — c'est lui, et non un interrupteur
   d'urgence, qui couvre les cas légitimes.
5. **Bornes d'effet.** Portée courte visée, rotation 15 min,
   durée de vie maximale 1 h, expiration et révocation par le
   silence, quarantaine de tampon et hystérésis de sortie,
   rate-limit capteur qui ne refuse que lectures et exemptions,
   **jamais** la protection.
6. **`allow` authentifié et minimal.** L'exemption exige une
   signature de clé de lieu vérifiée (fail-safe sinon), portée
   minimale, geste explicite, scopes opaques. Dé-protéger peut
   coûter une preuve ; protéger ne coûte rien.
7. **Plancher sémantique.** `warn-only` n'est pas honorer et ne
   porte pas l'étiquette PERIMETER. Les zones d'un lieu sont
   fixes et déclarées, jamais dynamiques par personne. Les
   tests de conformité sont ouverts et versionnés.

## 4. Ce que le protocole laisse aux lieux et à la loi

- **La politique du lieu** : floutage total, zones, horaires —
  déclarée, signée, publique, dans le plancher ci-dessus. Les
  lieux à devoir de vigilance (école, hôpital, salle de sport)
  sont l'ancrage d'adoption : c'est là que le sur-floutage est
  une fonctionnalité.
- **Les exceptions légitimes** : information d'actualité, foule
  non individualisée, sécurité, rétention légale — reprises du
  droit français tel quel, déclarées par le capteur ou le lieu.
  C'est la réponse à l'accusation « vous cachez des délits » :
  le protocole ne prétend pas abolir ces exceptions, il exige
  qu'elles soient visibles.
- **La sanction des abus** : harceler, saboter, imposer le
  signal à des salariés, entraver la justice sont des actes que
  la loi et les règlements de lieu sanctionnent déjà. Le
  protocole ne crée ni police ni tribunal.
- **La gouvernance des défauts** : ouverte, documentée, sans
  autorité centrale de dé-floutage. Qui certifie détient le
  pouvoir ; donc personne ne certifie.

## 5. Ce que le protocole refuse de faire

Chaque refus est motivé dans `03-PARADES.md` ; la liste est
normative :

- **Quorum de signaux** : écrase la minorité par construction,
  Sybil trivial, comptage = suivi. Ne filtre que les honnêtes.
- **Vote ou consentement de scène, fenêtre d'objection, délai
  avant flou** : veto des autres sur le refus d'un seul, fuite
  par construction.
- **Atténuation RSSI comme critère de dé-floutage** : mesure
  bruitée transformée en fuite, discriminante selon l'appareil.
- **Preuve de travail, identité coûteuse** (compte, SIM,
  captcha, dépôt) : taxe les pauvres, crée le registre des
  refusers.
- **Interrupteur d'urgence / dérogation d'autorité** : pouvoir
  de censure. Le non-honneur déclaré couvre déjà les cas
  légitimes.
- **Catégories de capteurs privilégiées** (presse, sécurité,
  particulier) : qui certifie détient le pouvoir, l'exception
  avale la règle. On distingue par fonction et déclaration,
  jamais par statut.
- **Séquestre chiffré dans le cœur** : image nette conservée
  « au cas où » détruit la promesse `no-retain`, crée le coffre
  cible des scènes de refusers et un détenteur de clés qui est
  un pouvoir de dé-floutage. Admissible seulement en roadmap,
  comme profil séparé nommé autrement (« capture scellée
  déclarée », reçu `stored = escrow`), pour des capteurs déjà
  légalement tenus d'enregistrer, conditions cumulatives.
- **Réputation, parrainage, listes de blocage d'émetteurs,
  honneur probabiliste ou payant, zones géographiques
  imposées** : suivi ou pouvoir, sous des noms doux.

## 6. La limite assumée

Un farceur à portée floutera une scène. Un délinquant émet
comme une victime. Un capteur menteur est attribuable, pas
empêché. C'est le prix d'un refus anonyme, gratuit et
individuel — le même prix que paie robots.txt, dont l'analogie
a une limite nette : son refus ne nuit pas aux tiers, le nôtre
peut. L'état de l'art ne tranche pas le taux d'abus réel :
aucun système comparable n'est déployé à grande échelle. La
doctrine impose donc de **mesurer** (pilotes, sur-floutage,
abus observés) plutôt que de promettre, et de réviser ce
document sur preuves, pas sur peurs.

## English summary

Scene mode is by construction an anonymous, free, unattributable
visual veto; that is the exact price of a refusal that
identifies no one. PERIMETER therefore bounds the *effect*
(range, duration, reversibility, declaration), never the
*emitter*: no quorum, no emitter registry, no emergency switch,
no privileged sensor classes, no escrow in the core. Protecting
is free and anonymous; un-protecting may cost a proof.
Legitimate non-honouring (safety, justice, medicine, news) is
declared, not hidden. Venue policy and the law handle the rest.
