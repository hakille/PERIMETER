# PERIMETER — Apps natives : carte d'ensemble

**Une idée, cinq surfaces, un seul cœur.** Toutes les apps montrent
le même flux (DESIGN.md §6) avec les mêmes mots français, les mêmes
couleurs, le même reçu. Seule la coquille change par OS.

## Carte

| OS | Dossier | Technologie | État |
|---|---|---|---|
| iOS 17+ | `ios/` | SwiftUI, Xcode 16, Swift 5.9 | Scaffold complet, prêt à ouvrir dans Xcode |
| Android (API 26+) | `android/` | Kotlin + Jetpack Compose, Material 3 | Scaffold complet, prêt à ouvrir dans Android Studio |
| macOS 14+ | `macos/` | SwiftUI + barre de menus | Scaffold complet, prêt à ouvrir dans Xcode |
| Windows 10/11 | `windows/` | Rust + Tauri 2, `perimeter-core` partagé | Scaffold complet, `npm run tauri dev` |
| Web (PWA) | `../apps/demo/` | HTML/CSS/JS, déjà construit | Nettoyé au standard du design system (voir §5) |

## Ce qui est partagé

- **Spec PERIMETER-1** (`../SPEC.md`) : format du signal, 4 drapeaux,
  `allow`, signature, reçu. Aucune app ne réinvente le signal.
- **Cœur Rust `perimeter-core`** (`../crates/perimeter-core/`) :
  parse/validation, HMAC-SHA-256, format BLE exact, Ed25519
  réel derrière le feature flag `ed25519` (v0.3), floutage de
  référence, reçu v1 + v2 et vérification de reçu. 24 tests
  (`cargo test`), 25 avec `--features ed25519`. **Windows
  l'utilise déjà** via dépendance de chemin ; iOS/Android/macOS
  le brancheront via le pont UniFFI/XCFramework (design en
  v0.3, `BRIDGE.md`, non implémenté) — la logique est déjà portée
  en Swift/Kotlin dans les modèles, avec le même JSON exact.
- **Copie française** (DESIGN.md §7) : mêmes phrases partout.
- **Design system** (`DESIGN.md`) : couleurs, typographie système,
  grille 4 pt, rayons 12, cibles 44 pt, mouvement 150 ms.

## Ce qui est natif par OS

| OS | Spécifique |
|---|---|
| iOS | Interrupteurs SwiftUI natifs, VoiceOver, Dynamic Type, persistance UserDefaults, aucune permission en v0.1 |
| Android | Switch Material 3, TalkBack, thème sombre système, `enableEdgeToEdge()`, aucune permission en v0.1 |
| macOS | Barre de menus (`MenuBarExtra`), raccourcis ⌘⇧P et ⌘1–4, fenêtre deux colonnes |
| Windows | Commandes Tauri vers le vrai `perimeter-core`, raccourci Ctrl+Maj+P, installeur MSI/NSIS |
| Web | PWA installable, service worker, hors-ligne |

## Simulé vs réel (v0.1, honnête)

| Élément | Statut |
|---|---|
| Modèle, drapeaux, JSON PERIMETER-1, reçu, persistance | **Réel** sur toutes les plateformes |
| Vérification par `perimeter-core` | **Réelle sur Windows** (Tauri) ; portée en Swift/Kotlin en v0.2 |
| Vue caméra (Léa floutée) | **Simulée partout** : personnages dessinés, flou natif — aucun visage réel reconnu, aucune photo prise |
| Diffusion BLE du signal | **Câblée en v0.2, non testée sur appareil réel** : `PerimeterBle.swift` (iOS), `PerimeterBle.kt` (Android), `PerimeterBleMac.swift` (macOS), `ble.rs` (Windows, statut honnête) — même charge utile de 10 octets (SPEC-V2 §2), TODO de test réel dans chaque fichier |
| Signature HMAC | **Réelle dans `perimeter-core`** ; non branchée dans les apps mobiles en v0.1 (signal affiché « non vérifiable ») |
| Signature Ed25519 | **Réelle en v0.3** : `ed25519-dalek` 2.x derrière le feature flag `ed25519` — `sign`/`verify` réels avec le flag (25 tests), refus explicite (`Ed25519NotAvailable`) sans lui. La graine vit dans le trousseau de l'OS sur un vrai appareil. |
| Pont `perimeter-core` | **Design seulement en v0.3** : voir `BRIDGE.md` (UniFFI, XCFramework iOS/macOS, `.so` Android) — non implémenté, à tester sur appareil réel (v0.4) |

## Construire / lancer chaque app

```sh
# iOS — Xcode 16+ : ouvrir ios/ comme projet App SwiftUI (voir ios/README.md)
# macOS — Xcode 16+ : ouvrir macos/ comme projet App SwiftUI (voir macos/README.md)
# Android — Android Studio : File → Open → android/ (voir android/README.md)
# Windows — npm install && npm run tauri dev   (voir windows/README.md)
# Web — cd ../apps/demo && python3 -m http.server 8000
# Cœur Rust — cd ../crates/perimeter-core && cargo test
```

## 5. Nettoyage de la démo Web (`apps/demo/index.html`)

Appliqué au standard du design system, sans changer le comportement :
`color-scheme: dark`, lissage de police, contour de focus visible
au clavier (`:focus-visible`), libellés français alignés sur les
apps natives. La démo reste une simulation étiquetée comme telle.

## Ce qui reste pour un vrai lancement en boutique

**Non créé ici, à faire par Amadou — rien n'a été publié :**

| Étape | Détail |
|---|---|
| Test sur vrai appareil | iPhone + Android + Mac + PC Windows, 3 testeurs extérieurs (checklist dans `../TEST-PHONE.md`) |
| Compte développeur Apple | 99 $/an, Apple Developer Program — requis pour l'App Store et TestFlight |
| Compte Google Play | 25 $ (unique), requis pour le Play Store |
| Compte Microsoft Store | Compte partenaire Microsoft, requis pour le Store |
| Signature Windows | Certificat de signature de code, sinon avertissement SmartScreen sur l'installeur |
| Icônes / captures | Icônes par taille (App Store / Play), captures d'écran FR, description, politique de confidentialité (« aucune donnée collectée ») |
| BLE réel | CoreBluetooth (iOS/macOS), `BluetoothLeAdvertiser` (Android), API Bluetooth Windows |
| Pont `perimeter-core` | XCFramework (Apple), UniFFI/JNI (Android) — pour que les apps mobiles vérifient avec le vrai Rust |

**Ordre recommandé :** 1) tester les scaffolds sur appareils réels,
2) brancher le BLE + le pont Rust (v0.2), 3) TestFlight / bêta fermée
Android, 4) boutiques.
