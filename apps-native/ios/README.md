# PERIMETER — iOS (SwiftUI, v0.6.0)

**Cible :** iOS 17+, Xcode 16+, Swift 5.9+, architecture `arm64`. Aucune dépendance externe.

> **État matériel honnête (v0.6.0) :** ce scaffold SwiftUI + CoreBluetooth
> n'a **jamais été compilé dans Xcode ni testé sur un iPhone physique**
> depuis cet environnement Linux. Toute la partie radio BLE/GATT reste à
> mesurer sur deux appareils réels (voir [`TEST-PHONE.md`](../../docs/guides/TEST-PHONE.md)).

## Fichiers

| Fichier | Quoi |
|---|---|
| `PerimeterApp.swift` | Point d'entrée `@main`, crée le modèle partagé |
| `PerimeterModel.swift` | État : activé, 4 drapeaux, médecin 1 h, `ephemeralId` (rotation 15 min), expiration dynamique (`now + 3600`), reçu, JSON PERIMETER-1, persistance `UserDefaults` |
| `PerimeterBle.swift` | Codec BLE 10 octets (`[UInt8]` sûr sur slices), cadrage GATT 512 octets (`...0002` / `...0003`), contrôle d'expiration en scan, échafaudage `CBMutableService` Read (`...0002`), **non testé sur iPhone réel** |
| `ContentView.swift` | Écran principal + `FlagRow` (interrupteurs SwiftUI natifs, VoiceOver, Dynamic Type) |
| `CameraSimView.swift` | Vue caméra simulée partagée iOS/macOS (`#if canImport(UIKit)` / `AppKit`) |
| `ReceiptView.swift` | Reçu local « vues / respectées / stockées » |
| `Info.plist` | Identifiant `com.hakille.perimeter`, version `0.6.0`, `arm64`, `NSBluetoothAlwaysUsageDescription` |

## Note CoreBluetooth (iOS)

Sur iOS, `CBPeripheralManager.startAdvertising(_:)` **ignore silencieusement**
`CBAdvertisementDataServiceDataKey`. L'émetteur iOS annonce donc l'UUID de
service `...0001` et sert le signal complet sur la caractéristique GATT en
lecture seule `...0002` ([`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)).
En réception (`CBCentralManager`), l'iPhone sait lire les 10 octets `ServiceData`
émis par Android/Linux/badges BLE et rejette toute annonce expirée.

## Ouvrir dans Xcode

1. Xcode → *Create a new Xcode project* → **App** → Interface **SwiftUI**,
   Language **Swift**, iOS 17+ minimum.
2. Remplacer les fichiers générés par ceux de ce dossier (même nom de cible : `PERIMETER`).
3. Product → Run (⌘R) sur simulateur ou iPhone physique (le BLE nécessite un appareil réel).

## Ce qui est implémenté vs simulé / non testé

- **Implémenté en Swift :** modèle, 4 drapeaux, expiration dynamique `+1 h`,
  rotation `ephemeral_id` 15 min, JSON [`SPEC.md`](../../docs/specs/SPEC.md) §3,
  reçu local, persistance `UserDefaults`, codec BLE 10 o + GATT 512 o, accessibilité.
- **Simulé :** la vue caméra (personnages dessinés, aucune permission `NSCameraUsageDescription`).
- **Non testé / à finaliser sur matériel réel :** radio CoreBluetooth + serveur
  GATT `...0002` sur iPhone physique, génération du `XCFramework` UniFFI
  (`perimeter-core` avec `--features ed25519`, voir [`BRIDGE.md`](../BRIDGE.md)).
