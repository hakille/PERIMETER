#!/usr/bin/env python3
"""Vérifie que les exemples de la spec PERIMETER sont cohérents.

- `.well-known/perimeter` doit être un JSON valide, version
  PERIMETER-1, avec les 4 drapeaux et un `expires_at` entier.
- `SPEC-V2.md` doit contenir l'UUID de service BLE provisoire et
  l'exemple de charge utile de 10 octets (SPEC-V2 §2.2).
- `SPEC.md` doit contenir la chaîne canonique v0.1.

Ce script ne prétend pas valider la cryptographie : il empêche
seulement qu'un exemple de spec et le code se désynchronisent
silencieusement. Sortie 0 = OK, 1 = échec (message explicite).
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def fail(msg: str) -> None:
    print(f"ERREUR : {msg}")
    sys.exit(1)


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
        if flag not in flags:
            fail(f".well-known/perimeter : drapeau manquant : {flag}")
    if not isinstance(data.get("expires_at"), int):
        fail(".well-known/perimeter : expires_at doit être un entier")
    print("OK : .well-known/perimeter (PERIMETER-1, 4 drapeaux)")

    # 2. SPEC-V2.md : UUID BLE + exemple de charge utile.
    spec_v2 = (ROOT / "SPEC-V2.md").read_text(encoding="utf-8")
    uuid = "50455249-4D45-5445-5200-000000000001"
    if uuid not in spec_v2:
        fail("SPEC-V2.md : UUID de service BLE introuvable")
    if "02 0F 90 FA 36 6B 78 56 34 12" not in spec_v2:
        fail("SPEC-V2.md : exemple de charge utile BLE introuvable ou modifié")
    print("OK : SPEC-V2.md (UUID BLE, exemple 10 octets)")

    # 3. SPEC.md : chaîne canonique v0.1.
    spec = (ROOT / "SPEC.md").read_text(encoding="utf-8")
    if "PERIMETER-1|<subject>" not in spec:
        fail("SPEC.md : chaîne canonique v0.1 introuvable")
    print("OK : SPEC.md (chaîne canonique v0.1)")

    print("Spec cohérente.")


if __name__ == "__main__":
    main()
