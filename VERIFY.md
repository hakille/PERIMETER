# Vérifier un reçu PERIMETER (v0.3)

Un reçu PERIMETER dit : « j'ai vu ton signal, je l'ai respecté,
je n'ai rien stocké ». N'importe qui peut le vérifier, en local,
sans envoyer de données nulle part — avec la CLI Rust, ou dans la
démo Web. Aucun compte, aucun serveur, aucune photo.

## Ce que la vérification contrôle (5 contrôles)

| # | Contrôle | Ce que ça veut dire |
|---|---|---|
| 1 | **Hash du signal** | Le `signal_hash` du reçu égale le SHA-256 de la chaîne canonique du signal fourni. Le reçu parle bien de *ce* signal, pas d'un autre. |
| 2 | **Signal valide au moment du reçu** | Le signal n'était pas expiré et ses champs étaient corrects à l'horodatage du reçu. |
| 3 | **Rien stocké** | `stored == 0`. |
| 4 | **Toutes les caméras vues ont respecté** | `honoured == cameras_seen`. |
| 5 | **Reçu non daté dans le futur** | `timestamp <= maintenant`. |

Verdict **« REÇU VÉRIFIÉ »** seulement si les 5 contrôles passent.

## Ce que ça prouve — et ce que ça ne prouve PAS

**Ça prouve :**

- le reçu correspond bien au signal que tu as émis (contrôle 1) ;
- le signal était valide quand le reçu a été émis (contrôle 2) ;
- le lieu *affirme* n'avoir rien stocké et avoir respecté (contrôles 3–4).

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
  position, ni adresse MAC, ni `ephemeral_id` : il ne prouve
  rien sur ton identité — c'est voulu.
- **que le signal était signé par toi.** La vérification du
  hash ne vérifie pas la signature Ed25519 du signal : pour ça,
  voir `Signal::verify_ed25519_signal` (v0.3, feature `ed25519`).
  La signature Ed25519 de la *caméra* (`camera_signature`)
  n'est pas vérifiée ici : le reçu ne contient pas la clé
  publique de la caméra. Un reçu signé par la caméra sera
  vérifiable quand les lieux publieront leur clé publique
  (voir `PLACE.md` §4).

## Avec la CLI Rust

```sh
cd crates/perimeter-core
# Exemple : reçu + signal d'exemple (timestamps 2027, fictifs)
cargo run -- verify-receipt '<receipt-json>' '<signal-json>'
# Code de sortie 0 = vérifié, 1 = non vérifié, 2 = usage invalide.
```

Un reçu v2 ressemble à ceci :

```json
{
  "version": "PERIMETER-2",
  "cameras_seen": 2,
  "honoured": 2,
  "stored": 0,
  "timestamp": 1798761600,
  "place_id": "cafe-lexemple",
  "signal_hash": "9f86d081… (SHA-256 hex de la chaîne canonique du signal)",
  "camera_signature": null
}
```

Le `signal_hash` est le SHA-256 hex de la chaîne canonique
v0.1 du signal (`PERIMETER-1|subject|no-face|no-voice|
no-identify|no-retain|expires_at|allow triés`) — calculé par
`signal_hash()` dans `perimeter-core`, ou par
`cargo run -- example` pour un signal d'exemple.

## Dans la démo Web

`apps/demo/` contient une section « Vérifier un reçu » :
colle un reçu JSON et un signal JSON, la vérification se fait
dans ton navigateur (SHA-256 via `crypto.subtle`, local
uniquement, rien n'est envoyé). Les 5 contrôles s'affichent
un par un, avec le verdict.

## Pour un lieu : comment émettre un bon reçu

1. Émettre le reçu **au moment** où la personne est captée,
   avec l'horodatage réel (jamais dans le futur).
2. Mettre `stored: 0` seulement si vraiment rien n'a été
   retenu — sinon, dire la vérité (`stored: 1` et le reçu
   ne sera pas « vérifié », c'est le but).
3. `place_id` : ton identifiant opaque, fourni par toi
   (ex. `"cafe-lexemple"`), jamais une position GPS.
4. Ne jamais mettre dans un reçu : visage, photo, voix, nom,
   position, adresse MAC, `ephemeral_id`.
