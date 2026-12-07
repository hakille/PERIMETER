# PERIMETER — macOS (SwiftUI)

**Cible :** macOS 14+, Xcode 16+, Swift 5.9+. Aucune dépendance externe.
La caméra est **simulée** ; aucune photo n'est prise.

## Fichiers

| Fichier | Quoi |
|---|---|
| `PerimeterMacApp.swift` | Point d'entrée `@main` : fenêtre + **barre de menus** (`MenuBarExtra`) |
| `MacContentView.swift` | Écran principal en deux colonnes + raccourcis clavier |
| `PerimeterModel.swift` | **À copier depuis `../ios/PerimeterModel.swift`** dans la cible macOS (même modèle, même persistance) |
| `CameraSimView.swift` | **À copier depuis `../ios/CameraSimView.swift`** |
| `ReceiptView.swift` | **À copier depuis `../ios/ReceiptView.swift`** |

## Ouvrir dans Xcode

1. Xcode → *Create a new Xcode project* → **App** → macOS, Interface
   **SwiftUI**, Swift, macOS 14+ minimum.
2. Ajouter les 5 fichiers Swift ci-dessus à la cible.
3. Product → Run (⌘R).

## Pourquoi une barre de menus

Sur Mac, PERIMETER ne doit pas être une fenêtre ouverte toute la
journée : c'est un réglage système. La barre de menus montre
l'état en un coup d'œil (bouclier vert / barré), et ⌘⇧P
active/désactive sans ouvrir la fenêtre. C'est la version
« invisible après adoption » du protocole (README.md).

## Raccourcis

| Raccourci | Action |
|---|---|
| ⌘⇧P | Activer / désactiver PERIMETER |
| ⌘Q | Quitter |

> Note : les raccourcis ⌘1–4 par drapeau sont prévus en v0.2
> via un menu Commandes — le raccourci attaché à un `Toggle`
> ne se déclenche pas de façon fiable, il a été retiré du scaffold
> plutôt que de livrer une promesse non vérifiée.

## Prochaines étapes (v0.2)

- CoreBluetooth : diffusion BLE du signal (SPEC.md §6.1).
- Pont `perimeter-core` Rust (parse/signature) via XCFramework.
- Préférences système : lancement au démarrage (optionnel, désactivé par défaut).
