# PERIMETER — « Ne me capte pas », lisible par les machines

**Un `humans.txt` pour les gens.**

PERIMETER est une couche minuscule, ouverte et locale pour le monde
physique : une personne règle **une fois** « ne pas enregistrer mon
visage, ne pas m'identifier, ne pas me retenir, ne pas utiliser ma
voix », et toute caméra, lunette ou robot qui respecte le protocole
la floute, ne la stocke pas, ne l'identifie pas — en direct, sur
l'appareil, et lui donne un reçu.

> **En 10 secondes :** tu lèves ton téléphone vers une amie qui a
> activé PERIMETER — son visage est flouté en direct, avant même
> la photo. Elle le désactive — il réapparaît. Aucun compte,
> aucun cloud, aucune photo envoyée.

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

1. **Tu règles une fois.** Sur ton téléphone, dans ton
   portefeuille d'identité européen (EUDI Wallet), ou sur un
   badge BLE à ~2 € : les 4 drapeaux `no-face`, `no-voice`,
   `no-identify`, `no-retain`, plus des exceptions avec
   expiration (`allow: doctor, 1 h`).
2. **Ton téléphone diffuse.** En Bluetooth Low Energy, via un
   fichier `https://.well-known/perimeter`, ou en QR/NFC.
   Le signal ne contient ni nom, ni photo, ni empreinte faciale —
   juste un identifiant éphémère et pseudonyme.
3. **La caméra respecte, en direct.** Elle floute ton visage
   dans son viseur, supprime les images, refuse la reconnaissance
   faciale sur toi — sur l'appareil, sans rien envoyer.
4. **Tu reçois un reçu.** « 2 caméras vues, 2 ont respecté,
   0 stockée. »

La spec complète : [`SPEC.md`](SPEC.md) (PERIMETER-1, 3 pages).

## Ce que PERIMETER n'est PAS

- **Pas une app à ouvrir.** C'est un protocole + une bibliothèque,
  comme `robots.txt` ou le DNS : invisible après adoption.
- **Pas un assistant.** Il ne répond pas, ne décide pas, n'agit
  pas pour toi.
- **Pas un vérificateur de vérité.** Il ne dit pas si une image
  est vraie ou fausse.
- **Pas une base de données de visages.** Aucun visage n'est
  uploadé, l'appariement est local et éphémère, et il n'y a
  aucun serveur central en v0.1.
- **Pas un droit légal.** C'est un **signal technique** : une
  demande, pas un droit opposable aux caméras de sécurité /
  CCTV. Le statut juridique d'une diffusion « ne me capte pas »
  sous le RGPD n'est pas établi — un avis juridique sera
  nécessaire avant toute affirmation en ce sens (voir SPEC.md §8).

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

| Dossier / fichier | Quoi |
|---|---|
| [`SPEC.md`](SPEC.md) | Spec PERIMETER-1 : transports, drapeaux, signature, limites |
| [`SPEC-V2.md`](SPEC-V2.md) | Spec PERIMETER-2 (v0.2–v0.4) : format BLE exact (10 octets), Ed25519 en option, reçu v2 — v0.3 : crypto Ed25519 réelle (`ed25519-dalek`, feature flag) ; v0.4 : reçu signé par le lieu (§5.1) |
| [`SPEC-GATT.md`](SPEC-GATT.md) | Lecture GATT du signal complet (v0.4) : service et caractéristiques, charge de 512 octets max, flux en 7 étapes, délai de session 5 s |
| [`crates/perimeter-core/`](crates/perimeter-core/) | Crate Rust de référence (parse, signature HMAC-SHA-256, Ed25519 réel derrière le flag, BLE, GATT, reçus signés par le lieu, vérification de reçu, floutage) — 32 tests (34 avec `--features ed25519`) ; interface UniFFI `src/perimeter.udl` (définition seulement, v0.4) ; échange complet simulé `tests/e2e_exchange.rs` + CLI `perimeter exchange` (v0.5) |
| [`sdk-web/`](sdk-web/) | SDK Web pour caméras (v0.5) : `honour.js` zéro-dépendance (parse, expiration, décision de floutage, reçu, vérification — SHA-256 pur JS), 19 tests Node (`honour.test.js`), page de test navigateur (`honour.test.html`) |
| [`PILOT.md`](PILOT.md) | Kit pilote 1 jour pour le premier lieu (v0.5) : panneau, fiche de comptage, formulaire d'avis — page imprimable `apps/site/pilot.html` |
| [`GLASSES.md`](GLASSES.md) | Spec lunettes connectées (v0.5) : ce que Ray-Ban Meta, Vision Pro, Android XR devraient faire — aucun accord, aucun partenariat inventé |
| [`ROADMAP.md`](ROADMAP.md) | Feuille de route vers la v1.0 (v0.5) : 6 éléments, statut honnête par élément, ordre de travail |
| [`VERIFY.md`](VERIFY.md) | Vérifier un reçu : ce que ça prouve et ne prouve pas (CLI + démo Web, local) — v0.4 : 6e contrôle, signature du lieu |
| [`PLACE.md`](PLACE.md) | Guide pour un lieu qui respecte PERIMETER (`.well-known`, panneau, reçus) — v0.4 : signer ses reçus et publier sa clé publique |
| [`SECURITY.md`](SECURITY.md) | Modèle de menaces, mitigations, risques ouverts, signalement de vulnérabilité (aucun audit externe) |
| [`CHANGELOG.md`](CHANGELOG.md) | Historique des versions v0.1 → v0.4 (2026-12-07) |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Comment contribuer : tests, spec, style, code de conduite |
| [`EUDI.md`](EUDI.md) | Note de design : comment l'EUDI Wallet pourrait porter le signal un jour — non intégré |
| [`PRESS.md`](PRESS.md) | Kit presse FR + EN (aucune couverture inventée) |
| [`apps/demo/`](apps/demo/) | Démo PWA deux téléphones : floutage en direct **simulé**, avec reçu — v0.2 : mode caméra réelle optionnel (local, cadre entier flouté) ; v0.3 : détection de visage FaceDetector quand le navigateur la propose (locale, repli cadre entier) + vérificateur de reçu local |
| [`apps-native/`](apps-native/) | Apps natives iOS / Android / macOS / Windows + design system — v0.2 : modules BLE câblés (non testés sur appareil réel) ; v0.3 : design du pont Rust UniFFI/XCFramework (`BRIDGE.md`) ; v0.4 : interface UniFFI écrite (`perimeter.udl`, liaisons non générées) |
| [`apps/site/`](apps/site/) | Page d'accueil statique, en français + page lieu (`place.html`) — v0.4 : bascule de langue FR / EN sur la page d'accueil, sans ressource externe |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | CI : `cargo test` + vérification des exemples de spec |
| [`PRIVACY.md`](PRIVACY.md) | Politique de confidentialité : aucune donnée collectée (FR + EN) |
| [`STORE.md`](STORE.md) | Checklist boutiques (App Store / Play Store / Microsoft Store) — rien publié |
| [`PLAN.md`](PLAN.md) | Feuille de route solo de 8 semaines |
| [`PROJECT.md`](PROJECT.md) | Suivi du projet : statut, étapes, décisions |
| [`.well-known/perimeter`](.well-known/perimeter) | Exemple de fichier `.well-known/perimeter` |

## Démarrer en 2 minutes

```sh
# Tests Rust
cd crates/perimeter-core
cargo test
cargo test --features ed25519   # Ed25519 réel (34 tests)
cargo run -- example
cargo run -- exchange            # échange complet simulé (v0.5)
cargo run -- verify-receipt '<receipt-json>' '<signal-json>'
cargo run --features ed25519 -- place-keygen-from-seed <seed-hex-64>
cargo run --features ed25519 -- place-sign-receipt '<receipt-json>' <place-secret-hex-64>

# Tests SDK Web (caméras)
cd ../../sdk-web
node honour.test.js              # 19 tests, aucun framework

# Démo (navigateur, sans installation)
cd ../../apps/demo
python3 -m http.server 8000
# ouvrir http://localhost:8000

# Site
cd ../site
python3 -m http.server 8001
# ouvrir http://localhost:8001
```

## Statut

**En cours — v0.5 construite (2026-12-07).** SDK Web pour caméras
(`sdk-web/honour.js`, zéro dépendance, 19 tests, hash vérifié
contre la crate Rust), échange complet simulé de bout en bout
(`tests/e2e_exchange.rs` + CLI `perimeter exchange` — personne
→ BLE → GATT → floutage → reçu signé par le lieu → vérification),
kit pilote 1 jour (`PILOT.md` + page imprimable `pilot.html`),
spec lunettes connectées (`GLASSES.md`, aucun accord inventé),
feuille de route vers la v1.0 (`ROADMAP.md`, 6 éléments, aucun
coché). Cœur Rust 0.5.0 : 32 tests verts (34 avec le flag
Ed25519). Il reste la vidéo de 60 secondes et le premier lieu
qui respecte PERIMETER (voir [`PLAN.md`](PLAN.md)) — et le test
du BLE, du GATT et des apps sur de vrais appareils, jamais fait
ici.

**Réel vs simulé en v0.5 :** réel — parse/validation, HMAC,
format BLE (10 octets, testé), Ed25519 (signature +
vérification réelles avec le flag, 34 tests), reçu v2 et sa
vérification (CLI + démo, 5 contrôles), reçu signé par le
lieu (signature + vérification réelles avec le flag, CLI
`place-keygen` / `place-sign-receipt` / `verify-receipt`
vérifiées de bout en bout), format GATT (encode/decode
testés), détection de visage FaceDetector quand le
navigateur la propose (locale, sans modèle téléchargé),
SDK Web (SHA-256 pur JS testé, hash identique à la crate
Rust), échange complet simulé (test d'intégration + CLI,
vérifiés dans les deux sens) ;
**simulé / câblé non testé** — diffusion BLE sur
iOS/Android/macOS/Windows, lecture GATT entre deux
appareils réels, caméra réelle de la démo (cadre entier
flouté, FaceDetector indisponible sur la plupart des
navigateurs), échange de bout en bout (simulé, sans radio) ;
**pas encore implémenté** — le pont Rust
mobile (interface UniFFI écrite, liaisons non générées,
`BRIDGE.md`), l'intégration EUDI Wallet (note de design
seulement, `EUDI.md`).

Projet unique d'Amadou, développeur solo (Rust + TypeScript).
Licence : Apache-2.0.
