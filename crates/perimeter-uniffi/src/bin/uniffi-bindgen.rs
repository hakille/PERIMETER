//! Générateur de liaisons UniFFI (Swift/Kotlin) pour PERIMETER.
//!
//! Usage :
//!   cargo run -p perimeter-uniffi --features bindgen --bin uniffi-bindgen -- \
//!     generate --library target/release/libperimeter_uniffi.so \
//!     --language swift --language kotlin --out-dir apps-native/bindings

fn main() {
    uniffi::uniffi_bindgen_main()
}
