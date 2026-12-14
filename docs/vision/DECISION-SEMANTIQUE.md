# DÉCISION — Sémantique v1 : mode scène (protection par présence)

**Date :** 2026-12-14
**Statut :** décision prise, applicable à tout le discours public du
projet à partir de cette date. Ce document ne vaut ni envoi ni
promesse externe ; l'état de publication de l'arbre est suivi dans
`CHANGELOG.md` (arbre unifié poussé le 2026-12-14).
**Qui décide :** Amadou a délégué entièrement les décisions
techniques au coordinateur du projet ; cette décision est celle du
coordinateur, dans ce mandat.
**Où vit ce document, et pourquoi :** dans `docs/vision/`, pas dans
`msf-brief/`. La sémantique engage tout le projet (README, vision,
outreach, mapping OpenXR, futurs briefs), pas seulement la
conversation avec le Metaverse Standards Forum. Le brief pour
Miguel Seabra Melo (`../../msf-brief/`) en est une application ; il
contient la règle en toutes lettres pour pouvoir circuler seul,
mais la référence canonique est ici. Si les deux divergent un jour,
c'est ce document qui fait foi et le brief qui doit être corrigé.

> **La décision, en une phrase :** en sémantique v1, dès qu'un
> appareil qui honore PERIMETER entend un signal valide à
> proximité, **toute la scène est protégée** — tous les visages
> détectés sont floutés, aucune identité n'est retenue, rien n'est
> attribué à une personne désignée. La protection **par personne**
> (flouter seulement la personne qui a émis le signal) est une
> feuille de route **v2+**, jamais une promesse v1.

---

## 1. Vocabulaire — ne pas confondre les « v »

Le projet a déjà plusieurs numéros de version ; cette décision
ajoute un axe, elle n'en renomme aucun :

| Terme | Ce que c'est | Ce que ce n'est pas |
|---|---|---|
| **Sémantique v1** (cette décision) | La première sémantique d'honneur déployable : mode scène / protection par présence | Ni le format de signal, ni une version du logiciel |
| **Sémantique v2+** | Feuille de route : protection par personne, si un mécanisme d'association honnête existe un jour (§7) | Ni une date, ni une promesse, ni `SPEC-V2.md` |
| PERIMETER-1 / PERIMETER-2 | Formats de signal (`SPEC.md`, `SPEC-V2.md`) | Pas des sémantiques d'honneur |
| v0.7.0, v1.0 (ROADMAP) | Versions du code et jalon « ça marche pour de vrai » | Pas des sémantiques |

Toute phrase publique qui dit « v1 » sans préciser « sémantique »
dans un contexte d'ambiguïté doit être réécrite. Toute phrase qui
décrit le flou d'**une seule** personne désignée comme un
comportement actuel ou promis en première version est fausse au
regard de cette décision et doit être corrigée (§8).

## 2. La règle exacte (sémantique v1)

Un appareil ou un lieu qui honore PERIMETER applique la règle
suivante, localement, sans rien envoyer à un serveur :

1. **Déclencheur = présence.** Dès qu'un signal PERIMETER valide
   (bien formé, non expiré) est entendu à proximité — annonce BLE
   de 10 octets, ou signal complet lu par GATT / `.well-known` /
   QR-NFC — la protection s'active pour **toute la scène** que
   l'appareil capte, tant que le signal est présent (avec une
   courte hystérésis à la sortie pour distinguer un départ d'une
   perte radio ; la durée exacte reste à calibrer, ce n'est pas
   une mesure).
   - L'annonce BLE est un **indice non signé** : elle suffit à
     déclencher le flou (règle d'or : en cas de doute, le plus
     protecteur gagne ; le pire cas est un flou inutile). Elle ne
     suffit pas à produire un reçu vérifiable ni à faire valoir
     une exception `allow` — cela exige le signal complet signé.
2. **Union des drapeaux.** Si plusieurs signaux sont présents, on
   applique l'union de leurs drapeaux : le plus protecteur gagne,
   toujours. Un drapeau inconnu ou incompris vaut `no-retain`.
3. **Effet par drapeau, à l'échelle de la scène :**
   - `no-face` → **tous les visages détectés** dans la scène sont
     floutés, avant stockage et avant livraison à une application,
     dans le viseur / passthrough comme dans l'enregistrement.
     « Détectés » est dit honnêtement : un visage que le détecteur
     rate n'est pas flouté par cette règle. Si la détection n'est
     pas fiable dans le contexte, la réponse conforme est de
     dégrader l'image entière ou de ne rien retenir — pas de
     prétendre que « tous les visages » ont été floutés.
   - `no-voice` → pendant la présence du signal, pas de
     transcription et pas de rétention d'audio brut de la scène.
     On ne cherche **pas** à attribuer chaque voix (pas de
     diarisation pour « ne couper que la bonne personne »).
   - `no-identify` → aucune identification (reconnaissance
     faciale, recherche d'identité, nom affiché) sur **personne**
     dans la scène pendant la présence du signal.
   - `no-retain` → rien de la scène n'est retenu : ni images, ni
     audio, ni mesh / profondeur / entités spatiales persistées
     concernant les personnes présentes ; `stored` vaut 0 dans le
     reçu.
4. **Aucune identité retenue, aucune association.** L'appareil ne
   cherche pas à savoir **qui** a émis le signal, ne relie pas
   l'`ephemeral_id` à un visage détecté, ne conserve pas
   l'identifiant au-delà de la session de présence, ne corrèle pas
   deux rotations d'identifiant, et n'expose ni identifiant, ni
   position, ni compte exact de personnes protégées (au plus un
   état « protection active », et si un compte est exposé, il est
   plafonné, ex. « 2+ »).
5. **Exceptions `allow` : pas de dé-floutage sélectif en v1.** Le
   format de signal conserve les exceptions nommées avec
   expiration, mais en mode scène l'appareil ne peut pas savoir à
   quel visage une exception s'applique : une exception ne
   dé-floute donc **jamais une personne désignée**. La seule
   exemption possible en v1 est **de scène entière** et
   authentifiée (SPEC.md §5, implémentée par `PolicyEngine`) :
   `no-face`/`no-voice` ne sont levés que si **toutes** les
   sources actives de la scène portent une entrée `allow`
   authentifiée pour ce lieu (empreinte de sa clé) ; une annonce
   BLE seule bloque l'exemption, le refus d'une autre personne
   présente gagne toujours, et `no-identify`/`no-retain` ne sont
   jamais levés. Toute formulation publique qui promet « sauf
   chez ton médecin, où seul ton visage réapparaît » décrit la
   sémantique v2+, pas la v1, et doit le dire.
6. **Reçu inchangé dans ses limites.** Le reçu atteste qu'un
   signal a été entendu et déclare ce que l'appareil dit avoir
   fait (compteurs, `stored = 0`, hash du signal, signature
   éventuelle du lieu / du runtime). Il rend une fausse
   déclaration **attribuable** ; il ne prouve pas que le flou a
   physiquement eu lieu. Le mode scène ne change rien à cette
   limite, et aucun texte ne doit la gommer.
7. **Signal volontaire, pas un droit.** La décision ne change
   rien au statut : PERIMETER est un signal technique qu'un
   appareil ou un lieu choisit d'honorer. Il ne lie ni les
   caméras de sécurité légitimes ni les obligations légales de
   rétention, et son statut sous le RGPD n'est pas établi.

## 3. Pourquoi — le raisonnement complet

### 3.1 Le problème d'association est le cœur du sujet

Un signal BLE dit : « une personne qui refuse d'être captée est à
quelques mètres ». Il ne dit pas **laquelle** des personnes
visibles dans le champ, c'est. Pour flouter seulement la bonne
personne, il faudrait relier l'identifiant éphémère diffusé à un
visage détecté. Toutes les voies connues pour le faire
contredisent le projet ou ne tiennent pas :

- **Corrélation radio / géométrique** (force du signal RSSI,
  direction d'arrivée, timing d'entrée/sortie du champ) : fragile
  en intérieur, en foule, avec des téléphones dans des poches ;
  et surtout, corréler un identifiant à un visage, c'est
  **identifier précisément les personnes qui ont demandé à ne pas
  l'être**. Même éphémère et locale, cette association crée
  exactement la donnée que PERIMETER promet de ne jamais créer.
- **Empreinte faciale déclarée à l'avance** (enrôler son visage
  pour être reconnu comme « à flouter ») : c'est une base de
  visages des personnes qui refusent — la négation du projet et
  une ligne rouge de `VISION.md`.
- **Geste d'appariement explicite** (la personne se désigne,
  scanne un code, touche l'appareil) : envisageable, mais c'est
  une interaction par rencontre, qui casse « réglé une fois,
  silencieux par défaut », et aucun mécanisme de ce type n'est
  conçu, testé ni validé aujourd'hui. C'est un candidat v2+ (§7),
  pas une base pour promettre la v1.
- **Heuristiques de scène** (suivi de trajectoires, estimation de
  qui tient quel téléphone) : recherche ouverte, sans mécanisme
  validé ni mesures dans ce projet. Promettre un résultat dessus
  serait inventer une capacité.

Conclusion honnête : **la protection par personne n'est pas
implémentable honnêtement aujourd'hui** avec les contraintes du
projet (pas d'identification, pas de base de visages, pas de
compte, local d'abord). La promettre quand même serait la faute
que ce projet s'interdit depuis le début : décrire comme fait ce
qui est espéré.

### 3.2 Le mode scène est plus protecteur, pas seulement plus simple

- Il protège aussi les personnes présentes qui n'ont émis aucun
  signal (enfants, personnes sans téléphone, personnes qui
  ignorent PERIMETER) dès qu'une seule personne signale. Le
  sur-floutage est un coût d'usage (§4), mais côté protection,
  l'erreur va dans le bon sens : flouter trop, jamais trop peu.
- Il ne crée **aucune donnée par personne** : pas d'association
  signal↔visage, pas de suivi, pas de compte exact. Il n'y a rien
  à fuiter, à vendre ou à réquisitionner, parce que ça n'existe
  pas.
- Il rend la conformité **testable** : « signal présent ⇒ tous
  les visages détectés floutés, rien retenu, indicateur affiché »
  est un comportement binaire qu'un tiers peut vérifier de
  l'extérieur. « Seule la bonne personne est floutée » exigerait
  de prouver une association invisible — intestable sans
  identifier les gens.

### 3.3 C'est la seule sémantique implémentable avec ce qui existe

La décision d'honneur devient binaire : présence + union des
drapeaux. Pas de suivi d'identité dans le runtime, pas de modèle
d'association, pas d'identifiant par personne à gérer. C'est ce
qui rend le mapping OpenXR (`../../openxr/OPENXR-MAPPING-V2.md`
§0.2) et le comportement d'un lieu (« nos caméras floutent tous
les visages quand un signal est présent ») décrivables,
implémentables et critiquables par un implémenteur dès
maintenant — alors que la version par personne renvoie à un
problème de recherche non résolu.

### 3.4 Cohérence avec les lignes rouges existantes

La décision ne déplace aucune ligne rouge de `VISION.md` ; elle en
est l'application : pas de base centrale de visages, pas de suivi
des personnes protégées, pas d'identité obligatoire, en cas de
doute le plus protecteur gagne, honnêteté sur l'état réel. Le mode
scène est ce que ces principes produisent quand on les applique
au problème d'association au lieu de l'esquiver.

## 4. Les coûts, dits en face

Le mode scène n'est pas gratuit. Tout texte public qui le
présente doit pouvoir assumer ces coûts sans les cacher :

1. **Sur-floutage.** Une seule personne qui signale floute tous
   les visages détectés de la scène, y compris ceux de personnes
   consentantes. En foule, une photo ou un passthrough peut
   devenir largement flouté. C'est le prix de la
   non-identification ; il doit être quantifié par des
   implémenteurs et des pilotes, pas nié. Les lieux à devoir de
   vigilance (école, hôpital, salle de sport) sont précisément
   ceux où ce prix est une fonctionnalité plutôt qu'un défaut —
   d'où « les lieux d'abord ».
2. **Abus / déni de service.** N'importe qui peut émettre
   l'annonce et flouter la scène autour d'un appareil qui honore.
   L'indice non signé rend ce coût faible à déclencher. Mitigations
   partielles seulement : portée courte visée, indicateur visible
   pour le porteur / le lieu, reçu attribuable. Il n'y a pas de
   mitigation complète sans authentification, qui réintroduirait
   de l'identité. Et le signal reste une demande : un système de
   sécurité légitime peut l'ignorer.
3. **Présence révélée.** Diffuser « ne me capte pas » révèle que
   *quelqu'un* à proximité refuse ; en petit groupe, une
   identification par élimination reste possible, et un écouteur
   passif peut suivre l'`ephemeral_id` pendant sa fenêtre de
   rotation (15 min). Le mode scène ne supprime pas ce risque du
   signal lui-même ; il évite seulement d'y ajouter une
   association au visage.
4. **Détection imparfaite.** « Tous les visages détectés » dépend
   du détecteur : visage de profil, masqué, petit, mal éclairé =
   possiblement non flouté. D'où la règle §2.3 : détection non
   fiable ⇒ dégrader l'image entière ou ne rien retenir. Aucune
   mesure de taux de détection n'existe dans ce projet à ce jour.
5. **Portée ≠ champ de vision.** Le signal peut être entendu
   alors que la personne n'est pas visible (flou inutile, coût
   nul côté protection) ou, inversement, une personne visible de
   loin peut ne pas être entendue (pas de protection). La portée
   courte est un choix de design, pas une garantie géométrique ;
   elle n'a jamais été mesurée entre deux appareils réels.
6. **Latence d'entrée.** Entre l'arrivée d'une personne qui
   signale et l'activation, il y a un délai (intervalle d'annonce
   + scan) : les premières images peuvent ne pas être floutées
   dans la vue du porteur. Pour la rétention, la règle doit être
   de ne rien écrire tant que l'état n'est pas connu, ou de
   purger les tampons récents à l'activation. Point à spécifier
   et à mesurer ; aucun chiffre n'est revendiqué ici.
7. **Voix de scène.** `no-voice` coupe transcription et rétention
   pour toute la scène, pas seulement pour la personne qui
   signale : coût d'usage réel pour les assistants et les
   enregistrements consentis à proximité.

## 5. Ce que la décision ne change pas

- Le **format du signal** (4 drapeaux, `allow`, annonce BLE
  10 octets, GATT, `.well-known/perimeter`, QR/NFC, rotation
  15 min, Ed25519 optionnel) : inchangé par cette décision.
  L'alignement des specs et du code sur la sémantique v1 relève
  des périmètres specs/code et reste à faire là-bas (§9) ; ce
  document ne prétend pas qu'il est fait.
- L'**état réel du projet** : aucun adoptant (aucun lieu, aucun
  fabricant), aucun pilote réalisé, aucune intégration runtime,
  aucun avis juridique, aucun audit de sécurité externe, UUID
  BLE provisoire non attribué par le Bluetooth SIG. Depuis le
  2026-12-14, l'APK debug émet réellement le signal sur le
  Pixel 9 d'Amadou (émission vérifiée) ; la détection et
  l'honneur entre deux appareils physiques restent non testés.
  La décision rend la promesse honnête ; elle ne crée aucune
  preuve terrain. Position anti-abus du projet :
  [`abus/04-DOCTRINE-ANTI-ABUS.md`](abus/04-DOCTRINE-ANTI-ABUS.md).
- Le **modèle `robots.txt`** : volontaire, gratuit à honorer, pas
  d'autorité centrale, les lieux d'abord.

## 6. Alternatives écartées

| Alternative | Pourquoi écartée pour la v1 |
|---|---|
| Flouter seulement la personne qui signale, par corrélation RSSI/direction/timing | Fragile et identifiante : crée l'association signal↔visage que le projet interdit (§3.1) |
| Enrôlement facial des personnes qui refusent | Base de visages des refusers : ligne rouge |
| Geste d'appariement par rencontre | Interaction par rencontre, rien de conçu/testé ; candidat v2+ seulement |
| Ne rien décider, laisser chaque implémenteur choisir | Produit des promesses publiques contradictoires et des comportements incompatibles ; c'est l'état que cette décision corrige |
| Flouter tous les visages par défaut, sans signal | Complémentaire et bienvenu chez les fabricants, mais ne porte ni les gradations (`no-retain`, exceptions), ni le reçu, ni la demande de la personne ; PERIMETER reste le canal de la demande |

## 7. Feuille de route v2+ — protection par personne

La protection par personne reste un objectif de recherche, à ces
conditions cumulatives avant toute promesse publique :

1. Un mécanisme d'association qui **n'identifie pas** la personne
   (candidat principal : appariement explicite et consenti, où la
   personne se désigne elle-même ; tout mécanisme passif devra
   prouver qu'il ne crée pas de donnée identifiante).
2. Une évaluation adversariale publiée : erreurs d'association
   (flouter la mauvaise personne = fuite pour la bonne), suivi
   entre rotations, identification par élimination.
3. Des mesures sur appareils réels (pas des simulations) :
   latence, taux d'erreur, coût de calcul.
4. Un repli obligatoire sur le mode scène dès que l'association
   est incertaine — le plus protecteur gagne, toujours.
5. Une nouvelle décision écrite, datée, qui remplace celle-ci
   explicitement. Sans elle, la sémantique v1 reste la seule
   promesse autorisée.

Aucune date n'est attachée à la v2+. Dire « bientôt par personne »
est interdit au même titre que le promettre. État de la recherche
et critères d'évidence détaillés :
[`RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md`](RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md)
(note de recherche, pas une spec).

## 8. Règles de formulation (tout le discours public)

**Formulations conformes (exemples, FR) :**

- « Dès qu'un signal PERIMETER est entendu à proximité, l'appareil
  qui l'honore floute tous les visages détectés de la scène et ne
  retient rien. »
- « PERIMETER protège la scène, pas un visage désigné : il ne
  cherche jamais à savoir qui a émis le signal. »
- « Une personne signale, toute la scène est protégée. »

**Formulations conformes (exemples, EN) :**

- "While a valid PERIMETER signal is heard nearby, an honouring
  device blurs all detected faces in the scene and retains
  nothing."
- "PERIMETER protects the scene, not a designated face: it never
  tries to work out who sent the signal."
- "One person signals; the whole scene is protected."

**Formulations interdites pour la v1** (sauf explicitement
étiquetées « vision long terme / v2+ ») :

- « la caméra floute ton visage » / "blurs your face" quand le
  contexte implique que seul ton visage est flouté ;
- « elle te floute en direct » / "blurs you live" comme
  description du mécanisme ;
- « 1 personne protégée » comme indicateur ou compteur exact ;
- toute exception `allow` décrite comme dé-floutant sélectivement
  une personne ;
- tout adoptant, pilote ou test BLE présenté comme réalisé.

Le test d'une phrase : si un lecteur peut en conclure « les autres
visages restent nets », la phrase est fausse en v1 et doit être
réécrite.

## 9. Conséquences et travail restant (hors de ce document)

- **Discours public** (README, `msf-brief/`, `openxr/`,
  `docs/vision/`, `docs/outreach/`) : aligné sur cette décision le
  2026-12-14. L'arbre unifié a été poussé sur GitHub le même jour
  (commit `dd42e433`, voir `CHANGELOG.md`) ; aucun texte n'a été
  envoyé à un tiers du seul fait de cette décision.
- **Specs et code** : alignés sur le mode scène le 2026-12-14
  (`SPEC.md` §7.1, `SPEC-V2.md`, `SPEC-GATT.md`, `SPEC-OPENXR.md`,
  `honour()`/`PolicyEngine` du cœur Rust avec `pairing: "scene"`,
  SDK Web). Le codec GATT Android a été resynchronisé à 770
  octets le 2026-12-14. L'alignement du code ne crée aucune
  preuve terrain : aucun appareil réel n'a encore honoré
  PERIMETER (l'émission depuis le Pixel 9 d'Amadou est vérifiée
  depuis le 2026-12-14, pas la détection par un second
  appareil).
- **Preuves terrain** : inchangées et toujours dues — test
  BLE/GATT entre deux appareils réels, premier lieu pilote,
  mesures de sur-floutage et de latence. La décision dit quoi
  mesurer (une scène protégée), pas que c'est mesuré.

---

## English summary

**Decision (2026-12-14, by the project coordinator under Amadou's
full delegation of technical decisions): PERIMETER's first
honouring semantics ("semantics v1" — not to be confused with the
PERIMETER-1/-2 signal formats or with software version numbers)
is scene mode, i.e. protection by presence.** While a valid
PERIMETER signal is heard nearby, an honouring device protects
the whole scene: all detected faces are blurred before storage or
delivery to apps, no identification is run on anyone, voice is
neither transcribed nor retained raw, and nothing about the scene
is retained (`stored = 0`). Flags from multiple signals combine
by union — the most protective wins. The device never works out
who sent the signal, never binds the ephemeral ID to a detected
face, retains no identity, and exposes no exact count of
protected people. `allow` exceptions stay in the signal format
but never selectively un-blur a person in v1, because the device
cannot know which face they apply to. The unsigned BLE
advertisement is enough to trigger blurring (worst case: an
unnecessary blur); a verifiable receipt still requires the signed
full signal, and a receipt makes a claim attributable — it does
not prove a camera did not lie. The signal remains a voluntary
technical request, not a legal right.

**Why:** a nearby BLE signal says *someone* opts out, not *which*
visible person it is. Binding the signal to one face would require
either correlation (RSSI, direction, timing — fragile, and it
identifies exactly the people who asked not to be identified), a
face-enrolment database of refusers (a project red line), an
explicit pairing gesture per encounter (undesigned, untested), or
scene heuristics with no validated mechanism. Per-person
protection is therefore not honestly implementable today under
the project's constraints. Scene mode is the only semantics that
is: it is binary (presence + union of flags), needs no
per-person identifier, creates no per-person data, protects
bystanders who never signalled, and is externally testable.

**Costs, stated plainly:** over-blurring (one signal blurs every
detected face, including consenting people's), abuse/denial of
service by anyone broadcasting the hint, presence disclosure in
small groups and within the 15-minute ID rotation window,
imperfect face detection ("all *detected* faces"; unreliable
detection must degrade the whole frame or retain nothing),
range-versus-field-of-view mismatch, entry latency, and
scene-wide voice suspension. None of these is measured yet:
adoption is zero, no real-device BLE/GATT test has been run, no
pilot has taken place, no runtime integration, legal opinion or
security audit exists, and the BLE UUID is provisional.

**Roadmap:** per-person protection is semantics v2+ research
only — it requires a non-identifying association mechanism
(explicit consented pairing is the main candidate), published
adversarial evaluation, real-device measurements, mandatory
fallback to scene mode on uncertainty, and a new dated decision
superseding this one. No date is attached. Until then, any public
sentence implying that only the signalling person's face is
blurred is false for v1 and must be rewritten: one person
signals; the whole scene is protected.
