#!/usr/bin/env python3
"""Vérifie que les specs PERIMETER, .well-known/perimeter et le code Rust sont cohérents.

Contrôles :
- `.well-known/perimeter` : JSON valide, version PERIMETER-1, 4 drapeaux, `expires_at` entier.
- `docs/specs/SPEC.md` : chaîne canonique v0.1 (`PERIMETER-1|<subject>`).
- `docs/specs/SPEC-V2.md` : UUID BLE (`...0001`) et vecteur BLE 10 octets.
- `docs/specs/SPEC-GATT.md` : UUID service + caractéristiques (`...0001`, `...0002`, `...0003`) et limite 512 octets.
- `crates/perimeter-core/src/**/*.rs` : mêmes UUID BLE/GATT et vecteur BLE 10 octets présents dans le code Rust.

Sortie 0 = OK, 1 = échec (message explicite).
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

BLE_SERVICE_UUID = "50455249-4D45-5445-5200-000000000001"
GATT_SIGNAL_UUID = "50455249-4D45-5445-5200-000000000002"
GATT_RECEIPT_UUID = "50455249-4D45-5445-5200-000000000003"
BLE_VECTOR_TEXT = "02 0F 90 FA 36 6B 78 56 34 12"
BLE_VECTOR_RUST_RE = re.compile(
    r"(?:0x02\s*,\s*0x0[fF]\s*,\s*0x90\s*,\s*0x[fF][aA]\s*,\s*0x36\s*,\s*0x6[bB]\s*,\s*0x78\s*,\s*0x56\s*,\s*0x34\s*,\s*0x12)"
    r"|020[fF]90[fF][aA]366[bB]78563412"
)


def fail(msg: str) -> None:
    print(f"ERREUR : {msg}", file=sys.stderr)
    sys.exit(1)


def read_text(rel_path: str) -> str:
    p = ROOT / rel_path
    if not p.is_file():
        fail(f"Fichier introuvable : {rel_path}")
    return p.read_text(encoding="utf-8")


def main() -> None:
    # 1. Fichier .well-known/perimeter : JSON valide, PERIMETER-1.
    well_known = ROOT / ".well-known" / "perimeter"
    if not well_known.is_file():
        fail(".well-known/perimeter introuvable")
    try:
        data = json.loads(well_known.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        fail(f".well-known/perimeter : JSON invalide ({exc})")
    if data.get("version") != "PERIMETER-1":
        fail(".well-known/perimeter : version doit être PERIMETER-1")
    flags = data.get("flags", {})
    for flag in ("no-face", "no-voice", "no-identify", "no-retain"):
        if flag not in flags or not isinstance(flags[flag], bool):
            fail(f".well-known/perimeter : drapeau manquant ou non booléen : {flag}")
    if not isinstance(data.get("expires_at"), int) or isinstance(data.get("expires_at"), bool):
        fail(".well-known/perimeter : expires_at doit être un entier")
    print("OK : .well-known/perimeter (PERIMETER-1, 4 drapeaux, expires_at entier)")

    # 2. docs/specs/SPEC.md : chaîne canonique v0.1.
    spec = read_text("docs/specs/SPEC.md")
    if "PERIMETER-1|<subject>" not in spec:
        fail("docs/specs/SPEC.md : chaîne canonique v0.1 introuvable")
    print("OK : docs/specs/SPEC.md (chaîne canonique v0.1)")

    # 3. docs/specs/SPEC-V2.md : UUID BLE + vecteur 10 octets.
    spec_v2 = read_text("docs/specs/SPEC-V2.md")
    if BLE_SERVICE_UUID not in spec_v2:
        fail("docs/specs/SPEC-V2.md : UUID de service BLE introuvable")
    if BLE_VECTOR_TEXT not in spec_v2:
        fail("docs/specs/SPEC-V2.md : vecteur BLE 10 octets introuvable ou modifié")
    print("OK : docs/specs/SPEC-V2.md (UUID BLE + vecteur 10 octets)")

    # 4. docs/specs/SPEC-GATT.md : UUID service + caractéristiques signal/reçu + limite 512 octets.
    spec_gatt = read_text("docs/specs/SPEC-GATT.md")
    for label, uuid in (
        ("service", BLE_SERVICE_UUID),
        ("caractéristique signal", GATT_SIGNAL_UUID),
        ("caractéristique reçu", GATT_RECEIPT_UUID),
    ):
        if uuid not in spec_gatt:
            fail(f"docs/specs/SPEC-GATT.md : UUID {label} ({uuid}) introuvable")
    if "512" not in spec_gatt:
        fail("docs/specs/SPEC-GATT.md : limite 512 octets introuvable")
    print("OK : docs/specs/SPEC-GATT.md (UUIDs ...0001/...0002/...0003 + limite 512 octets)")

    # 5. Vérifier la présence des mêmes constantes et du vecteur 10 octets dans crates/perimeter-core/src/**/*.rs
    rust_src_dir = ROOT / "crates" / "perimeter-core" / "src"
    if not rust_src_dir.is_dir():
        fail("crates/perimeter-core/src introuvable")
    rust_files = sorted(rust_src_dir.rglob("*.rs"))
    if not rust_files:
        fail("Aucun fichier .rs trouvé dans crates/perimeter-core/src")
    combined_rust = "\n".join(p.read_text(encoding="utf-8") for p in rust_files)

    for label, uuid in (
        ("BLE service", BLE_SERVICE_UUID),
        ("GATT signal", GATT_SIGNAL_UUID),
        ("GATT receipt", GATT_RECEIPT_UUID),
    ):
        if uuid.lower() not in combined_rust.lower():
            fail(
                f"crates/perimeter-core/src/**/*.rs : constante UUID {label} ({uuid}) introuvable"
            )

    if not BLE_VECTOR_RUST_RE.search(combined_rust):
        fail(
            f"crates/perimeter-core/src/**/*.rs : vecteur BLE 10 octets ({BLE_VECTOR_TEXT}) introuvable"
        )
    print(
        f"OK : crates/perimeter-core/src ({len(rust_files)} fichiers .rs, UUIDs BLE/GATT + vecteur 10 octets synchronisés)"
    )

    print("Spec et constantes Rust cohérentes.")


if __name__ == "__main__":
    main()
