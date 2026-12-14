# PERIMETER — « Ne me capte pas », lisible par les machines

**Un `humans.txt` pour les gens.**

> **Version française.** Le statut à jour (2026-12-14) est dans
> [`README.md`](README.md) et [`ROADMAP.md`](ROADMAP.md) (en anglais) ;
> la section « Statut » ci-dessous décrit la v0.7.0, corrigée sur les
> points dépassés le 2026-12-14.


PERIMETER est une couche minuscule, ouverte et locale pour le monde
physique : une personne règle **une fois** « ne pas enregistrer mon
visage, ne pas m'identifier, ne pas me retenir, ne pas utiliser ma
voix », et toute caméra, lunette ou robot qui respecte le protocole
protège alors **toute la scène** — en direct, sur l'appareil — et
lui donne un reçu.

> **Sémantique v1 : mode scène (décision du 2026-12-14).** Dès
> qu'un signal valide est entendu à proximité, l'appareil qui
> honore PERIMETER floute **tous les visages détectés** de la
> scène, n'identifie personne et ne retient rien : il ne cherche
> jamais à savoir qui a émis le signal. Une personne signale,
> toute la scène est protégée. Flouter seulement la personne qui
> signale exigerait de l'associer à un visage — donc de
> l'identifier ; c'est une feuille de route v2+, pas une promesse
> v1. Raisonnement complet :
> [`docs/vision/DECISION-SEMANTIQUE.md`](docs/vision/DECISION-SEMANTIQUE.md).

> **En 10 secondes :** tu lèves ton téléphone vers un groupe où une
> amie a activé PERIMETER — tous les visages détectés sont floutés
> en direct, avant même la photo, sans que l'appareil sache lequel
> est le sien. Elle le désactive — la scène redevient nette. Aucun
> compte, aucun cloud, aucune photo envoyée.

## Pourquoi maintenant

Le monde se remplit de capteurs qui ne t'appartiennent pas :
lunettes, téléphones, voitures, caméras de boutique, robots de
livraison, sonnettes. Et aujourd'hui, une personne n'a **aucun
moyen de dire, dans une forme qu'une machine peut obéir,
« ne m'enregistre pas »**.

- **CNIL, janvier 2026, enquête n = 2 128** : 67 % des personnes
  interrogées disent que les lunettes connectées posent un risque
  pour la vie privée ; 81 % disent que le risque d'être
  photographié/filmé sans consentement est *plus élevé avec des
  lunettes qu'avec un smartphone* ; environ 9 sur 10 trouveraient
  perturbant d'être enregistré sans être informé.
  Source : CNIL, « Smart glasses: the CNIL calls for vigilance »,
  https://www.cnil.fr/en/smart-glasses-cnil-calls-vigilance
- **Meta a vendu environ 7 millions de lunettes connectées en 2025,
  soit plus de 3 fois plus qu'en 2024** (EssilorLuxottica, via le
  rapport de recherche). Les lunettes Ray-Ban Display ont été
  lancées aux États-Unis le 30 septembre 2025 à 799 $.
- **États-Unis, août 2026 (enquête, n > 1 000)** : 72 % s'inquiètent
  d'être enregistrés secrètement par des appareils portables ;
  85 % soutiennent un indicateur visible d'enregistrement ;
  seulement 4 % des propriétaires disent toujours prévenir quand
  ils enregistrent.

Les chiffres de prévisions (ex. TrendForce : 950 000 lunettes AR
expédiées en 2026 → 32,11 millions en 2030) sont des **prévisions,
pas des faits** — ils ne sont utilisés ici que comme direction,
pas comme preuve.

## Comment ça marche

```mermaid
flowchart LR
    P["Personne (4 drapeaux + allow)"] --> BLE["Annonce BLE (10 octets, rotation 15 min)"]
    BLE --> GATT["Lecture GATT (≤ 770 octets, ≤ 5 s, sans appairage)"]
    GATT --> POL["Politique locale / Runtime OpenXR (floutage par prudence)"]
    POL --> RED["Rédaction sur l'appareil (floutage visage, 0 stockage)"]
    RED --> REC["Reçu v2 signé Ed25519 + chaîne de reçus / Merkle"]
    REC --> VER["Vérificateur local (CLI Rust, SDK Web, démo PWA)"]
```

1. **Tu règles une fois.** Sur ton téléphone, dans ton
   portefeuille d'identité européen (EUDI Wallet — piste lointaine, non intégré), ou sur un
   badge BLE à ~2 € : les 4 drapeaux `no-face`, `no-voice`,
   `no-identify`, `no-retain`, plus des exceptions avec
   expiration (`allow: doctor, 1 h`).
2. **Ton téléphone diffuse.** En Bluetooth Low Energy (10 octets),
   via un fichier `https://…/.well-known/perimeter`, ou en QR/NFC.
   Le signal ne contient ni nom, ni photo, ni empreinte faciale —
   juste un identifiant éphémère et pseudonyme.
3. **La caméra respecte, en direct.** Elle lit le signal complet
   via GATT (≤ 770 octets, ≤ 5 s, ou floute par prudence sur la
   seule annonce), floute tous les visages détectés de la scène
   dans son viseur, supprime les images, refuse toute
   reconnaissance faciale sur les personnes présentes — sur
   l'appareil, sans rien envoyer, et sans jamais chercher à savoir
   qui a émis le signal (mode scène, sémantique v1).
4. **Tu reçois un reçu vérifiable.** « 2 caméras vues, 2 ont
   respecté, 0 stockée déclarée par l'émetteur », optionnellement signé par la clé Ed25519
   du lieu et chaînable par preuve de Merkle pour un audit local.

La spec complète : [`docs/specs/SPEC.md`](docs/specs/SPEC.md)
(PERIMETER-1, 3 pages) et l'index complet dans
[`docs/README.md`](docs/README.md).

## Ce que PERIMETER n'est PAS

- **Pas une app à ouvrir.** C'est un protocole + une bibliothèque,
  comme `robots.txt` ou le DNS : invisible après adoption.
- **Pas un assistant.** Il ne répond pas, ne décide pas, n'agit
  pas pour toi.
- **Pas un vérificateur de vérité.** Il ne dit pas si une image
  est vraie ou fausse.
- **Pas une base de données de visages.** Aucun visage n'est
  uploadé, il n'y a aucun appariement entre un signal et un visage
  (mode scène : la présence du signal protège toute la scène), et
  il n'y a aucun serveur central.
- **Pas un droit légal.** C'est un **signal technique** : une
  demande, pas un droit opposable aux caméras de sécurité /
  CCTV. Le statut juridique d'une diffusion « ne me capte pas »
  sous le RGPD n'est pas établi — un avis juridique sera
  nécessaire avant toute affirmation en ce sens (voir
  [`docs/specs/SPEC.md`](docs/specs/SPEC.md) §8).

## Le modèle : `robots.txt`

Proposé par Martijn Koster en février 1994 sur une liste de
diffusion, devenu un standard de fait en juin 1994, volontaire,
sans autorité centrale, sans contrainte — et toujours respecté
par un demi-milliard de sites, formalisé seulement en 2022
(RFC 9309). Un petit fichier lisible par une personne est devenu
une couche universelle parce qu'il était *simple, utile aux deux
côtés, et gratuit à respecter*. PERIMETER vise la même chose,
pour les gens.

## Contenu du projet

### Documentation ([`docs/README.md`](docs/README.md))

| Dossier / fichier | Quoi |
|---|---|
| [`docs/README.md`](docs/README.md) | Index central de toute la documentation (specs, guides, vision, outreach) |
| [`docs/specs/SPEC.md`](docs/specs/SPEC.md) | Spec PERIMETER-1 : transports, drapeaux, signature HMAC-SHA-256, limites |
| [`docs/specs/SPEC-V2.md`](docs/specs/SPEC-V2.md) | Spec PERIMETER-2 : annonce BLE exacte (10 octets), Ed25519 en option, rotation des clés, reçu v2 et signature du lieu (§5.1) |
| [`docs/specs/SPEC-GATT.md`](docs/specs/SPEC-GATT.md) | Lecture GATT du signal complet : service et caractéristiques, charge de 770 octets max (JSON ≤ 768), flux en 7 étapes, délai de session 5 s |
| [`docs/specs/SPEC-OPENXR.md`](docs/specs/SPEC-OPENXR.md) | Brouillon de mapping PERIMETER × OpenXR (EN, KhronosGroup/OpenXR-Docs #216 — discussion, aucun accord fabricant) |
| [`docs/specs/SPEC-WASM.md`](docs/specs/SPEC-WASM.md) | Interface binaire WebAssembly (`perimeter-wasm` v0.7) : ABI mémoire linéaire brute sans `wasm-bindgen`, 11 exports, bac à sable déterministe sans horloge ambiante |
| [`docs/specs/SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md) | Couche de transparence cryptographique sans PII (v0.7) : `ReceiptChain`, arbre de Merkle SHA-256, engagements de présence salés + nullifiers 15 min, `VenueAuditBundle` |
| [`docs/specs/GLASSES.md`](docs/specs/GLASSES.md) | Spec lunettes connectées : ce que Ray-Ban Meta, Vision Pro, Android XR devraient faire — aucun accord, aucun partenariat inventé |
| [`docs/specs/EUDI.md`](docs/specs/EUDI.md) | Note de design : comment l'EUDI Wallet pourrait porter le signal un jour — non intégré |
| [`docs/guides/PLACE.md`](docs/guides/PLACE.md) | Guide pour un lieu qui respecte PERIMETER (`.well-known/perimeter` du lieu, panneau, reçus signés et clé publique) |
| [`docs/guides/PILOT.md`](docs/guides/PILOT.md) | Kit pilote 1 jour pour le premier lieu : panneau, fiche de comptage, formulaire d'avis — page imprimable `apps/site/pilot.html` |
| [`docs/guides/VERIFY.md`](docs/guides/VERIFY.md) | Vérifier un reçu : 5 contrôles + 6e contrôle (signature du lieu), ce que ça prouve et ne prouve pas |
| [`docs/guides/TEST-PHONE.md`](docs/guides/TEST-PHONE.md) | Protocole de test de la démo PWA sur vrai téléphone + 3 personnes extérieures |
| [`docs/guides/STORE.md`](docs/guides/STORE.md) | Checklist boutiques (App Store / Play Store / Microsoft Store) — rien publié |
| [`docs/guides/VIDEO-60S.md`](docs/guides/VIDEO-60S.md) | Script et storyboard de la vidéo 60 secondes (à tourner ; voir aussi [`video/README.md`](video/README.md)) |
| [`docs/vision/ROADMAP.md`](docs/vision/ROADMAP.md) | Feuille de route vers la v1.0 : 6 éléments de preuve terrain, statut honnête, ordre de travail |
| [`docs/vision/DECISION-SEMANTIQUE.md`](docs/vision/DECISION-SEMANTIQUE.md) | **Décision du 2026-12-14 : sémantique v1 = mode scène** (signal entendu ⇒ tous les visages détectés floutés, aucune identité retenue) ; protection par personne = feuille de route v2+, jamais promesse v1 |
| [`docs/vision/VISION.md`](docs/vision/VISION.md) | Vision à 10 ans, 7 lignes rouges, métrique nord (voir aussi [`ANALYSIS.md`](docs/vision/ANALYSIS.md), [`VERSIONS.md`](docs/vision/VERSIONS.md), [`PLAN-LONG-TERME.md`](docs/vision/PLAN-LONG-TERME.md)) |
| [`docs/vision/PLAN.md`](docs/vision/PLAN.md) | Feuille de route solo de 8 semaines et historique des itérations |
| [`docs/vision/PROJECT.md`](docs/vision/PROJECT.md) | Suivi du projet : statut, étapes, décisions |
| [`docs/outreach/PRESS.md`](docs/outreach/PRESS.md) | Kit presse FR + EN (aucune couverture inventée) |
| [`docs/outreach/OUTREACH.md`](docs/outreach/OUTREACH.md) | Approche des premiers lieux + sélection préparée à Paris ([`PARIS.md`](docs/outreach/PARIS.md)) et contacts mondiaux ([`CONTACTS-MONDE.md`](docs/outreach/CONTACTS-MONDE.md)) |

### Code, applications & gouvernance

| Dossier / fichier | Quoi |
|---|---|
| [`crates/perimeter-core/`](crates/perimeter-core/) | Crate Rust de référence **v0.7.0** (parseur JSON strict RFC 8259, HMAC-SHA-256, Ed25519 réel `verify_strict` + zéroïsation derrière `--features ed25519`, `KeyRing` & rotation, `ReceiptChain` + preuves Merkle $O(\log N)$, engagements de présence salés + nullifiers 15 min + `VenueAuditBundle`, session GATT sans-I/O & découpage ATT MTU, moteur de politique OpenXR, vecteurs d'or, CLI complète dont `mesh-sim` et `commitment-sim` ; contrat UniFFI canonique dans `crates/perimeter-uniffi/src/perimeter.udl`, enrichi `[Throws]`) |
| [`crates/perimeter-wasm/`](crates/perimeter-wasm/) | Module WebAssembly **v0.7.0** (`wasm32-unknown-unknown`, zéro `wasm-bindgen`, ABI mémoire linéaire brute `(ptr << 32) \| len` UTF-8 JSON) : exécute le vrai cœur Rust + Ed25519 en navigateur, Node.js et Edge ([`SPEC-WASM.md`](docs/specs/SPEC-WASM.md)) |
| [`sdk-web/`](sdk-web/) | SDK Web **v0.7.0** pour caméras : `honour.js` zéro-dépendance (UMD) + modules ESM & définitions TypeScript (parse, BLE, GATT, Ed25519, rédaction, Web Bluetooth, vérification, Merkle & engagements de présence) & parité Rust/JS épinglée par vecteurs d'or (script CI `check_parity.mjs` à resynchroniser, voir `docs/BUILD-AND-TEST.md`) |
| [`apps/demo/`](apps/demo/) | Démo PWA deux téléphones : floutage en direct **simulé** (mode caméra réelle locale optionnel + FaceDetector si supporté), vérificateur de reçu local, icônes PWA et Service Worker |
| [`apps/site/`](apps/site/) | Site vitrine statique FR / EN (`index.html`), **Laboratoire Spatial 3D AR** ([`spatial.html`](apps/site/spatial.html)), Simulateur de terrain interactif, page lieu (`place.html`), kit pilote imprimable (`pilot.html`) avec QR SVG hors-ligne |
| [`apps-native/`](apps-native/) | Apps natives iOS / Android / macOS / Windows + design system (`DESIGN.md`) + pont UniFFI (`BRIDGE.md`) — modules BLE câblés, non testés sur matériel physique |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | CI GitHub Actions (5 jobs parallèles) : Workspace Rust (`fmt`, `clippy`, `test` avec/sans `ed25519`, smoke tests CLI), WebAssembly (`perimeter-wasm`), SDK Web, parité Rust ↔ JS, vérifications specs / liens / Web |
| [`SECURITY.md`](SECURITY.md) | Modèle de menaces v0.7.0 (incluant bac à sable WASM et zéroïsation du sel d'engagement), durcissements appliqués, risques ouverts, signalement (aucun audit externe) |
| [`PRIVACY.md`](PRIVACY.md) | Politique de confidentialité : signal diffusé et limites, en toute honnêteté (FR + EN) |
| [`CHANGELOG.md`](CHANGELOG.md) | Historique complet des versions v0.1.0 → v0.7.0 |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Comment contribuer : tests Rust / WASM / Web, CI, spec, style, code de conduite |
| [`.well-known/perimeter`](.well-known/perimeter) | Fixture historique de test pour la CLI `verify` (signal de personne d'exemple, `allow` non authentifié donc jamais honoré) — **pas** un manifeste de lieu : `.well-known/perimeter` est réservé aux lieux (SPEC.md §6.2) et les parseurs de référence rejettent un document `.well-known` contenant un `subject` |

## Démarrer en 2 minutes

```sh
# Tests et CLI Rust (workspace v0.7.0, depuis la racine du dépôt)
cargo test --workspace
cargo test --workspace --features ed25519     # Ed25519 réel (verify_strict, rotation, reçus signés)
cargo run -p perimeter-core -- example        # signal d'exemple signé et vérifié
cargo run -p perimeter-core -- exchange       # échange complet simulé (personne → BLE → GATT → reçu)
cargo run -p perimeter-core -- audit          # auto-audit sécurité & durcissements locaux
cargo run -p perimeter-core -- vectors        # vecteurs d'or inter-langages (Rust ↔ WASM ↔ SDK Web)
cargo run -p perimeter-core -- gatt-sim       # simulation session GATT sans-I/O & découpage ATT MTU
cargo run -p perimeter-core -- openxr-sim     # simulation moteur de politique OpenXR (passthrough)
cargo run -p perimeter-core -- chain-sim      # simulation chaîne de reçus & preuve d'inclusion Merkle
cargo run -p perimeter-core -- mesh-sim       # simulation maillage multi-caméras & VenueAuditBundle
cargo run -p perimeter-core -- commitment-sim # simulation engagement de présence salé & nullifier 15 min
cargo run -p perimeter-core -- verify "$(cat .well-known/perimeter)" --now 1798761600
cargo run -p perimeter-core -- verify-receipt '<receipt-json>' '<signal-json>'
cargo run -p perimeter-core --features ed25519 -- place-keygen-from-seed <seed-hex-64>
cargo run -p perimeter-core --features ed25519 -- place-sign-receipt '<receipt-json>' <place-secret-hex-64>

# Compilation & test WebAssembly (perimeter-wasm v0.7.0)
rustup target add wasm32-unknown-unknown
cargo build -p perimeter-wasm --target wasm32-unknown-unknown --release --features ed25519
cp target/wasm32-unknown-unknown/release/perimeter_wasm.wasm crates/perimeter-wasm/pkg/perimeter_wasm.wasm
node crates/perimeter-wasm/tests/wasm_smoke.mjs

# Tests SDK Web (caméras)
node sdk-web/honour.test.js                   # tests UMD zéro-dépendance
node --test sdk-web/test/sdk.test.mjs         # suite ESM / BLE / GATT / rédaction / Ed25519 / transparence

# Démo & Site + Spatial 3D AR Lab (navigateur, sans installation)
python3 -m http.server 8000  # depuis la racine du dépôt, ouvrir /apps/demo/
# ouvrir http://localhost:8000
python3 -m http.server 8001 --directory apps/site
# ouvrir http://localhost:8001 et http://localhost:8001/spatial.html
```

## Statut

**En cours — v0.7.0 construite (2026-12-08).** Ajout du moteur
WebAssembly pur Rust sans `wasm-bindgen` (`crates/perimeter-wasm`,
cible `wasm32-unknown-unknown` avec Ed25519 réel `verify_strict` en
navigateur / Node.js / Edge), de la couche de transparence
cryptographique sans PII (engagements de présence salés
`PERIMETER-COMMIT-V1\0`, nullifiers d'époque 15 min
`PERIMETER-NULLIFIER-V1\0`, `VenueAuditBundle`, simulations CLI
`mesh-sim` et `commitment-sim`), du **Laboratoire Spatial 3D AR**
(`apps/site/spatial.html`), des spécifications [`SPEC-WASM.md`](docs/specs/SPEC-WASM.md)
et [`SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md), et du
pipeline CI GitHub Actions à **5 jobs parallèles** (correctif
`verify --now 1798761600`, job dédié `wasm`, et parité Rust ↔ JS
étendue aux vecteurs de transparence).

La ville choisie pour les premiers lieux est **Paris**
([`docs/outreach/PARIS.md`](docs/outreach/PARIS.md)), des lieux et organisations ont été contactés depuis (2026-12-07 →
2026-12-14), mais **aucun lieu n'a encore accepté**, **la vidéo 60 secondes réelle n'est pas
encore tournée**, et **aucun test BLE/GATT sur deux téléphones réels
n'a encore été exécuté** (voir [`docs/vision/ROADMAP.md`](docs/vision/ROADMAP.md)).

**Adoption : zéro.** Aucun lieu, aucun fabricant, aucun runtime
n'honore PERIMETER aujourd'hui ; aucun pilote n'a été réalisé.

**Réel vs simulé en v0.7.0 :**

- **Réel (testé en local et en CI) :** parseur JSON RFC 8259 /
  validation stricte, HMAC-SHA-256, format BLE (10 octets), Ed25519
  réel (`verify_strict`, clés zéroïsées derrière `--features ed25519`),
  rotation de clés (`KeyRing`), reçu v2 + signature du lieu +
  vérification (5/6 contrôles), chaîne de reçus `ReceiptChain` +
  preuves d'inclusion Merkle $O(\log N)$, engagements de présence
  salés + nullifiers 15 min + `VenueAuditBundle`, module WebAssembly
  `perimeter-wasm` compilé en `wasm32-unknown-unknown` avec Ed25519
  réel exécuté sous Node.js et navigateur, format GATT + machine à
  états `GattSession` sans-I/O + découpage ATT MTU, moteur de politique
  OpenXR en Rust, vecteurs d'or et parité Rust ↔ SDK Web (`sdk-web`),
  détection de visage `FaceDetector` quand le navigateur la propose
  (locale, sans modèle téléchargé), `perimeter.udl` canonique
  (`crates/perimeter-uniffi/src/`) validé par `uniffi`, liaisons
  Swift/Kotlin générées mais non compilées côté natif.
- **Simulé / câblé non testé sur matériel physique :** Laboratoire
  Spatial 3D AR (`apps/site/spatial.html` : rendu 3D navigateur avec
  primitives protocole/WASM réelles, sans lunettes AR/XR physiques),
  diffusion BLE et lecture GATT sur iOS / Android / macOS / Windows
  (code natif câblé ; Android : annonce BLE branchée, 117 vérifications
  JVM vertes, aucun APK ; iOS / macOS / Windows jamais compilés ici ;
  aucun test sur de vrais téléphones / lunettes ; WebAssembly n'accorde aucun accès BLE périphérique),
  mode caméra réelle de la démo Web (cadre entier flouté quand
  `FaceDetector` est absent), simulations CLI (`exchange`, `gatt-sim`,
  `openxr-sim`, `chain-sim`, `mesh-sim`, `commitment-sim`, sans radio).
- **Pas encore réalisé / hors v0.7.0 :** tests BLE/GATT entre deux
  appareils physiques, premier lieu pilote réel à Paris, compilation native des liaisons
  UniFFI générées le 2026-12-14 (23 fonctions, Swift/Kotlin non compilées ;
  XCFramework / `.so` à produire, voir
  [`apps-native/BRIDGE.md`](apps-native/BRIDGE.md)), soumissions aux
  boutiques ([`docs/guides/STORE.md`](docs/guides/STORE.md)),
  intégration EUDI Wallet (note de design seulement,
  [`docs/specs/EUDI.md`](docs/specs/EUDI.md)), audit de sécurité
  externe indépendant.

Projet unique d'Amadou, développeur solo (Rust + TypeScript).
Licence : Apache-2.0.
