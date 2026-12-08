# PERIMETER — macOS (SwiftUI, v0.6.0)

**Cible :** macOS 14+, Xcode 16+, Swift 5.9+. Aucune dépendance externe.

> **État matériel honnête (v0.6.0) :** ce scaffold SwiftUI + `MenuBarExtra` +
> CoreBluetooth n'a **jamais été compilé dans Xcode ni testé sur un Mac physique**
> depuis cet environnement Linux. Voir [`TEST-PHONE.md`](../../docs/guides/TEST-PHONE.md)
> pour la validation terrain.

## Fichiers

| Fichier | Quoi |
|---|---|
| `PerimeterMacApp.swift` | Point d'entrée `@main` : `WindowGroup(id: "main")` + **barre de menus** (`MenuBarExtra`) avec `@Environment(\.openWindow)` pour rouvrir une fenêtre fermée |
| `MacContentView.swift` | Écran principal en deux colonnes (`⌘⇧P` activer/désactiver) |
| `PerimeterBleMac.swift` | Codec BLE 10 octets (`[UInt8]` sûr), cadrage GATT 512 octets (`...0002` / `...0003`), contrôle d'expiration en scan, échafaudage `CBMutableService` Read (`...0002`), **non testé sur Mac réel** |
| `../ios/PerimeterModel.swift` | **À ajouter à la cible macOS** (même modèle, rotation `ephemeralId` 15 min, expiration dynamique `+1 h`) |
| `../ios/CameraSimView.swift` | **À ajouter à la cible macOS** (compatible AppKit via `#if canImport(AppKit)`) |
| `../ios/ReceiptView.swift` | **À ajouter à la cible macOS** |

## Ouvrir dans Xcode

1. Xcode → *Create a new Xcode project* → **App** → macOS, Interface
   **SwiftUI**, Swift, macOS 14+ minimum.
2. Ajouter les 6 fichiers Swift du tableau ci-dessus à la cible macOS.
3. Ajouter `NSBluetoothAlwaysUsageDescription` dans la configuration de la cible
   si vous activez `PerimeterBleMacManager`.
4. Product → Run (⌘R).

## Pourquoi une barre de menus

Sur Mac, PERIMETER vit dans la barre de menus (`MenuBarExtra`) : l'état est
visible d'un coup d'œil, `⌘⇧P` bascule la protection sans ouvrir la fenêtre, et
*« Ouvrir PERIMETER… »* appelle `openWindow(id: "main")` puis `NSApp.activate`
pour rouvrir proprement la fenêtre principale si elle a été fermée.

## Raccourcis actifs

| Raccourci | Action |
|---|---|
| `⌘⇧P` | Activer / désactiver PERIMETER |
| `⌘Q` | Quitter |

> Note : les raccourcis individuels par drapeau ne sont pas activés dans ce
> scaffold et passeront par un menu `Commands` dédié dans une version ultérieure.

## Prochaines étapes

- Compiler et tester `PerimeterBleMacManager` (annonce `...0001` + lecture GATT
  `...0002`, [`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)) sur un Mac réel
  face à un iPhone/Android.
- Brancher le `XCFramework` UniFFI `perimeter-core` (`--features ed25519`,
  voir [`BRIDGE.md`](../BRIDGE.md)).
- Option « Lancer à l'ouverture de session » (désactivée par défaut).
