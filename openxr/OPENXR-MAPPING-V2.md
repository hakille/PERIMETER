# PERIMETER × OpenXR — mapping technique approfondi (v2, brouillon local)

**Statut :** document de travail local, 2026-12-14. Pas un standard,
pas une extension OpenXR, **aucun accord avec Khronos ni avec aucun
fabricant de runtime**. Il approfondit `../SPEC-OPENXR.md` (v0.1,
non modifié) à partir d'une recherche web du 2026-12-14 (sources
en fin de document). Rien ici n'affirme qu'OpenXR ou un runtime
quelconque supporte PERIMETER aujourd'hui. Sémantique alignée
le 2026-12-14 sur la décision mode scène
(`../docs/vision/DECISION-SEMANTIQUE.md`).

**Contexte :** Emily Stearns (Khronos) a suggéré le 2026-12-08 de
mapper PERIMETER sur OpenXR ; issue publique
KhronosGroup/OpenXR-Docs#216, miroir interne KHR:openxr/openxr#2890,
aucun commentaire humain à ce jour (état donné par le porteur du
projet, non revérifié ici — la recherche web n'a pas retrouvé le
contenu de l'issue).

---

## 0. Deux corrections honnêtes par rapport à la v0.1

La recherche invalide ou fragilise deux affirmations de
`SPEC-OPENXR.md`. Elles sont signalées ici plutôt que corrigées en
silence, et le document v0.1 n'est pas modifié (décision du porteur
requise pour le mettre à jour).

### 0.1 « Les apps ne voient jamais les images brutes » — plus vrai

La v0.1 (§1) fonde tout le mapping sur : *« In OpenXR, apps never
see raw camera frames. »* C'était le modèle historique du
passthrough composé par le runtime, et ça reste vrai **dans**
OpenXR pour `XR_FB_passthrough` et
`XR_ANDROID_passthrough_camera_state` (état seulement, pas de
pixels). Mais ce n'est plus vrai du système complet :

- **Meta Passthrough Camera API** (Quest 3 / 3S, Horizon OS v74+) :
  les apps accèdent aux images RGB des caméras frontales via
  l'**Android Camera2 API, hors OpenXR**, avec la permission
  `horizonos.permission.HEADSET_CAMERA` (ou `android.permission.CAMERA`),
  passthrough activé. Meta documente jusqu'à 1728×1728 sur
  Quest 3/3S (Horizon OS v209+). Source : documentation Meta
  Developers (voir §10).
- **`XR_BD_camera_image`** (ByteDance/Pico, extension vendeur
  publiée dans la spec 1.1.63, 2026-09-01) : accès aux images
  caméra **dans** OpenXR, par extension vendeur.

**Conséquence pour PERIMETER :** un mapping purement OpenXR ne
suffit plus. Si le runtime floute le passthrough mais que la même
app lit les images brutes via Camera2, la protection est
contournée par construction. Le point d'application réel est
donc **le service caméra de l'OS / le HAL**, avec OpenXR comme
une des surfaces à gouverner — pas l'inverse. Toute proposition
au groupe de travail doit le dire explicitement, sinon elle sera
démontée au premier commentaire d'un implémenteur.

### 0.2 « Décider par personne dans le champ » — problème d'association non résolu

La v0.1 (§2) suppose que le runtime décide « per person in view ».
Or le signal BLE dit *« une protection de scène est demandée à quelques
mètres »*, il ne dit pas **laquelle** des personnes visibles
c'est. Associer un `ephemeral_id` à un visage détecté exigerait
soit une corrélation (RSSI, direction, timing) fragile et
potentiellement identifiante, soit un geste d'appariement
explicite — les deux contredisent les lignes rouges du projet
(pas d'identification des personnes qui refusent, SPEC.md §8.4).

**Sémantique décidée (2026-12-14) : protection par présence —
mode scène — pas par attribution.** Décision du coordinateur,
dans le mandat de délégation technique d'Amadou ; raisonnement
complet dans `../docs/vision/DECISION-SEMANTIQUE.md`. C'est la
**sémantique v1** du projet (à ne pas confondre avec le format
PERIMETER-2 ni avec ce mapping « v2 ») : elle s'applique à tout
le discours public, pas seulement à OpenXR.

- Dès qu'un signal valide avec `no-face` est entendu à proximité,
  le runtime floute **tous les visages détectés** dans le
  passthrough et dans tout flux caméra livré aux apps, tant que
  le signal est présent (avec hystérésis, §6).
- Idem `no-voice` : pas de transcription ni de rétention audio
  brut pendant la présence du signal, plutôt qu'une diarisation
  attribuant chaque voix.
- Le sur-floutage (flouter aussi des personnes qui n'ont rien
  demandé) est le prix de la non-identification. C'est cohérent
  avec la règle d'or (SPEC.md §4 : en cas de doute, le plus
  protecteur) et avec SPEC-V2 §2.5 (flouter sur indice non signé
  est sans danger). C'est aussi un argument de design à assumer
  publiquement : PERIMETER protège une **zone**, pas un visage
  désigné.
- Une attribution par personne est une feuille de route
  **sémantique v2+**, jamais une promesse v1 : elle exigerait un
  mécanisme d'association qui n'identifie pas (candidat
  principal : appariement explicite et consenti, la personne se
  désigne), une évaluation adversariale, des mesures sur
  appareils réels, un repli obligatoire sur le mode scène en cas
  d'incertitude, et une nouvelle décision datée. Aucune date.

Cette sémantique simplifie tout le reste : pas besoin de suivre
des identités, pas de base de visages, décision binaire par
session/zone.

---

## 1. État d'OpenXR pertinent (vérifié 2026-12-14)

- **Version :** core 1.1 (2024-04-15) ; releases de spec 1.1.x
  fréquentes — 1.1.65 (2026-10-16) est la plus récente retrouvée.
  OpenXR 1.2 n'est pas sorti (annoncé « ? » dans les supports
  Khronos 2025).
- **Architecture :** application → loader → API layers optionnelles
  → runtime. Le runtime possède les capteurs, la composition, les
  permissions et les indicateurs ; la spec définit ce qu'une app
  peut demander et comment un refus se signale
  (ex. `XR_ERROR_PERMISSION_INSUFFICIENT`), pas la politique de
  données. C'est exactement la frontière où PERIMETER doit se
  brancher.
- **Passthrough : pas d'extension portable.** Chaque vendeur a la
  sienne :
  - Meta : `XR_FB_passthrough` (couche de composition
    `XrCompositionLayerPassthroughFB`, styles, passthrough
    sélectif/projeté), plus `XR_META_passthrough_preferences`,
    `XR_META_passthrough_color_lut`, etc.
  - Google/Android XR : `XR_ANDROID_passthrough_camera_state`
    (état de disponibilité caméra), 
    `XR_ANDROID_composition_layer_passthrough_mesh` ; permissions
    Android `SCENE_UNDERSTANDING_COARSE/FINE` selon la surface.
  - Varjo : passthrough par le core — `XR_ENVIRONMENT_BLEND_MODE_ALPHA_BLEND`
    dans `XrFrameEndInfo` ; extensions propres
    `XR_VARJO_environment_depth_estimation`,
    `XR_VARJO_composition_layer_depth_test`,
    `XR_VARJO_marker_tracking`.
  - Aucune de ces surfaces n'expose, à notre connaissance, de
    point d'accroche « région protégée à flouter » : la
    composition du passthrough est interne au runtime.
- **Compréhension de scène :** famille ratifiée
  `XR_EXT_spatial_entity` (+ anchor, plane/marker/image/object/
  mesh tracking, persistence ; 1.1.49 → 1.1.65), et surfaces
  vendeur `XR_FB_scene`/`XR_FB_scene_capture`,
  `XR_META_spatial_entity_room_mesh`, `XR_ANDROID_scene_meshing`,
  `XR_MSFT_scene_understanding`, `XR_ML_world_mesh_detection`,
  profondeurs `XR_META_environment_depth` /
  `XR_VARJO_environment_depth_estimation` /
  `XR_ANDROID_depth_texture`. Un mesh de pièce ou une carte de
  profondeur peut contenir la **forme des personnes présentes** :
  `no-retain` doit donc couvrir mesh, profondeur et entités
  spatiales persistées, pas seulement les images RGB.
- **Personnes :** les extensions de tracking corporel/visage
  connues (`XR_FB_face_tracking`, `XR_ANDROID_face_tracking`,
  body tracking…) concernent **le porteur**, pas les tiers.
  Notre recherche n'a trouvé aucune extension OpenXR traitant du
  consentement ou de la protection des **bystanders** (personnes
  autour du porteur). Affirmation limitée à cette recherche :
  à confirmer par le groupe de travail — c'est une des questions
  de la relance #216.
- **Enregistrement / capture :** pas de surface OpenXR unique
  « recording ». La capture passe par l'OS (ex. MediaProjection
  côté Android/Horizon, casting, screenshots système) et par les
  apps elles-mêmes via les accès caméra ci-dessus. Même
  conclusion qu'en §0.1 : gouverner OpenXR seul ne gouverne pas
  la capture.
- **Permissions :** modèle émergent côté Android XR et Horizon OS
  (permissions runtime par capacité sensible, ex.
  `HEADSET_CAMERA`, `SCENE_UNDERSTANDING_*`,
  `XR_EXT_aosp_hand_tracking_permission` pour une chaîne de
  permission cross-vendeur sur AOSP). C'est un précédent utile :
  Khronos a déjà standardisé une **chaîne de permission** quand
  la politique restait à l'OS. PERIMETER pourrait suivre ce
  patron (voir §5.4).

## 2. Où le signal s'accroche — points d'application

Par ordre de priorité (du plus fondamental au plus superficiel) :

| # | Point d'accroche | Rôle PERIMETER | Qui le contrôle |
|---|---|---|---|
| A | **Service caméra OS / HAL** | Flouter avant livraison à *tout* consommateur (passthrough, Camera2/PCA, `XR_BD_camera_image`, capture système) | OS (Horizon OS, Android XR, Varjo Base…) |
| B | **Runtime OpenXR — composition passthrough** | Flou dans la vue du porteur (`XR_FB_passthrough`, alpha-blend Varjo, mesh Android) si A n'existe pas | Runtime |
| C | **Runtime — surfaces de scène** | Supprimer/retarder mesh, profondeur, entités spatiales et leur persistance pendant la présence du signal (`no-retain`) | Runtime |
| D | **Runtime — audio** | Couper transcription et rétention audio brut (`no-voice`) | Runtime / OS |
| E | **Runtime — identification** | Ne lancer aucune reconnaissance/lookup sur les personnes présentes (`no-identify`) ; ne rien afficher | Runtime / app système |
| F | **Surface app-facing (extension)** | Informer les apps coopératives : état de protection, événements, politique de capture — **jamais** leur livrer du non-flouté « à charge de flouter » | Spec OpenXR |
| G | **API layer** | Prototype/démo seulement (voir §7) : ne voit pas les pixels du passthrough, ne peut pas flouter | Tiers (loader) |
| H | **Canal reçu** | Hors OpenXR : GATT (SPEC-GATT §2, caractéristique `...0003`) ou affichage porteur | Runtime + téléphone de la personne |

Principe directeur, inchangé depuis la v0.1 et renforcé par §0.1 :
**la protection ne doit pas dépendre de l'opt-in de l'application.**
Une app qui n'active pas l'extension F reçoit quand même des flux
floutés via A/B. L'extension ne sert qu'à *savoir* et à *coopérer*
(ex. ne pas déclencher un scan de scène), pas à *autoriser*.

## 3. Flux de données (cible)

```
Personne protégée (téléphone/badge)
  │  BLE adv. 10 octets, -12 dBm, 200–500 ms (SPEC-V2 §2)
  │  [optionnel] GATT read : signal complet signé Ed25519 (SPEC-GATT §3)
  ▼
Service PERIMETER du runtime/OS  ── écoute BLE basse fréquence
  │  tant que caméras actives (session FOCUSED / passthrough /
  │  caméra livrée à une app / capture système)
  │  décision locale, éphémère : présence + drapeaux agrégés
  │  (règle d'or : union des drapeaux des signaux présents)
  ├──► A/B : flou visages dans passthrough + flux caméra apps
  ├──► C   : gel/suppression mesh-profondeur-entités, pas de persistance
  ├──► D   : pas de transcription, pas d'audio brut retenu
  ├──► E   : pas d'identification, pas de nom affiché
  ├──► F   : événement OpenXR aux apps (état agrégé, sans identité)
  ├──► Indicateur porteur : « protection active — scène floutée, rien stocké » (état, jamais un compte exact)
  └──► H   : reçu v2 signé par le runtime, lisible en GATT
             (signal_hash, stored=0 ; VERIFY.md : prouve l'origine
              et la cohérence, pas l'honnêteté)
```

Aucune donnée ne sort de l'appareil pour décider : pas de serveur,
pas d'upload de visages, pas de journal d'`ephemeral_id`
(SPEC-V2 §2.3). L'agrégation par présence (§0.2) rend ce flux
implémentable sans suivi d'identité.

## 4. Cycle de vie du signal côté runtime

États proposés pour le service PERIMETER du runtime :

1. **Inactif** — aucune caméra active : pas de scan BLE (énergie,
   et ne pas écouter quand on ne capte pas).
2. **Écoute** — session OpenXR `FOCUSED`, passthrough actif,
   caméra livrée à une app, ou capture système : scan BLE
   basse fréquence filtré sur l'UUID de service PERIMETER
   (provisoire, SPEC-V2 §2.1 — non attribué par le Bluetooth SIG,
   à ne pas traiter comme définitif).
3. **Protection active** — au moins un signal non expiré entendu :
   appliquer l'union des drapeaux ; démarrer le minuteur
   d'hystérésis à chaque annonce reçue.
4. **Sortie** — plus d'annonce pendant une fenêtre d'hystérésis
   (proposition : 10–30 s, à calibrer ; l'annonce émet toutes
   les 200–500 ms, donc quelques secondes suffisent à distinguer
   un départ d'une perte radio), ou `expires_at` atteint, ou fin
   de session/capture : lever la protection, oublier les
   `ephemeral_id` vus, émettre le reçu de session si demandé.
5. **Rotation** — l'`ephemeral_id` tourne toutes les 15 min
   (SPEC-V2 §2.4) : le runtime doit traiter l'ancien et le
   nouveau comme deux présences, sans chercher à les relier ;
   l'hystérésis couvre la transition si les annonces se
   recouvrent, sinon un bref trou de protection est possible —
   à documenter comme limite, pas à « réparer » par corrélation.

Cas limites à spécifier avant tout code runtime : signaux
contradictoires (union, règle d'or), `allow` avec scope
(SPEC.md §5 — le runtime ne peut honorer un `allow` que s'il
sait quel scope il est, ce qui suppose une identité de lieu/app
déclarée ; par défaut, ignorer `allow` = plus protecteur),
signal entendu mais personne visible (flouter quand même : coût
nul si aucun visage), foule (compteur plafonné, §5.2).

## 5. API proposée — pseudo-IDL (discussion, pas une spec)

Nom de travail : `XR_<AUTHOR>_bystander_privacy`. `<AUTHOR>` est
un placeholder : un author ID doit être enregistré auprès de
Khronos (merge request sur `xr.xml` d'OpenXR-Docs, possible sans
être membre), et ni `EXT` (namespace partagé, approbation du WG
requise) ni `KHR` (réservé au travail du WG) ne peuvent être
revendiqués par un proposant externe. Voir `EXTENSION-PATH.md`.

### 5.1 Capacité système (lecture seule)

```c
// Chaînable sur XrSystemProperties via xrGetSystemProperties
typedef struct XrSystemBystanderPrivacyProperties<AUTHOR> {
    XrStructureType type;
    void* next;
    XrBool32 supportsBystanderProtection; // runtime écoute et applique
    XrBool32 protectionIndependentOfApp;  // vrai = A/B actifs sans opt-in app
    XrBool32 supportsSignedReceipt;       // reçu v2 signé disponible (H)
    uint32_t supportedFlags;              // bits no-face/no-voice/no-identify/no-retain
} ...;
```

### 5.2 État et événement (agrégé, sans identité)

```c
typedef enum XrBystanderProtectionState<AUTHOR> {
    XR_BYSTANDER_PROTECTION_INACTIVE_<AUTHOR> = 0,
    XR_BYSTANDER_PROTECTION_LISTENING_<AUTHOR> = 1,
    XR_BYSTANDER_PROTECTION_ACTIVE_<AUTHOR> = 2,   // signal présent, appliqué
} ...;

typedef struct XrBystanderProtectionState<AUTHOR>_t {
    XrStructureType type; void* next;
    XrBystanderProtectionState<AUTHOR> state;
    uint32_t activeFlags;        // union des drapeaux présents
    uint32_t protectedCountCap;  // 0, 1, ou "2+" — jamais un compte exact
                                 // (un compte exact est un canal d'info
                                 //  sur les personnes présentes)
    XrTime   activeSince;        // début de la présence courante
} ...;

XrResult xrGetBystanderProtectionState<AUTHOR>(
    XrSession session,
    XrBystanderProtectionState<AUTHOR>_t* state);

// Événement via xrPollEvent, comme les autres XrEventData*
typedef struct XrEventDataBystanderProtectionChanged<AUTHOR> {
    XrStructureType type; const void* next;
    XrSession session;
    XrBystanderProtectionState<AUTHOR> state;
    uint32_t activeFlags;
} ...;
```

Ce que l'API ne donne **jamais** à l'app : `ephemeral_id`,
position/direction de la personne, nombre exact, images
non floutées, moyen de désactiver la protection. Une app peut
seulement adapter son comportement (ex. reporter un scan de
scène, afficher l'indicateur, ne pas lancer d'identification).

### 5.3 Politique de capture chaînée (coopération, pas permission)

```c
// Chaînable sur XrSessionCreateInfo : l'app déclare comment elle
// coopère ; le runtime reste libre d'appliquer plus strict.
typedef struct XrBystanderPrivacyPolicy<AUTHOR> {
    XrStructureType type; void* next;
    XrBool32 suppressScenePersistenceWhenProtected; // défaut XR_TRUE
    XrBool32 showProtectionIndicator;               // défaut XR_TRUE
} ...;
```

Point de design à débattre : faut-il même ce struct, ou la
politique doit-elle être 100 % runtime/OS sans aucun levier app ?
La v2 penche pour le minimum : état + événement (§5.1–5.2),
politique seulement si un implémenteur en démontre le besoin.

### 5.4 Alternative « chaîne de permission »

Précédent `XR_EXT_aosp_hand_tracking_permission` (1.1.65) :
standardiser une chaîne de permission OS
(ex. `org.khronos.openxr.permission.…`) plutôt qu'une API.
Pour PERIMETER, l'équivalent serait de standardiser le
**comportement runtime attendu** (écoute, flou, non-rétention,
indicateur, reçu) comme profil/guideline, sans nouvelle surface
app. C'est peut-être le bon niveau : la protection est un
comportement du système, pas une fonctionnalité d'app. Question
ouverte n°1 de la v0.1, toujours ouverte — mais §0.1 la reformule :
extension OpenXR, comportement runtime documenté, ou exigence
OS (Android/Horizon) avec OpenXR en simple témoin ?

## 6. Reçus dans un runtime

- Format : reçu v2 existant (SPEC-V2 §5) — `cameras_seen`,
  `honoured`, `stored=0`, `timestamp`, `signal_hash`,
  `camera_signature` Ed25519. Pour un casque, `place_id` devient
  un identifiant opaque de runtime/appareil **fourni par le
  fabricant**, jamais un numéro de série traçable par défaut.
- Clé de signature : clé Ed25519 du runtime, clé publique publiée
  par le fabricant (même patron que le reçu signé par un lieu,
  SPEC-V2 §5.1). Rotation 30 jours recommandée là aussi.
- Livraison : caractéristique GATT reçu (`...0003`, SPEC-GATT
  §2.1) servie par le casque, lue par le téléphone de la
  personne ; pas de Write, pas d'appairage (SPEC-GATT §2.3, §5).
  OpenXR n'a pas de canal vers un appareil tiers proche : cette
  partie reste **hors OpenXR** par construction.
- Honnêteté (VERIFY.md) : le reçu prouve l'origine et la
  cohérence avec le signal, **pas** que le runtime n'a rien
  stocké en secret. La valeur est l'attribuabilité (clé publique,
  fabricant nommé) + du code auditable, pas une preuve physique.
  Toute présentation au WG doit garder cette limite en première
  page.

## 7. Ce qu'un prototype peut prouver sans aucun fabricant

- **API layer OpenXR (PC/Linux)** : intercepter les appels app,
  simuler l'état §5.2, injecter un indicateur (quad), bloquer
  l'activation d'extensions de scène pendant la protection.
  Prouve l'ergonomie API et le cycle de vie ; ne prouve **pas**
  le flou (l'API layer ne voit pas les pixels du passthrough —
  architecture loader/layers/runtime, doc Khronos).
- **Monado (runtime open source, Collabora)** : seul runtime où
  un tiers peut brancher B/C/D sans accord fabricant, sur
  matériel supporté. C'est le chemin de démonstration réaliste
  (voir `EXTENSION-PATH.md`). Monado sert aussi de base à
  plusieurs runtimes commerciaux selon la presse spécialisée —
  affirmation de seconde main, à ne pas utiliser comme argument
  sans source primaire.
- **Téléphone comme faux casque** : déjà le cas de la démo web et
  des apps natives du repo ; utile pour le signal et le reçu,
  pas pour la composition passthrough.

## 8. Performance — budgets cibles, pas des mesures

Aucun chiffre ci-dessous n'est mesuré sur un runtime réel ; ce
sont des budgets à valider avec un implémenteur.

- **Scan BLE** : filtré sur un UUID, basse fréquence, seulement
  caméras actives. Les OS mobiles font déjà ce type de scan en
  arrière-plan ; le coût est surtout un coût de politique
  (qui a le droit de scanner en continu), pas de calcul.
- **Détection de visages** : le vrai coût. Les runtimes font déjà
  de la perception (mains, scène, profondeur) ; ajouter une
  détection de visages temps réel sur le flux passthrough est
  plausible sur les SoC XR récents mais **non démontré ici**.
  Alternative moins chère et plus protectrice : pendant la
  présence du signal, dégrader tout le passthrough ou passer en
  mode « présence » — inacceptable en usage, probablement.
  À trancher avec des chiffres d'implémenteur.
- **Flou** : shader de composition sur des régions, coût faible
  devant la détection ; doit être appliqué avant tout readback
  app (A) pour ne pas créer de copie non floutée.
- **Latence de protection** : annonce 200–500 ms + scan runtime
  ⇒ protection effective en ~1 s dans le pire cas raisonnable.
  Les premières frames après l'entrée d'une personne émettant le signal
  peuvent donc être non floutées en passthrough (vue du porteur,
  non stockée) ; pour la rétention, la règle doit être : rien
  n'est écrit tant que l'état n'est pas connu, ou les buffers
  récents sont purgés à l'activation. Point à spécifier.

## 9. Menaces et abus (à assumer devant le WG)

- **Usurpation / déni de service** : n'importe qui peut émettre
  l'annonce et flouter tous les visages détectés autour d'un
  casque. C'est le revers assumé du mode scène (sémantique v1)
  et de « flouter sur indice non signé » : le sur-floutage est le
  prix de la non-identification, à quantifier par contexte —
  lieux à devoir de vigilance d'abord — pas à nier. Mitigations
  partielles : portée courte visée (-12 dBm), indicateur visible
  pour le porteur, reçu attribuable. Pas de mitigation complète
  sans authentification — qui réintroduirait de l'identité.
  SPEC.md §8.3 assume déjà ce compromis pour les caméras ;
  il faut l'assumer aussi pour les casques.
- **Contournement par l'app** : accès caméra hors OpenXR (§0.1),
  capture système, second appareil. PERIMETER ne protège que
  dans les systèmes qui l'implémentent au niveau A.
- **Runtime malhonnête** : reçu signé mais faux (§6).
- **Fuite par l'état** : compte exact, timing, direction —
  d'où le plafond `2+` et l'absence de position en §5.2.
- **Suivi** : `ephemeral_id` rotatif, pas de journal ; mais un
  runtime qui journaliserait en secret ne peut pas être détecté
  par le protocole. Code ouvert et audit, encore.

## 10. Sources (recherche du 2026-12-14)

Primaires :

- Khronos, *OpenXR Working Group Extension Processes* —
  https://registry.khronos.org/OpenXR/specs/1.0/extprocess.html
- Khronos, *OpenXR Standardization Process FAQ* —
  https://www.khronos.org/openxr/openxr-standardization-process-faq
- Khronos, releases OpenXR-Docs (1.1.63, 1.1.65, `XR_BD_camera_image`,
  `XR_EXT_aosp_hand_tracking_permission`, famille spatial) —
  https://github.com/KhronosGroup/OpenXR-Docs/releases
- Khronos, *Loader — Design and Operation* (API layers) —
  https://registry.khronos.org/OpenXR/specs/1.1/loader.html
- Meta Developers, *Passthrough Camera API overview* (Camera2,
  `HEADSET_CAMERA`, Quest 3/3S, Horizon OS v74+) —
  https://developers.meta.com/vr/documentation/android-apps/spatial-sdk/spatial-sdk-pca-overview/
- Android Developers, *Build with supported OpenXR extensions*
  (extensions `XR_ANDROID_*`, permissions scène) —
  https://developer.android.com/develop/xr/openxr/extensions
- Varjo Developers, *Mixed Reality / OpenXR* (alpha-blend core,
  extensions `XR_VARJO_*`) —
  https://developer.varjo.com/docs/openxr/mixed-reality
- Khronos, adhésion (niveaux et tarifs) —
  https://www.khronos.org/members/

Secondaires (utilisées comme pistes, pas comme preuves) :
profil de surfaces privées OpenXR (github.com/timothywadecook/
privacylibrary), presse XR sur Monado, wiki VR/AR. Les
affirmations qui en dépendent sont marquées comme telles.

Documents PERIMETER : `../SPEC.md`, `../SPEC-V2.md`,
`../SPEC-GATT.md`, `../VERIFY.md`, `../GLASSES.md`,
`../SPEC-OPENXR.md` (v0.1, non modifié).
