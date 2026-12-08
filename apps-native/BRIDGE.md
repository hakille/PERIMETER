# Pont `perimeter-core` (Rust) vers iOS / macOS / Android — contrat UniFFI v0.6

**Statut honnête (v0.6.0) : contrat UDL validé (`uniffi 0.28.3`, 2026-12-08) — liaisons Swift/Kotlin NON générées et NON testées sur matériel mobile réel.**

Aujourd'hui (voir [`APPS.md`](APPS.md)), **seul Windows (Tauri 2)** appelle
directement le vrai cœur Rust `perimeter-core` (parse/validation, BLE 10 octets,
cadrage GATT 512 octets, reçus v2 et vérification locale). iOS, macOS et Android
portent encore la logique en Swift/Kotlin avec le même format binaire exact —
ce qui fonctionne en scaffold mais duplique le code à auditer.

**Objectif :** une seule implémentation de vérité — `Signal`, HMAC + Ed25519,
BLE 10 octets, GATT 512 octets, `ReceiptV2` — en Rust, appelée depuis Swift
(iOS/macOS) et Kotlin (Android) via UniFFI.

---

## 1. Choix de l'outil : UniFFI 0.28+

- **Choisi : [UniFFI](https://github.com/mozilla/uniffi-rs) 0.28+** (Mozilla).
  Une seule définition d'interface (`crates/perimeter-core/src/perimeter.udl`)
  génère les liaisons Swift **et** Kotlin.
- **Validation syntaxique (2026-12-08) :** `uniffi::generate_scaffolding`
  (`uniffi 0.28.3`) parse `perimeter.udl` sans erreur. Les artefacts binaires
  (XCFramework Apple, `.so` Android) n'ont pas encore été compilés ni testés
  sur iPhone/Mac/Android réel.
- **Ce que UniFFI ne remplace pas :** les API radio OS (`CoreBluetooth`,
  `BluetoothLeAdvertiser` / `BluetoothGattServer`) et la caméra/floutage
  natif restent dans le code Swift/Kotlin.

---

## 2. Surface UDL v0.6 (`crates/perimeter-core/src/perimeter.udl`)

Alignée 1:1 avec `crates/perimeter-core/src/perimeter.udl` (v0.6.0) :

- **Gestion d'erreurs typée :** chaque fonction faillible porte l'attribut
  `[Throws=PerimeterError]` afin qu'UniFFI génère des `throws` Swift et des
  exceptions Kotlin typées — **jamais de panic à travers le pont FFI**.
- **Champs optionnels propres :** les champs absents des dictionnaires sont
  typisés `string?` / `u64?` / `boolean?` (plus de chaînes vides ambiguës).
- **Métadonnées protocole exposées :** des accesseurs en lecture seule exposent
  les constantes normatives (`PERIMETER_BLE_SERVICE_UUID`, UUIDs GATT `...0002`
  et `...0003`, `GATT_MAX_PAYLOAD_BYTES = 512`, `GATT_SESSION_TIMEOUT_SECS = 5`,
  `EPHEMERAL_ID_ROTATION_SECS = 900`, `ed25519_available`) pour supprimer toute
  constante dupliquée côté Swift/Kotlin.

```webidl
namespace perimeter {
    // --- Métadonnées protocole (v0.6) ---
    string protocol_version();
    string ble_service_uuid();
    string gatt_signal_char_uuid();
    string gatt_receipt_char_uuid();
    u32 gatt_max_payload_bytes();
    u64 gatt_session_timeout_secs();
    u64 ephemeral_id_rotation_secs();
    boolean ed25519_available();

    // --- Signal ---
    [Throws=PerimeterError]
    PerimeterSignal parse_signal(string json);
    boolean validate_signal(PerimeterSignal signal, u64 now_unix);
    string signal_to_json(PerimeterSignal signal);
    string signal_canonical_string(PerimeterSignal signal);

    // --- Signature Ed25519 (feature `ed25519` requise, sinon Ed25519NotAvailable) ---
    [Throws=PerimeterError]
    string sign_signal_ed25519(string signal_json, sequence<u8> seed);
    [Throws=PerimeterError]
    boolean verify_signal_ed25519(string signal_json);
    [Throws=PerimeterError]
    string place_public_key(sequence<u8> seed);

    // --- BLE (10 octets, SPEC-V2.md §2.2) ---
    [Throws=PerimeterError]
    sequence<u8> ble_encode(string signal_json, u32 ephemeral_id);
    [Throws=PerimeterError]
    PerimeterAdvertisement ble_decode(sequence<u8> bytes);

    // --- GATT (u16 LE + UTF-8 JSON, max 512 octets, SPEC-GATT.md §2.2) ---
    [Throws=PerimeterError]
    sequence<u8> gatt_encode_signal(string signal_json);
    [Throws=PerimeterError]
    PerimeterSignal gatt_decode_signal(sequence<u8> bytes);
    [Throws=PerimeterError]
    sequence<u8> gatt_encode_receipt(string receipt_json);
    [Throws=PerimeterError]
    PerimeterReceipt gatt_decode_receipt(sequence<u8> bytes);

    // --- Reçu v2 & vérification locale (VERIFY.md) ---
    [Throws=PerimeterError]
    string receipt_hash(string signal_json);
    [Throws=PerimeterError]
    PerimeterReceiptCheck verify_receipt(string receipt_json, string signal_json, u64 now_unix);
    [Throws=PerimeterError]
    string sign_receipt_with_place_key(string receipt_json, sequence<u8> place_seed);
    [Throws=PerimeterError]
    PerimeterReceiptCheck verify_receipt_signed(
        string receipt_json,
        string signal_json,
        string place_public_key_hex,
        u64 now_unix
    );
};

dictionary PerimeterSignal {
    string version;
    string subject;
    boolean no_face;
    boolean no_voice;
    boolean no_identify;
    boolean no_retain;
    string allow_json;
    u64 expires_at;
    u64? issued_at;
    string? signature;
    string? sig_alg;
    string? public_key;
    string? signature_v2;
};

dictionary PerimeterAdvertisement {
    boolean no_face;
    boolean no_voice;
    boolean no_identify;
    boolean no_retain;
    u64 expires_at;
    u32 ephemeral_id;
};

dictionary PerimeterReceipt {
    u32 cameras_seen;
    u32 honoured;
    u32 stored;
    u64 timestamp;
    string? place_id;
    string signal_hash;
    string? camera_signature_hex;
};

dictionary PerimeterReceiptCheck {
    boolean signal_hash_matches;
    boolean signal_valid_at_receipt;
    boolean stored_is_zero;
    boolean honoured_all_seen;
    boolean timestamp_not_in_future;
    boolean? camera_signature_valid;
    boolean ok;
    boolean fully_verified_with_signature;
};

[Error]
enum PerimeterError {
    "InvalidJson",
    "MissingField",
    "UnsupportedVersion",
    "Expired",
    "BadSignature",
    "InvalidSubject",
    "InvalidFlag",
    "Ed25519NotAvailable",
};
```

### Règles de sécurité du pont

- **Clé secrète :** la graine Ed25519 (32 octets) est générée et conservée
  dans le trousseau de l'OS (Keychain Apple / Keystore Android) ; le pont ne la
  reçoit que le temps de la signature et ne la journalise jamais.
- **Zéro fausse signature :** sans le feature flag `--features ed25519`,
  `sign_signal_ed25519`, `verify_signal_ed25519`, `place_public_key` et
  `sign_receipt_with_place_key` échouent explicitement avec
  `PerimeterError::Ed25519NotAvailable`.
- **Re-validation systématique :** tout JSON qui traverse le pont est parsé et
  validé côté Rust (`Signal::from_json` / `ReceiptV2::from_json`).

---

## 3. Prérequis Cargo & étapes de build

Avant d'exécuter `uniffi-bindgen`, le manifeste de la crate exposant le pont
(ou un wrapper dédié `perimeter-ffi`) doit déclarer les types de bibliothèque
natifs :

```toml
[lib]
name = "perimeter_core"
crate-type = ["rlib", "staticlib", "cdylib"]
```

- `rlib` : utilisé par Rust/CLI et Windows Tauri.
- `staticlib` (`.a`) : utilisé pour assembler le `XCFramework` iOS / macOS.
- `cdylib` (`.so` / `.dylib`) : utilisé par Android JNI et `uniffi-bindgen --library`.

### iOS / macOS — XCFramework (avec `--features ed25519`)

```sh
# 1. Cibles Apple (une fois, sur macOS avec Xcode 16+) :
rustup target add aarch64-apple-ios aarch64-apple-ios-sim \
  x86_64-apple-ios-sim aarch64-apple-darwin

# 2. Compiler en release avec vraie cryptographie Ed25519 :
cd crates/perimeter-core
cargo build --release --features ed25519 --target aarch64-apple-ios
cargo build --release --features ed25519 --target aarch64-apple-ios-sim
cargo build --release --features ed25519 --target aarch64-apple-darwin

# 3. Générer les liaisons Swift depuis l'UDL validé :
uniffi-bindgen generate \
  --library target/aarch64-apple-ios/release/libperimeter_core.a \
  --language swift \
  --out-dir generated/swift

# 4. Assembler le XCFramework avec xcodebuild -create-xcframework
#    et l'intégrer dans les cibles Xcode ios/ et macos/.
```

Points d'attention Apple :
- Le `XCFramework` doit être signé avec le profil de l'app avant toute
  soumission TestFlight / App Store.
- Vérifier `ed25519_available() == true` au démarrage si la build est destinée
  à signer des signaux PERIMETER-2.

### Android — UniFFI / JNI `.so` (avec `--features ed25519`)

```sh
# 1. Cibles Android (NDK installé via Android Studio) :
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

# 2. Compiler chaque ABI avec vraie cryptographie Ed25519 :
cd crates/perimeter-core
cargo build --release --features ed25519 --target aarch64-linux-android
cargo build --release --features ed25519 --target armv7-linux-androideabi
cargo build --release --features ed25519 --target x86_64-linux-android

# 3. Générer les liaisons Kotlin :
uniffi-bindgen generate \
  --library target/aarch64-linux-android/release/libperimeter_core.so \
  --language kotlin \
  --out-dir generated/kotlin

# 4. Copier chaque libperimeter_core.so dans :
#    apps-native/android/app/src/main/jniLibs/<abi>/libperimeter_core.so
#    et les sources générées dans le module app (règles ProGuard déjà prêtes
#    dans apps-native/android/app/proguard-rules.pro).
```

---

## 4. Plan de test sur appareils réels (obligatoire avant toute diffusion)

**Jamais exécuté sur matériel mobile réel — tout est à vérifier dans cet ordre :**

1. **Chargement FFI minimal :** appeler `protocol_version()`, `ble_service_uuid()`
   et `ed25519_available()` sur iPhone réel et Android réel.
2. **Parité JSON & binaire :** le même vecteur produit des octets identiques
   via `ble_encode`, `gatt_encode_signal` et la CLI Rust (`cargo run -- ...`).
3. **Ed25519 croisé :** signer sur iPhone (`--features ed25519`), lire en GATT
   sur Android (et inversement), vérifier le reçu signé via `verify_receipt_signed`.
4. **Radio BLE + GATT :** portée 2–3 m, budget 31 octets primaire Android,
   lecture GATT `...0002` depuis un iPhone (`CBPeripheralManager` ne pouvant
   pas émettre `ServiceData`), session < 5 s, rotation 15 min (voir
   [`SPEC-GATT.md`](../docs/specs/SPEC-GATT.md) et [`TEST-PHONE.md`](../docs/guides/TEST-PHONE.md)).
5. **Budget latence :** parse + validation + vérification < 1 ms sur téléphone réel.

---

## 5. Ce qui n'est PAS dans ce pont

- La détection de visage et le rendu vidéo/floutage (Vision iOS, ML Kit Android,
  FaceDetector Web).
- Les piles radio OS (`CoreBluetooth`, `BluetoothLeAdvertiser` / `BluetoothGattServer`,
  `BluetoothLEAdvertisementPublisher`).
- Les interfaces utilisateur (SwiftUI, Jetpack Compose, Tauri WebView).
