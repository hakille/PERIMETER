# PERIMETER — Windows (Rust + Tauri)

**Cible :** Windows 10/11, Rust 1.75+, Node 18+, Tauri CLI 2.
Le cœur PERIMETER-1 vient de `perimeter-core`, **partagé** avec
les autres plateformes — c'est la seule app native qui réutilise
déjà le vrai code Rust (parse, signature HMAC-SHA-256, reçu).

## Fichiers

| Fichier | Quoi |
|---|---|
| `package.json` | Scripts `dev` / `build` (Tauri CLI 2) |
| `src-tauri/Cargo.toml` | Dépendances : `tauri 2`, `serde`, `perimeter-core` (chemin local) |
| `src-tauri/tauri.conf.json` | Fenêtre 960×640, identifiant `com.hakille.perimeter`, cibles MSI/NSIS |
| `src-tauri/src/main.rs` | Commandes Tauri : `perimeter_verify`, `perimeter_example`, `perimeter_receipt` |
| `src/index.html` | Interface : état, 4 drapeaux, caméra simulée, reçu, JSON |
| `src/styles.css` | Même langage visuel que DESIGN.md (clair/sombre) |
| `src/main.js` | État local + appel au cœur Rust ; raccourci Ctrl+Maj+P |

## Construire

```sh
cd apps-native/windows
npm install
npm run tauri dev      # développement (fenêtre de test)
npm run build          # installeur .msi / .exe dans src-tauri/target/release/bundle/
```

Prérequis Windows : Rust (rustup), Node, et le SDK WebView2
(déjà présent sur Windows 10/11 récents). La première compilation
télécharge les dépendances Tauri — prévoir quelques minutes.

## Ce qui est réel / simulé

- **Réel :** la vérification du signal par `perimeter-core`
  (bouton « Vérifier avec le cœur Rust »), le JSON PERIMETER-1
  exact, le reçu, les raccourcis clavier, le thème sombre suivi
  du système.
- **Simulé :** la vue caméra (personnages dessinés, flou CSS),
  la diffusion BLE (pas de radio en v0.1).

## Prochaines étapes (v0.2)

- Diffusion BLE via l'API Bluetooth Windows.
- Icône + signature de code (certificat requis pour
  l'installeur sans avertissement SmartScreen).
- Publication Microsoft Store (compte développeur requis —
  **non créé ici**, voir APPS.md).
