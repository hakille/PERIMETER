# PERIMETER — iOS (SwiftUI)

**Cible :** iOS 17+, Xcode 16+, Swift 5.9+. Aucune dépendance externe.
Aucune permission demandée en v0.1 : la caméra est **simulée**,
aucune photo n'est prise, aucune donnée ne quitte l'appareil.

## Fichiers

| Fichier | Quoi |
|---|---|
| `PerimeterApp.swift` | Point d'entrée `@main`, crée le modèle partagé |
| `PerimeterModel.swift` | État : activé, 4 drapeaux, médecin 1 h, reçu, JSON PERIMETER-1, persistance locale |
| `ContentView.swift` | Écran principal + `FlagRow` (interrupteurs natifs) |
| `CameraSimView.swift` | Vue caméra simulée (Léa floutée quand actif) |
| `ReceiptView.swift` | Reçu local « vues / respectées / stockées » |
| `Info.plist` | Nom, identifiant `com.hakille.perimeter`, version 0.1.0 |

## Ouvrir dans Xcode

1. Xcode → *Create a new Xcode project* → **App** → Interface **SwiftUI**,
   Language **Swift**, iOS 17+ minimum.
2. Remplacer les fichiers générés par ceux de ce dossier
   (même nom de cible : `PERIMETER`).
3. Product → Run (⌘R) sur simulateur iPhone ou appareil.

## Ce qui est réel / simulé

- **Réel :** le modèle, les drapeaux, le JSON PERIMETER-1 exact
  (SPEC.md §3), le reçu, la persistance locale, l'accessibilité
  (VoiceOver, Dynamic Type, cibles 44 pt).
- **Simulé :** la vue caméra (personnages dessinés, flou SwiftUI),
  la diffusion BLE (le bouton active le signal, pas la radio BLE —
  le BLE arrive en v0.2 avec CoreBluetooth), la signature
  (HMAC-SHA-256 vit dans `perimeter-core` Rust ; le pont vers
  Swift arrive avec un module C / une librairie XCFramework).

## Prochaines étapes (v0.2)

- CoreBluetooth : diffuser le signal en BLE (SPEC.md §6.1).
- Pont `perimeter-core` : parse/validation/signature en Rust,
  appelés depuis Swift.
- Widget iOS + Live Activity du reçu.
