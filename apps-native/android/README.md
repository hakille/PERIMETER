# PERIMETER — Android (Kotlin + Jetpack Compose)

**Cible :** minSdk 26, targetSdk 35, Kotlin 2.0, Android Studio
Hedgehog+. Aucune dépendance propriétaire. Aucune permission
demandée en v0.1 : la caméra est **simulée**, aucune photo n'est
prise, aucune donnée ne quitte l'appareil.

## Fichiers

| Fichier | Quoi |
|---|---|
| `settings.gradle.kts` / `build.gradle.kts` | Projet Gradle (nom `PERIMETER`) |
| `app/build.gradle.kts` | App : Compose BOM 2024.10, Material 3, `com.hakille.perimeter` |
| `app/src/main/AndroidManifest.xml` | Aucune permission en v0.1 (voir commentaire) |
| `app/src/main/java/com/hakille/perimeter/MainActivity.kt` | Point d'entrée, `enableEdgeToEdge()` |
| `…/PerimeterViewModel.kt` | État : activé, 4 drapeaux, médecin 1 h, reçu, JSON PERIMETER-1 |
| `…/PerimeterUi.kt` | Écran principal + rangées de drapeaux (cibles 44 dp) |
| `…/CameraSim.kt` | Vue caméra simulée (flou natif Compose) + reçu local |
| `…/ui/theme/Theme.kt` | Couleurs PERIMETER clair/sombre (DESIGN.md §1) |

## Ouvrir dans Android Studio

1. *File → Open* → ce dossier `android/`.
2. Laisser Gradle synchroniser, puis Run (▶) sur émulateur
   ou appareil (API 26+).

## Ce qui est réel / simulé

- **Réel :** le modèle, les drapeaux, le JSON PERIMETER-1 exact,
  le reçu, l'accessibilité (TalkBack, tailles de texte système,
  cibles 44 dp), le thème sombre suivi du système.
- **Simulé :** la vue caméra (personnages dessinés, flou Compose),
  la diffusion BLE (le bouton active le signal, pas la radio —
  BLE en v0.2), la signature HMAC (vit dans `perimeter-core` Rust ;
  pont via JNI / UniFFI en v0.2).

## Prochaines étapes (v0.2)

- BLE : diffusion du signal (SPEC.md §6.1) via `BluetoothLeAdvertiser`.
- Pont `perimeter-core` via UniFFI (parse/validation/signature).
- Tuile Paramètres rapides : activer/désactiver sans ouvrir l'app.
