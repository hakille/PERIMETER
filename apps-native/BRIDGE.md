# Pont `perimeter-core` (Rust) vers iOS / Android — design v0.3

**Statut : design + prochaines étapes — pas implémenté.**
Ce document décrit comment les apps natives utiliseront le vrai
cœur Rust au lieu de la logique portée en Swift/Kotlin. Aujourd'hui
(voir `APPS.md`), seul Windows utilise le vrai `perimeter-core`
(via Tauri) ; iOS, Android et macOS portent la logique en
Swift/Kotlin avec le même JSON exact — ce qui marche, mais double
le code à maintenir et à auditer.

**Objectif :** une seule implémentation de la vérité — `Signal`,
signature HMAC + Ed25519, BLE, reçu — en Rust, appelée depuis
Swift et Kotlin. Une spec, une crate, zéro divergence.

## 1. Choix de l'outil : UniFFI

**Choisi : [UniFFI](https://github.com/mozilla/uniffi-rs)** (Mozilla,
utilisé par Firefox iOS/Android). Une seule définition d'interface
(`perimeter.udl` ou attributs `#[uniffi::export]`), UniFFI génère
les liaisons Swift **et** Kotlin. Alternative écartée : écrire
le pont à la main en C / JNI — plus de code, plus de risques,
deux ponts à maintenir au lieu d'un.

**Ce que UniFFI ne fait pas :** il ne génère pas le
XCFramework Apple ni la bibliothèque `.so` Android — c'est
l'étape de build (§3). Et il ne remplace pas les permissions
BLE / caméra, qui restent du code natif par OS.

## 2. Surface à exposer (minimale, v0.3)

Exposer le moins possible — chaque fonction exposée est une
surface à maintenir. La logique métier (drapeaux, JSON exact,
canonique, reçu) reste en Rust ; l'UI reste native.

```rust
// Idée d'interface (fichier .udl ou #[uniffi::export]) :
// - parse_signal(json: String) -> Signal
// - validate_signal(signal: Signal, now_unix: u64) -> bool
// - signal_to_json(signal: Signal) -> String
// - sign_signal_ed25519(signal_json: String, seed: Vec<u8>) -> String
// - verify_signal_ed25519(signal_json: String) -> bool
// - ble_encode(signal_json: String, ephemeral_id: u32) -> Vec<u8>
// - ble_decode(bytes: Vec<u8>) -> Signal (partiel : drapeaux + expiry)
// - receipt_hash(signal_json: String) -> String
// - verify_receipt(receipt_json: String, signal_json: String, now_unix: u64) -> ReceiptCheck
```

Règles :

- **Aucune clé secrète ne traverse le pont en clair plus que
  nécessaire.** La graine Ed25519 (32 octets) est générée et
  conservée dans le trousseau de l'OS (Keychain / Keystore) ;
  le pont ne la reçoit que pour signer, et ne la logue jamais.
  À terme (v0.4) : signer *dans* le trousseau via Secure
  Enclave / StrongBox, sans que la clé sorte du matériel.
- **Les erreurs traversent comme des valeurs, pas des crashs :**
  `parse_signal` rend une erreur typée (`InvalidJson`,
  `Expired`, …), jamais un panic. UniFFI convertit les
  `Result<T, Error>` Rust en exceptions Swift/Kotlin.
- **Pas de `String` non validé** : tout JSON qui entre dans
  le pont est re-validé par `Signal::from_json` côté Rust.

## 3. Build — étape par étape

### iOS / macOS — XCFramework

```sh
# 1. Cibles Apple (une fois) :
rustup target add aarch64-apple-ios aarch64-apple-ios-sim \
  x86_64-apple-ios-sim aarch64-apple-darwin
# 2. Compiler la crate en bibliothèque statique pour chaque cible :
cargo build --release --target aarch64-apple-ios
cargo build --release --target aarch64-apple-ios-sim
cargo build --release --target aarch64-apple-darwin
# 3. Générer les liaisons Swift avec uniffi-bindgen :
cargo install uniffi-bindgen  # ou via cargo uniffi
uniffi-bindgen generate --library target/aarch64-apple-ios/release/libperimeter_core.a --language swift --out-dir generated/swift
# 4. Assembler le XCFramework (xcodebuild) et l'ajouter au projet
#    Xcode (ios/ et macos/) comme framework embarqué.
```

Points d'attention Apple :

- Le XCFramework doit être signé comme le reste de l'app ;
  un framework non signé bloque la soumission App Store.
- `cargo-lipo` est une alternative à l'étape 4 (un seul
  binaire « fat » par plateforme), mais Apple recommande
  le XCFramework depuis Xcode 12.
- Le feature flag `ed25519` doit être activé au build
  (`cargo build --features ed25519`) pour la vraie signature ;
  sans lui, `sign_ed25519` refuse — l'app doit afficher
  « signature non disponible dans cette build », jamais
  simuler.

### Android — UniFFI / JNI (`.so`)

```sh
# 1. Cibles Android (NDK installé via Android Studio) :
rustup target add aarch64-linux-android armv7-linux-androideabi \
  x86_64-linux-android
# 2. Compiler pour chaque ABI :
cargo build --release --target aarch64-linux-android
# 3. Générer les liaisons Kotlin :
uniffi-bindgen generate --library target/aarch64-linux-android/release/libperimeter_core.so --language kotlin --out-dir generated/kotlin
# 4. Copier les .so dans android/app/src/main/jniLibs/<abi>/ et
#    les sources Kotlin générées dans le module app ; charger
#    avec System.loadLibrary("perimeter_core") au démarrage.
```

Points d'attention Android :

- Le NDK et les variables `CC_aarch64-linux-android` /
  `AR_…` doivent pointer vers le bon toolchain du NDK,
  sinon le build échoue avec des erreurs de lieur obscures.
- Tailles : un `.so` par ABI (~quelques centaines de Ko avec
  `ed25519-dalek`) — acceptable, mais à surveiller dans le
  budget de taille du Play Store.
- Le trousseau Android (Keystore) conserve la graine ; le
  pont JNI ne la reçoit que pour signer.

## 4. Ce qu'il faut tester sur un vrai appareil

**Jamais validé sur cette machine Linux — tout est à tester
sur appareil réel, dans cet ordre :**

1. **Liaison minimale :** une app qui appelle
   `parse_signal` + `signal_to_json` et affiche le JSON —
   iPhone + Android. Si ça crash au chargement de la
   bibliothèque, c'est le pont, pas la logique.
2. **Parité JSON :** le même signal, parsé côté Rust via
   le pont et côté Swift/Kotlin porté, donne le même JSON
   octet pour octet. Toute divergence = bug de pont.
3. **Signature Ed25519 de bout en bout :** signer sur
   iPhone (feature `ed25519` activée), vérifier sur Android
   (et inversement) avec `verify_ed25519_signal`. Puis
   vérifier avec la CLI Rust (`cargo run -- verify …`).
4. **BLE + pont :** `ble_encode` côté émetteur, `ble_decode`
   côté récepteur, à 2–3 m, avec rotation de l'`ephemeral_id`
   toutes les 15 min (voir `TEST-PHONE.md` + SPEC-V2 §2).
5. **Performance :** temps d'appel du pont < 1 ms pour
   parse/validation (mesurer sur appareil, pas sur
   simulateur) ; taille de l'app avant/après pont.

## 5. Ce qui n'est PAS dans ce pont

- La détection de visage / la caméra : reste du code natif
  (FaceDetector Web, Vision iOS, ML Kit Android) — le pont
  ne reçoit que des rectangles, jamais une image.
- Le BLE : les API radio restent natives (CoreBluetooth,
  `BluetoothLeAdvertiser`) — le pont ne fait que
  l'encodage/décodage de la charge utile de 10 octets.
- L'UI : SwiftUI / Compose restent seuls maîtres de
  l'interface.

## 6. Ordre de travail recommandé (v0.3 → v0.4)

**v0.4 (2026-12-07) — fait :** l'interface UniFFI existe
désormais comme définition :
`crates/perimeter-core/src/perimeter.udl` — parse, validation,
signature Ed25519, BLE, GATT (v0.4), reçu et reçu signé par
le lieu. **Définition seulement** : les liaisons Swift /
Kotlin ne sont pas générées ici (pas de `uniffi-bindgen`
lancé, pas de XCFramework, pas de `.so`), et la syntaxe UDL
(visée : uniffi-rs 0.28+) doit être validée par le générateur
avant tout usage. Le pont mobile ne fonctionne donc pas
encore — ce fichier est le contrat qu'il devra respecter.

1. Valider la définition : `uniffi-bindgen generate` sur la
   bibliothèque compilée, corriger la syntaxe UDL si le
   générateur la rejette, puis générer les liaisons Swift
   et Kotlin et vérifier qu'elles compilent.
2. Ajouter la surface minimale (§2) à `perimeter-core`
   derrière un module `uniffi` (feature `uniffi`, désactivé
   par défaut — la crate reste zéro-dépendance sans lui).
3. Script de build `scripts/build-bridge.sh` (iOS + Android)
   avec les cibles et les chemins NDK en variables.
4. Intégrer le XCFramework dans `ios/` et les `.so` dans
   `android/`, remplacer les modèles Swift/Kotlin portés par
   des appels au pont — un OS à la fois, iOS d'abord.
5. Tests de parité (§4.2) en CI : même vecteur de test
   (signal JSON + signature) vérifié par la CLI Rust, le
   pont iOS et le pont Android.
6. Ensuite seulement : Secure Enclave / StrongBox (v0.5).
