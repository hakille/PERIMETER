# PERIMETER — Apps natives : carte d'ensemble (v0.6.0)

**Une idée, cinq surfaces, un seul cœur.** Toutes les apps partagent le même
flux ([`DESIGN.md`](DESIGN.md) §7), le même vocabulaire français, la palette
**Obsidian Optical Precision** (sombre par défaut + parité claire WCAG AA) et
le même format de signal / BLE / GATT / reçu v2.

> **Transparence matérielle (v0.6.0) :** aucun des 4 scaffolds natifs
> (iOS, macOS, Android, Windows) n'a encore été compilé ni testé sur un iPhone,
> Mac, téléphone Android ou PC Windows physique depuis cet environnement Linux.
> Voir [`TEST-PHONE.md`](../docs/guides/TEST-PHONE.md) pour la checklist de
> validation terrain.

---

## 1. Carte des surfaces

| OS | Dossier | Technologie | Version | État honnête |
|---|---|---|---|---|
| **Windows 10/11** | [`windows/`](windows/) | Rust + Tauri 2 + `perimeter-core` partagé | `0.6.0` | Console Obsidian v0.6 complète, 9 commandes Tauri vers le vrai Rust (`ble.rs` délégué à `perimeter-core`), radio BLE Windows non branchée, **non compilé/testé sur PC Windows réel** |
| **iOS 17+** | [`ios/`](ios/) | SwiftUI, Xcode 16, Swift 5.9, CoreBluetooth | `0.6.0` | Scaffold complet + BLE/GATT (`PerimeterBle.swift`) + rotation `ephemeral_id` 15 min, **non compilé/testé sur iPhone réel** |
| **macOS 14+** | [`macos/`](macos/) | SwiftUI + `MenuBarExtra` + CoreBluetooth | `0.6.0` | Scaffold complet + réouverture fenêtre `openWindow(id: "main")` + BLE/GATT (`PerimeterBleMac.swift`), **non compilé/testé sur Mac réel** |
| **Android (API 26–35)** | [`android/`](android/) | Kotlin 2.0 + Jetpack Compose Material 3 | `0.6.0` | Projet Gradle complet (`libs.versions.toml`, thèmes, icône adaptative, ProGuard), fix BLE 31 o via `scanResponse`, repli flou API 26–30, persistance `SharedPreferences`, **non compilé/testé sur téléphone Android réel** |
| **Web (PWA)** | [`../apps/demo/`](../apps/demo/) | HTML / CSS / JS local | `0.6.0` | Démo interactive locale |

---

## 2. Ce qui est partagé

- **Spécifications protocole :**
  - [`SPEC.md`](../docs/specs/SPEC.md) — format `PERIMETER-1`, 4 drapeaux, `allow`, reçu local.
  - [`SPEC-V2.md`](../docs/specs/SPEC-V2.md) — annonce BLE 10 octets, Ed25519, reçu v2.
  - [`SPEC-GATT.md`](../docs/specs/SPEC-GATT.md) — caractéristiques GATT `...0002` (signal) et `...0003` (reçu), cadrage u16 LE + JSON ≤ 512 octets, session ≤ 5 s.
- **Cœur Rust [`perimeter-core`](../crates/perimeter-core/) :**
  parse/validation, HMAC-SHA-256, Ed25519 réel derrière `--features ed25519`,
  codec BLE 10 octets, cadrage GATT 512 octets, floutage de référence,
  reçus v1/v2 et vérification locale (`verify_receipt_v2` / `verify_receipt_v2_signed`).
  - **Windows** l'appelle directement via dépendance locale `../../../crates/perimeter-core`.
  - **iOS / macOS / Android** utiliseront le contrat UniFFI documenté dans
    [`BRIDGE.md`](BRIDGE.md) (`perimeter.udl` validé par `uniffi 0.28.3`,
    liaisons Swift/Kotlin pas encore générées).
- **Design System & copie FR :** [`DESIGN.md`](DESIGN.md) v0.6 (Obsidian Optical Precision).

---

## 3. Ce qui est natif par OS

| OS | Spécifique |
|---|---|
| **iOS** | SwiftUI natif, VoiceOver, Dynamic Type, `UserDefaults`, CoreBluetooth (`NSBluetoothAlwaysUsageDescription`, `arm64`, GATT Read `...0002` car iOS ignore `ServiceData` en émission) |
| **macOS** | Barre de menus `MenuBarExtra`, `openWindow(id: "main")`, raccourcis `⌘⇧P` et `⌘Q`, vue deux colonnes partageant `CameraSimView.swift` (`#if canImport(AppKit)`) |
| **Android** | Jetpack Compose Material 3, `Modifier.toggleable(role = Role.Switch)` sans doublon TalkBack, repli masque pixélisé API 26–30, `SharedPreferences`, BLE 31 o (`ServiceData` primaire + `ServiceUuid` en `scanResponse`) avec gardes de permissions Android 12+ |
| **Windows** | Tauri 2 (`withGlobalTauri: true`, `capabilities/default.json`, `build.rs`), 9 commandes Rust vers `perimeter-core`, télémétrie BLE/GATT + vérificateur local de reçu v2, raccourci `Ctrl+Maj+P`, `localStorage` |

---

## 4. Simulé vs réel (v0.6.0, état honnête)

| Élément | Statut |
|---|---|
| Modèle, 4 drapeaux, expiration dynamique (`now + 3600`), rotation `ephemeral_id` 15 min, persistance locale | **Implémenté** sur iOS, macOS, Android et Windows (**vérifié en JS/Rust sur Linux ; non exécuté sur matériel mobile/Windows**) |
| Vérification signal, codec BLE/GATT & vérificateur de reçu v2 par `perimeter-core` | **Branché en Rust sur Windows (Tauri 2)** ; codec BLE/GATT miroir en Swift/Kotlin en attendant le build UniFFI (`BRIDGE.md`) |
| Vue caméra (Léa floutée) | **Simulée partout** : personnages dessinés, aucun visage réel reconnu, aucune photo prise |
| Radio BLE / GATT physique | **Câblée mais NON TESTÉE sur appareil réel** : `PerimeterBle.swift` (iOS), `PerimeterBleMac.swift` (macOS), `PerimeterBle.kt` (Android) ; **non branchée à la radio Windows** dans `windows/src-tauri/src/ble.rs` (codec délégué à `perimeter-core`) |
| Signature Ed25519 | **Réelle en Rust** derrière `--features ed25519` (`ed25519-dalek` 2.x) ; refus explicite (`Ed25519NotAvailable`) sans le flag |
| Pont mobile UniFFI | **Contrat UDL validé (`uniffi 0.28.3`, 2026-12-08)** — XCFramework Apple et `.so` Android non encore générés (`BRIDGE.md`) |

---

## 5. Construire / lancer chaque app (sur sa machine cible)

```sh
# iOS — macOS + Xcode 16+ (voir ios/README.md)
# macOS — macOS + Xcode 16+ (voir macos/README.md)
# Android — Android Studio Hedgehog+ : File → Open → apps-native/android/ (voir android/README.md)
# Windows — cd apps-native/windows && npm install && npm run dev   (voir windows/README.md)
# Web — cd apps/demo && python3 -m http.server 8000
# Cœur Rust — cd crates/perimeter-core && cargo test --features ed25519
```

---

## 6. Ce qui reste avant une publication boutique

**Rien n'a été publié ; ces étapes nécessitent du matériel physique et les comptes éditeur :**

| Étape | Détail |
|---|---|
| Tests terrain | iPhone + Android + Mac + PC Windows réels (checklist complète dans [`../docs/guides/TEST-PHONE.md`](../docs/guides/TEST-PHONE.md)) |
| Pont UniFFI mobile | Compiler le `XCFramework` (Apple) et les `.so` JNI (Android) avec `--features ed25519` ([`BRIDGE.md`](BRIDGE.md) §3) |
| Radio Windows | Brancher `BluetoothLEAdvertisementPublisher` + `GattServiceProvider` (crate `windows`) sur PC réel |
| Comptes & signatures | Apple Developer (99 $/an), Google Play (25 $), Microsoft Store + certificat de signature Windows (SmartScreen) |
| Fiches boutique | Captures d'écran FR, icônes par taille, politique « zéro donnée collectée » ([`../docs/guides/STORE.md`](../docs/guides/STORE.md)) |
