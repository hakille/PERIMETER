# Vérifier un reçu PERIMETER (v0.4)

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

Un reçu PERIMETER **déclare**, drapeau par drapeau : « j'ai vu
ton signal, voici ce que j'ai honoré et ce que je n'ai pas
honoré, je déclare n'avoir rien stocké » (graduation par
drapeau, SPEC-V2.md §5). La
correspondance et, si signé, l'origine de cette déclaration se
vérifient en local (CLI Rust ou démo Web). Le reçu ne prouve
pas l'honnêteté. **Sémantique v1 (décision du coordinateur, 2026-12-14) : protection par présence / mode scène.** Un signal présent déclenche la protection de toute la scène — cadre entier masqué, tous les visages masqués, ou capture suspendue — sans identifier qui a émis. La protection ciblée par personne (ne flouter que l'émetteur parmi d'autres) est une feuille de route v2+, jamais une promesse v1. Aucun fabricant ni lieu n'a encore adopté PERIMETER.

Un lieu peut **signer** ses reçus avec sa clé Ed25519
(voir SPEC-V2.md §5.1) : la vérification contrôle alors un
dernier point — que le reçu vient bien de ce lieu, statuts par
drapeau compris. Un reçu non signé reste vérifiable sur les
contrôles déclaratifs, mais une exemption `allow` déclarée n'y
est jamais vérifiée.

## Ce que la vérification contrôle (6 contrôles + 1 optionnel)

| # | Contrôle | Ce que ça veut dire |
|---|---|---|
| 1 | **Hash du signal** | Le `signal_hash` du reçu égale le SHA-256 de la chaîne canonique du signal fourni. Le reçu parle bien de *ce* signal, pas d'un autre. |
| 2 | **Signal valide au moment du reçu** | Le signal n'était pas expiré et ses champs étaient corrects à l'horodatage du reçu. |
| 3 | **Stockage déclaré nul** | `stored == 0` (déclaré, pas prouvé). |
| 4 | **Respect déclaré pour toutes les caméras vues** | `honoured == cameras_seen` (déclaré). |
| 5 | **Reçu non daté dans le futur** | `timestamp <= maintenant`. |
| 6 | **Drapeaux gradués honorés** | `flags_honoured` est cohérent avec les drapeaux demandés par le signal (`not-requested` ⟺ non demandé) et chaque drapeau demandé est déclaré `honoured`, ou `exempted` avec exemption vérifiée (reçu signé par la clé du lieu + `allow` authentifié nommant cette clé, `no-face`/`no-voice` seulement). Un seul drapeau `not-honoured` refuse le verdict, et le vérificateur le nomme — `no-retain` distinctement. |

Verdict **« REÇU VÉRIFIÉ »** seulement si les 6 contrôles passent.

| 7 | **Signature du lieu** (optionnel) | La `camera_signature` du reçu est valide avec la clé publique Ed25519 publiée par le lieu. `Some(true)` = le reçu vient bien de ce lieu et n'a pas été modifié après signature. `Some(false)` = signature invalide. `None` = reçu non signé, ou clé non fournie, ou Ed25519 non disponible dans cette build — la signature n'a pas été vérifiée (elle n'est pas déclarée invalide pour autant). |

Verdict **« REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU »** seulement
si les 6 contrôles passent **et** le contrôle 7 vaut
`Some(true)` (`fully_verified_with_signature()` en Rust).

## Ce que ça prouve — et ce que ça ne prouve PAS

**Ça prouve :**

- le reçu correspond bien au signal que tu as émis (contrôle 1) ;
- le signal était valide quand le reçu a été émis (contrôle 2) ;
- le lieu *affirme* n'avoir rien stocké et avoir respecté chaque drapeau demandé, nommément (contrôles 3–4 et 6) ; un drapeau déclaré non honoré est visible, pas noyé dans un « protégé » global.

**Ça ne prouve PAS :**

- **qu'une caméra n'a pas menti dans son reçu.** Un reçu est une
  affirmation vérifiable, pas une preuve physique. Si une caméra
  stocke en douce et écrit `stored: 0`, la vérification ne peut
  pas le détecter. C'est pour ça que PERIMETER mise sur des lieux
  qui s'engagent publiquement (voir `PLACE.md`) et sur du code
  ouvert et auditable — pas sur la cryptographie seule.
- **qu'aucune autre caméra n'a enregistré.** Le reçu ne couvre
  que les caméras *vues* (celles qui se sont signalées). Une
  caméra cachée ou non conforme n'apparaît dans aucun reçu.
- **qui tu es.** Le reçu ne contient ni nom, ni visage, ni
  coordonnées GPS, ni adresse MAC, ni `ephemeral_id` ; mais
  `place_id` + horodatage peuvent révéler une présence.
- **que le signal était signé par toi.** La vérification du
  hash ne vérifie pas la signature Ed25519 du signal : pour ça,
  voir `Signal::verify_ed25519_signal` (v0.3, feature `ed25519`).
- **qu'une caméra n'a pas menti, même avec un reçu signé.**
  La signature du lieu (v0.4) prouve l'origine du reçu, pas
  son honnêteté : un lieu peut signer un reçu faux. La
  signature rend le mensonge attribuable — la clé du lieu
  est publique, le lieu est nommé — elle ne l'empêche pas.
  Voir `SECURITY.md` §2–3.

## Avec la CLI Rust

```sh
cd crates/perimeter-core
# Exemple : reçu + signal d'exemple (timestamps 2027, fictifs)
cargo run -- verify-receipt '<receipt-json>' '<signal-json>'
# Code de sortie 0 = vérifié, 1 = non vérifié, 2 = usage invalide.

# v0.4 — avec la clé publique du lieu (hex 64 car.) : vérifie
# aussi la signature du reçu (contrôle 7) et les exemptions déclarées.
cargo run --features ed25519 -- verify-receipt '<receipt-json>' '<signal-json>' '<place-public-key-hex>'
# Verdict « REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU » + code 0 seulement
# si les 6 contrôles passent et la signature est valide.

# v0.4 — générer une clé de lieu, signer un reçu (démo, feature ed25519) :
cargo run --features ed25519 -- place-keygen-from-seed <seed-hex-64>
cargo run --features ed25519 -- place-sign-receipt '<receipt-json>' <place-secret-hex-64>
# La clé secrète affichée est pour la démo : en production, elle
# vit dans le trousseau du système du lieu, jamais dans un terminal.
```

Un reçu gradué ressemble à ceci :

```json
{
  "version": "PERIMETER-3",
  "pairing": "scene",
  "cameras_seen": 2,
  "honoured": 2,
  "stored": 0,
  "flags_honoured": {
    "no-face": "honoured",
    "no-voice": "honoured",
    "no-identify": "honoured",
    "no-retain": "honoured"
  },
  "timestamp": 1798761600,
  "place_id": "cafe-lexemple",
  "signal_hash": "9f86d081… (SHA-256 hex, domaine + canonique v3 du signal)",
  "camera_signature": null,
  "clock": "untrusted",
  "place_key": "unverified"
}
```

Le `signal_hash` est
`SHA-256("PERIMETER-3-SIGNAL-HASH\0" ‖ canonique v3 du signal)`
(SPEC-V2.md §5) — calculé par `signal_hash()` dans
`perimeter-core`, ou par `cargo run -- example` pour un signal
d'exemple. Un reçu `PERIMETER-2` sans `flags_honoured` est
rejeté : la graduation n'est pas optionnelle.

## Dans la démo Web

`apps/demo/` contient une section « Vérifier un reçu » :
colle un reçu JSON et un signal JSON, la vérification se fait
dans ton navigateur. Les contrôles s'affichent un par un,
avec le verdict — correspondance/origine, pas honnêteté.

## Pour un lieu : comment émettre un bon reçu

1. Émettre le reçu **au moment** où la personne est captée,
   avec l'horodatage réel (jamais dans le futur).
2. Mettre `stored: 0` seulement si vraiment rien n'a été
   retenu — sinon, dire la vérité (`stored: 1` et le reçu
   ne sera pas « vérifié », c'est le but). Même règle par
   drapeau : `flags_honoured` dit la vérité drapeau par
   drapeau, y compris `not-honoured` (non-honneur déclaré,
   ex. sécurité ou information) et `exempted` seulement avec
   un `allow` authentifié pour ta clé, `no-face`/`no-voice`
   uniquement — jamais pour `no-identify` ni `no-retain`.
3. `place_id` : ton identifiant opaque, fourni par toi
   (ex. `"cafe-lexemple"`), pas de coordonnées GPS ; avec
   l'horodatage, il peut révéler une présence.
4. Ne jamais mettre dans un reçu : visage, photo, voix, nom,
   coordonnées GPS, adresse MAC, `ephemeral_id`.
