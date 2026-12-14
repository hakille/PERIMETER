//! Build UniFFI : génère le scaffolding FFI depuis `src/perimeter.udl`
//! (interface v0.6, 23 fonctions). Intégré et vérifié le 2026-12-14
//! — voir PORT-V07-REPORT.md.

fn main() {
    uniffi::generate_scaffolding("src/perimeter.udl").unwrap();
}
