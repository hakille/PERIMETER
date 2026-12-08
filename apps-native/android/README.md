# PERIMETER — Android (Kotlin + Jetpack Compose, v0.6.0)

**Cible :** minSdk 26 (Android 8), targetSdk 35 (Android 15), Kotlin 2.0,
AGP 8.7, Jetpack Compose Material 3. Aucune dépendance propriétaire.

> **État matériel honnête (v0.6.0) :** le projet Gradle est structurellement
> complet (`libs.versions.toml`, thèmes, icône adaptative, ProGuard), mais n'a
> **jamais été compilé ni exécuté sur un téléphone Android physique** depuis
> cet environnement Linux. La radio BLE, les permissions Android 12+ et la
> portée restent à vérifier sur matériel réel (voir [`TEST-PHONE.md`](../../docs/guides/TEST-PHONE.md)).

## Fichiers

| Fichier | Quoi |
|---|---|
| `settings.gradle.kts` / `build.gradle.kts` | Projet Gradle (`PERIMETER`) |
| `gradle/libs.versions.toml` | Catalogue de versions (AGP 8.7.2, Kotlin 2.0.21, Compose plugin) |
| `app/build.gradle.kts` | Module app (`com.hakille.perimeter`, `versionName = "0.6.0"`, Compose BOM 2024.10) |
| `app/proguard-rules.pro` | Règles R8/ProGuard (prêtes pour les futures liaisons UniFFI/JNA) |
| `app/src/main/AndroidManifest.xml` | Déclaration des permissions BLE Android 12+ (`BLUETOOTH_ADVERTISE`/`SCAN`/`CONNECT`) et API ≤ 30 ; aucune permission caméra |
| `app/src/main/res/values/{themes,colors}.xml` | `Theme.Perimeter` (Obsidian `#070A10`) et couleurs |
| `app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml` & `drawable/ic_launcher_foreground.xml` | Icône adaptative vectorielle (bouclier émeraude) |
| `…/MainActivity.kt` | Point d'entrée, `enableEdgeToEdge()` |
| `…/PerimeterViewModel.kt` | `AndroidViewModel` avec persistance `SharedPreferences`, expiration dynamique (`now + 3600`), `ephemeralId` tournant (15 min) |
| `…/PerimeterBle.kt` | Codec BLE 10 o + GATT 512 o (`...0002`/`...0003`), paquet primaire ≤ 31 o (`ServiceData` primaire + `ServiceUuid` en `scanResponse`), `ADVERTISE_MODE_BALANCED`, `.setConnectable(true)`, accesseurs dynamiques, gardes de permissions API 31+, contrôle d'expiration en scan |
| `…/PerimeterUi.kt` | Écran principal (cibles ≥ 48 dp, `Modifier.toggleable(role = Role.Switch)` sans doublon TalkBack, état actif médecin, Signal JSON repliable monospace) |
| `…/CameraSim.kt` | Vue caméra simulée avec flou Compose API 31+ et masque pixélisé de repli API 26–30 + bordure émeraude + `ReceiptCard` |
| `…/ui/theme/Theme.kt` | Palette **Obsidian Optical Precision** v0.6 (sombre `#070A10` + clair WCAG AA, [`DESIGN.md`](../DESIGN.md)) |

## Ouvrir dans Android Studio

1. *File → Open* → ce dossier `apps-native/android/`.
2. Laisser Gradle synchroniser avec le catalogue `gradle/libs.versions.toml`,
   puis Run (▶) sur émulateur ou appareil réel (API 26+).

## Ce qui est implémenté vs simulé / non testé

- **Implémenté en Kotlin :** modèle, 4 drapeaux, expiration dynamique `+1 h`,
  persistance `SharedPreferences`, rotation `ephemeralId` 15 min, JSON
  [`SPEC.md`](../../docs/specs/SPEC.md) §3, codec BLE 10 o + GATT 512 o
  ([`SPEC-V2.md`](../../docs/specs/SPEC-V2.md), [`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)),
  accessibilité TalkBack, repli visuel API 26–30.
- **Simulé :** la vue caméra (personnages dessinés, aucune photo prise).
- **Non testé / à finaliser sur téléphone réel :** émission/scan BLE physique,
  dialogue de demande de permissions Android 12+ dans l'UI, serveur
  `BluetoothGattServer` pour `...0002`, et bibliothèques `.so` UniFFI
  (`perimeter-core` avec `--features ed25519`, voir [`BRIDGE.md`](../BRIDGE.md)).
