# CONSÉQUENCES — ce que la réflexion anti-abus change concrètement

> Tranché le 2026-12-14, à la suite de
> [`04-DOCTRINE-ANTI-ABUS.md`](04-DOCTRINE-ANTI-ABUS.md).
> Aucune implémentation dans cette vague, sauf corrections de
> contradictions documentaires. Les propositions de spec ci-
> dessous sont documentées, pas appliquées.

## À faire maintenant (v1, avant ou pendant le premier pilote)

1. **Discours public** : assumer l'abus en face partout où le
   mode scène est présenté — une phrase type : « Oui, un signal
   peut flouter une scène entière ; c'est le prix d'un refus
   anonyme, et les lieux décident de leur politique. » Ne jamais
   laisser un interlocuteur découvrir l'objection seul : c'est
   l'objection n°1 des lieux, des journalistes et des juristes.
2. **Graduation par drapeau dans les reçus et la démo** :
   distinguer visiblement `no-face` (réversible), `no-voice`,
   `no-identify` (absolu) et `no-retain` (destructeur de preuve
   potentielle). Proposition de spec : reçu par drapeau honoré,
   pas un booléen global « protégé ».
3. **Indicateur d'honneur** : toute implémentation de référence
   (démo, app) affiche sobrement qu'elle floute et pourquoi.
   La transparence est une parade, pas une option cosmétique.
4. **Plancher sémantique écrit** : `warn-only` ≠ honorer, pas
   d'étiquette PERIMETER pour un avertissement seul ; zones de
   lieu fixes et déclarées uniquement. Proposition de spec :
   nommer les niveaux d'honneur et interdire l'étiquette sous
   le plancher.
5. **Durcissement `allow`** : scopes opaques (un scope
   « doctor » révèle un contexte), portée minimale, geste
   explicite. Proposition de spec documentée, à appliquer au
   prochain passage specs/code.
6. **Mesure pilote** : le protocole de test lieu inclut la
   mesure du sur-floutage et un journal d'abus observés
   (agrégé, différé, sans contenu ni émetteur). Leçon Yondr :
   mesurer l'effet réel, pas l'effet espéré.
7. **App Android** : graduation côté émetteur visible (portée
   courte par défaut, durée choisie, profils) et texte honnête
   sur l'effet de scène — l'écran actuel dit « les capteurs
   proches qui le respectent te floutent », formulation à
   aligner sur la décision sémantique §8 (« floutent la
   scène »). Correction de formulation, pas de fonction.

## Roadmap v2+ (jamais condition du flou de base)

- Jetons anonymes à quota / attestation matérielle — seulement
  si l'abus massif est mesuré, avec garde-fou anti-deux-classes.
- Preuve de proximité scopée à l'exemption et au reçu fort :
  « protéger est gratuit et anonyme ; dé-protéger peut coûter
  une preuve ».
- Profil séparé « capture scellée déclarée » (`stored =
  escrow`), nommé autrement que `no-retain`, pour capteurs
  légalement tenus d'enregistrer, conditions cumulatives
  lourdes (voir doctrine §5).
- Balise de déclaration du lieu, journal de transparence des
  politiques, provenance signée de l'image floutée.
- Protection par personne : inchangée, conditions cumulatives
  de la décision sémantique §7 ; l'anti-abus ne la rend ni plus
  proche ni plus promise.

## À ne jamais faire

Quorum, vote de scène, fenêtre d'objection, délai avant flou,
dé-floutage RSSI, preuve de travail conditionnante, identité
coûteuse, registre ou liste de blocage d'émetteurs, réputation,
interrupteur d'urgence, catégories de capteurs privilégiées,
séquestre dans le cœur ou sous étiquette `no-retain`, honneur
probabiliste ou payant, zones géographiques imposées.
Motifs : [`03-PARADES.md`](03-PARADES.md), doctrine §5.

## Contradictions corrigées dans cette vague

- `DECISION-SEMANTIQUE.md` §5/§9 : l'état réel mentionnait
  « aucun test BLE/GATT entre deux appareils » sans distinguer
  l'émission — l'APK debug émet réellement sur le Pixel 9
  d'Amadou depuis le 2026-12-14 (vérifié), la détection entre
  deux appareils reste non testée. Formulation précisée.
- Idem §9 : le codec GATT Android « encore plafonné à 512
  octets » a été resynchronisé à 770 octets le 2026-12-14.
  Formulation précisée.
