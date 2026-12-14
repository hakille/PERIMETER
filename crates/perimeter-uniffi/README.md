# `perimeter-uniffi` — pont UniFFI (Swift/Kotlin) vers `perimeter-core`

**Statut honnête (2026-12-14) :** crate intégrée au workspace, compilée et
testée côté Rust (3 tests de parité, avec et sans le feature `ed25519`).
Liaisons Swift/Kotlin **générées** dans `apps-native/bindings/`
(`perimeter.swift`, `perimeterFFI.h`, `perimeterFFI.modulemap`,
`uniffi/perimeter/perimeter.kt`) mais **non compilées côté natif, non
intégrées aux apps** ; pas de XCFramework, pas de `.so` Android, aucun
test sur appareil réel. Historique : `PORT-V07-REPORT.md` à la racine ;
décisions de fusion : `MERGE.md` à la racine.

## Contrat : une seule source de vérité

- **Fichier canonique : `src/perimeter.udl` dans cette crate** (décision
  du 2026-12-14). C'est lui que `build.rs` consomme
  (`uniffi::generate_scaffolding("src/perimeter.udl")`) et depuis lequel
  les liaisons ont été générées.
- La copie historique `crates/perimeter-core/src/perimeter.udl` est un
  **doublon à supprimer lors du futur push** (elle était identique à ce
  fichier avant l'ajout de l'en-tête de décision du 2026-12-14 ;
  l'interface — fonctions, types, erreurs — est inchangée, donc les
  liaisons générées restent valides). Ne jamais modifier la copie du
  cœur : toute évolution du contrat se fait ici, puis les liaisons sont
  régénérées et revérifiées.
- Pourquoi ici et pas dans le cœur : le contrat appartient à la crate
  qui l'implémente et qui contient le seul code FFI `unsafe` généré du
  workspace ; `perimeter-core` garde `#![forbid(unsafe_code)]` et ne
  dépend pas d'UniFFI.

## Surface v0.6 : 23 fonctions, 17 erreurs

- **5 métadonnées infaillibles** : `ble_service_uuid`,
  `gatt_signal_char_uuid`, `gatt_receipt_char_uuid`,
  `ed25519_available`, `core_version`.
- **5 signal** (toutes `[Throws=PerimeterError]`) : `parse_signal`,
  `validate_signal`, `signal_to_json`, `signal_to_compact_json`,
  `signal_canonical_string`.
- **3 Ed25519**, **2 BLE**, **4 GATT**, **4 reçu** — toutes faillibles,
  jamais de panic à travers le pont. Sans le feature `ed25519`, les
  fonctions de signature refusent avec `Ed25519NotAvailable`.
- **`PerimeterError` : 17 variantes** (`InvalidJson` …
  `ChainIntegrityError`), champs optionnels en `string?` / `u64?` /
  `boolean?`.

## Métadonnées : décision BRIDGE.md vs UDL (2026-12-14)

`apps-native/BRIDGE.md` listait 8 métadonnées. **Décision : le contrat
reste à 5.** Les 4 fonctions supplémentaires n'existent ni dans l'UDL,
ni dans l'implémentation, ni dans les liaisons générées ; les ajouter
maintenant invaliderait les liaisons sans pouvoir les compiler côté
natif. Valeurs normatives actuelles (constantes du cœur, déjà
dupliquées à l'identique dans le code Swift/Kotlin existant) :

| Fonction BRIDGE.md (hors contrat) | Valeur normative | Source cœur |
|---|---|---|
| `protocol_version()` | — aucune constante ; PERIMETER-1 et PERIMETER-2 coexistent, `core_version()` couvre le besoin | — |
| `gatt_max_payload_bytes()` | 770 | `GATT_MAX_PAYLOAD_BYTES` (`gatt.rs`) |
| `gatt_session_timeout_secs()` | 5 | `GATT_SESSION_TIMEOUT_SECS` (`gatt.rs`) |
| `ephemeral_id_rotation_secs()` | 900 | `EPHEMERAL_ID_ROTATION_SECS` (`ble.rs`) |

Si une révision du contrat les ajoute un jour, ce sera en une fois :
UDL ici + implémentation + régénération des liaisons + compilation
native + suppression des constantes dupliquées Swift/Kotlin.

Autres écarts de `apps-native/BRIDGE.md` par rapport au contrat réel,
à corriger dans ce fichier par son propriétaire (hors périmètre de la
fusion du 2026-12-14, listés dans `MERGE.md`) : il déclare
`validate_signal` / `signal_to_json` / `signal_canonical_string`
infaillibles (elles lèvent `PerimeterError`), il ignore `core_version`
et `signal_to_compact_json`, son énumération d'erreurs n'a que
9 variantes au lieu de 17, et ses étapes de build visent encore
`crates/perimeter-core` au lieu de cette crate.

## `validate_signal` : sémantique tranchée (2026-12-14)

```webidl
[Throws=PerimeterError]
boolean validate_signal(PerimeterSignal signal, u64 now_unix);
```

- **`Ok(true)` est le seul succès.** La fonction ne rend **jamais**
  `Ok(false)`.
- Tout échec lève `PerimeterError` avec la raison : `Expired`,
  `NotYetValid` (`issued_at` dans le futur), erreurs de structure,
  `allow_json` mal formé (`InvalidJson` / `MissingField` /
  `InvalidFlag`).
- Raison du choix : fail-closed et diagnosticable — l'appelant reçoit
  la cause au lieu d'un `false` muet, en cohérence avec
  `Signal::validate` du cœur et avec le reste du pont (toutes les
  fonctions signal sont faillibles).
- **Côté natif :** traiter toute erreur levée comme « signal non
  valide » (floutage par prudence, jamais l'inverse) ; journaliser au
  plus la variante d'erreur, jamais le contenu du signal.
- Vérifié par les tests de parité de `src/uniffi_api.rs` (`Expired` et
  `NotYetValid` propagées, `allow_json` mal formé en erreur).

## Commandes

```sh
cargo test -p perimeter-uniffi                    # refus Ed25519 sans flag
cargo test -p perimeter-uniffi --features ed25519 # signature réelle
cargo test --workspace                            # tout le workspace
```
