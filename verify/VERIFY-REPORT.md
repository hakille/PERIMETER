# PERIMETER — Rapport de vérification des implémentations de référence

**Date :** 2026-12-14 (~01:10 CET) · **Machine :** VM Linux x86_64,
cargo/rustc 1.100.1 (`~/.cargo/bin`, absent du PATH par défaut),
Node v24.22.1, Python 3.12.3. **Absents :** Java, Gradle, Android SDK,
Xcode/`xcodebuild`, Swift, Kotlin — donc aucun build natif mobile/desktop
n'a été tenté ni simulé. Aucun push, aucun envoi externe.
Correctifs appliqués pendant la vérification : voir `FIXES.md`
(les comptes « après » ci-dessous les incluent).

## Résumé honnête

| Composant | Compile ? | Tests ? | Jamais tourné sur vrai appareil ? |
|---|---|---|---|
| `crates/perimeter-core` (Rust 0.6.0, lib + CLI) | ✅ debug + release | ✅ 33 / 35 / 36 / 38 selon features (détail §1) | CLI oui sur cette VM ; **jamais** entre deux appareils, aucune radio |
| `sdk-web/honour.js` | ✅ (JS, `node --check`) | ✅ 20/20 Node | Page de test navigateur non ouverte ici (syntaxe vérifiée seulement) |
| `apps/demo` (PWA) | ✅ statique, servi en local HTTP 200 | ⚠️ aucun test automatisé ; JS inline syntaxe OK | **Non** — pas ouverte dans un navigateur, caméra réelle non testée |
| `apps/site` (3 pages) | ✅ statique, HTTP 200, liens locaux OK | ⚠️ aucun test ; JS inline syntaxe OK | Non ouverte dans un navigateur |
| `apps-native/android` | ❌ **bloqué** (pas de Java/SDK) + fichiers manquants (§5) | aucun test dans le repo | **Jamais** (dit dans le code lui-même) |
| `apps-native/ios` + `macos` | ❌ **bloqué** (pas de Xcode/Swift, pas de `.xcodeproj`) | aucun | **Jamais** |
| `apps-native/windows` (Tauri) | ❌ **bloqué + cassé sur le papier** : chemin de dépendance faux (§5) | aucun | **Jamais** |
| `apps-native/bindings` (UniFFI Swift/Kotlin générés) | ⚠️ non compilés ici (pas de Swift/Kotlin) ; le côté Rust UniFFI compile et passe ses tests | 3 tests de parité Rust ✅ | **Jamais** intégrés à une app |

## 1. Cœur Rust — `crates/perimeter-core`

Contenu réel : `src/lib.rs` (1 974 lignes avant correctifs : Signal
parse/validate, SHA-256 + HMAC maison sans dépendance, BLE 10 octets,
Ed25519 format + crypto réelle derrière feature, reçu v2 + signature du
lieu, charges GATT encode/decode, `honour`/`blur_region`, reçu v1),
`src/main.rs` (CLI 443 lignes), `src/uniffi_api.rs` + `perimeter.udl`,
`tests/e2e_exchange.rs` (échange simulé). Zéro dépendance par défaut ;
`ed25519-dalek 2.2.0` et `uniffi 0.28.3` optionnels.

Commandes exactes (`cd crates/perimeter-core`, PATH incluant `~/.cargo/bin`) :

| Commande | Avant correctifs | Après correctifs |
|---|---|---|
| `cargo test` | 30 unitaires + 2 e2e = **32 ✅** | 31 + 2 = **33 ✅** |
| `cargo test --features ed25519` | 31 + 3 = **34 ✅** | 32 + 3 = **35 ✅** |
| `cargo test --features uniffi` | non mesuré avant | 34 + 2 = **36 ✅** |
| `cargo test --features uniffi,ed25519` | 34 + 3 = **37 ✅** | 35 + 3 = **38 ✅** |
| `cargo build --release --features ed25519` | — | ✅ binaire 625 Ko |
| `cargo clippy --all-targets --features ed25519,uniffi` | 6 warnings, 0 erreur | (non relancé ; warnings inchangés pour l'essentiel) |
| `cargo fmt --check` | ❌ diffs | ❌ toujours : **47 diffs** — non corrigé (formatage seul, churn évité, voir FIXES.md) |

CLI réellement exécutée : `perimeter exchange` (avec `--features ed25519` :
signal HMAC + Ed25519 vérifié, annonce BLE 10 octets décodée, GATT
511 octets, 1 région à flouter, reçu signé par le lieu,
« REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU ✓ »), `perimeter example`,
`perimeter verify '<json>'`. Tout est **simulé en local** : aucune radio
BLE/GATT n'existe dans la crate, seulement l'encodage/décodage des octets.

Warnings clippy (6, bénins) : 2× `map_err(|e| e)` identité (lib.rs:215,223),
`manual_is_multiple_of`, `manual_unwrap_or_default`,
`chunks_exact` constante, doc-comment vide (code UniFFI généré).

## 2. SDK web — `sdk-web/`

`honour.js` (323 lignes, UMD navigateur+Node, zéro dépendance) :
`parseSignal`, `isExpired`, `canonicalString`, `signalHash`/`sha256Hex`
(pur JS), `decide`, `buildReceipt`, `verifyReceipt` (5 contrôles).
Pas d'Ed25519, pas de BLE/GATT, pas de détection de visage — annoncé
honnêtement dans son README.

- `node --check sdk-web/honour.js` ✅
- `node sdk-web/honour.test.js` : **19/19 avant, 20/20 après** correctifs
  (hash vérifié contre vecteurs SHA-256 connus + Python hashlib ;
  chaîne canonique identique à la crate Rust).
- `honour.test.html` : syntaxe JS inline vérifiée, **non exécutée**
  dans un navigateur pendant cette vérification.

## 3. Démo — `apps/demo/`

PWA statique tout-en-un (`index.html` 524 lignes, `manifest.json` JSON
valide, `sw.js`, icônes). Servie par `python3 -m http.server` en local :
`apps/demo/`, manifest et sw.js en **HTTP 200**. JS inline : `node --check` ✅.
Aucun test automatisé. **Non ouverte dans un vrai navigateur ici** :
rendu, service worker et mode « caméra réelle » (`getUserMedia`, flou du
cadre entier) sont donc **non vérifiés visuellement**.
Honnêteté du contenu : étiquetée « Démo simulée » partout ; personnages
dessinés sur canvas ; BLE simulé ; reçu codé en dur (2/2/0) ;
`subject` fixe `ephemeral-lea-7f3a`, `signature: null` — c'est une maquette
de comportement, pas une émission de signal réelle. Elle contient en
revanche un vrai vérificateur de reçu v2 (hash SHA-256 via
`crypto.subtle`, 5 contrôles).

## 4. Site — `apps/site/`

`index.html` (FR/EN), `pilot.html`, `place.html` : statiques, HTTP 200 en
local, tous les liens locaux (`../demo/`, `../../SPEC.md`, …) pointent sur
des fichiers existants, JS inline syntaxe OK. Aucun test. Écarts de
contenu (non corrigés, hors périmètre d'écriture `apps/` ? — corrigeables
mais ce sont des choix éditoriaux, signalés ici) : le pied de page dit
« Rust + TypeScript » alors qu'il n'y a aucun TypeScript dans le repo
(JS vanilla) ; versions affichées anciennes (v0.1/v0.3/v0.5 selon la page) ;
la page promet la diffusion « Bluetooth… ou QR/NFC » alors qu'aucune
implémentation QR/NFC n'existe (§6).

## 5. Natif — `apps-native/` (lecture seule, rien modifié)

Inventaire réel : Android (6 fichiers Kotlin, Compose, caméra simulée,
`PerimeterBle.kt` 174 lignes), iOS (6 Swift + Info.plist, caméra simulée,
`PerimeterBle.swift` 162 lignes), macOS (3 Swift), Windows (Tauri :
`main.rs`+`ble.rs`, front HTML/JS), bindings UniFFI générés
(Kotlin 1 788 lignes, Swift 1 376 lignes). Le code dit lui-même, partout,
« jamais tourné sur un téléphone / appareil réel requis » — confirmé :
**aucun de ces composants n'a compilé pendant cette vérification**
(outils absents), et plusieurs ne compileraient pas tels quels :

- **Android** : pas de `gradlew`, pas de `gradle/libs.versions.toml`
  alors que `app/build.gradle.kts` utilise `alias(libs.plugins.…)` ;
  `proguard-rules.pro` référencé mais absent. Inconstructible en l'état,
  même avec un SDK.
- **iOS/macOS** : aucun `.xcodeproj`/`Package.swift` — sources à glisser
  dans un projet Xcode à créer (le README iOS le décrit). Non compilé.
- **Windows** : `src-tauri/Cargo.toml` dépend de
  `perimeter-core = { path = "../../crates/perimeter-core" }`, qui depuis
  `apps-native/windows/src-tauri/` pointe vers `apps-native/crates/…`
  **inexistant** (il faudrait `../../../crates/perimeter-core`).
  De plus pas de `build.rs` ni d'`icons/` pour Tauri. Cassé sur le papier.
- **Bindings** : générés, jamais compilés ni intégrés à une app
  (cohérent avec README racine). Le pont Rust (`--features uniffi`)
  compile et ses 3 tests de parité passent.

## 6. Cohérence code ↔ spec

**Conforme et testé :** format JSON PERIMETER-1 et règles de parse
(SPEC §3), chaîne canonique v1 (§3.2) et v2 (SPEC-V2 §4.2), HMAC-SHA-256,
annonce BLE 10 octets + UUID provisoire + rejet version/bits réservés
(SPEC-V2 §2, exemple de la spec testé octet pour octet), Ed25519 réel
avec le flag / refus explicite sans (SPEC-V2 §4.5), reçu v2 + hash +
signature du lieu (SPEC-V2 §5/§5.1), charges GATT ≤ 512 octets + UUIDs
(SPEC-GATT §2), `python3 .github/scripts/check_spec.py` ✅ (le job CI
« spec » ; le job CI Rust ne lance que `cargo test` sans features et
`example` — ni Ed25519, ni UniFFI, ni le SDK web).

**Écarts réels (après correctifs de FIXES.md) :**

1. **`allow` n'est appliqué nulle part dans la décision.** `honour()`
   (Rust) et `decide()` (JS) ne prennent pas de scope : un médecin
   autorisé (§5) serait quand même flouté. `Signal::allows()` existe et
   est testé, mais rien ne le branche. C'est l'écart fonctionnel majeur.
2. **Seul `no-face` a un effet dans le code de décision.** `no-voice`,
   `no-identify`, `no-retain` sont parsés/transportés/signés, mais aucune
   API de référence ne dit quoi en faire (SPEC §7.2 reste de la prose).
3. **Parseur JSON maison (Rust)** : toujours pas un vrai parseur JSON.
   Après durcissement il exige un objet `{…}`, rejette drapeaux non
   booléens, flottants et `sig_alg` inconnu ; mais il cherche les champs
   par nom (un champ imbriqué homonyme peut gagner), ne gère pas
   `\uXXXX`, accepte les doublons (premier gagnant). À remplacer par un
   vrai parseur le jour où une dépendance est acceptée, ou à documenter
   comme limite. Le SDK JS, lui, utilise `JSON.parse`.
4. **`BleAdvertisement::decode` ne rejette pas une annonce expirée**,
   contrairement à la phrase de SPEC-V2 §2.2 (« Le décodage rejette :
   … `expires_at` passé ») : il faut appeler `is_expired(now)` séparément.
   Écart spec/code mineur, à trancher dans un sens ou l'autre.
5. **Transports absents** : QR/NFC (SPEC §6.3) — aucune implémentation ;
   `.well-known/perimeter` — un exemple statique (valide, expire
   2027-01-01), pas de serveur ni de client qui le lit ; BLE/GATT réels —
   encodage seulement, radio uniquement dans le natif non compilé.
6. **Rotation** : constantes 15 min / 30 jours + logique `KeyRotation`
   testée, mais aucun code ne génère/rotate réellement un
   `ephemeral_id` ou une clé, ni ne touche un trousseau OS.
7. **Comptes de tests périmés dans les docs** (non corrigés : `.md`
   racine et `apps-native/` hors périmètre d'écriture) : SPEC-V2 §4.5
   annonce 24/25 tests, `apps-native/APPS.md` aussi, SPEC-GATT dit
   « 31 tests » ; réel après correctifs : 33/35. Le README racine et
   `crates/perimeter-core/README.md` annonçaient 32/34 (vrai avant
   correctifs, périmé d'un test depuis) et le titre du README de la
   crate dit « v0.5.0 » alors que `Cargo.toml` est en 0.6.0.
   Le README du SDK annonce 19 tests (20 depuis le correctif).

## 7. Ce qui n'a pas été vérifié

Rendu navigateur de la démo/du site/de la page de test SDK ; caméra
réelle de la démo ; tout le natif (compilation, BLE réel, portée,
permissions) ; comportement sur vrai téléphone ; CI GitHub réelle
(seules ses commandes ont été rejouées en local).
