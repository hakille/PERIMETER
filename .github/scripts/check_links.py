#!/usr/bin/env python3
"""Vérifie l'intégrité des liens, actifs et chemins du dépôt PERIMETER.

Contrôles :
1. Tous les liens Markdown relatifs `[...](...)` dans chaque `.md` pointent vers un fichier/dossier existant.
2. Toutes les URLs `https://github.com/hakille/PERIMETER/(blob|tree)/main/<path>` dans `.md` et `.html` résolvent vers des chemins existants du dépôt.
3. Les attributs relatifs `href` / `src` dans les fichiers `.html` pointent vers des fichiers existants.
4. Les icônes déclarées dans `apps/demo/manifest.json` existent.
5. Les actifs pré-cachés dans `apps/demo/sw.js` existent.
6. Les chemins locaux `path = "..."` dans tous les `Cargo.toml` existent.
7. Aucun chemin local personnel ne fuite dans les docs/code du dépôt.

Les dossiers coulisses non publiés (BACKSTAGE_DIRS) sont ignorés comme
sources, mais un lien public vers eux est une erreur.

Sortie 0 = OK, 1 = erreurs détectées.
"""
import json
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]
SKIP_DIRS = {".git", "target", "node_modules", ".idea", ".vscode", "__pycache__"}

# Dossiers « coulisses » : présents dans l'arbre de travail local mais
# volontairement NON publiés sur GitHub (brouillons d'outreach, textes
# prêts à envoyer, archives de fusion, staging, signature locale).
# Leurs liens internes ne sont pas vérifiés ici — ils ne font pas partie
# du dépôt public. En revanche, un lien depuis un fichier public vers
# l'un de ces dossiers EST une erreur : il serait cassé sur GitHub
# (c'est exactement ce qui a fait échouer la CI du commit 539612c :
# docs/README.md -> ../wave-v05-docs/README.md).
BACKSTAGE_DIRS = {
    "contributeurs",
    "outreach-prep",
    "ready-to-send",
    "wave-v05-docs",
    "port-staging",
    "social",
    ".local-signing",
}

# Découpés pour ne pas déclencher l'auto-détection dans ce script.
FORBIDDEN_FRAGMENTS = (
    "/home/" + "antigravity",
    "~/" + "workspace/projects/",
)

GH_URL_RE = re.compile(
    r"https://github\.com/hakille/PERIMETER/(?:blob|tree)/main/([^\s)>'\"`]+)"
)
MD_LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
HTML_ATTR_RE = re.compile(r"""\b(?:href|src)\s*=\s*(?:"([^"]*)"|'([^']*)')""", re.IGNORECASE)
CARGO_PATH_RE = re.compile(r"""\bpath\s*=\s*"([^"]+)\"""")


def is_backstage(path: Path) -> bool:
    """Vrai si `path` (absolu ou relatif à ROOT) est dans un dossier coulisses."""
    try:
        rel = path.resolve().relative_to(ROOT)
    except ValueError:
        return False
    return bool(rel.parts) and rel.parts[0] in BACKSTAGE_DIRS


def iter_files(suffixes: tuple[str, ...]):
    for p in sorted(ROOT.rglob("*")):
        if any(part in SKIP_DIRS for part in p.parts):
            continue
        if is_backstage(p):
            continue
        if p.is_file() and p.suffix.lower() in suffixes:
            yield p


def strip_md_code(text: str) -> str:
    # Supprime les blocs de code clôturés puis les segments de code en ligne.
    text = re.sub(r"```[\s\S]*?```", "", text)
    text = re.sub(r"`[^`\n]+`", "", text)
    return text


def strip_html_script_style(text: str) -> str:
    text = re.sub(r"<!--[\s\S]*?-->", "", text)
    text = re.sub(r"<script\b[^>]*>[\s\S]*?</script>", "", text, flags=re.IGNORECASE)
    text = re.sub(r"<style\b[^>]*>[\s\S]*?</style>", "", text, flags=re.IGNORECASE)
    return text


def is_external_or_ignored(ref: str) -> bool:
    r = ref.strip().strip("<>")
    if not r or r.startswith("#"):
        return True
    lower = r.lower()
    if lower.startswith(("http://", "https://", "mailto:", "tel:", "data:", "blob:", "javascript:")):
        return True
    if "${" in r or "{{" in r:
        return True
    return False


def resolve_rel_path(base_file: Path, raw_ref: str) -> Path:
    ref = raw_ref.strip().split()[0].strip("<>")
    ref = ref.split("#", 1)[0].split("?", 1)[0]
    ref = unquote(ref)
    if ref.startswith("/"):
        return ROOT / ref.lstrip("/")
    return (base_file.parent / ref).resolve()


def main() -> None:
    errors: list[str] = []

    # 1. Liens Markdown relatifs + URLs GitHub dans *.md
    md_count = 0
    for md in iter_files((".md",)):
        md_count += 1
        raw = md.read_text(encoding="utf-8", errors="replace")
        rel_md = md.relative_to(ROOT)

        cleaned = strip_md_code(raw)
        for match in MD_LINK_RE.finditer(cleaned):
            target = match.group(1).strip()
            if is_external_or_ignored(target):
                continue
            resolved = resolve_rel_path(md, target)
            if is_backstage(resolved):
                errors.append(f"[MD lien vers coulisses non publiées] {rel_md} -> {target}")
            elif not resolved.exists():
                errors.append(f"[MD lien cassé] {rel_md} -> {target}")

        for match in GH_URL_RE.finditer(raw):
            gh_rel = match.group(1).split("#", 1)[0].rstrip(".,;:)")
            if is_backstage(ROOT / gh_rel):
                errors.append(f"[GitHub URL vers coulisses non publiées] {rel_md} -> {match.group(0)}")
            elif not (ROOT / gh_rel).exists():
                errors.append(f"[GitHub URL cassée] {rel_md} -> {match.group(0)}")

    print(f"Vérifié : {md_count} fichiers Markdown")

    # 2. Attributs href/src relatifs + URLs GitHub dans *.html
    html_count = 0
    for html in iter_files((".html",)):
        html_count += 1
        raw = html.read_text(encoding="utf-8", errors="replace")
        rel_html = html.relative_to(ROOT)

        for match in GH_URL_RE.finditer(raw):
            gh_rel = match.group(1).split("#", 1)[0].rstrip(".,;:)")
            if is_backstage(ROOT / gh_rel):
                errors.append(f"[GitHub URL vers coulisses non publiées] {rel_html} -> {match.group(0)}")
            elif not (ROOT / gh_rel).exists():
                errors.append(f"[GitHub URL cassée] {rel_html} -> {match.group(0)}")

        cleaned = strip_html_script_style(raw)
        for match in HTML_ATTR_RE.finditer(cleaned):
            ref = (match.group(1) if match.group(1) is not None else match.group(2)).strip()
            if is_external_or_ignored(ref):
                continue
            resolved = resolve_rel_path(html, ref)
            if is_backstage(resolved):
                errors.append(f"[HTML actif vers coulisses non publiées] {rel_html} -> {ref}")
            elif not resolved.exists():
                errors.append(f"[HTML actif cassé] {rel_html} -> {ref}")

    print(f"Vérifié : {html_count} fichiers HTML")

    # 3. Icônes dans apps/demo/manifest.json
    manifest_path = ROOT / "apps" / "demo" / "manifest.json"
    if manifest_path.is_file():
        try:
            manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
            for icon in manifest.get("icons", []):
                src = icon.get("src", "")
                if src and not is_external_or_ignored(src):
                    resolved = resolve_rel_path(manifest_path, src)
                    if not resolved.exists():
                        errors.append(f"[Manifest icône manquante] apps/demo/manifest.json -> {src}")
            print(f"Vérifié : apps/demo/manifest.json ({len(manifest.get('icons', []))} icônes)")
        except json.JSONDecodeError as exc:
            errors.append(f"[Manifest JSON invalide] apps/demo/manifest.json: {exc}")

    # 4. Actifs pré-cachés dans apps/demo/sw.js
    sw_path = ROOT / "apps" / "demo" / "sw.js"
    if sw_path.is_file():
        sw_text = sw_path.read_text(encoding="utf-8", errors="replace")
        # Extrait les littéraux de tableau contenant des chemins ./xxx ou xxx.ext
        cached_refs: list[str] = []
        for arr_match in re.finditer(r"\[([\s\S]*?)\]", sw_text):
            body = arr_match.group(1)
            entries = re.findall(r"""['"]([^'"]+)['"]""", body)
            if any(e.startswith("./") or e.endswith((".html", ".js", ".json", ".png", ".svg", ".css")) for e in entries):
                cached_refs.extend(entries)
        for ref in cached_refs:
            if ref in ("./", "/"):
                continue
            if is_external_or_ignored(ref):
                continue
            resolved = resolve_rel_path(sw_path, ref)
            if not resolved.exists():
                errors.append(f"[SW actif manquant] apps/demo/sw.js -> {ref}")
        print(f"Vérifié : apps/demo/sw.js ({len(cached_refs)} entrées de cache)")

    # 5. Dépendances / chemins locaux `path = "..."` dans tous les Cargo.toml
    cargo_count = 0
    for cargo in sorted(ROOT.rglob("Cargo.toml")):
        if any(part in SKIP_DIRS for part in cargo.parts):
            continue
        if is_backstage(cargo):
            continue
        cargo_count += 1
        rel_cargo = cargo.relative_to(ROOT)
        raw_lines = cargo.read_text(encoding="utf-8", errors="replace").splitlines()
        text = "\n".join(line for line in raw_lines if not line.lstrip().startswith("#"))
        for match in CARGO_PATH_RE.finditer(text):
            p_str = match.group(1)
            target = (cargo.parent / p_str).resolve()
            if not target.exists():
                errors.append(f"[Cargo.toml path cassé] {rel_cargo} -> {p_str}")
    print(f"Vérifié : {cargo_count} fichiers Cargo.toml")

    # 6. Aucun chemin local personnel dans les fichiers texte du dépôt
    text_exts = (
        ".md", ".rs", ".js", ".mjs", ".cjs", ".ts", ".html", ".css",
        ".json", ".toml", ".py", ".yml", ".yaml", ".swift", ".kt", ".kts", ".udl",
    )
    scanned = 0
    for f in iter_files(text_exts):
        scanned += 1
        content = f.read_text(encoding="utf-8", errors="replace")
        for bad in FORBIDDEN_FRAGMENTS:
            if bad in content:
                errors.append(f"[Chemin local fuité] {f.relative_to(ROOT)} contient '{bad}'")
    print(f"Vérifié : {scanned} fichiers texte (aucun chemin local fuité)")

    if errors:
        print(f"\nÉCHEC : {len(errors)} problème(s) détecté(s) :", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        sys.exit(1)

    print("OK : tous les liens, actifs et chemins sont valides.")


if __name__ == "__main__":
    main()
