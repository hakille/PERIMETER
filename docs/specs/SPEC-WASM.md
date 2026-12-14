# PERIMETER — Interface binaire WebAssembly `perimeter-wasm` (v0.7, brouillon)

**Version :** PERIMETER-2 + WASM ABI v1 (`perimeter-wasm` v0.7.0, 2026-12-08)
**Statut :** brouillon technique — implémenté et testé en local et en CI, pas un standard.
**Base :** [`SPEC.md`](SPEC.md), [`SPEC-V2.md`](SPEC-V2.md), [`SPEC-GATT.md`](SPEC-GATT.md), [`SPEC-OPENXR.md`](SPEC-OPENXR.md) et [`SPEC-TRANSPARENCY.md`](SPEC-TRANSPARENCY.md).

**Principe inchangé :** petit, local d'abord, zéro donnée faciale, zéro serveur central, déterministe, auditable. Exécuter `perimeter-core` en WebAssembly apporte la cryptographie Rust réelle (SHA-256, HMAC-SHA-256, Ed25519 `verify_strict`, Merkle, engagements de présence) dans le navigateur, Node.js et les runtimes Edge — **jamais** d'accès radio BLE supplémentaire.

---

## 1. Pourquoi une ABI mémoire linéaire brute sans `wasm-bindgen`

`perimeter-wasm` compile le cœur de référence `perimeter-core` vers la cible standard `wasm32-unknown-unknown` avec **zéro dépendance `wasm-bindgen`**, zéro macro procédurale JS et zéro couche de colle générée :

1. **Surface d'attaque et d'audit minimale.** Toute l'interface tient dans quelques fonctions `extern "C"` exportées et une mémoire linéaire WebAssembly standard (`memory`). Un auditeur peut inspecter le binaire `.wasm` (`wasm-objdump`, `wasm-tools`) sans démêler des centaines de lignes de glue JS générée.
2. **Portabilité universelle.** Le même binaire `perimeter_wasm.wasm` s'exécute sans modification dans un navigateur moderne (`WebAssembly.instantiate` / `instantiateStreaming`), Node.js 22+, Deno, Cloudflare Workers / Fastly Compute et des runtimes natifs (Wasmtime, WasmEdge).
3. **Cohérence avec la discipline zéro-dépendance.** `perimeter-core` reste zéro-dépendance par défaut (et n'ajoute que `ed25519-dalek` 2.x derrière `--features ed25519`). Ne pas tirer `wasm-bindgen`, `js-sys` ni `web-sys` préserve l'arbre de dépendances auditable décrit dans [`SECURITY.md`](../../SECURITY.md) §4.
4. **Déterminisme strict.** Aucune API hôte implicite (`Date.now()`, `Math.random()`, `fetch()`, système de fichiers) n'est importée dans le module : toute entrée temporelle ou aléatoire est transmise explicitement par l'appelant.

---

## 2. Modèle mémoire et convention d'appel

### 2.1 Allocation et libération

Le module WebAssembly exporte sa mémoire linéaire (`memory`) ainsi que deux primitives d'allocation pour permettre à l'hôte (JS / TS / Wasmtime) d'écrire des requêtes et de libérer les réponses :

| Export WASM | Signature C / WASM | Rôle |
|---|---|---|
| `memory` | `WebAssembly.Memory` | Mémoire linéaire partagée (octets bruts UTF-8) |
| `perimeter_alloc` | `(len: u32) -> u32` | Alloue un tampon contigu de `len` octets dans le tas WASM et retourne son pointeur (`0` si `len == 0` ou échec d'allocation) |
| `perimeter_dealloc` | `(ptr: u32, len: u32) -> ()` | Libère un tampon précédemment alloué par `perimeter_alloc` ou retourné par une fonction `perimeter_wasm_*` |

**Règles de propriété mémoire :**

- L'hôte alloue un tampon d'entrée avec `perimeter_alloc(byteLen)`, y copie des octets UTF-8 valides, appelle la fonction `perimeter_wasm_*`, puis libère le tampon d'entrée avec `perimeter_dealloc(inPtr, inLen)`.
- Chaque fonction `perimeter_wasm_*` alloue son tampon de réponse JSON UTF-8 côté Rust et retourne un entier `u64` empaqueté (voir §2.2).
- Après lecture de la tranche `[outPtr .. outPtr + outLen)` dans `memory.buffer`, l'hôte **doit** appeler `perimeter_dealloc(outPtr, outLen)` pour éviter toute fuite mémoire.
- Les tampons contenant des secrets temporaires (sels d'engagement, graines) sont zéroïsés avant libération côté Rust lorsqu'ils transitent par des types sensibles (`Drop` / zéroïsation explicite).

### 2.2 Convention de retour `u64` empaqueté `(ptr << 32) | len`

Toutes les fonctions métier retournent un entier non signé 64 bits (`BigInt` en JavaScript / `i64` en WASM) encodant l'adresse et la taille en octets de la réponse JSON UTF-8 :

```text
bits [63..32] : ptr (u32) — décalage en octets dans `memory.buffer`
bits [31..0]  : len (u32) — longueur en octets UTF-8 de la réponse JSON

packed: u64 = ((ptr as u64) << 32) | (len as u64)
```

Décodage côté hôte JavaScript (Node.js / navigateur) :

```js
const ptr = Number((packed >> 32n) & 0xffffffffn);
const len = Number(packed & 0xffffffffn);
const bytes = new Uint8Array(instance.exports.memory.buffer, ptr, len);
const jsonText = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
instance.exports.perimeter_dealloc(ptr, len);
const result = JSON.parse(jsonText);
```

### 2.3 Enveloppe de réponse UTF-8 JSON

Chaque fonction retourne un objet JSON RFC 8259 strict encodé en UTF-8. Aucune fonction ne provoque volontairement de *trap* WASM (`panic!`) sur entrée malformée : les erreurs de parsing, de validation, de dépassement de taille ou de cryptographie sont sérialisées proprement en JSON :

```json
{ "ok": true,  "...": "..." }
{ "ok": false, "error": "description explicite sans fuite de secret" }
```

Les réponses sans paramètre (`perimeter_wasm_info`, `perimeter_wasm_audit`, `perimeter_wasm_vectors`) retournent directement un document JSON déterministe (ou une enveloppe `{ "ok": true, ... }` selon la fonction). L'hôte ne doit jamais supposer qu'un `ptr == 0` contient du JSON valide : il vérifie `ptr !== 0 && len > 0` avant lecture.

---

## 3. Fonctions exportées (`perimeter-wasm` v0.7.0)

| Fonction exportée | Entrée | Sortie (`u64` empaqueté → JSON UTF-8) |
|---|---|---|
| `perimeter_alloc` | `(len: u32)` | `ptr: u32` — alloue `len` octets |
| `perimeter_dealloc` | `(ptr: u32, len: u32)` | `()` — libère le tampon |
| `perimeter_wasm_info` | `()` | Métadonnées du module : version de crate, version de protocole, disponibilité réelle d'`ed25519` (`verify_strict`), cible et capacités sans-I/O |
| `perimeter_wasm_audit` | `()` | Auto-audit local des invariants sécurité (`perimeter-core` : parseur RFC 8259, anti-injection de délimiteurs, bornes `u32`, `verify_strict` Ed25519, Merkle, GATT fail-safe) |
| `perimeter_wasm_vectors` | `()` | Document JSON complet des vecteurs d'or déterministes (identique bit-à-bit à `perimeter vectors` en CLI native) |
| `perimeter_wasm_verify_signal` | `(ptr: u32, len: u32, now_unix: u64)` *(ou JSON avec `now_unix`)* | Parse RFC 8259 + validation stricte d'un signal PERIMETER-1 / PERIMETER-2 à l'instant `now_unix`, calcul de `signal_hash`, vérification Ed25519 si présent (`verify_strict`) et décision de floutage |
| `perimeter_wasm_verify_receipt` | `(ptr: u32, len: u32, now_unix: u64)` *(enveloppe JSON `receipt`, `signal`, optionnel `place_public_key`)* | Exécution des contrôles locaux gradués (`VERIFY.md`, statuts par drapeau inclus) + contrôle Ed25519 du lieu et exemptions si clé publique fournie |
| `perimeter_wasm_encode_ble` | `(ptr: u32, len: u32)` | Encode un signal + `ephemeral_id` en trame BLE exacte de 10 octets (`SPEC-V2.md` §2.2), retournée en hexadécimal / octets |
| `perimeter_wasm_decode_ble` | `(ptr: u32, len: u32)` | Décode une trame BLE de 10 octets (hex ou octets) et valide version `0x02`, masque de drapeaux, `expires_at` et `ephemeral_id` |
| `perimeter_wasm_openxr_eval` | `(ptr: u32, len: u32)` | Évalue le moteur de politique OpenXR en **mode scène** (`SPEC-OPENXR.md`, SPEC.md §7.1 : sortie `pairing: "scene"`, `scene_protected`, masques pour toutes les régions observées) |
| `perimeter_wasm_commitment_create` | `(ptr: u32, len: u32)` | Calcule un engagement de présence salé (`PERIMETER-COMMIT-V1\0`) et un nullifier d'époque 15 min (`PERIMETER-NULLIFIER-V1\0`) conformes à [`SPEC-TRANSPARENCY.md`](SPEC-TRANSPARENCY.md) |

**Remarque sur l'horloge (`now_unix`) :** le module WASM n'importe **aucune** horloge système. Toute vérification temporelle (`expires_at`, `issued_at`, fenêtre de grâce de rotation de clé, époque de 15 minutes) reçoit explicitement `now_unix` (secondes Unix UTC) de l'appelant. Deux appels avec les mêmes octets d'entrée et le même `now_unix` produisent une sortie strictement identique bit-à-bit.

---

## 4. Modèle de bac à sable et exécution déterministe

Le binaire `perimeter_wasm.wasm` est conçu comme une **fonction pure en bac à sable** :

- **Zéro réseau :** aucun import `fetch`, socket ou WebSocket. Le module ne peut exfiltrer ni signal, ni clé, ni sel, ni reçu.
- **Zéro système de fichiers :** aucun import WASI filesystem (`fd_read`, `path_open`, etc.) n'est requis pour l'exécution standard.
- **Zéro horloge ambiante :** `now_unix` est fourni explicitement, éliminant les comportements non reproductibles et les canaux auxiliaires temporels côté module.
- **Zéro entropie cachée :** lorsque des opérations nécessitent un sel (engagement de présence) ou une graine, l'hôte génère les octets via son CSPRNG (`crypto.getRandomValues` navigateur / `node:crypto`) et les passe explicitement au module.
- **Mémoire isolée :** le module ne lit ni ne modifie le DOM, `localStorage`, les cookies ou la caméra du navigateur. L'hôte décide seul de ce qu'il copie dans la mémoire linéaire.
- **Repli sûr (*fail-safe*) :** si le chargement WASM échoue (politique CSP restrictive, environnement ancien), une application cliente peut basculer sur le SDK JS pur (`sdk-web`) avec parité vérifiée par les vecteurs d'or, ou appliquer le floutage par prudence.

---

## 5. Compilation et chargement de référence

### 5.1 Compilation locale

```sh
rustup target add wasm32-unknown-unknown
cargo build -p perimeter-wasm --target wasm32-unknown-unknown --release --features ed25519
```

L'artefact produit est `target/wasm32-unknown-unknown/release/perimeter_wasm.wasm`, copié dans `crates/perimeter-wasm/pkg/perimeter_wasm.wasm` et chargé par le wrapper ESM zéro-dépendance `crates/perimeter-wasm/pkg/perimeter_wasm.mjs`.

### 5.2 Test de fumée Node.js 22+

```sh
node crates/perimeter-wasm/tests/wasm_smoke.mjs
```

La CI GitHub Actions exécute un job dédié `wasm` ([`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)) qui compile la cible `wasm32-unknown-unknown` avec `--features ed25519`, vérifie l'artefact et lance `wasm_smoke.mjs`.

---

## 6. Périmètre honnête — ce que WASM fait et NE fait PAS

**Ce que `perimeter-wasm` apporte réellement (v0.7.0) :**

- Exécution du vrai cœur Rust `perimeter-core` (parseur JSON strict RFC 8259, SHA-256, HMAC-SHA-256, **Ed25519 réel `verify_strict`**, BLE 10 octets, GATT, Merkle, engagements de présence, moteur de politique OpenXR) dans le navigateur, Node.js et les workers Edge.
- Parité cryptographique garantie par les vecteurs d'or entre binaire natif, module WASM et `sdk-web`.
- Vérification locale hors-ligne de reçus signés et d'engagements sans envoyer aucune donnée à un serveur.

**Ce que `perimeter-wasm` ne fait PAS :**

- **N'accorde aucun accès BLE périphérique (annonce / serveur GATT).** Les navigateurs interdisent toujours la diffusion BLE périphérique depuis JavaScript ou WebAssembly ; Web Bluetooth (quand présent) reste limité au rôle central/client et soumis aux restrictions OS/navigateur. Pour diffuser en BLE sur téléphone ou ordinateur, les apps natives (`apps-native/`) restent nécessaires.
- **Ne remplace pas le trousseau matériel de l'OS.** La mémoire linéaire WebAssembly est accessible au contexte JavaScript hôte : une clé secrète de lieu ou de personne à longue durée de vie ne doit pas être stockée en clair dans une page Web publique.
- **Ne garantit pas l'honnêteté d'une caméra.** Comme en CLI native ([`VERIFY.md`](../guides/VERIFY.md), [`SECURITY.md`](../../SECURITY.md)), WASM vérifie la validité cryptographique des signaux, reçus et preuves — pas le comportement physique d'un capteur malveillant.
- **Aucun audit externe indépendant** n'a encore été réalisé sur `perimeter-wasm` ni sur `perimeter-core`.

---

## 7. Historique

- **v0.7 (2026-12-08)** : première version de cette spécification. ABI mémoire linéaire brute sans `wasm-bindgen`, convention `u64` `(ptr << 32) | len`, 11 exports documentés (`perimeter_alloc`, `perimeter_dealloc` + 9 opérations métier), modèle de bac à sable déterministe sans horloge ambiante, périmètre honnête (Ed25519 réel en navigateur/Node/Edge, zéro accès BLE périphérique).
