# PERIMETER — Android (Kotlin + Jetpack Compose, v0.6.0)

**Cible :** minSdk 26 (Android 8), compileSdk/targetSdk 35 (Android 15),
Jetpack Compose Material 3. Aucune dépendance propriétaire.
**Versions épinglées** (build rejouable depuis un clone frais, voir
« Build » plus bas) : Gradle **8.9** (wrapper, SHA-256 épinglé), AGP
**8.7.2**, Kotlin **2.0.21**, Compose BOM **2024.10.00**, JDK **17**,
Android SDK platform **35** + build-tools **34.0.0**.

> **État matériel honnête (2026-12-14) :**
> l'émission BLE est **branchée** (activation = émission,
> permissions runtime Android 12+, paquet de 31 octets exacts, rotation
> 15 min, scan mode scène, serveur GATT signal, service de premier plan),
> et l'APK debug **émet réellement sur le Pixel 9 d'Amadou** (vérifié
> par capture le 2026-12-14). En revanche la **détection entre deux
> appareils n'est pas testée** : aucune portée mesurée, aucun
> adoptant/pilote. Discours aligné sur la doctrine anti-abus du
> 2026-12-14 : mode scène (tous les visages floutés, jamais une seule
> personne), graduation par drapeau, indicateur d'honneur visible.
> L'APK n'est pas
> dans le dépôt (artefact de build, gitignoré) : il se reconstruit avec
> `./gradlew :app:assembleDebug`. Le protocole
> de test Pixel 9 est dans `../../pilot-paris/BLE-TEST-PROTOCOL.md`.

## Fichiers

| Fichier | Quoi |
|---|---|
| `settings.gradle.kts` / `build.gradle.kts` | Projet Gradle (`PERIMETER`) |
| `gradlew` / `gradlew.bat` / `gradle/wrapper/` | Wrapper Gradle 8.9 épinglé (`distributionSha256Sum` dans `gradle-wrapper.properties`) : aucun Gradle système requis |
| `gradle.properties` | `android.useAndroidX=true` (requis par Compose), R non transitif, style Kotlin |
| `gradle/libs.versions.toml` | Catalogue de versions (AGP 8.7.2, Kotlin 2.0.21, Compose plugin) |
| `app/build.gradle.kts` | Module app (`com.hakille.perimeter`, `versionName = "0.6.0"`, Compose BOM 2024.10) |
| `app/proguard-rules.pro` | Règles R8/ProGuard (prêtes pour les futures liaisons UniFFI/JNA) |
| `app/src/main/AndroidManifest.xml` | Permissions BLE Android 12+ (`BLUETOOTH_ADVERTISE`/`SCAN` neverForLocation/`CONNECT`), API ≤ 30, service de premier plan `connectedDevice` ; aucune permission caméra |
| `app/src/main/res/values/{themes,colors}.xml` | `Theme.Perimeter` (Obsidian `#070A10`) et couleurs |
| `app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml` & `drawable/ic_launcher_foreground.xml` | Icône adaptative vectorielle (bouclier émeraude) |
| `…/MainActivity.kt` | Point d'entrée, `enableEdgeToEdge()` |
| `…/PerimeterViewModel.kt` | `AndroidViewModel` : persistance `SharedPreferences`, expiration `now + 3600` partagée annonce/JSON, `ephemeralId` tournant (15 min, activation, changement de drapeaux), câblage radio + état réel affiché (« Signal émis » seulement si émission confirmée, jamais « protégé »), mode scène + indicateur d'honneur |
| `…/PerimeterBleCodec.kt` | Codec **pur JVM** (aucun Android) : charge utile 10 o, budget 31 o (primaire 31 o exacts + réponse de scan 18 o), GATT 770 o, règle mode scène (flou de la scène entière) + effets honorés par drapeau |
| `…/PerimeterBle.kt` | Radio Android : émission connectable `ADVERTISE_MODE_BALANCED` / TX faible, scan filtré mode scène, serveur GATT lecture seule `...0002` (reçu `...0003` non servi en v1), permissions API 31+, reprise au rallumage du Bluetooth, erreurs d'annonce remontées |
| `…/PerimeterBleService.kt` | Service de premier plan `connectedDevice` : maintien en vie en arrière-plan + notification avec action Arrêter |
| `…/PerimeterUi.kt` | Écran principal (cibles ≥ 48 dp, demande de permissions à l'activation, indicateur d'honneur, carte « Ce que ça fait, honnêtement », état Bluetooth, Signal JSON repliable) |
| `app/src/test/…/PerimeterBleCodecTest.kt` | Tests JVM du codec : vecteur SPEC-V2 §2.2, budget 31 o, aller-retour 16 combinaisons de drapeaux, rejets, GATT, mode scène (`./gradlew :app:testDebugUnitTest`) |
| `…/CameraSim.kt` | Vue caméra simulée mode scène : **tous** les visages floutés ensemble (flou Compose API 31+, masque pixélisé API 26–30, bordure émeraude) + `ReceiptCard` simulé et dit comme tel |
| `…/ui/theme/Theme.kt` | Palette **Obsidian Optical Precision** v0.6 (sombre `#070A10` + clair WCAG AA, [`DESIGN.md`](../DESIGN.md)) |

## Build (rejouable depuis un clone frais)

Prérequis, rien d'autre :

- **JDK 17** (`java -version` ; AGP 8.7.2 exige JDK 17).
- **Android SDK** avec platform **35** et build-tools **34.0.0**
  (défaut AGP 8.7.2), pointé par `ANDROID_HOME` — ou `sdk.dir=…` dans
  un `local.properties` local (gitignoré, jamais commité).
  Installation sans Android Studio :
  `sdkmanager "platforms;android-35" "build-tools;34.0.0"`.
- **Réseau au premier build** : le wrapper télécharge Gradle 8.9
  (SHA-256 vérifié) et Gradle télécharge AGP/Kotlin/Compose depuis
  `google()` / `mavenCentral()` / `gradlePluginPortal()`
  (déclarés dans `settings.gradle.kts`). Ensuite `--offline` suffit.

```sh
cd apps-native/android
./gradlew :app:testDebugUnitTest   # 127 vérifications JVM du codec
./gradlew :app:assembleDebug       # app/build/outputs/apk/debug/app-debug.apk
./gradlew :app:assembleRelease     # app-release-unsigned.apk (non signée)
adb install app/build/outputs/apk/debug/app-debug.apk   # téléphone réel
```

Résultats vérifiés le 2026-12-14 sur la machine du mainteneur
(JDK Temurin 17.0.21.1, SDK platform 35, build-tools 34.0.0) :
`testDebugUnitTest` vert (1 test JUnit = 127 vérifications du codec,
dont l'indicateur d'honneur), `assembleDebug` vert ; `app-debug.apk`
9 512 767 octets (signée avec le certificat debug standard),
SHA-256 `71b910ff…dc7d`. L'émission de l'APK debug a été vérifiée sur
le Pixel 9 d'Amadou (capture du 2026-12-14) ; la détection entre deux
appareils reste non testée (voir plus bas).

## Ouvrir dans Android Studio

1. *File → Open* → ce dossier `apps-native/android/`.
2. Laisser Gradle synchroniser (wrapper 8.9 + catalogue
   `gradle/libs.versions.toml`), puis Run (▶) sur émulateur ou
   appareil réel (API 26+). Android Studio fournit JDK 17 et peut
   installer platform 35 / build-tools 34.0.0 si absents.

## Ce qui est implémenté vs simulé / non testé

- **Implémenté en Kotlin :** modèle, 4 drapeaux, expiration `+1 h`,
  persistance, rotation `ephemeralId` 15 min avec ré-émission, JSON
  [`SPEC.md`](../../docs/specs/SPEC.md) §3, codec BLE 10 o + GATT 770 o
  ([`SPEC-V2.md`](../../docs/specs/SPEC-V2.md), [`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)),
  **émission branchée sur le bouton** (permissions runtime, paquet 31 o,
  service de premier plan), scan mode scène → flou de la scène entière
  dans la caméra simulée + indicateur d'honneur (drapeau par drapeau),
  serveur GATT signal `...0002`, accessibilité TalkBack.
- **Vérifié hors appareil (2026-12-14) :** build Gradle rejoué depuis
  l'arbre (wrapper 8.9, `--offline`) : `testDebugUnitTest` vert
  (127 vérifications du codec), `assembleDebug` vert. Détail dans
  « Build » plus haut.
- **Simulé :** la vue caméra (personnages dessinés, aucune photo prise).
- **Vérifié sur téléphone réel :** l'émission de l'APK debug sur le
  Pixel 9 d'Amadou (capture du 2026-12-14).
- **Non testé :** détection entre deux appareils (scan mode scène),
  lecture GATT physique, portée, latence, batterie, arrière-plan écran
  éteint. Bibliothèques `.so` UniFFI toujours à brancher
  (`perimeter-core` avec `--features ed25519`, voir [`BRIDGE.md`](../BRIDGE.md)) :
  le JSON servi en GATT est donc **non signé** (« non vérifiable »).

## Livraison APK à Amadou (règle du 2026-12-14)

Incident du 2026-12-14 : « Appli non installée » sur le Pixel 9 — chaque
environnement de build générait sa propre clé debug et Android refuse
une mise à jour signée par une autre clé. Correctif : keystore debug
stable dans `../../.local-signing/` (hors GitHub, voir son README),
utilisé automatiquement par `app/build.gradle.kts`. À chaque livraison :
incrémenter `versionCode`/`versionName`, nom versionné
`PERIMETER-<version>-debug.apk`. Première installation avec la clé
stable (0.6.1) : désinstaller l'ancienne app d'abord ; ensuite les
mises à jour s'installent par-dessus.
