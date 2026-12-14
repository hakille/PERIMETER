# PERIMETER × OpenXR — chemin réaliste vers une extension (brouillon local)

**Statut :** analyse locale, 2026-12-14. Aucun contact pris, rien
posté, rien promis. Les durées sont des **estimations**, pas des
engagements de Khronos ni de qui que ce soit. Base : processus
d'extension Khronos et FAQ de standardisation OpenXR (sources en
fin de document), mapping technique dans `OPENXR-MAPPING-V2.md`.

---

## 0. La vérité de départ

PERIMETER est aujourd'hui un protocole porté par une personne,
sans runtime, sans membre Khronos, sans implémentation dans un
casque. Une extension OpenXR, elle, est portée par des
**entreprises qui implémentent des runtimes**. Le chemin n'est
donc pas « écrire une spec et la soumettre », c'est « convaincre
au moins un, puis au moins deux implémenteurs de runtime que le
comportement vaut d'être standardisé, et les laisser porter
l'extension avec nous ».

Deux faits du processus Khronos cadrent tout le reste :

1. **Un non-membre peut participer au début.** La spec est
   publique, les issues/PR sur OpenXR-Docs sont ouvertes, et un
   non-membre peut enregistrer un author ID et une extension
   vendeur par merge request sur `xr.xml` (revue par l'éditeur
   de la spec : CI, style, pas d'ajout aux bitmasks core/KHR).
   L'**Advisory Panel** OpenXR est gratuit et donne accès à des
   ressources sous NDA/IP et à du feedback précoce — sans accès
   aux réunions du Working Group.
2. **La fin du chemin est membre-only.** `EXT` exige ≥ 2
   entreprises dont ≥ 1 dans le Working Group, plus l'approbation
   du WG pour les noms (namespace partagé) ; les discussions
   `EXT` se font hors de la zone IP Khronos. `KHR` exige un
   champion membre du WG, développement dans la zone IP
   (GitLab interne), approbation à la majorité du WG,
   ratification, et un test de conformité associé. Le processus
   prévient explicitement que promouvoir en `KHR` des
   contributions de non-membres pose un risque IP — les
   contributeurs externes sont encouragés à rejoindre Khronos.

Et un fait technique (mapping v2 §0.1) qui change la cible :
depuis l'accès caméra brut hors OpenXR (Meta PCA via Camera2) et
`XR_BD_camera_image`, **l'extension OpenXR seule ne protège
personne**. Le livrable qui compte est un comportement
runtime/OS ; l'extension n'est que sa surface visible côté apps.
Le chemin ci-dessous vise donc « comportement + surface », pas
« extension pour l'extension ».

## 1. Les étapes, dans l'ordre réel

### Étape 0 — Maintenant : exister dans la discussion (semaines)

- Issue #216 : relance technique avec du contenu nouveau
  (brouillon prêt, non posté : `ISSUE-216-FOLLOWUP.md`).
- Rejoindre l'**Advisory Panel** (gratuit) si les conditions
  conviennent — décision du porteur, aucun engagement pris ici.
- Canal Metaverse Standards Forum : Emily Stearns a présenté
  Amadou à Miguel Seabra Melo (vice-président du MSF, leader de
  son Ecosystem Working Group) le 2026-12-14 ; des emails ont été
  envoyés cette nuit-là à la demande d'Amadou, réponse en
  attente. Le MSF n'est **pas** un organisme de standardisation :
  il produit des recommandations, cas d'usage et exigences pour
  aider les SDO. L'ancien groupe Privacy, Cybersecurity &
  Identity a été replié dans l'Ecosystem Working Group : c'est
  donc lui la porte d'entrée actuelle pour le sujet bystander. Valeur réaliste : légitimité, vocabulaire commun,
  rencontres d'implémenteurs — pas une extension.
- **Sortie attendue :** au moins un retour technique d'un
  implémenteur, ou le silence confirmé. Le silence est aussi une
  information : il dit que le sujet n'a pas encore de porteur
  industriel.

### Étape 1 — Prototype démontrable sans fabricant (1–3 mois, estimation)

Objectif : montrer, pas décrire. Trois niveaux, du moins cher
au plus convaincant :

1. **API layer + app de démo** (PC) : état de protection simulé
   depuis un vrai signal BLE de téléphone, indicateur, gel des
   extensions de scène. Prouve l'ergonomie de l'API proposée.
2. **Monado** : brancher écoute BLE + flou passthrough + reçu
   dans le runtime open source, sur matériel supporté. C'est la
   seule « vendor extension » qu'on peut implémenter soi-même de
   bout en bout. Collabora/Monado est aussi financé par le WG
   OpenXR pour des travaux d'écosystème (FAQ Khronos) — un
   prototype Monado parle la langue du WG.
3. **Test du mode scène** : démontrer la sémantique v1 par
   présence (décision du 2026-12-14,
   `../docs/vision/DECISION-SEMANTIQUE.md` ; mapping v2 §0.2)
   avec plusieurs personnes et un casque/téléphone — signal
   entendu ⇒ tous les visages détectés floutés, aucune identité
   retenue — mesurer latence d'activation et taux de
   sur-floutage. **Pas encore fait** : aucun test BLE entre
   appareils réels n'a eu lieu. Chiffres réels, même petits,
   valent mieux qu'une spec de plus.

**Sortie attendue :** vidéo + code + chiffres, joignables à
l'issue #216 ou à une présentation MSF. Sans ça, l'étape 2 est
une demande de foi.

### Étape 2 — Première implémentation vendeur (6–18 mois, estimation)

C'est l'étape qui décide de tout. Il faut **un** runtime qui
implémente le comportement (points A–E du mapping) et accepte
de l'exposer, même sous son propre préfixe
(`XR_META_…`, `XR_VARJO_…`, `XR_ANDROID_…`, `XR_BD_…`).
Formellement, une extension vendeur peut être enregistrée par
un non-membre ; en pratique, seul le fabricant du runtime peut
implémenter la partie qui compte.

Candidats par logique d'intérêt (aucun contact pris, aucune
préférence exprimée par eux) :

| Runtime | Pourquoi ils pourraient écouter | Obstacle principal |
|---|---|---|
| **Monado / Collabora** | Open source, déjà dans l'orbite du WG, prototype possible sans eux puis avec eux | Pas de produit grand public propre ; portée limitée |
| **Varjo** | Entreprise/industriel : lieux de travail, personnes tierces filmées = sujet RH/sécurité concret ; passthrough core simple | Petit marché, priorités produit |
| **Google Android XR** | Permissions scène déjà structurées ; précédent « chaîne de permission » ; pression régulatoire EU | Énorme machine, accès lent |
| **Meta (Quest/Horizon OS)** | Plus grand parc, PCA vient d'ouvrir l'accès caméra brut : le sujet bystander devient le leur | Le plus exposé, donc le plus prudent ; historique de contrôle |
| **ByteDance/Pico** | `XR_BD_camera_image` montre qu'ils ouvrent la caméra ; différenciation possible | Accès et langue, marché EU |
| **Magic Leap / HTC / Qualcomm Spaces** | Différenciation entreprise | Ressources, priorités |

**Sortie attendue :** une extension vendeur publiée (numéro
enregistré, spec dans OpenXR-Docs) ou, à défaut, un comportement
runtime documenté publiquement par un fabricant. Même sans le
nom PERIMETER dessus, ce serait la première victoire réelle.

### Étape 3 — Multi-vendeur `EXT` (12–30 mois après l'étape 2, estimation)

Conditions formelles : ≥ 2 entreprises, ≥ 1 membre du WG,
discussions hors zone IP, approbation des noms par le WG,
champion qui porte la merge request, revue de l'éditeur.
Conditions réelles : deux runtimes qui ont implémenté quelque
chose d'assez proche pour qu'une surface commune ait du sens,
et des développeurs d'apps (moteurs : Unity, Unreal, Godot)
qui demandent la portabilité.

À ce stade, la question de l'adhésion Khronos se pose pour de
vrai. Tarifs publics constatés le 2026-12-14
(khronos.org/members) : Associate à partir de 4 000 $/an
(220 $/employé, ≤ 100 employés, sans vote), Non-Profit
9 000 $/an, Academic 1 000 $/an, Contributor 22 000 $/an
(avec vote), Promoter 90 000 $/an. Pour un porteur solo, même
l'Associate suppose une structure (la SAS envisagée pour
AULOMI est un autre sujet — ne pas mélanger sans décision
explicite) et un budget annuel réel. Alternative : être porté
par un membre allié (université, fondation, Collabora…) plutôt
qu'adhérer soi-même.

### Étape 4 — `KHR` puis core (années, si jamais)

Champion membre, majorité du WG, zone IP, ratification, test de
conformité (CTS) associé — sans test, pas de pleine application
du cadre IP. Puis, éventuellement, intégration au core lors
d'une version majeure (1.2+), comme d'autres fonctionnalités
nées en extensions vendeur. À titre d'échelle : la famille
spatial entities a mis des années à passer de surfaces vendeur
à `XR_EXT_spatial_entity` ratifié (1.1.49, 2025) et continue de
s'étendre en 1.1.65 (2026). PERIMETER, sujet de politique
autant que de technique, ira plus lentement, pas plus vite.

**Probabilité honnête :** l'étape 4 est un horizon, pas un plan.
Le plan, c'est les étapes 0–2. Un comportement runtime adopté
par deux fabricants sans jamais devenir `KHR` serait déjà un
succès complet du point de vue des personnes filmées.

## 2. Chemins parallèles qui ne passent pas par Khronos

À mener en parallèle, pas en secours — ils peuvent aboutir
avant, et ils renforcent le dossier OpenXR :

- **Guideline / profil de comportement** via le MSF (Ecosystem
  Working Group, qui porte désormais l'ancien périmètre Privacy,
  Cybersecurity & Identity) : « ce qu'un runtime devrait faire
  face à un signal bystander » — en mode scène, sans API
  nouvelle.
- **Niveau OS** : Android/Horizon OS gouvernent déjà l'accès
  caméra par permissions ; une politique OS « signal présent ⇒
  flux flouté pour toutes les apps » est techniquement le point
  A du mapping. C'est là que la protection se joue, OpenXR ou non.
- **Lieux d'abord** (stratégie existante du projet, SPEC.md §10) :
  écoles, gyms, hôpitaux, coworking — adoption visible sans
  attendre aucun fabricant de casques.
- **Régulateurs** : CNIL/EDPB ont déjà appelé à des signaux
  lisibles par machine et à des indicateurs d'enregistrement
  apparents (SPEC.md §8.5) ; un signal reconnu par un régulateur
  crée la demande que les fabricants suivent. Aucune affirmation
  juridique n'est faite ici : PERIMETER reste un signal technique
  volontaire, pas un droit.

## 3. Alliés à trouver (par rôle, pas par nom inventé)

1. **Un implémenteur runtime** (étape 2) — l'allié sans lequel
   rien ne bouge. Monado/Collabora est le plus accessible.
2. **Un champion membre du WG** — requis formellement pour
   `KHR`, utile dès `EXT`. Se trouve via l'Advisory Panel, le
   MSF, ou un implémenteur convaincu.
3. **Un moteur** (Unity/Unreal/Godot) qui expose l'état de
   protection aux développeurs d'apps — crée la demande côté apps.
4. **Une voix privacy crédible** : recherche académique
   bystander, ONG, ou régulateur — pour que le sujet ne soit pas
   porté par le seul inventeur du signal.
5. **Un lieu pilote** avec casques (formation, santé, industrie)
   où des tiers sont filmés — le cas d'usage qui parle aux
   fabricants entreprise.
6. **Un juriste IP/standards** avant toute contribution formelle
   à un processus `KHR` (cadre IP Khronos, licences, brevets) —
   et avant de signer quoi que ce soit.

## 4. Prérequis à régler avant l'étape 2

- [x] Décider la sémantique : **mode scène / protection par
      présence, sémantique v1** — décision du coordinateur le
      2026-12-14 (`../docs/vision/DECISION-SEMANTIQUE.md`) ;
      protection par personne = feuille de route v2+, jamais
      promesse v1.
- [ ] Mettre à jour `SPEC-OPENXR.md` en conséquence (v0.1 dit
      encore « per person ») — hors du périmètre de la passe
      d'alignement du discours public, à faire par le périmètre
      specs ; tant que ce n'est pas fait, ne pas prétendre que la
      spec v0.1 décrit déjà le mode scène.
- [ ] Trancher le nom de travail de l'extension et vérifier la
      disponibilité d'un author ID (règles du style guide
      Khronos) — sans déposer quoi que ce soit sans accord.
- [ ] UUID BLE : provisoire et non attribué (SPEC-V2 §2.1) ;
      un fabricant demandera la voie Bluetooth SIG ou une
      alternative. Préparer la réponse.
- [ ] Chiffres : latence, sur-floutage, coût détection de
      visages sur un SoC XR réel (étape 1).
- [ ] Réponse écrite aux objections connues : usurpation/DoS,
      contournement Camera2, reçu qui ne prouve pas
      l'honnêteté, compte exact = fuite (mapping v2 §9).
- [ ] Structure porteuse si adhésion un jour envisagée
      (coûts §1 étape 3) — pas avant l'étape 2.

## 5. Ce qui peut tuer le chemin (et quoi faire)

- **Silence du WG** (état actuel de #216) → contenu nouveau +
  prototype, pas de relances vides ; passer par MSF/Advisory Panel.
- **« C'est un sujet OS, pas OpenXR »** → c'est en partie vrai
  (§0) ; l'accepter et demander le minimum OpenXR utile :
  état/événement pour les apps + comportement runtime documenté.
- **« Le flou de tous les visages est inacceptable en produit »**
  → cas d'usage entreprise/lieux d'abord, où c'est une
  fonctionnalité, pas un défaut.
- **Un fabricant implémente sa propre version fermée** → c'est
  quand même une victoire pour les personnes ; pousser ensuite
  l'interopérabilité du signal (c'est lui, le standard qui compte).
- **Fatigue du porteur solo** → les étapes 0–1 sont tenables
  seul ; l'étape 2 exige un allié, pas plus d'heures.

## Sources (2026-12-14)

- Khronos, *OpenXR Working Group Extension Processes* —
  https://registry.khronos.org/OpenXR/specs/1.0/extprocess.html
- Khronos, *OpenXR Standardization Process FAQ* (Advisory Panel,
  membre vs adopter, CTS, chemin vendeur → EXT → core) —
  https://www.khronos.org/openxr/openxr-standardization-process-faq
- Khronos, adhésion et tarifs —
  https://www.khronos.org/members/
- Khronos, releases OpenXR-Docs (spatial entities, `XR_BD_camera_image`) —
  https://github.com/KhronosGroup/OpenXR-Docs/releases
- Metaverse Standards Forum, groupes de domaine (Privacy,
  Cybersecurity & Identity ; processus, pas un SDO) —
  https://metaverse-standards.org/news/blog/metaverse-standards-forum-continues-to-expand-domain-activities/

Documents PERIMETER : `OPENXR-MAPPING-V2.md` (même dossier),
`../SPEC.md`, `../SPEC-V2.md`, `../SPEC-OPENXR.md`.
