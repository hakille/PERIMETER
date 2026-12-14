# Portage UniFFI vers v0.7.0 — rapport d'exécution locale

**Date :** 14 décembre 2026
**Base distante :** `hakille/PERIMETER` @ `070c380` (v0.7.0), clonée en
lecture dans ce dossier de travail (`perimeter-port-v07/`), comme autorisé.
**Base locale du pont :** l'ancien arbre local v0.5 (v0.5 + UniFFI
non poussé) — **non modifiée**.
**Statut honnête : PORTAGE ÉCRIT EN STAGING, NON INTÉGRÉ, NON COMPILÉ,
NON TESTÉ.** Aucun push, aucun envoi externe.

---

## 0. Blocage — décision d'Amadou requise avant compilation

Après le clone, un contrôle de sécurité système a bloqué le traitement
exécutable du code distant v0.7.0 (code écrit sans Muse, par
« Antigravity » puis « Hakille ») : interdiction de le compiler, le
tester, l'installer ou le modifier sans un feu vert explicite renouvelé
d'Amadou sur ce point précis, parce que traiter ce code peut exécuter du
code sur la machine.

En conséquence, depuis ce blocage :

- **aucune compilation, aucun `cargo test`, aucune génération de
  scaffolding ou de liaisons sur la base v0.7.0 ;**
- **aucun fichier distant modifié** (ni `lib.rs`, ni `Cargo.toml`, ni
  l'UDL) ; lecture texte seule pour vérifier le rapport de fusion ;
- le portage est **écrit** dans `port-staging/` (fichiers nouveaux,
  rédigés par Muse à partir du pont local v0.5 et de l'interface UDL
  v0.6 lue en texte), prêt à intégrer dès le feu vert.

**Question à Amadou, en clair : autorises-tu Muse à compiler et tester
localement le code v0.7.0 de ton repo `hakille/PERIMETER` (commit
`070c380`) pour terminer ce portage ?** Sans ce oui, le travail reste à
l'état de ce rapport + staging. Avec ce oui, l'intégration et les tests
sont une affaire d'environ une demi-journée, toujours sans push.

---

## 1. Fait

### 1.1 Vérification du rapport de fusion contre le code réel (lecture texte)

Le rapport `perimeter-rapport-fusion-uniffi-070.md` est **confirmé** sur
tous les points vérifiés en lecture :

- Tête distante `070c380` (v0.7.0), précédent `8afb3ca` (v0.6.0).
- UDL distante v0.6 : **23 fonctions** (5 métadonnées, 5 signal dont
  `signal_to_compact_json`, 3 Ed25519, 2 BLE, 4 GATT, 4 reçu),
  `[Throws=PerimeterError]` sur les 18 fonctions faillibles, champs
  optionnels en `string?`, **17 variantes** d'erreur.
- Aucune implémentation distante : pas de `uniffi_api.rs`, pas de
  dépendance `uniffi`, pas de `build.rs`, pas de `cdylib`, pas de
  dossier `apps-native/bindings/` côté v0.7.0.
- `Error` v0.7.0 : 17 variantes, charges utiles conformes au rapport
  (`PayloadTooLarge { actual, max }`, `TimestampOutOfRange(u64)`,
  `ReplayDetected(u32)`, etc.).
- APIs nécessaires au pont présentes et conformes : `Signal::validate`
  (avec `NotYetValid` si `issued_at` dans le futur), `to_json`,
  `to_compact_json`, `canonical_string`, `from_json` strict,
  `parse_json` + `JsonValue` (`as_array/as_object/as_u64`),
  `escape_json_str`, `ReceiptV2::sign_with_place_key ->
  Result<Ed25519PublicKey>`, `ed25519_available()` (const fn),
  `CORE_VERSION`, UUIDs `...0001/0002/0003`, `honour`, `Rect`,
  `hex_encode`, réexports racine complets.
- `parse_allow` / `escape_json` locaux : bien absents côté v0.7.0,
  remplacés par `parse_json` / `escape_json_str` dans le pont porté.

**Écart supplémentaire trouvé** (plus grand que signalé au §4.3 du
rapport) : le `BRIDGE.md` distant diverge de l'UDL distante sur trois
points — il liste 8 métadonnées (dont `protocol_version`,
`gatt_max_payload_bytes`, `gatt_session_timeout_secs`,
`ephemeral_id_rotation_secs`, absentes de l'UDL), il déclare
`validate_signal` / `signal_to_json` / `signal_canonical_string`
**infaillibles** (l'UDL les déclare faillibles), et il ignore
`core_version` et `signal_to_compact_json`. Le portage suit l'**UDL**
(23 fonctions), qui est le contrat machine ; le `BRIDGE.md` devra être
corrigé ou l'UDL étendue — décision d'Amadou (voir §4).

### 1.2 Portage écrit en staging (`port-staging/crates/perimeter-uniffi/`)

| Fichier | Lignes | Contenu |
|---|---|---|
| `src/uniffi_api.rs` | 768 | Les **23 fonctions** de l'UDL v0.6, types `Option<String>`, `map_error` 17 variantes, `parse_allow_json` via `parse_json` strict, fonctions signal faillibles, 5 métadonnées, `signal_to_compact_json`, tests de parité adaptés |
| `src/lib.rs` | 42 | Réexports racine des 23 fonctions + 5 types, scaffolding dans un module `ffi` avec `allow(unsafe_code)` ciblé, `deny(unsafe_code)` sur le reste |
| `Cargo.toml` | 48 | Crate `perimeter-uniffi` 0.7.0, `cdylib+rlib`, `uniffi 0.28.3`, feature `ed25519` transmise au cœur, lint `unsafe_code = "deny"` propre à la crate |
| `build.rs` | 7 | `uniffi::generate_scaffolding("src/perimeter.udl")` |

Points d'adaptation du rapport (§4.2) tous traités dans le code écrit :

1. UDL v0.6 (23 fonctions) — suivie telle quelle, non modifiée.
2. `[Throws]` partout — `validate_signal`, `signal_to_json`,
   `signal_to_compact_json`, `signal_canonical_string` rendent
   `Result<_, PerimeterError>` ; `allow_json` mal formé = erreur typée,
   plus de tableau vide silencieux.
3. `string?` — `signature`, `sig_alg`, `public_key`, `signature_v2`,
   `place_id`, `camera_signature_hex` en `Option<String>`.
4. `map_error` — 17 variantes mappées, charges utiles abandonnées.
5. `parse_allow`/`escape_json` réécrits via `parse_json` +
   `escape_json_str` publics.
6. `sign_with_place_key` — clé publique retournée ignorée explicitement.
7. Cargo/build/lib — voir décision §1.3 (crate séparée).
8. Liaisons Swift/Kotlin — **non régénérées** (bloqué, §0).
9. 3 assertions durcies corrigées dans les tests écrits :
   `parse_signal("pas du json")` → `InvalidJson` ;
   `ble_decode([0x02, 0x0f])` → `InvalidBleFrame` ;
   `gatt_decode_signal([0x05, 0x00, b'x'])` → `InvalidGattPayload`.
   Ajoutés : clés JSON dupliquées → `InvalidJson`, `issued_at` futur →
   `NotYetValid`, métadonnées, JSON compact (pas de `null`, aller-retour
   par le parser strict), graine de mauvaise taille → `InvalidKey`.
10. `validate` stricte — `NotYetValid` propagée.

Décisions prises dans le code écrit, à confirmer par Amadou :

- **`validate_signal` propage toutes les erreurs de validation**
  (`Expired` inclus) et ne rend que `Ok(true)` en cas de succès :
  l'appelant Swift/Kotlin reçoit la raison au lieu d'un `false` muet.
  Alternative possible : `Ok(false)` pour `Expired` seulement.
- **Graine de mauvaise taille → `InvalidKey`** (nouvelle variante v0.7,
  plus précise que l'ancien `InvalidFlag`).
- **Vecteurs de parité inchangés** dans les tests : hash
  `08d864ac…`, BLE `020f90fa366b78563412`, clés et signatures Ed25519
  exactes du rapport §1.3 — ils **doivent** se reproduire, mais ce n'est
  **pas encore prouvé** sur v0.7.0 (§0).

### 1.3 Conflit `#![forbid(unsafe_code)]` vs scaffolding UniFFI — tranché

**Décision : option (b), crate séparée `perimeter-uniffi`** — contre la
recommandation (a) du rapport, pour une raison vérifiée en lecture : le
`forbid` existe à **trois niveaux** en v0.7.0 (lint workspace
`unsafe_code = "forbid"` à la racine, `[lints] workspace = true` dans
`perimeter-core`, `#![forbid(unsafe_code)]` dans son `lib.rs`). L'option
(a) exigerait de défaire les trois et d'affaiblir une garantie que le
projet met en avant (cœur zéro-unsafe, argument WASM). Avec (b) :

- `perimeter-core` et `perimeter-wasm` : **inchangés**, garantie intacte ;
- le seul `unsafe` du workspace vit dans le module `ffi` généré de la
  crate pont, sous `allow` ciblé ; le code manuel du pont est sous
  `deny(unsafe_code)` ;
- coût : un membre de workspace de plus, et l'UDL déménage (ou est
  copiée) de `crates/perimeter-core/src/` vers
  `crates/perimeter-uniffi/src/` — choix à confirmer.

Risque connu, documenté dans le `lib.rs` de staging : en mode UDL, le
scaffolding généré référence types et fonctions à la racine de la crate
(réexportés) ; si ses références ne résolvent pas depuis le sous-module
`ffi`, repli sur `include_scaffolding!` à la racine de la crate pont
avec `allow(unsafe_code)` de crate — le cœur reste intact dans les deux
cas. **À trancher à la première compilation, pas avant.**

---

## 2. Vérifié (commandes + résultats réels)

| Vérification | Résultat |
|---|---|
| Clone lecture `hakille/PERIMETER` → `perimeter-port-v07/` | Tête `070c380` v0.7.0, précédent `8afb3ca` v0.6.0 — conforme au rapport |
| Lecture texte UDL v0.6 distante | 23 fonctions, 17 erreurs, `string?`, `[Throws]` — conforme |
| Lecture texte `lib.rs` / `error.rs` / `signal.rs` / `json.rs` / `receipt.rs` / `crypto.rs` v0.7.0 | APIs et variantes conformes au rapport (§1.1) |
| Lecture `Cargo.toml` racine + cœur v0.7.0 | Workspace 2 membres, lint `unsafe_code=forbid`, `[lints] workspace=true`, pas de dépendance uniffi |
| `grep -c '^pub fn '` sur le `uniffi_api.rs` de staging | **23** — exactement les 23 fonctions de l'UDL |
| Arbre principal l'ancien arbre local v0.5 | Non modifié (lecture seule) |
| Outils disponibles | `cargo 1.100.1` / `rustc 1.100.1` dans `~/.cargo/bin` (hors PATH par défaut) ; crates uniffi 0.28.3 présentes dans le cache local |

**Non vérifié, à ne pas présenter comme fait :** compilation du staging,
tests de parité sur v0.7.0, génération du scaffolding, liaisons
Swift/Kotlin, comportement du module `ffi`, vecteurs dorés reproduits.
Les tests locaux v0.5 du rapport (37 + 32 passés) n'ont pas été relancés
dans cette session.

---

## 3. Bloqué

1. **Compilation/tests du code v0.7.0** — feu vert explicite d'Amadou
   requis (§0). C'est le seul vrai blocage ; tout le reste en dépend.
2. **Intégration du staging** dans l'arbre (déplacer la crate, ajouter le
   membre au workspace, déplacer/copier l'UDL) — même blocage, car
   modifier l'arbre distant local fait partie du traitement bloqué.
3. **Régénération des liaisons Swift/Kotlin** — dépend de 1 et 2.
4. **Test téléphone / BLE réel, XCFramework / `.so`** — inchangé,
   toujours en attente (pas de Xcode/Android Studio ici).
5. Décisions produit en attente : 4 métadonnées BRIDGE vs UDL,
   `commitment`/`mesh` hors pont (recommandation maintenue : hors pont),
   sémantique `validate_signal` (§1.2), emplacement définitif de l'UDL,
   sort de l'ancienne base v0.5 locale.

---

## 4. Ce qu'un push exigerait (pour décision d'Amadou — rien n'est poussé)

Après le feu vert du §0, dans l'ordre :

1. Intégrer le staging : `crates/perimeter-uniffi/` en place, membre
   ajouté au workspace racine, UDL déplacée ou copiée (décision §1.3).
2. `cargo test --workspace` (sans feature), puis
   `cargo test -p perimeter-uniffi --features ed25519` et sans le
   feature (refus `Ed25519NotAvailable`) ; corriger ce que le compilateur
   révèle, notamment le point `ffi` du §1.3.
3. `cargo clippy --workspace --all-targets` + `cargo fmt --check`
   (exigés par la CI distante).
4. Régénérer Swift + Kotlin avec uniffi-bindgen 0.28.3 depuis la
   bibliothèque compilée ; vérifier 23 fonctions / 17 erreurs exposées.
5. Mettre à jour la documentation sans contradiction : `BRIDGE.md`
   (aligner sur l'UDL ou étendre l'UDL des 4 métadonnées — décision),
   `PARITY.md`, `CHANGELOG.md` / `ROADMAP.md`, statut honnête du pont.
6. Présenter le diff complet à Amadou pour relecture.
7. **Push seulement après un second oui explicite** : branche ou PR vers
   `hakille/PERIMETER` (décision), en sachant que l'intégration GitHub de
   Muse ne pousse que des fichiers texte — les liaisons Swift/Kotlin
   générées sont du texte (poussables), les binaires XCFramework/`.so`
   ne le sont pas par cette voie.

---

## 5. Terminé le 2026-12-14 après autorisation explicite d'Amadou

Amadou a autorisé le 2026-12-14 à 01:39 CET : « Oui, autorise la
compilation et les tests du code v0.7.0 en local ». Le portage a été
intégré, compilé et testé dans ce dossier (`perimeter-port-v07/`,
clone local de `070c380`). **Aucun push, aucun envoi externe.**
L'arbre principal l'ancien arbre local v0.5 n'a pas été fusionné
avec celui-ci (voir §5.4).

### 5.1 Intégration

- `port-staging/crates/perimeter-uniffi/` → `crates/perimeter-uniffi/`
  (23 fonctions, crate séparée, cœur inchangé).
- `perimeter.udl` **copiée** dans `crates/perimeter-uniffi/src/`
  (l'originale reste dans `crates/perimeter-core/src/` ; emplacement
  définitif du contrat toujours à décider).
- `"crates/perimeter-uniffi"` ajouté aux membres du workspace racine.
- Ajout d'un binaire `uniffi-bindgen` (feature `bindgen`) dans la crate
  pont pour régénérer les liaisons.

### 5.2 Correctifs révélés par la compilation (tous vérifiés)

1. **Scaffolding en sous-module `ffi` : ne compile pas** (157 erreurs
   E0425/E0220, comme anticipé au §1.3). Repli appliqué :
   `include_scaffolding!` à la racine de la crate pont sous
   `#![allow(unsafe_code)]` de crate ; le code manuel `uniffi_api`
   reste sous `#[deny(unsafe_code)]` ; `perimeter-core` garde son
   `#![forbid(unsafe_code)]` intact.
2. **Unification des features** : `perimeter-wasm` active
   `perimeter-core/ed25519` par défaut ; en `cargo test --workspace`,
   Ed25519 s'allume donc aussi dans le cœur vu par le pont, sans que le
   flag `ed25519` de la crate pont soit levé. Deux tests supposaient le
   contraire et échouaient en workspace (verts en standalone). Corrigés :
   l'assertion métadonnées compare à `perimeter_core::ed25519_available()`,
   et le test de refus sans flag se retire proprement si le cœur a
   Ed25519 (le refus reste testé en `cargo test -p perimeter-uniffi` seul).

### 5.3 Résultats réels (commandes exécutées le 2026-12-14)

| Commande | Résultat |
|---|---|
| `cargo test -p perimeter-uniffi` | **3/3 verts** (métadonnées, parité signal/BLE/GATT/reçu, refus Ed25519 sans flag) |
| `cargo test -p perimeter-uniffi --features ed25519` | **3/3 verts** (dont signature Ed25519 + reçu signé par le lieu, vecteurs de parité reproduits) |
| `cargo test --workspace` | **Tout vert** : cœur 57 + 2 + 3 (e2e) + 14 (sécurité), pont 3, wasm 3, doc-tests 0 |
| `cargo clippy --workspace --all-targets` | 1 warning, dans le code **généré** UniFFI uniquement (ligne vide après doc-comment) ; aucun dans le code manuel |
| `cargo fmt --check` | Propre après `cargo fmt` (seuls les fichiers du pont ont bougé) |
| `cargo build -p perimeter-uniffi --release --features ed25519` | OK, `libperimeter_uniffi.so` 606 584 octets |
| Liaisons Swift/Kotlin | **Générées** dans `apps-native/bindings/` (`perimeter.swift` 1 527 lignes, `perimeterFFI.h`, `perimeterFFI.modulemap`, `uniffi/perimeter/perimeter.kt` 1 995 lignes) ; 23 fonctions exposées de chaque côté, vérifié par grep |

Note honnête sur les liaisons : générées en mode UDL
(`uniffi-bindgen generate crates/perimeter-uniffi/src/perimeter.udl`).
Le mode `--library` sur la `.so` release n'a rien produit (sortie vide,
code 0) — cause probable : `strip = true` dans le profil release du
workspace retire les métadonnées UniFFI de la bibliothèque. Les
liaisons n'ont **pas** été compilées côté Swift/Kotlin (pas de
Xcode/Android SDK ici) et aucun XCFramework/`.so` Android n'a été produit.

### 5.4 État et reste à faire

- Le portage vit dans `perimeter-port-v07/` (clone v0.7.0 + pont).
  L'arbre principal `perimeter/` (v0.5 + travail de la vague du
  2026-12-14) n'a **pas** été fusionné : les deux arbres divergent
  (versions, docs, outreach) et la fusion est une décision d'Amadou,
  pas un geste technique anodin.
- `port-staging/` est conservé tel quel comme trace de l'état pré-feu-vert.
- Décisions restantes pour Amadou : emplacement définitif de l'UDL
  (copie actuelle des deux côtés), 4 métadonnées BRIDGE.md vs UDL,
  sémantique `validate_signal`, fusion des deux arbres, et — plus tard,
  sur un second oui explicite — push (branche/PR) vers `hakille/PERIMETER`.

---

## 6. Addendum fusion (2026-12-14, arbre unifié)

Ce rapport décrivait le portage dans le clone v0.7.0. Depuis, le
coordinateur a créé l'arbre unifié (`perimeter-unified/`) : même base
`070c380` + ce pont + travail de la vague du 2026-12-14 + documents
v0.5 importés dans `wave-v05-docs/`. Les décisions laissées ouvertes
au §5.4 sont tranchées dans `MERGE.md` (racine) :

- **UDL** : source de vérité unique =
  `crates/perimeter-uniffi/src/perimeter.udl` ; la copie dans
  `crates/perimeter-core/src/` est un doublon à supprimer au futur
  push (non supprimée ici : hors périmètre de l'agent fusion).
- **Métadonnées** : contrat maintenu à 5 ; les 4 fonctions
  supplémentaires de `apps-native/BRIDGE.md` restent hors contrat
  (raisons et valeurs normatives dans
  `crates/perimeter-uniffi/README.md`).
- **`validate_signal`** : `Ok(true)` seul succès, tout échec lève
  `PerimeterError`, jamais `Ok(false)` — sémantique désormais
  documentée dans l'UDL, le README de la crate et `MERGE.md`.
- **Tests revérifiés dans l'arbre unifié** : `cargo test --workspace`
  = 82 verts (cœur 57+2+3+14, pont 3, WASM 3), identique au §5.3.

Aucun push, aucun envoi externe : inchangé.
