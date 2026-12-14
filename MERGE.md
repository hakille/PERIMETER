# MERGE.md — Fusion PERIMETER v0.5 + v0.7 (arbre unifié)

**Date :** 2026-12-14. **Statut : poussé le 2026-12-14** (oui explicite
d'Amadou) — 134 fichiers texte sur `hakille/PERIMETER`, branche `main`,
commit `dd42e433d40e98cf7869dee5d7b51d5266a833d6`, HEAD vérifié sur
GitHub au-dessus de `070c380f`. Restent hors push : binaires `social/`,
nouveau `perimeter_wasm.wasm` (git classique uniquement) et suppression
du doublon `crates/perimeter-core/src/perimeter.udl` (manuelle, le
snapshot ne supprime pas). Aucun envoi externe ni publication.
Ce fichier est l'inventaire de
fusion : ce qui vient d'où, les doublons, chaque déplacement, les
décisions tranchées, et le contenu exact d'un futur push. Sémantique
v1 actée par le coordinateur : **mode scène / protection par
présence** (documentée par les agents des dossiers concernés, p. ex.
`docs/vision/DECISION-SEMANTIQUE.md`).

## 1. Provenance — ce qui vient d'où

| Origine | Contenu dans cet arbre |
|---|---|
| Clone v0.7.0 `070c380` (base, 148 fichiers suivis) | Tout l'arbre suivi : `crates/perimeter-core`, `crates/perimeter-wasm`, `sdk-web/`, `apps/`, `apps-native/` (dont `BRIDGE.md`), `docs/` (specs/guides/vision/outreach), racine (`README`, `CHANGELOG`, `CONTRIBUTING`, `SECURITY`, `PRIVACY`, `LICENSE`), `.github/`, `.well-known/`, `video/` |
| Portage UniFFI du 2026-12-14 (voir `PORT-V07-REPORT.md`) | `crates/perimeter-uniffi/` (7 fichiers), `apps-native/bindings/` (4 fichiers de liaisons générées), membre ajouté au `Cargo.toml` racine, `Cargo.lock` régénéré, `PORT-V07-REPORT.md`, `port-staging/` (trace pré-intégration, 4 fichiers) |
| Vague du 2026-12-14 (dossiers importés, agents en parallèle) | `msf-brief/` (4), `spec-hardening/` (3), `openxr/` (3), `verify/` (2), `pilot-paris/` (3), `outreach-prep/` (4), `demo/` (4), `legal/` (5), `social/` (7, dont 4 binaires), `ready-to-send/` (9 au moment de l'inventaire) |
| Ancien arbre local v0.5 | 26 documents importés dans `wave-v05-docs/`, rangés le 2026-12-14 (voir §3) |
| Fusion du 2026-12-14 (ce chantier) | `MERGE.md`, `crates/perimeter-uniffi/README.md`, `wave-v05-docs/README.md`, bandeaux d'état dans les 6 guides, §6 de `docs/README.md`, entrée « Non publié » du `CHANGELOG.md`, addendum §6 de `PORT-V07-REPORT.md`, en-tête de décision dans l'UDL canonique |

## 2. Doublons v0.7 (`docs/`) vs v0.5 (`wave-v05-docs/`)

Méthode : comparaison fichier à fichier des 26 documents importés
contre leurs homonymes `docs/`. Résultat : **3 identiques, 20
différents, 3 sans équivalent** ; côté v0.7, 3 documents sans
équivalent v0.5 (`docs/README.md`, `docs/specs/SPEC-WASM.md`,
`docs/specs/SPEC-TRANSPARENCY.md` — nouveautés v0.7, canoniques).

Les copies v0.5 portent presque toutes le bandeau d'honnêteté du
2026-12-14 (« arbre local v0.5 + UniFFI v0.6 non poussé ; distant
v0.6/v0.7 »), désormais **périmé** dans l'arbre unifié : il ne doit
pas être recopié tel quel dans `docs/`, il est remplacé par le bandeau
« arbre unifié » (§3). Écarts de contenu au-delà du bandeau
(lignes propres à chaque version, mesurées avant les éditions
parallèles du 2026-12-14) :

- **Identiques octet pour octet** : `SPEC.md`
  (sha256 `3384ac9a…`), `SPEC-V2.md` (`23b364bb…`), `VISION.md`
  (`d8dc3a21…`).
- **Bandeau seul** (aucun autre écart) : `EUDI`, `GLASSES`,
  `OUTREACH`, `PARIS`, `PILOT`, `SPEC-GATT`, `VERIFY`.
- **Petits écarts d'honnêteté/chiffres** : `STORE`, `TEST-PHONE`,
  `VIDEO-60S`, `SPEC-OPENXR` (5 lignes côté v0.5), `ANALYSIS`,
  `VERSIONS`, `PLAN-LONG-TERME`, `CONTACTS-MONDE`, `PRESS`.
- **Écarts substantiels** (fusion ligne à ligne requise, v0.7 parfois
  plus récente) : `PLACE` (v0.7 = v0.6 du guide, plus récente que la
  v0.3 importée), `PLAN` (20/45 lignes), `PROJECT` (101/116),
  `ROADMAP` (70/66 — la copie v0.5 y décrit les liaisons UniFFI
  générées, la v0.7 non).
- **Sans équivalent v0.7** : `HANDOFF.md`, `DOC-AUDIT.md`, `INDEX.md`
  (état de référence pré-fusion ; supersédés pour l'état courant par
  ce fichier, conservés comme trace).

**Où vit quoi à terme :** `docs/` reste la documentation canonique
unique. `wave-v05-docs/` est une archive rangée, pas une seconde
source : rien ne s'y édite, et le dossier entier est candidat à
l'archivage hors dépôt après le futur push, une fois
`pending-merge/` résolu.

## 3. Rangements effectués le 2026-12-14 (sans perte, rien supprimé)

Déplacements dans `wave-v05-docs/` (26 fichiers, aucun contenu
modifié pendant le déplacement) :

- → `unique/` : `HANDOFF.md`, `DOC-AUDIT.md`, `INDEX.md`
- → `identical-duplicates/` : `SPEC.md`, `SPEC-V2.md`, `VISION.md`
- → `merged-into-guides/` : `PILOT.md`, `PLACE.md`, `STORE.md`,
  `TEST-PHONE.md`, `VERIFY.md`, `VIDEO-60S.md`
- → `pending-merge/` : `ANALYSIS.md`, `CONTACTS-MONDE.md`, `EUDI.md`,
  `GLASSES.md`, `OUTREACH.md`, `PARIS.md`, `PLAN-LONG-TERME.md`,
  `PLAN.md`, `PRESS.md`, `PROJECT.md`, `ROADMAP.md`, `SPEC-GATT.md`,
  `SPEC-OPENXR.md`, `VERSIONS.md` — fusion dans `docs/specs/`,
  `docs/vision/`, `docs/outreach/` à faire par les propriétaires de
  ces dossiers (hors périmètre de ce chantier) ; **ne pas supprimer
  avant**.

Fusions dans `docs/guides/` (périmètre de ce chantier) : bandeau
« État au 2026-12-14 (arbre unifié…) » ajouté aux 6 guides ;
`STORE.md` : chiffres de tests corrigés (22 → workspace 82) et statut
du pont corrigé (liaisons générées, XCFramework/`.so` absents) ;
`VIDEO-60S.md` : « 13 tests » périmé remplacé par le chiffre
workspace vérifié. Le reste des guides v0.7 était égal ou plus récent
que les copies v0.5 (notamment `PLACE.md` v0.6) et a été conservé.

Aucun fichier supprimé dans ce chantier. La seule suppression
recommandée est celle de la copie UDL du cœur, au futur push (§4).

## 4. Décisions tranchées

### 4.1 Emplacement définitif de `perimeter.udl`

**Source de vérité unique : `crates/perimeter-uniffi/src/perimeter.udl`.**
C'est le fichier que `build.rs` consomme et depuis lequel les liaisons
Swift/Kotlin ont été générées ; le contrat appartient à la crate qui
l'implémente et qui contient le seul `unsafe` généré du workspace,
pendant que `perimeter-core` garde `forbid(unsafe_code)` et ne dépend
pas d'UniFFI. La copie historique
`crates/perimeter-core/src/perimeter.udl` (interface identique ;
sha256 commun `d8a4ed33…` avant l'en-tête de décision ajouté le
2026-12-14 au fichier canonique — en-tête seul, interface inchangée,
liaisons toujours valides) est un **doublon à supprimer lors du futur
push**. Elle n'a pas été supprimée ici : `crates/perimeter-core/` est
hors du périmètre de l'agent fusion. En attendant : ne jamais la
modifier.

### 4.2 Métadonnées BRIDGE.md vs UDL

**Le contrat reste à 23 fonctions, dont exactement 5 métadonnées
infaillibles** (`ble_service_uuid`, `gatt_signal_char_uuid`,
`gatt_receipt_char_uuid`, `ed25519_available`, `core_version`). Les
4 fonctions supplémentaires de `apps-native/BRIDGE.md`
(`protocol_version`, `gatt_max_payload_bytes`,
`gatt_session_timeout_secs`, `ephemeral_id_rotation_secs`) restent
**hors contrat** : elles n'existent ni dans l'UDL, ni dans
l'implémentation, ni dans les liaisons générées ; les ajouter
invaliderait les liaisons sans pouvoir les compiler côté natif.
`protocol_version` n'a aucune constante source (PERIMETER-1 et -2
coexistent ; `core_version` couvre le besoin). Valeurs normatives des
3 autres, déjà dupliquées à l'identique en Swift/Kotlin : 512 octets,
5 s, 900 s (constantes du cœur). Détail :
`crates/perimeter-uniffi/README.md`.

`apps-native/BRIDGE.md` (hors périmètre de ce chantier, à corriger par
son propriétaire) diverge donc encore du contrat réel sur : 8
métadonnées annoncées au lieu de 5 ; `validate_signal` /
`signal_to_json` / `signal_canonical_string` déclarées infaillibles
(elles lèvent `PerimeterError`) ; `core_version` et
`signal_to_compact_json` absentes ; énumération d'erreurs à
9 variantes au lieu de 17 ; étapes de build visant
`crates/perimeter-core` au lieu de `crates/perimeter-uniffi` ;
statut « liaisons non générées » périmé (générées, non compilées).

### 4.3 Sémantique `validate_signal`

```webidl
[Throws=PerimeterError]
boolean validate_signal(PerimeterSignal signal, u64 now_unix);
```

**`Ok(true)` est le seul succès ; la fonction ne rend jamais
`Ok(false)`.** Tout échec lève `PerimeterError` avec la raison
(`Expired`, `NotYetValid`, structure, `allow_json` mal formé).
Fail-closed et diagnosticable, cohérent avec `Signal::validate` et
avec le reste du pont. Côté natif : toute erreur = signal non valide
(floutage par prudence), journaliser au plus la variante. Documenté
dans l'UDL canonique, `crates/perimeter-uniffi/README.md` et
`uniffi_api.rs` ; vérifié par les tests de parité.

## 5. Ce qu'un futur push contiendrait (rien n'est poussé)

Inventaire figé le **2026-12-14 à 02:31 CET** (`git status` contre
`070c380`) ; des agents travaillent en parallèle, les comptes
bougeront — régénérer par `git status --porcelain
--untracked-files=all` avant tout push. À cet instant : **38 fichiers
suivis modifiés, 89 fichiers non suivis**, plus ce `MERGE.md`
(90 non suivis au total).

### 5.1 Poussable par l'intégration GitHub de Muse (texte uniquement)

- **Modifiés (38, tous texte)** : `Cargo.toml` (1 ligne : membre
  `perimeter-uniffi`), `Cargo.lock`, `CHANGELOG.md`,
  `CONTRIBUTING.md`, `README.md`, `SECURITY.md`, `PRIVACY.md`,
  `docs/README.md`, 6 guides, 4 outreach, 6 specs, 7 vision,
  `apps/demo/README.md`, `apps/demo/index.html`, 4 pages
  `apps/site/`, `PerimeterBle.kt`. (Plusieurs relèvent des chantiers
  parallèles sémantique v1 / spec-hardening, pas de ce chantier.)
- **Nouveaux texte (86, `MERGE.md` inclus)** : `MERGE.md`, `PORT-V07-REPORT.md`,
  `crates/perimeter-uniffi/` (7), `apps-native/bindings/` (4 —
  Swift/Kotlin/C générés, texte), `PerimeterBleCodec.kt`, dossiers de
  la vague (`msf-brief`, `spec-hardening`, `openxr`, `verify`,
  `pilot-paris`, `outreach-prep`, `demo`, `legal`,
  `docs/vision/DECISION-SEMANTIQUE.md`), `ready-to-send/` (9),
  `port-staging/` (4), `wave-v05-docs/` (27), 3 `.json` de `social/`.
- **Suppression texte** : `crates/perimeter-core/src/perimeter.udl`
  (doublon, §4.1) — à inclure dans le push pour n'avoir qu'une UDL.

### 5.2 Non poussable par cette voie (binaires)

- **4 fichiers** : `social/perimeter-banner.png` (767 Ko) et
  3 `social/media-generation-*.webp` (88–176 Ko). Il faudrait un
  `git push` classique depuis la machine d'Amadou, ou les exclure.
- Déjà sur le distant et **inchangés** (donc absents du diff) :
  `apps/demo/icon-192.png`, `icon-512.png`,
  `crates/perimeter-wasm/pkg/perimeter_wasm.wasm`. Aucun nouveau
  binaire de build (XCFramework, `.so`, APK) n'existe.
- `.github/workflows/ci.yml` est **inchangé** ; s'il devait changer,
  l'intégration GitHub ne peut pas pousser les workflows (403, scope
  manquant, constaté en décembre 2026) — voie classique requise.

### 5.3 Recommandations d'exclusion du push (décision Amadou)

Techniquement poussable ≠ à pousser. Recommandé d'exclure, au moins
du premier push : `port-staging/` (trace supersédée par la crate
intégrée), `wave-v05-docs/identical-duplicates/` et
`merged-into-guides/` (archive, contenu déjà dans `docs/`),
`ready-to-send/` et `outreach-prep/` (brouillons d'envoi externe),
les 3 `.json` de génération `social/`. À trancher : publier ou non
les dossiers de travail de la vague (`msf-brief/`, `legal/`,
`pilot-paris/`, `demo/`, `verify/`, `spec-hardening/`, `openxr/`)
et l'archive `wave-v05-docs/` restante.

## 6. Tests (chiffres exacts, 2026-12-14)

`cargo test --workspace` dans l'arbre unifié, avant et après les
rangements de ce chantier : **82 verts, 0 échec** — cœur 57 (unit) +
2 (binaire) + 3 (`e2e_exchange`) + 14 (`security_and_advanced`),
pont UniFFI 3, WASM 3, doc-tests 0. Identique au rapport de portage
(§5.3). Les liaisons Swift/Kotlin restent **non compilées côté
natif** ; aucun test sur appareil réel.

**État transitoire à 02:34 CET :** un chantier parallèle modifie
`crates/perimeter-core` (sémantique v1 : nouveau champ
`AllowEntry.place_key_hash`) ; à cet instant `cargo test --workspace`
ne compile plus — il reste 1 erreur `E0063` dans
`crates/perimeter-uniffi/src/uniffi_api.rs` (initialiseur `AllowEntry`
ligne 220 à mettre à jour, et décision à prendre : le pont doit-il
transporter `place_key_hash` dans `allow_json` ?). Cet échec vient du
chantier parallèle en cours, pas des rangements de fusion ; il n'a
pas été corrigé ici pour ne pas entrer en conflit avec cet agent.
À revérifier une fois son chantier terminé.

## 7. Doublons et écarts restants (honnête)

1. `crates/perimeter-core/src/perimeter.udl` — doublon de l'UDL
   canonique, suppression au futur push (§4.1).
2. `wave-v05-docs/pending-merge/` — 14 documents à fusionner dans
   `docs/specs|vision|outreach` par leurs propriétaires ; les copies
   v0.5 y portent un bandeau périmé à ne pas recopier.
3. `wave-v05-docs/identical-duplicates/` + `merged-into-guides/` —
   conservés comme trace, supprimables sans perte après décision.
4. `apps-native/BRIDGE.md` — écarts listés au §4.2, correction par
   son propriétaire ; en attendant, le contrat qui fait foi est
   l'UDL + `crates/perimeter-uniffi/README.md`.
5. `port-staging/` — copie pré-intégration du pont, supersédée par
   `crates/perimeter-uniffi/` (différences : commentaires de statut,
   feature `bindgen`, scaffolding racine) ; trace, pas une source.
6. Constantes 512 / 5 s / 900 s dupliquées en Swift/Kotlin — valeurs
   vérifiées identiques au cœur ; déduplication seulement via une
   future révision du contrat (§4.2).
