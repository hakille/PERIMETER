# ANALYSE — PERIMETER, analyse honnête et profonde

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Date :** 2026-12-07
**Statut :** analyse de travail, pas une étude de marché
professionnelle. Les faits cités sont ceux du projet
(`README.md`, `SPEC.md`, `CONTACTS-MONDE.md`) avec leurs
sources ; les projections sont étiquetées comme des
projections ; les jugements sont étiquetés comme des jugements.
Aucun partenariat, aucune approbation, aucune couverture de
presse n'est inventée ici.

---

## 1. Le problème, précisément

Aujourd'hui, une personne n'a **aucun moyen de dire, dans
une forme qu'une machine peut obéir, « ne m'enregistre pas »**.
C'est le trou exact que PERIMETER bouche :

- On peut demander à voix haute à quelqu'un de ne pas nous
  photographier — mais pas à ses lunettes, pas à sa caméra
  de surveillance, pas à un robot de livraison.
- On peut mettre un panneau « défense de photographier » —
  mais un panneau n'est pas lisible par une machine, et il
  ne produit aucune preuve.
- On peut porter plainte après coup (RGPD) — mais c'est
  après coup, lent, et ça ne floute rien en direct.

PERIMETER ne crée pas le droit de refuser : il crée le
**moyen technique** de le dire, au moment où ça compte —
avant la capture, pas après.

---

## 2. Marché et timing — pourquoi maintenant, pourquoi pas avant

### 2.1 Les faits (sourcés, projet)

- **CNIL, janvier 2026, enquête n = 2 128** : 67 % des
  personnes interrogées disent que les lunettes connectées
  posent un risque pour la vie privée ; 81 % disent que le
  risque d'être photographié/filmé sans consentement est
  *plus élevé avec des lunettes qu'avec un smartphone* ;
  environ 9 sur 10 trouveraient perturbant d'être enregistré
  sans être informé. Source : CNIL, « Smart glasses: the
  CNIL calls for vigilance »,
  https://www.cnil.fr/en/smart-glasses-cnil-calls-vigilance
- **Meta a vendu environ 7 millions de lunettes connectées
  en 2025, soit plus de 3 fois plus qu'en 2024**
  (EssilorLuxottica, via le rapport de recherche). Les
  lunettes Ray-Ban Display ont été lancées aux États-Unis
  le 30 septembre 2025 à 799 $.
- **États-Unis, août 2026, enquête n > 1 000** : 72 %
  s'inquiètent d'être enregistrés secrètement par des
  appareils portables ; 85 % soutiennent un indicateur
  visible d'enregistrement ; seulement 4 % des
  propriétaires disent toujours prévenir quand ils
  enregistrent.
- **CEPD, 13 octobre 2026** : l'enregistrement doit être
  clairement apparent (cité dans `SPEC.md` §8 et `GLASSES.md`).
- **Règlement (UE) 2024/1183 (EUDI Wallet, non intégré à
  PERIMETER)** : chaque État membre offre au moins un
  portefeuille d'identité numérique
  européen gratuit au plus tard le 24 décembre 2026 ; banques,
  énergie, transports, santé, télécoms et grandes plateformes
  relèvent d'obligations d'acceptation limitées à certaines catégories, à la demande volontaire de l'utilisateur (pas une acceptation générale de PERIMETER).

### 2.2 Les projections (étiquetées comme telles — pas des faits)

- **TrendForce (projection)** : 950 000 lunettes AR
  expédiées en 2026 → 32,11 millions en 2030. C'est une
  projection d'analystes, pas un fait. Elle ne sert qu'à
  une chose : la direction est à la hausse, l'ordre de
  grandeur du marché des lunettes va changer en 4 ans.
- **Projection de travail (nôtre, pas sourcée)** : les robots
  de livraison, les voitures avec caméras 360° et les
  sonnettes connectées suivent la même courbe que les
  lunettes — des capteurs qui se déplacent, qu'on ne voit
  pas toujours, et qu'on ne peut pas interpeller. Aucun
  chiffre n'est avancé ici parce qu'aucun n'a été vérifié.

### 2.3 Pourquoi pas avant 2026 — et pourquoi 2026 est le moment

Trois choses se sont alignées en 2026, et aucune n'existait
ensemble avant :

1. **Les lunettes sont devenues un produit de masse**
   (7 millions en 2025). Avant, le problème était théorique ;
   maintenant, il est visible dans la rue — et les régulateurs
   s'en sont saisis (CNIL janvier 2026, CEPD octobre 2026).
2. **Le BLE est partout, et les OS tournent déjà les
   identifiants.** iOS et Android fournissent des adresses
   MAC aléatoires et tournantes, des trousseaux de clés, des
   API de diffusion BLE : le socle technique du signal existe
   sans rien inventer.
3. **L'EUDI Wallet arrive** (décembre 2026). Pour la première
   fois, il existe un cadre européen pour une clé de
   signature portée par la personne, sans créer une identité
   d'État dans le signal. PERIMETER n'en a pas besoin pour
   exister — mais il en aura besoin pour être vérifiable par
   un tiers à grande échelle.

**Jugement :** la fenêtre est maintenant, et elle est de
quelques années. Si PERIMETER n'existe pas quand les
lunettes deviennent banales, le réflexe sera « on ne peut
rien y faire » — et les régulateurs imposeront une solution
descendante (interdiction, indicateur obligatoire, registre),
sans qu'une couche volontaire et légère ait eu sa chance.

---

## 3. Ce qui existe déjà — concurrents et alternatives

PERIMETER n'arrive pas dans un désert. Voici ce qui existe,
ce que ça fait, et ce qui manque — par catégorie. Aucun
produit n'est présenté comme partenaire ou comme concurrent
déclaré : ce sont des approches existantes, publiques.

### 3.1 Les approches existantes

| Approche | Ce qu'elle fait | Ce qui manque pour notre problème |
|---|---|---|
| **Indicateur visible d'enregistrement** (LED sur les Ray-Ban Meta, point vert/orange iOS/Android quand la caméra est active) | Dit *que* ça enregistre, à ceux qui regardent | Ne dit pas *qui* refuse ; ne floute personne ; ne donne aucun reçu. C'est une information, pas une réponse. |
| **Floutage après coup** (flou d'arrière-plan en visio, floutage de visages dans les photos partagées) | Floute après la capture, sur décision de celui qui filme | Trop tard : l'image existe déjà. Et c'est celui qui filme qui décide, pas la personne filmée. |
| **Panneau / signalétique « vidéosurveillance »** (obligatoire, RGPD) | Informe qu'une zone est filmée | Pas lisible par une machine, pas de refus possible, pas de reçu. |
| **Plainte / droit d'opposition (RGPD)** | Permet de s'opposer après coup, de demander l'effacement | Après coup, lent, individuel, sans effet en direct. |
| **Do Not Track (DNT, navigateur)** | Un signal « ne me suivez pas » envoyé par le navigateur | **Précédent le plus important — et le plus inquiétant** : un signal volontaire, sans contrainte, largement ignoré par les sites. Voir §3.2. |
| **Global Privacy Control (GPC)** | Un signal « ne pas vendre / partager mes données », porté par le navigateur | Similaire à DNT, mais avec un appui juridique en Californie (CCPA) : la leçon est que le signal seul ne suffit pas, l'appui juridique aide. |
| **`robots.txt`** | Un fichier lisible par les machines qui dit aux robots ce qu'ils peuvent explorer | Le modèle de PERIMETER — mais pour des *pages web*, pas pour des *personnes*, et sans reçu. |
| **C2PA (provenance des contenus)** | Signe la provenance d'un fichier (qui l'a créé, modifié) | Parle du fichier, pas de la capture : elle dit d'où vient une image, pas si la personne dedans avait refusé. Complémentaire, pas concurrente (voir `CONTACTS-MONDE.md` §1.5). |
| **Reconnaissance faciale avec opt-out** (listes d'exclusion chez certains vendeurs) | Permet de demander à ne pas être identifié | Centralisé, il faut donner son visage pour être exclu — l'inverse de PERIMETER. Et ça ne floute pas. |
| **EUDI Wallet (présentation sélective)** | Permet de prouver un attribut sans révéler le reste | Ne contient pas de signal « ne me capte pas » aujourd'hui ; c'est un porteur possible, pas une solution (voir `EUDI.md`). |

### 3.2 La leçon de Do Not Track — le précédent à ne pas répéter

Do Not Track (DNT) est le fantôme qui hante PERIMETER, et
il faut le regarder en face :

- **Ce que DNT a fait :** un navigateur envoyait `DNT: 1` —
  « ne me suivez pas ». Simple, gratuit, volontaire, standardisé
  dans une spec W3C.
- **Ce qui s'est passé :** la plupart des sites l'ont ignoré.
  Sans contrainte, sans bénéfice visible pour celui qui
  respecte, sans preuve de respect, le signal est mort.
  Les navigateurs l'ont retiré ou cessé de le promouvoir.

**Ce que PERIMETER fait différemment — et ce qui reste à prouver :**

| Différence | Pourquoi ça aide | Ce qui reste à prouver |
|---|---|---|
| **Le reçu** : la personne voit qui a respecté | DNT n'avait aucune preuve ; PERIMETER en a une, vérifiable localement | Que les lieux émettent vraiment des reçus, et que les gens les lisent |
| **Le lieu y gagne** : panneau visible, argument de confiance, clientèle | DNT ne rapportait rien à celui qui respectait | Qu'un lieu gagne réellement des clients avec le panneau (pilote `PILOT.md`) |
| **Le signal est local et court** (quelques mètres, 15 min) | DNT suivait l'utilisateur partout sur le web ; PERIMETER ne suit personne | Que la portée courte suffit (test BLE réel, 2–3 m) |
| **Vigilance des régulateurs** (CNIL, CEPD — ni approbation ni demande de PERIMETER) | DNT n'avait pas ce contexte de vigilance/transparence | Qu'un régulateur cite PERIMETER ou un format équivalent dans ses lignes directrices |

**Jugement honnête :** ces différences sont réelles, mais
aucune n'a encore été prouvée sur le terrain. DNT est la
raison pour laquelle la v1.0 exige un lieu réel et des
reçus réels — pas seulement du code. Si le pilote montre
que les lieux ne gagnent rien et que les gens ne lisent
pas les reçus, PERIMETER mourra comme DNT, et il faudra
le reconnaître (voir `VISION.md` §5, futur C).

### 3.3 Qui pourrait faire la même chose — et pourquoi ce n'est pas encore fait

- **Un fabricant de lunettes** (Meta, Apple, Google) pourrait
  ajouter un « mode respect » à ses lunettes demain — et le
  faire mieux que PERIMETER, avec du matériel dédié. Pourquoi
  ne le fait-il pas ? Parce que ça ne rapporte rien
  directement, et que ça suppose d'admettre que ses lunettes
  posent un problème. C'est un risque (voir §5), pas une
  certitude : un fabricant pourrait aussi adopter PERIMETER
  pour montrer qu'il est responsable — c'est la vague 2 de
  `CONTACTS-MONDE.md`.
- **Un régulateur** pourrait imposer un format de signal.
  C'est le risque d'incompatibilité (voir `PLAN.md`) : si
  la CNIL ou le CEPD exige un autre format, PERIMETER doit
  être assez petit pour s'y mapper — c'est pour ça que la
  spec tient en quelques pages.
- **Un autre projet open source** pourrait proposer un signal
  concurrent. C'est sain : PERIMETER n'a pas besoin d'être
  le seul, il a besoin que *quelque chose* de petit, local
  et vérifiable existe. Si un meilleur signal apparaît, la
  bonne décision est de converger, pas de se battre.

---

## 4. Forces, faiblesses, opportunités, menaces (SWOT)

### Forces

- **Petit et lisible.** La spec PERIMETER-1 tient en quelques
  pages ; le cœur Rust est zéro-dépendance sans le flag
  Ed25519 ; le SDK Web est zéro-dépendance. Un développeur
  peut tout lire en une journée.
- **Local d'abord, sans compte, sans cloud.** Aucune donnée
  à fuiter, aucun serveur à pirater, aucun compte à créer.
  C'est un argument de confiance qu'aucun concurrent
  centralisé ne peut égaler.
- **Vérifiable.** Reçu avec hash et signature du lieu,
  clé publique publiée, code ouvert. La confiance ne repose
  pas sur une promesse.
- **Le bon ordre : lieux d'abord.** Les lieux ont un devoir
  de vigilance et un panneau visible ; ils n'ont pas besoin
  d'attendre les plateformes. C'est la seule stratégie qui
  ne dépend pas d'une décision de Meta, Google ou Apple.
- **Code réel, testé.** Cœur Rust 0.5.0 : 32 tests verts
  (34 avec le flag Ed25519) ; SDK Web : 19 tests Node,
  hash vérifié contre la crate Rust ; échange complet simulé
  de bout en bout. Ce n'est pas une maquette en papier.

### Faiblesses

- **Rien n'est prouvé sur appareil réel.** BLE, GATT, apps
  natives, FaceDetector : câblés, jamais testés entre deux
  appareils réels. La v1.0 (6 éléments, `ROADMAP.md`) n'a
  aucun élément coché. Tout le projet repose encore sur une
  promesse de test.
- **Projet solo.** Un développeur, Amadou. Pas d'équipe,
  pas de relecteur permanent, pas d'audit externe. Si
  Amadou s'arrête, le projet s'arrête — sauf si une
  communauté existe (voir `CONTRIBUTING.md`, à faire vivre).
- **Volontaire.** Aucune contrainte : une caméra peut
  ignorer le signal sans conséquence immédiate. C'est la
  faiblesse structurelle du modèle `robots.txt` — et la
  raison pour laquelle le reçu et le panneau sont essentiels.
- **Pas de modèle économique.** Aucun revenu prévu, aucun
  financement. Les coûts sont petits (voir §6) mais réels :
  comptes boutiques, temps, déplacements. Un projet sans
  argent peut durer des années en solo — mais pas recruter.
- **Dépendant du test des lieux.** Si les 10 premiers lieux
  refusent, le projet n'a pas de preuve. Le critère d'arrêt
  est écrit (`PLAN.md`), mais il sera dur à appliquer.

### Opportunités

- **Les régulateurs ont posé la question.** CNIL (janvier
  2026) et CEPD (octobre 2026) ont dit que l'enregistrement
  doit être apparent et que les lunettes posent un risque.
  PERIMETER est une réponse implémentable à une question
  déjà posée — pas une solution en quête d'un problème.
- **L'EUDI Wallet arrive** (décembre 2026). Une clé de
  signature portée par la personne, sans identité dans le
  signal : c'est le chaînon qui rend le signal vérifiable
  par un tiers à grande échelle.
- **Les lieux veulent se distinguer.** Confiance, panneau
  visible, argument commercial : pour un café, une salle de
  sport, un coworking, respecter PERIMETER coûte zéro euro
  et se voit. C'est un argument de vente, pas un coût.
- **La standardisation est ouverte.** W3C (Community Group)
  et IETF (Internet-Draft) acceptent les discussions
  publiques d'un petit protocole — c'est la vague 1 de
  `CONTACTS-MONDE.md`, et elle ne coûte qu'un message.
- **Les robots et les voitures arrivent.** Lunettes, robots
  de livraison, voitures avec caméras 360° : le nombre de
  capteurs qui se déplacent ne fera qu'augmenter. Le
  problème grandit — la solution, si elle existe, grandit
  avec lui.

### Menaces

- **Les géants ignorent PERIMETER.** Meta, Google, Apple
  ne respectent pas le signal ; sans eux, le cas d'usage
  le plus visible (les lunettes) reste sans effet.
  Mitigation : commencer par les lieux, là où la loi mord
  déjà et où respecter est un argument de vente (voir
  `PLAN.md`, risques).
- **Un régulateur impose un format incompatible.** La CNIL
  ou le CEPD exige un autre signal. Mitigation : spec
  minuscule, mappable sur ce qu'ils exigeront (voir
  `PLAN.md`).
- **Un fabricant lance son propre signal propriétaire.**
  Un signal fermé, lié à un compte, avec des données
  centralisées — qui tue le signal ouvert par la taille.
  Mitigation : PERIMETER est ouvert (Apache-2.0), petit,
  et déjà public ; la convergence est préférable à la
  concurrence (voir §3.3).
- **Abus / usurpation.** Quelqu'un diffuse « ne me capte
  pas » pour échapper à une caméra de sécurité légitime.
  Mitigation : les drapeaux sont des demandes, pas des
  droits sur la sécurité / CCTV (SPEC.md §8).
- **Fatigue des bannières.** PERIMETER devient un pop-up
  à chaque coin de rue, ignoré comme les cookies.
  Mitigation : réglé une fois, silencieux par défaut,
  vérifiable par le reçu (SPEC.md §8).
- **Détournement de l'appariement.** Un appariement
  signal↔visage servirait à identifier justement ceux qui ont
  refusé. Mitigation décidée le 2026-12-14 : **aucun
  appariement en sémantique v1** — mode scène, toute la scène
  protégée, aucune identité retenue, code ouvert, visage jamais
  envoyé. Le risque résiduel est le sur-floutage et l'abus, pas
  l'association. Par personne = v2+ seulement.
- **Un incident de sécurité.** Une faille qui permet de
  suivre des personnes via leur signal, ou de falsifier
  des reçus à grande échelle. Mitigation : rotation des
  identifiants et des clés, pas de liste centrale,
  signalement public (`SECURITY.md`, « Reporting a vulnerability »), audit externe
  à prévoir avant la v1.0 (voir `VERSIONS.md`).

---

## 5. Les risques qui peuvent tuer PERIMETER — et ce qui les mitige

| # | Risque mortel | Probabilité (jugement) | Mitigation | Signe d'alerte |
|---|---|---|---|---|
| 1 | **Indifférence des lieux** : après 10 lieux contactés, aucun n'accepte même le panneau | Moyenne — c'est le risque n° 1 | Demander pourquoi, corriger la spec et le pitch, pivoter vers KNOCK si le besoin exprimé est ailleurs (`PLAN.md`, critères d'arrêt) | 0 lieu après 10 contacts |
| 2 | **DNT, deuxième édition** : le signal est ignoré par les fabricants, les reçus ne sont pas lus | Moyenne | Lieux d'abord (preuve physique), reçu vérifiable, régulateurs en vague 1 | 1 lieu pilote sans suite, 0 reçu vérifié en 3 mois |
| 3 | **Standard imposé incompatible** : un régulateur exige un autre format | Faible à moyenne | Spec minuscule et mappable ; discussion ouverte W3C / IETF en vague 1 | Une ligne directrice qui définit un format différent |
| 4 | **Signal propriétaire d'un géant** : Meta / Apple / Google lance son propre signal fermé | Moyenne | Ouvert, public, déjà implémenté ; proposer la convergence, pas la guerre | Annonce d'un signal propriétaire fermé |
| 5 | **Abus médiatisé** : « PERIMETER aide les criminels à échapper aux caméras » | Faible mais impact maximal | SPEC.md §8 est explicite (demandes, pas droits sur la sécurité) ; communication prête (`PRESS.md`) ; ne jamais promettre l'invisibilité | Un article qui présente PERIMETER comme un outil d'évasion |
| 6 | **Faille de sécurité** : suivi via le signal, faux reçus à grande échelle | Faible | Rotation 15 min / 30 jours, pas de central, audit externe avant v1.0, signalement public | Un rapport de vulnérabilité confirmé |
| 7 | **Épuisement du solo** : Amadou s'arrête, personne ne reprend | Moyenne | Documentation complète, `CONTRIBUTING.md`, code petit et lisible, communauté à construire dès la v1.0 | 3 mois sans commit ni réponse aux issues |
| 8 | **Le test réel échoue** : BLE / GATT ne marchent pas entre deux téléphones, ou la démo n'est pas comprise en 10 secondes | Moyenne | Tester tôt (v1.0, éléments 1–2), simplifier la démo avant la spec, noter les échecs dans `PROJECT.md` | Test BLE négatif deux fois de suite |

**Le plus grand risque, en une phrase :** l'indifférence —
que personne, ni lieu ni fabricant ni régulateur, ne voie
l'intérêt de respecter un signal volontaire. Tout le reste
(technique, sécurité, standardisation) se corrige ; l'indifférence
ne se corrige qu'en prouvant, avec un lieu réel, que respecter
rapporte quelque chose.

---

## 6. Ce qui prouverait que ça marche — et ce qui prouverait que ça a échoué

### Ça marche si… (preuves, dans l'ordre)

1. **Un lieu réel** affiche le panneau, publie
   `.well-known/perimeter` et émet des reçus pendant 1 jour
   (kit pilote `PILOT.md`), puis décide de continuer une
   semaine. **C'est la preuve n° 1 — sans elle, rien d'autre
   ne compte.**
2. **Trois personnes extérieures** comprennent la démo en
   10 secondes sans explication (`TEST-PHONE.md`).
3. **Le BLE et le GATT marchent entre deux téléphones** à
   2–3 m, avec rotation de l'identifiant et reçu vérifié.
4. **Un régulateur ou un standardisateur répond** — même
   pour critiquer (vague 1, `CONTACTS-MONDE.md`).
   Au 2026-12-07, Amadou a validé l'envoi de tous les
   messages ; le premier courriel (W3C) a été envoyé, les
   autres envois sont suivis dans `CONTACTS-MONDE.md` et
   `PARIS.md`.
5. **Un fabricant ou un développeur de caméras** utilise le
   SDK Web (`sdk-web/honour.js`) ou le cœur Rust dans une
   vraie caméra, même en bêta.
6. **Les lieux se recommandent entre eux** : un deuxième
   lieu vient parce que le premier lui en a parlé — pas
   parce qu'Amadou l'a démarché.

### Ça a échoué si… (à reconnaître, pas à nier)

1. **Après 10 lieux contactés, aucun n'accepte le panneau.**
   → Arrêter de coder, demander pourquoi, pivoter vers
   KNOCK (`PLAN.md`, critères d'arrêt).
2. **Après 3 mois de pilote, aucun reçu vérifié, aucun
   visiteur ne lit les reçus.** → Le reçu ne sert à rien :
   le corriger ou l'abandonner, pas l'étendre.
3. **La démo n'est pas comprise en 10 secondes par 3
   personnes extérieures, deux fois de suite.** → Simplifier
   la démo, pas la spec.
4. **Un régulateur impose un format incompatible et
   PERIMETER ne peut pas s'y mapper.** → Converger vers le
   format imposé, ou archiver proprement.
5. **Amadou n'a plus le temps ni l'envie, et personne ne
   reprend.** → Archiver le dépôt proprement, publier ce
   qui a été appris, ne pas laisser un projet fantôme.

**Règle :** l'échec se reconnaît à des faits (0 lieu, 0 reçu,
0 réponse), pas à un sentiment. Les critères sont écrits
avant, pour qu'on ne les déplace pas après.

---

## 7. Sources

- CNIL, janvier 2026, enquête n = 2 128 — 67 % / 81 % /
  ~9 sur 10. https://www.cnil.fr/en/smart-glasses-cnil-calls-vigilance
- Meta, ~7 millions de lunettes connectées vendues en 2025,
  > 3× 2024 (EssilorLuxottica, via le rapport de recherche).
- États-Unis, août 2026, enquête n > 1 000 — 72 % / 85 % / 4 %.
- CEPD, 13 octobre 2026 — l'enregistrement doit être
  clairement apparent.
- Règlement (UE) 2024/1183 (EUDI Wallet) — portefeuille au
  plus tard le 24 décembre 2026 ; acceptation obligatoire au
  plus tard le 24 décembre 2027.
- `robots.txt` — proposé par Martijn Koster, février 1994 ;
  standard de fait en juin 1994 ; RFC 9309 en 2022.
- TrendForce — **projection** : 950 000 lunettes AR expédiées
  en 2026 → 32,11 millions en 2030. Projection, pas un fait.
- État du projet au 2026-12-07 : `README.md`, `SPEC.md`,
  `SPEC-V2.md`, `SPEC-GATT.md`, `SECURITY.md`, `ROADMAP.md`,
  `CONTACTS-MONDE.md`, `OUTREACH.md`, `PILOT.md`,
  `CHANGELOG.md` (v0.1 → v0.5).

## 8. English summary

Honest deep analysis. Market/timing: smart glasses are now
mass-market (Meta ~7M in 2025), regulators have asked the
question (CNIL Jan 2026, EDPB Oct 2026), BLE and EUDI Wallet
make the signal technically possible now. Existing approaches
(recording LEDs, post-capture blur, CCTV signage, GDPR
complaints, Do Not Track, GPC, robots.txt, C2PA, face
opt-out lists) all miss the core: a machine-readable refusal
before capture, with a verifiable receipt. The Do Not Track
precedent is the key lesson: a voluntary signal without
proof, benefit, or regulator backing dies — PERIMETER answers
with receipts, a benefit for venues, and regulators first.
Biggest risk: indifference — no venue, manufacturer or
regulator cares. Success is proven by a real venue, a real
BLE/GATT test, and real verified receipts; failure is proven
by 0 venues after 10 contacts, and must be recognised, not
denied.
