# Pont `perimeter-core` (Rust) vers iOS / macOS / Android — contrat UniFFI

**Statut honnête (2026-12-14) :** le pont est intégré au workspace
(crate `crates/perimeter-uniffi/`), compilé et testé côté Rust
(3 tests de parité, avec et sans le feature `ed25519`). Les liaisons
Swift/Kotlin sont **générées** dans `apps-native/bindings/`
(`perimeter.swift`, `perimeterFFI.h`, `perimeterFFI.modulemap`,
`uniffi/perimeter/perimeter.kt`) mais **non compilées côté natif, non
intégrées aux apps** : pas de XCFramework, pas de `.so` Android, aucun
test sur appareil réel. Historique : `PORT-V07-REPORT.md` à la racine ;
décisions de fusion : `MERGE.md` à la racine.

**Source de vérité unique du contrat :
`crates/perimeter-uniffi/src/perimeter.udl`** (23 fonctions,
17 variantes d'erreur). C'est le fichier que `build.rs` consomme et
depuis lequel les liaisons ont été générées. La copie historique
`crates/perimeter-core/src/perimeter.udl` était un doublon, supprimée
localement le 2026-12-14 (sa suppression sur GitHub reste à faire :
le push par snapshot ne supprime pas de fichiers). Toute évolution du
contrat se fait dans l'UDL canonique, puis les liaisons sont
régénérées et revérifiées.

Aujourd'hui (voir [`APPS.md`](APPS.md)), **seul Windows (Tauri 2)**
appelle directement le vrai cœur Rust `perimeter-core`. iOS, macOS et
Android portent encore la logique en Swift/Kotlin avec le même format
binaire exact — ce qui fonctionne en scaffold mais duplique le code à
auditer. Android a en plus son émission BLE branchée dans le code
(annonce 31 octets conforme, 117 vérifications JVM vertes), sans APK
ni test téléphone à ce jour.

**Objectif :** une seule implémentation de vérité — `Signal`,
HMAC + Ed25519, BLE 10 octets, GATT, reçus et vérification locale —
en Rust, appelée depuis Swift (iOS/macOS) et Kotlin (Android) via
UniFFI.

---

## 1. Choix de l'outil : UniFFI 0.28+

- **Choisi : [UniFFI](https://github.com/mozilla/uniffi-rs) 0.28+**
  (Mozilla). Une seule définition d'interface
  (`crates/perimeter-uniffi/src/perimeter.udl`) génère les liaisons
  Swift **et** Kotlin.
- Le contrat vit dans la crate qui l'implémente et qui contient le
  seul code FFI `unsafe` généré du workspace ; `perimeter-core` garde
  `#![forbid(unsafe_code)]` et ne dépend pas d'UniFFI.
- **Ce que UniFFI ne remplace pas :** les API radio OS
  (`CoreBluetooth`, `BluetoothLeAdvertiser` / `BluetoothGattServer`)
  et la caméra/floutage natif restent dans le code Swift/Kotlin.

---

## 2. Surface UDL réelle (23 fonctions, 17 erreurs)

- **5 métadonnées infaillibles** : `ble_service_uuid`,
  `gatt_signal_char_uuid`, `gatt_receipt_char_uuid`,
  `ed25519_available`, `core_version`.
- **5 signal, toutes `[Throws=PerimeterError]`** : `parse_signal`,
  `validate_signal`, `signal_to_json`, `signal_to_compact_json`,
  `signal_canonical_string`.
- **3 Ed25519, 2 BLE, 4 GATT, 4 reçu** — toutes faillibles, jamais de
  panic à travers le pont. Sans le feature `ed25519`, les fonctions
  de signature refusent avec `Ed25519NotAvailable`.
- **`PerimeterError` : 17 variantes** (`InvalidJson`, `MissingField`,
  `UnsupportedVersion`, `Expired`, `NotYetValid`, `BadSignature`,
  `InvalidSubject`, `InvalidFlag`, `Ed25519NotAvailable`,
  `InvalidCanonicalField`, `InvalidBleFrame`, `InvalidGattPayload`,
  `PayloadTooLarge`, `TimestampOutOfRange`, `InvalidKey`,
  `ReplayDetected`, `ChainIntegrityError`).
- Champs optionnels typés `string?` / `u64?` / `boolean?`.

Le détail normatif est l'UDL lui-même ; ce fichier ne le recopie pas
pour ne pas diverger. Résumé et décisions :
`crates/perimeter-uniffi/README.md`.

### Hors contrat (décision du 2026-12-14)

Quatre métadonnées autrefois listées ici ne font **pas** partie du
contrat : `protocol_version()` (aucune constante source ;
PERIMETER-1 et PERIMETER-2 coexistent, `core_version()` couvre le
besoin), `gatt_max_payload_bytes()` (valeur normative **770**,
constante `GATT_MAX_PAYLOAD_BYTES` du cœur),
`gatt_session_timeout_secs()` (**5**), `ephemeral_id_rotation_secs()`
(**900**). Ces constantes sont dupliquées à l'identique dans le code
Swift/Kotlin existant ; les ajouter au contrat se fera, le cas
échéant, en une seule révision complète (UDL + implémentation +
régénération + compilation native).

### Sémantique `validate_signal` (tranchée le 2026-12-14)

`Ok(true)` est le seul succès ; la fonction ne rend jamais
`Ok(false)`. Tout échec lève `PerimeterError` avec la raison
(`Expired`, `NotYetValid`, structure, `allow_json` mal formé).
Fail-closed et diagnosticable. Côté natif : toute erreur = signal non
valide (floutage par prudence), journaliser au plus la variante,
jamais le contenu du signal.

### Règles de sécurité du pont

- **Clé secrète :** la graine Ed25519 (32 octets) est générée et
  conservée dans le trousseau de l'OS (Keychain Apple / Keystore
  Android) ; le pont ne la reçoit que le temps de la signature et ne
  la journalise jamais.
- **Zéro fausse signature :** sans le feature flag `ed25519`, les
  fonctions de signature échouent explicitement avec
  `Ed25519NotAvailable`.
- **Re-validation systématique :** tout JSON qui traverse le pont est
  parsé et validé côté Rust.

---

## 3. Étapes de build (à exécuter sur macOS / avec NDK — jamais faites ici)

La crate qui expose le pont est **`crates/perimeter-uniffi`**, pas
`perimeter-core`. Commandes de vérification côté Rust :

```sh
cargo test -p perimeter-uniffi                    # refus Ed25519 sans flag
cargo test -p perimeter-uniffi --features ed25519 # signature réelle
cargo test --workspace                            # tout le workspace
```

### iOS / macOS — XCFramework (avec `--features ed25519`)

```sh
# 1. Cibles Apple (une fois, sur macOS avec Xcode) :
rustup target add aarch64-apple-ios aarch64-apple-ios-sim \
  x86_64-apple-ios-sim aarch64-apple-darwin

# 2. Compiler la crate pont en release, par cible :
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target aarch64-apple-ios
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target aarch64-apple-ios-sim
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target aarch64-apple-darwin

# 3. Liaisons Swift : déjà générées dans apps-native/bindings/
#    (régénérer depuis l'UDL canonique si le contrat change).

# 4. Assembler le XCFramework avec xcodebuild -create-xcframework
#    et l'intégrer dans les cibles Xcode ios/ et macos/.
```

Points d'attention Apple :
- Le `XCFramework` doit être signé avec le profil de l'app avant toute
  soumission TestFlight / App Store.
- Vérifier `ed25519_available() == true` au démarrage si la build est
  destinée à signer des signaux.

### Android — UniFFI / JNI `.so` (avec `--features ed25519`)

```sh
# 1. Cibles Android (NDK installé via Android Studio) :
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

# 2. Compiler la crate pont en release, par ABI :
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target aarch64-linux-android
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target armv7-linux-androideabi
cargo build --release -p perimeter-uniffi --features ed25519 \
  --target x86_64-linux-android

# 3. Liaisons Kotlin : déjà générées dans
#    apps-native/bindings/uniffi/perimeter/perimeter.kt

# 4. Copier chaque .so produit dans
#    apps-native/android/app/src/main/jniLibs/<abi>/
#    (règles ProGuard déjà prêtes dans
#    apps-native/android/app/proguard-rules.pro).
```

---

## 4. Plan de test sur appareils réels (obligatoire avant toute diffusion)

**Jamais exécuté sur matériel mobile réel — tout est à vérifier dans
cet ordre :**

1. **Chargement FFI minimal :** appeler `core_version()`,
   `ble_service_uuid()` et `ed25519_available()` sur iPhone réel et
   Android réel.
2. **Parité JSON & binaire :** le même vecteur produit des octets
   identiques via `ble_encode`, `gatt_encode_signal` et la CLI Rust.
3. **Ed25519 croisé :** signer sur iPhone (`--features ed25519`),
   lire en GATT sur Android (et inversement), vérifier le reçu signé
   via `verify_receipt_signed`.
4. **Radio BLE + GATT :** portée 2–3 m, budget 31 octets primaire
   Android, lecture GATT depuis un iPhone (`CBPeripheralManager` ne
   pouvant pas émettre `ServiceData`), session < 5 s, rotation
   15 min (voir [`SPEC-GATT.md`](../docs/specs/SPEC-GATT.md) et
   [`TEST-PHONE.md`](../docs/guides/TEST-PHONE.md)).
5. **Budget latence :** parse + validation + vérification < 1 ms sur
   téléphone réel.

---

## 5. Ce qui n'est PAS dans ce pont

- La détection de visage et le rendu vidéo/floutage (Vision iOS,
  ML Kit Android, FaceDetector Web).
- Les piles radio OS (`CoreBluetooth`, `BluetoothLeAdvertiser` /
  `BluetoothGattServer`, `BluetoothLEAdvertisementPublisher`).
- Les interfaces utilisateur (SwiftUI, Jetpack Compose, Tauri
  WebView).
