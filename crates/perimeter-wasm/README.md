# `perimeter-wasm` (v0.7.0)

Moteur WebAssembly **zéro-`wasm-bindgen`** compilé directement depuis [`perimeter-core`](../perimeter-core/) (`#![forbid(unsafe_code)]`) vers `wasm32-unknown-unknown`, avec **Ed25519 `verify_strict`** activé par défaut.

Voir la spécification complète : [`docs/specs/SPEC-WASM.md`](../../docs/specs/SPEC-WASM.md).

## Compilation & test local

```sh
# 1. Ajouter la cible WASM (une seule fois)
rustup target add wasm32-unknown-unknown

# 2. Compiler le binaire optimisé taille avec Ed25519
cargo build -p perimeter-wasm --target wasm32-unknown-unknown --release --features ed25519
cp target/wasm32-unknown-unknown/release/perimeter_wasm.wasm crates/perimeter-wasm/pkg/perimeter_wasm.wasm

# 3. Exécuter les tests Rust + tests smoke WebAssembly dans Node.js
cargo test -p perimeter-wasm --features ed25519
node crates/perimeter-wasm/tests/wasm_smoke.mjs
```

## Ce que ce module fait (et ne fait pas)

- **Réel :** exécute le vrai moteur Rust `perimeter-core` (parseur RFC 8259, SHA-256, HMAC, Ed25519 `verify_strict`, BLE 10 octets, GATT, politique OpenXR, engagements de présence) dans V8 / navigateurs / edge workers, sans aucune dépendance JS générée.
- **Ne fait pas :** aucun accès réseau, aucun accès disque, aucune horloge ambiante (l'appelant passe `now_unix`), et ne donne pas d'accès radio BLE périphérique au navigateur.
