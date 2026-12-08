# PERIMETER — Windows (Rust + Tauri 2, v0.6.0)

**Cible :** Windows 10/11, Rust 1.75+, Node 18+, Tauri CLI 2.
Le cœur PERIMETER-1/2 vient directement de [`perimeter-core`](../../crates/perimeter-core/)
(`../../../crates/perimeter-core`) — c'est aujourd'hui la seule app native qui
exécute directement la vraie crate Rust (validation, HMAC-SHA-256, codec BLE
10 octets, cadrage GATT 512 octets, reçus v2 et vérificateur local).

> **État matériel honnête (v0.6.0) :** la syntaxe JS, les configurations JSON
> et le chemin Cargo ont été validés sur Linux, mais le binaire Tauri Windows
> (`.msi` / `.exe`) et WebView2 n'ont **jamais été compilés ni testés sur un PC
> Windows physique**. La radio BLE Windows (`BluetoothLEAdvertisementPublisher`)
> n'est pas encore branchée. Voir [`TEST-PHONE.md`](../../docs/guides/TEST-PHONE.md).

## Fichiers

| Fichier | Quoi |
|---|---|
| `package.json` | Scripts `dev` / `build` (Tauri CLI 2, version `0.6.0`) |
| `src-tauri/Cargo.toml` | Dépendances : `tauri 2`, `serde`, `serde_json`, `perimeter-core` (`../../../crates/perimeter-core`) |
| `src-tauri/build.rs` | Script de build Tauri 2 (`tauri_build::build()`) |
| `src-tauri/capabilities/default.json` | Capacité fenêtre Tauri 2 (`core:default`, local uniquement) |
| `src-tauri/tauri.conf.json` | `withGlobalTauri: true`, `frontendDist: "../src"`, fond `#070a10`, CSP stricte, MSI/NSIS |
| `src-tauri/src/ble.rs` | Codec BLE 10 o et cadrage GATT 512 o **délégués à `perimeter-core`** (zéro duplication) + statut radio honnête |
| `src-tauri/src/main.rs` | 9 commandes Tauri : `perimeter_protocol_info`, `perimeter_verify`, `perimeter_example`, `perimeter_receipt`, `perimeter_ble_status`, `perimeter_ble_payload` (4 drapeaux + expiration + ephemeral_id), `perimeter_gatt_encode_signal`, `perimeter_receipt_v2`, `perimeter_verify_receipt` |
| `src/index.html` / `styles.css` / `main.js` | Console **Obsidian Optical Precision** v0.6 ([`DESIGN.md`](../DESIGN.md)) : thème sombre + parité claire WCAG AA, icônes SVG, interrupteurs pilules `56×34`, télémétrie BLE/GATT, vérificateur local de reçu v2 (badges 4 états), Signal JSON repliable, `localStorage`, `prefers-reduced-motion`, `Ctrl+Maj+P` |

## Construire sur Windows

```sh
cd apps-native/windows
npm install
npm run dev            # fenêtre de développement Tauri 2
npm run build          # installeur .msi / .exe dans src-tauri/target/release/bundle/
```

Prérequis Windows : Rust (`rustup`), Node.js 18+, Build Tools C++ MSVC et le
runtime WebView2 (préinstallé sur Windows 10/11 récents).

## Ce qui est réel vs simulé / non testé

- **Réel dans Tauri (`perimeter-core`) :** validation locale du signal,
  encodage BLE 10 octets ([`SPEC-V2.md`](../../docs/specs/SPEC-V2.md)),
  cadrage GATT 512 octets ([`SPEC-GATT.md`](../../docs/specs/SPEC-GATT.md)),
  génération et vérification locale de reçu v2 ([`VERIFY.md`](../../docs/guides/VERIFY.md)),
  persistance `localStorage`, raccourci `Ctrl+Maj+P`, parité clair/sombre.
- **Simulé / non branché :** vue caméra (personnages dessinés), diffusion radio
  BLE Windows (`BluetoothLEAdvertisementPublisher` + `GattServiceProvider` à
  brancher via la crate `windows` sur PC réel).

## Prochaines étapes

- Compiler et tester l'app sur un PC Windows 10/11 réel.
- Brancher la radio BLE/GATT Windows (crate `windows`) et mesurer la portée
  face à un téléphone iOS/Android.
- Ajouter icônes d'application et certificat de signature de code (évite
  l'avertissement SmartScreen avant distribution / Microsoft Store).
