# PERIMETER — Android (Kotlin + Jetpack Compose, v0.6.0)

**Cible :** minSdk 26 (Android 8), targetSdk 35 (Android 15), Kotlin 2.0,
AGP 8.7, Jetpack Compose Material 3. Aucune dépendance propriétaire.

> **État matériel honnête (câblage BLE pilote Paris, 2026-12-14) :**
> l'émission BLE est maintenant **branchée** (activation = émission,
> permissions runtime Android 12+, paquet de 31 octets exacts, rotation
> 15 min, scan mode scène, serveur GATT signal, service de premier plan),
> mais elle n'a **jamais tourné sur un téléphone physique** : aucun test
> radio, aucune portée mesurée, aucun APK produit dans cet environnement
> (pas d'AGP/plugin Compose hors-ligne ; le codec pur et le code radio
> non-Compose sont compile-vérifiés en JVM, voir plus bas). Le protocole
> de test Pixel 9 est dans `../../pilot-paris/BLE-TEST-PROTOCOL.md`.

## Fichiers

| Fichier | Quoi |
|---|---|
| `settings.gradle.kts` / `build.gradle.kts` | Projet Gradle (`PERIMETER`) |
| `gradle/libs.versions.toml` | Catalogue de versions (AGP 8.7.2, Kotlin 2.0.21, Compose plugin) |
| `app/build.gradle.kts` | Module app (`com.hakille.perimeter`, `versionName = "0.6.0"`, Compose BOM 2024.10) |
| `app/proguard-rules.pro` | Règles R8/ProGuard (prêtes pour les futures liaisons UniFFI/JNA) |
| `app/src/main/AndroidManifest.xml` | Permissions BLE Android 12+ (`BLUETOOTH_ADVERTISE`/`SCAN` neverForLocation/`CONNECT`), API ≤ 30, service de premier plan `connectedDevice` ; aucune permission caméra |
| `app/src/main/res/values/{themes,colors}.xml` | `Theme.Perimeter` (Obsidian `#070A10`) et couleurs |
| `app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml` & `drawable/ic_launcher_foreground.xml` | Icône adaptative vectorielle (bouclier émeraude) |
| `…/MainActivity.kt` | Point d'entrée, `enableEdgeToEdge()` |
| `…/PerimeterViewModel.kt` | `AndroidViewModel` : persistance `SharedPreferences`, expiration `now + 3600` partagée annonce/JSON, `ephemeralId` tournant (15 min, activation, changement de drapeaux), câblage radio + état réel affiché (« Protégé » seulement si émission confirmée), mode scène |
| `…/PerimeterBleCodec.kt` | Codec **pur JVM** (aucun Android) : charge utile 10 o, budget 31 o (primaire 31 o exacts + réponse de scan 18 o), GATT 512 o, règle mode scène / protection par présence |
| `…/PerimeterBle.kt` | Radio Android : émission connectable `ADVERTISE_MODE_BALANCED` / TX faible, scan filtré mode scène, serveur GATT lecture seule `...0002` (reçu `...0003` non servi en v1), permissions API 31+, reprise au rallumage du Bluetooth, erreurs d'annonce remontées |
| `…/PerimeterBleService.kt` | Service de premier plan `connectedDevice` : maintien en vie en arrière-plan + notification avec action Arrêter |
| `…/PerimeterUi.kt` | Écran principal (cibles ≥ 48 dp, demande de permissions à l'activation, carte état Bluetooth + mode scène, Signal JSON repliable) |
| `app/src/test/…/PerimeterBleCodecTest.kt` | Tests JVM du codec : vecteur SPEC-V2 §2.2, budget 31 o, aller-retour 16 combinaisons de drapeaux, rejets, GATT, mode scène (`./gradlew :app:testDebugUnitTest`) |
| `…/CameraSim.kt` | Vue caméra simulée avec flou Compose API 31+ et masque pixélisé de repli API 26–30 + bordure émeraude + `ReceiptCard` |
| `…/ui/theme/Theme.kt` | Palette **Obsidian Optical Precision** v0.6 (sombre `#070A10` + clair WCAG AA, [`DESIGN.md`](../DESIGN.md)) |

## Ouvrir dans Android Studio

1. *File → Open* → ce dossier `apps-native/android/`.
2. Laisser Gradle synchroniser avec le catalogue `gradle/libs.versions.toml`,
   puis Run (▶) sur émulateur ou appareil réel (API 26+).

## Ce qui est implémenté vs simulé / non testé

- **Implémenté en Kotlin :** modèle, 4 drapeaux, expiration `+1 h`,
  persistance, rotation `ephemeralId` 15 min avec ré-émission, JSON
  [`SPEC.md`](../../docs/specs/SPEC.md) §3, codec BLE 10 o + GATT 512 o
  ([`SPEC-V2.md`](../../docs/specs/SPEC-V2.md), [`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)),
  **émission branchée sur le bouton** (permissions runtime, paquet 31 o,
  service de premier plan), scan mode scène → floutage par présence dans
  la caméra simulée, serveur GATT signal `...0002`, accessibilité TalkBack.
- **Vérifié hors appareil (2026-12-14) :** 117 vérifications JVM du codec
  exécutées et vertes ; code radio/ViewModel/service compilé en JVM contre
  `android.jar` ; écrans Compose type-vérifiés (codegen Compose et APK
  non produits : pas d'AGP hors-ligne dans cet environnement).
- **Simulé :** la vue caméra (personnages dessinés, aucune photo prise).
- **Non testé sur téléphone réel :** émission/scan/GATT physiques, portée,
  latence, batterie, arrière-plan écran éteint, dialogue de permissions
  sur Pixel 9. Bibliothèques `.so` UniFFI toujours à brancher
  (`perimeter-core` avec `--features ed25519`, voir [`BRIDGE.md`](../BRIDGE.md)) :
  le JSON servi en GATT est donc **non signé** (« non vérifiable »).
