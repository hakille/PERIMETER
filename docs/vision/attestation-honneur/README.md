# Attestation d'honneur anonyme — recherche + prototype (futur, sans promesse)

**Date :** 2026-12-14 — **Statut : RECHERCHE + PROTOTYPE LOCAL. Ni spec,
ni format de fil, ni promesse, ni date.** Rien ici ne modifie la
sémantique v1 (mode scène), `SPEC.md`, `SPEC-V2.md`, le reçu v2 ni
aucun code Android/démo. La version portée par le prototype,
`PERIMETER-HONOUR-ATTESTATION-0`, ne doit jamais apparaître sur le fil
v1. Aucun envoi, aucun push dans cette vague.

**En une phrase :** une caméra ou un lieu signe, **par drapeau**, ce
qu'il déclare avoir honoré pendant une époque de 15 minutes, lié à un
défi frais de l'émetteur, sans aucun champ qui désigne l'émetteur —
vérifiable hors-ligne, et dont l'omission du journal d'époque est
détectable par son détenteur. Ça attribue une déclaration ; ça ne
prouve pas un flou. Toute la pièce tient dans cette distinction.

Fichiers : [`attestation.mjs`](attestation.mjs) (prototype, zéro
dépendance, Node ≥ 18), [`attestation.test.mjs`](attestation.test.mjs)
(15 tests), [`vecteurs.json`](vecteurs.json) (vecteur déterministe,
graine publique de test). Lancer :
`node --test docs/vision/attestation-honneur/attestation.test.mjs` et
`node docs/vision/attestation-honneur/attestation.mjs` (démo fictive).

---

## 1. Pourquoi cette pièce, parmi les candidates

Trois candidates étaient sur la table : attestation anonyme d'honneur,
reçu vérifiable hors-ligne enrichi, appariement consenti v2 en
simulation. Les deux premières sont en fait la même pièce vue des deux
bouts — et c'est elle qui a le plus d'impact maintenant, pour quatre
raisons :

1. **C'est le trou exact du reçu actuel.** Le reçu v2
   (`docs/specs/SPEC-V2.md` §5) déclare `cameras_seen / honoured /
   stored` en compteurs globaux : il ne dit pas **quel drapeau** a été
   honoré. Or la doctrine anti-abus (§3.3) et ses conséquences (§2)
   exigent la graduation par drapeau dans les reçus — `no-face`
   réversible n'a pas le même statut que `no-retain`, destructeur de
   preuve potentielle. Le reçu actuel peut déclarer « honoré » en
   ayant honoré le flou et violé la non-rétention.
2. **La transparence est la parade retenue, pas un ornement.**
   Indicateur, reçu attribuable, politique de lieu signée, journal
   hashé sans contenu, agrégats différés (parades §5.2, §6.1–6.2,
   doctrine §3.4) : sans attestation vérifiable, « déclarer plutôt que
   mentir » reste un slogan. Avec, le mensonge devient un fait signé,
   daté à l'époque près, opposable au lieu.
3. **Ça sert le pilote et les lieux, dès maintenant.** Un lieu
   volontaire peut montrer ce qu'il déclare ; un émetteur peut
   vérifier sans compte, sans serveur, sans s'identifier. C'est
   l'ancrage « lieux d'abord » rendu testable.
4. **L'appariement v2, lui, doit attendre des preuves terrain.** La
   recherche v2 (`../RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md`) a fixé
   ses critères et son expérience réfutante ; une simulation de plus
   n'ajouterait rien qu'une impression de progrès. L'attestation, au
   contraire, est codable, testable et réfutable aujourd'hui.

## 2. État de l'art, en court (ce qu'on emprunte, ce qu'on refuse)

| Approche | Ce qu'elle prouve | Emprunt / refus pour PERIMETER |
|---|---|---|
| **Reçu signé actuel + couche transparence** (`SPEC-TRANSPARENCY.md`) | Origine et intégrité d'une déclaration globale ; chaîne de reçus, Merkle, engagements salés, nullifiers d'époque | Base réutilisée (époque 15 min, engagements salés, racine signée). Manques comblés ici : résultat **par drapeau**, empreinte de **politique**, **défi frais** de l'émetteur, raison fermée de non-honneur, horodatage réduit à l'époque, liste blanche anti-identifiant |
| **Certificate Transparency** (RFC 6962, remplacé par RFC 9162) | Un journal append-only ne peut ni réécrire ni omettre en silence : racine signée, preuves d'inclusion/consistance | Emprunt : tête d'époque signée + inclusion O(log n) ; l'omission devient détectable par le détenteur. Différence assumée : les feuilles CT sont publiques par conception, les nôtres sont des engagements salés opaques — un journal de présence publique serait un oracle (parades §6.2) |
| **C2PA / Content Credentials** | Qui a signé quelles assertions sur quels octets ; le manifeste ne dit pas que les assertions sont vraies | Emprunt : la discipline « assertion signée ≠ vérité », assertions typées plutôt que texte libre. Refus : lier l'attestation au contenu (hash d'image) créerait un enregistrement de scène ; ici on atteste un comportement déclaré, jamais un contenu. Réf. : explainer C2PA, https://spec.c2pa.org/specifications/specifications/2.2/explainer/Explainer.html |
| **Privacy Pass** (RFC 9576–9578) | Un client prouve une propriété sans être relié à l'émission du jeton (VOPRF, signatures aveugles RSA) | Pas emprunté dans le prototype : ici l'attesteur est le lieu qui déclare **son propre** comportement, il doit savoir ce qu'il signe. Piste v1 de recherche : **signatures partiellement aveugles** (métadonnées publiques signées en clair — époque, politique, drapeaux — défi aveuglé) pour que même le lieu ne puisse pas relier une attestation publiée à une session. Aucune bibliothèque standard ne le fournit aujourd'hui ; ne pas écrire cette cryptographie soi-même |
| **Attestation matérielle** (Android Key Attestation, TEE/StrongBox) | Une clé vit dans du matériel, chaîne jusqu'à une racine fabricant | Refus comme condition : gardien fabricant, deux classes de caméras, exactement le risque « attestation matérielle » des parades §3.4. Admissible un jour comme **renfort optionnel déclaré** (« clé en TEE »), jamais comme condition d'honneur ni d'étiquette. Réf. : https://developer.android.com/identity/digital-credentials/credential-issuer/keystore-attestation |
| **Preuves à divulgation nulle / enclaves** | Confinement d'un calcul | Brique, pas mécanisme (recherche v2 §3.6) : une enclave peut confiner la détection de visages, elle ne prouve pas à un tiers hors-ligne que le flou a eu lieu sans racine de confiance fabricant |

Leçon commune : **aucun de ces systèmes ne prouve un fait physique
négatif** (« rien n'a été enregistré »). Ils rendent des déclarations
attribuables, datées et infalsifiables après coup. PERIMETER doit
vendre exactement ça, et rien de plus.

## 3. Conception du prototype

### 3.1 Le flux (hypothèse de transport : GATT, non implémenté ici)

1. L'émetteur tire un **défi frais de 16 octets** et le présente à la
   caméra/le lieu (caractéristique GATT dédiée, à spécifier — hors
   périmètre de cette pièce).
2. La caméra répond par une **attestation signée Ed25519** (clé du
   lieu, celle de `.well-known/perimeter`) : époque de 15 min,
   empreinte de la clé, empreinte de la politique en vigueur, résultat
   **par drapeau**, `stored`, caméras vues/honorées déclarées, raison
   fermée si non-honneur, empreinte du défi.
3. L'émetteur vérifie **hors-ligne** : signature, empreinte de clé,
   défi, politique attendue, fraîcheur à l'époque près.
4. Le lieu inscrit au journal d'époque une **feuille opaque**
   (engagement salé sur l'attestation ; sel remis au seul émetteur) et
   publie, différé, la **tête d'époque signée** (époque, taille,
   racine Merkle, politique) et des **agrégats supprimés si
   l'époque compte < 20 attestations**.

### 3.2 Choix qui portent la doctrine

- **Liste blanche stricte de champs.** Tout champ ajouté
  (`ephemeral_id`, `name`, `mac`, `subject`…) fait échouer la
  vérification. La non-identification est une propriété du schéma,
  testée, pas une promesse de rédaction.
- **Résultat par drapeau, énumération fermée** : `honoured`,
  `declared_not_honoured`, `not_requested`, `not_applicable`. Le
  non-honneur exige une **raison fermée** (`safety`,
  `legal_retention`, `news`, `medical`, `warn_only`, `zone_excluded`,
  `unspecified`) — déclarer, pas se cacher (doctrine §3.4), et sans
  texte libre qui fuirait un contexte.
- **Cohérences vérifiées des deux côtés** (émission et vérification) :
  `no-retain` honoré ⇒ `stored = 0` ; `warn_only` ⇒ `no-face` non
  honoré (plancher sémantique) ; `cameras_honoured ≤ cameras_seen` ;
  `pairing = "scene"` sinon rejet.
- **Époque, jamais d'horodatage fin.** Le reçu v2 porte un `timestamp`
  à la seconde, enregistrement de présence assumé mais réel ;
  l'attestation ne connaît que la fenêtre de 15 min déjà révélée par
  la rotation. Fraîcheur : époque courante ± 1.
- **Défi frais, empreinte seule.** L'attestation est liée à la demande
  sans contenir d'identifiant : seul le détenteur du défi peut la
  relier à lui-même, et deux attestations du même émetteur ne
  partagent aucun champ corrélable (testé). Le défi ne doit jamais
  être réutilisé ni journalisé par l'émetteur au-delà du reçu.
- **Canonique binaire signée**, domaine séparé, champs
  length-préfixés, entiers gros-boutistes — jamais de JSON signé tel
  quel. Vecteur déterministe épinglé dans les tests : toute dérive du
  canonique casse la suite, exprès.
- **Journal sans oracle de présence.** Feuilles salées opaques,
  publication différée, agrégats supprimés sous K = 20, aucun
  compteur temps réel. L'inclusion se prouve avec le sel privé ;
  l'omission se détecte en comparant attestation signée et racine
  publiée.

### 3.3 Divergence assumée avec la couche transparence existante

`SPEC-TRANSPARENCY.md` §3.2 duplique la dernière feuille quand le
niveau est impair ; ce prototype **promeut l'impair tel quel** (style
RFC 6962), ce qui évite qu'une même feuille apparaisse deux fois dans
l'arbre. Les deux constructions sont défendables ; elles sont
incompatibles. Si cette pièce avance vers une spec, il faudra choisir
une seule construction, la documenter et régénérer les vecteurs —
pas laisser deux Merkle coexister sous le même nom.

## 4. Ce qui est prouvé, ce qui est simulé, ce qui n'existe pas

**Prouvé par les 15 tests** (exécutés le 2026-12-14, Node, zéro
dépendance) : aller-retour émission/vérification hors-ligne ; rejet
d'un champ d'identifiant, d'une altération, d'une mauvaise clé, d'un
mauvais défi, d'une mauvaise politique, d'un rejeu hors époque, d'un
`pairing` non-scène ; incohérences de graduation rejetées dès
l'émission ; non-corrélabilité des champs entre deux attestations ;
inclusion Merkle (tailles 1–9) et détection d'omission ; suppression
d'agrégat sous K = 20 ; vecteur déterministe épinglé.

**Simulé / hypothétique** : le transport du défi et de l'attestation
(GATT non spécifié ni codé ici, détection deux appareils toujours non
testée) ; la distribution de la clé du lieu (`.well-known`, limite
I-19 connue : rotation/compromission non résolues) ; la politique
exemple ; les compteurs de caméras, déclarés par le lieu.

**N'existe pas** : preuve du flou physique ; preuve qu'aucune autre
caméra n'a enregistré ; signatures partiellement aveugles ;
confidentialité différentielle des agrégats (suppression K seulement) ;
preuve de consistance entre têtes d'époque successives (CT en a une,
à reprendre si le journal devient public) ; implémentation Rust/JS de
référence, parité, fuzz du parseur ; revue indépendante.

**Limite centrale, testée comme telle** : un lieu menteur signe une
fausse déclaration parfaitement valide (test « limite honnête »). Le
prototype rend le mensonge attribuable et l'omission détectable ; il
ne rend pas le mensonge impossible. C'est le même statut que le reçu
actuel, avec une déclaration plus fine, plus fraîche et mieux bornée.

Autres limites à dire : le lieu sait, au moment de l'émission, qu'une
demande a eu lieu (le défi transite chez lui) — l'anonymat protège
contre la corrélation ultérieure et les tiers, pas contre l'observation
locale, déjà assumée pour le signal lui-même ; en très petit groupe,
une attestation publiée par son détenteur désigne le groupe ; la clé
du lieu compromise rend les attestations attribuables à l'usurpateur
jusqu'à rotation publiée ; K = 20 est un seuil de prototype, pas une
garantie formelle de non-réidentification.

## 5. Critères avant toute promesse publique

Aucun texte public ne doit présenter l'attestation comme une
fonctionnalité, une date ou un « bientôt » tant que **toutes** ces
cases ne sont pas remplies et publiées :

1. **Transport réel mesuré** : défi + attestation échangés entre deux
   appareils réels (Pixel 9 + récepteur indépendant), latence et
   échecs mesurés, dans les grilles du pilote — pas avant la
   détection deux appareils, toujours non testée.
2. **Une seule construction Merkle** choisie et documentée (§3.3),
   vecteurs partagés Rust/JS, parité vérifiée, parseur strict fuzzé
   comme le reste du cœur.
3. **Clé de lieu** : distribution, rotation et compromission traitées
   au-delà de `.well-known` (I-19), ou limite réassumée par écrit dans
   la spec qui adopterait l'attestation.
4. **Analyse d'anonymat publiée** : ce que le lieu, un observateur du
   journal et un détenteur d'attestation peuvent corréler ; seuil K
   justifié ou remplacé (fusion d'époques, bruit) ; petit groupe et
   identification par élimination traités explicitement.
5. **Pilote** : au moins un lieu volontaire émet de vraies
   attestations pendant le protocole de mesure
   (`../../pilot-paris/PROTOCOLE-MESURE.md`), journal d'abus agrégé à
   l'appui, y compris les demandes d'identification reçues.
6. **Vocabulaire verrouillé** : partout, « déclaration signée
   attribuable », jamais « preuve que vous n'avez pas été filmé » ;
   graduation par drapeau visible dans toute interface qui montre une
   attestation.
7. **Décision écrite et datée** d'adoption dans la spec (nouvelle
   version de reçu, rupture assumée si besoin), remplaçant ce
   prototype — qui reste alors comme trace de recherche, pas comme
   format concurrent.

## English summary

Research + local prototype, not a spec or a promise: an anonymous
honour attestation. A camera/venue signs, **per flag**
(`no-face`/`no-voice`/`no-identify`/`no-retain`: honoured, declared
not honoured with a closed reason list, not requested, not
applicable), what it declares it honoured during a 15-minute epoch,
bound to a fresh 16-byte emitter challenge (hash only), with venue-key
and policy fingerprints, coarse epoch instead of a precise timestamp,
and a strict field allowlist that rejects any emitter identifier.
Verified offline with the venue public key. A salted-leaf Merkle epoch
log with a signed head makes omission detectable by the holder without
publishing presence; aggregates are suppressed below K=20. Chosen over
per-person pairing simulation because the current receipt cannot say
which flag was honoured — the exact gap the anti-abuse doctrine flags
— while v2 pairing must wait for field evidence. Prior art: current
receipt/transparency layer, Certificate Transparency (RFC 6962/9162),
C2PA assertions, Privacy Pass (RFC 9576–9578; partially blind
signatures noted as research, not implemented), hardware attestation
refused as a condition. 15 tests pass, including the honest-limit test:
a lying venue signs a perfectly valid false declaration — this
attributes statements, it never proves a blur happened. Seven criteria
(real two-device transport, single Merkle construction, venue-key
lifecycle, published anonymity analysis, pilot evidence, locked
wording, dated adoption decision) gate any public promise.
