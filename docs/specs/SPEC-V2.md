# PERIMETER-2 — Spécification (v0.2, brouillon)

**Version :** PERIMETER-2 (v0.2, 2026-12-07)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Auteur :** Amadou, développeur solo. Licence : Apache-2.0.
**Base :** PERIMETER-1 (`SPEC.md`). Ce document ne remplace pas
PERIMETER-1 : il ajoute ce qui manquait pour une vraie diffusion
radio (BLE), une signature vérifiable par un tiers (Ed25519) et
un reçu vérifiable (reçu gradué par drapeau, §5). Un signal PERIMETER-1 reste valide ;
un signal PERIMETER-2 est un signal PERIMETER-1 + les champs §4.

**Principe inchangé :** petit, lisible par une personne,
licence du protocole gratuite (mise en œuvre à la charge de
l'adoptant), local d'abord, aucune donnée faciale dans le
signal, aucune base centrale. **Sémantique v1 (décision du coordinateur, 2026-12-14) : protection par présence / mode scène.** Un signal présent déclenche la protection de toute la scène — cadre entier masqué, tous les visages masqués, ou capture suspendue — sans identifier qui a émis. La protection ciblée par personne (ne flouter que l'émetteur parmi d'autres) est une feuille de route v2+, jamais une promesse v1. Aucun fabricant ni lieu n'a encore adopté PERIMETER. PERIMETER-2 ne crée pas un droit — c'est un signal
technique (voir SPEC.md §8, qui reste applicable en entier).

---

## 1. Ce qui change par rapport à PERIMETER-1

| Sujet | PERIMETER-1 (v0.1) | PERIMETER-2 (v0.2) |
|---|---|---|
| Diffusion BLE | « annonce courte », non spécifiée | Format exact §2, 10 octets, UUID de service §2.1 |
| Signature | HMAC-SHA-256, secret d'appareil | Ed25519 en option (§4) ; HMAC reste accepté, affiché « vérifiable par l'appareil seulement » |
| Reçu | `cameras_seen / honoured / stored` | Reçu gradué (§5, version de fil `PERIMETER-3` depuis le 2026-12-14) : horodatage, `place_id`, hash du signal, statut de chaque drapeau (`flags_honoured`), signature optionnelle de la caméra — toujours sans donnée faciale |
| Identifiant éphémère | « change régulièrement » | Rotation unifiée toutes les 15 minutes : MAC, `ephemeral_id`, `subject` 128 bits, clé présentée (§2.4) |
| Clés | secret unique, jamais tourné | Clé maîtresse 30 jours jamais présentée ; clé de fenêtre 15 minutes présentée (§4.3) |

Le durcissement du 2026-12-14 resserre en outre, dans les deux
versions : mode scène (SPEC.md §7.1), `issued_at` obligatoire,
durée ≤ 1 h, canonique v3 seule signée (§4.2), `allow`
authentifié par empreinte de clé du lieu (SPEC.md §5),
`.well-known` réservé aux lieux, parse JSON strict. Les
signatures antérieures au durcissement sont invalides (rupture
assumée avant tout pilote, §6). Le même jour, la **graduation
par drapeau** (doctrine anti-abus §3.3) fait passer le reçu en
version de fil `PERIMETER-3` et sa forme canonique signée en
**v4** (§5–§5.1) : le signal, lui, reste `PERIMETER-1` /
canonique v3 — les numéros de version du signal, du reçu et des
formes canoniques sont des axes distincts.

## 2. Diffusion BLE — format exact

### 2.1 UUID de service (provisoire)

```
50455249-4D45-5445-5200-000000000001
```

Les 9 premiers octets sont l'ASCII de `PERIMETER` (`50 45 52 49
4D 45 54 45 52`). C'est un UUID **provisoire, choisi pour la v0.2** :
il n'est pas attribué par le Bluetooth SIG. Avant toute
standardisation, il faudra soit demander un UUID 16 bits au SIG,
soit le faire valider dans le cadre W3C / IETF (voir
`CONTACTS-MONDE.md`). Aucune app ne doit traiter cet UUID comme
définitif ou officiel.

Même UUID pour l'annonce (advertising) et pour le service GATT
qui expose le signal complet (§2.5).

### 2.2 Charge utile de l'annonce (10 octets, ordre fixe)

L'annonce BLE tient dans la limite de 31 octets d'une annonce
classique : 10 octets de charge utile + UUID de service + en-têtes.
Aucun nom, aucune photo, aucune empreinte dans l'annonce.

| Octets | Champ | Format | Rôle |
|---|---|---|---|
| 0 | `version` | u8 | Doit valoir `0x02`. Toute autre valeur = annonce ignorée. |
| 1 | `flags` | u8, masque de bits | bit 0 = `no-face`, bit 1 = `no-voice`, bit 2 = `no-identify`, bit 3 = `no-retain`. Bits 4–7 réservés, doivent valoir 0. Un bit réservé à 1 = annonce rejetée par les parseurs de référence (limite assumée : une annonce future inconnue ne déclenche pas de floutage de prudence en v1 ; voir SPEC.md §4 pour la règle d'or sur les drapeaux JSON). |
| 2–5 | `expires_at` | u32, petit-boutiste (LE) | Fin de validité du signal, secondes Unix. Après, ignoré. Valide jusqu'en 2106 (u32). |
| 6–9 | `ephemeral_id` | u32, petit-boutiste (LE) | Identifiant éphémère aléatoire (§2.4). Sert à corréler l'annonce et le signal complet, jamais à suivre une personne. |

Exemple (les 4 drapeaux, expire le 2027-01-01 01:00:00 UTC =
`1798765200` = `0x6B36FA90`, `ephemeral_id` = `0x12345678`) :

```
02 0F 90 FA 36 6B 78 56 34 12
```

Implémentation de référence : `BleAdvertisement::encode` /
`BleAdvertisement::decode` dans `perimeter-core` (v0.2).
Le décodage rejette : version ≠ `0x02`, bit réservé à 1,
charge utile ≠ 10 octets ; une annonce expirée est ignorée par
la politique. `expires_at > 2^32−1` est rejeté à l'encodage,
jamais tronqué ni saturé en silence.

### 2.3 Portée et puissance

- **Portée visée : quelques mètres.** C'est voulu : on ne signale
  que les capteurs proches. Puissance d'émission suggérée :
  **−12 dBm** (faible), intervalle d'annonce **200–500 ms**,
  jamais en continu à pleine puissance.
- La caméra scanne en arrière-plan à faible rythme ; elle ne
  conserve un `ephemeral_id` vu que le temps de la session,
  puis l'oublie. **Aucun journal d'`ephemeral_id` conservé,
  aucune corrélation entre deux rotations.**
- L'adresse MAC est celle, aléatoire et tournante, fournie par
  l'OS (iOS / Android la tournent déjà). PERIMETER n'utilise
  jamais une adresse MAC statique comme identifiant.

### 2.4 Rotation unifiée des identifiants présentés (15 minutes)

**Tout ce qu'un capteur peut observer tourne ensemble, toutes
les 15 minutes** (fenêtre alignée sur l'horloge Unix, époque =
`floor(now / 900)`), et à chaque activation/désactivation et
changement de drapeaux (nonce de session incrémenté) :

- l'adresse MAC BLE aléatoire fournie par l'OS ;
- `ephemeral_id` (32 bits) ;
- `subject` : `ephemeral-` + 128 bits hex ;
- la clé publique Ed25519 **présentée** (clé de fenêtre, §4.3).

Dérivation de référence (HKDF-SHA-256, graine maîtresse d'appareil
jamais présentée ; sels séparés par domaine, info = époque BE ‖
nonce BE) : `subject`, `ephemeral_id` et graine de clé de fenêtre
sont dérivés de la même époque et du même nonce, donc stables
dans la fenêtre et non reliables entre fenêtres sans la graine.
`expires_at` est arrondi à la **fin de la fenêtre courante** :
aucun identifiant présenté ne survit à sa fenêtre.

- Un capteur ne conserve ni `ephemeral_id`, ni `subject`, ni clé
  présentée au-delà de la session, et ne journalise pas les
  annonces : un journal d'annonces est un journal de présence.
- Conséquence honnête : deux fenêtres ne sont pas reliables par
  les identifiants seuls. Restent reliables par le contexte
  (lieu, heure, trajectoire) — limite assumée de tout protocole
  radio de présence. Émettre annonce « quelqu'un refuse » à
  portée radio ; c'est le principe du protocole.
- En v1 (mode scène), la présence d'un signal protège toute la
  scène, sans traiter les émetteurs un par un (SPEC.md §7.1).

### 2.5 Signal complet : annonce = indice de prudence, GATT = signal

Une signature Ed25519 fait 64 octets : elle ne tient **pas**
dans une annonce BLE de 31 octets. Donc :

- **L'annonce (10 octets) est un indice non signé.** Une caméra
  qui la reçoit applique la règle d'or : elle protège la scène
  (mode scène, SPEC.md §7.1). Protéger sur un indice non vérifié
  est sans danger (le pire cas est un flou inutile) — l'inverse
  ne l'est pas. Faux signaux : un tiers peut diffuser de fausses
  annonces pour faire flouter une scène ; c'est un déni de
  service visuel assumé (SPEC.md §8.3), borné par la portée
  radio, pas corrigeable sans identifier les émetteurs.
- **Le signal complet** de la fenêtre courante se lit par GATT
  sur l'appareil de la personne (SPEC-GATT.md), au choix de
  l'émetteur. **Jamais via `.well-known`** : ce fichier est
  réservé aux lieux (SPEC.md §6.2) ; une personne ne publie pas
  son signal à une URL stable.
- **Un reçu signé (§5) exige le signal complet.** Un reçu basé
  sur la seule annonce porte `signature: null` et est affiché
  « non vérifiable ».

## 3. Ce qui reste hors BLE

- Pas de connexion BLE persistante, pas d'appairage, pas de
  BLE « connecté » en v0.2 : annonce + lecture GATT ponctuelle
  seulement. L'appairage créerait un lien traçable — exclu.
- Pas de diffusion en continu quand PERIMETER est désactivé :
  radio arrêtée, rien n'est émis.
- Pas de géolocalisation dans le signal : ni GPS, ni nom de
  lieu, ni SSID Wi-Fi.

## 4. Signature Ed25519 (optionnelle en v0.2)

### 4.1 Pourquoi Ed25519, pourquoi en option

HMAC-SHA-256 (v0.1) est un mécanisme d'intégrité de
démonstration : il ne prouve pas l'origine à une caméra tierce,
qui ne peut vérifier sans partager le secret (ce qui détruirait
la preuve). Ed25519 (signature à clé publique) permet à
**n'importe quelle caméra** de vérifier le signal avec la seule
clé publique, sans secret partagé. C'est ce qu'il faut pour que
le signal soit vérifiable par un tiers. L'EUDI Wallet n'est pas
intégré (§4.4) : piste future de garde de clé seulement.

En v0.2, Ed25519 est **optionnelle** : un signal sans signature
Ed25519 (HMAC ou non signé) reste valide, affiché « non
vérifiable par un tiers ». Rien ne casse la v0.1.

### 4.2 Format — champs JSON ajoutés

```json
{
  "version": "PERIMETER-1",
  "subject": "ephemeral-b4add7b7adfe70b07b22657c9f61cab1",
  "flags": { "no-face": true, "no-voice": true, "no-identify": true, "no-retain": true },
  "allow": [],
  "issued_at": 1798761600,
  "expires_at": 1798765200,
  "signature": null,
  "sig_alg": "ed25519",
  "public_key": "a44742fa… (64 caractères hex, 32 octets, clé de fenêtre)",
  "signature_v2": "001122… (128 caractères hex, 64 octets)"
}
```

| Champ | Type | Obligatoire | Rôle |
|---|---|---|---|
| `sig_alg` | chaîne | non | `"ed25519"` ou `"hmac-sha256"`. Absent = HMAC ou non signé. Toute autre valeur = signal rejeté. |
| `public_key` | hex, 64 car. | si `sig_alg` = `"ed25519"` | Clé publique de **fenêtre** (32 octets, §4.3). Jamais une identité, jamais la clé maîtresse. Présente sans `sig_alg="ed25519"` = signal invalide (anti-downgrade). |
| `signature_v2` | hex, 128 car. | si `sig_alg` = `"ed25519"` | Signature Ed25519 (64 octets) de la forme canonique v3 ci-dessous. Présente sans `sig_alg="ed25519"` = signal invalide. |

**Forme canonique v3** (c'est elle — et seulement elle — qui est
signée, en Ed25519 comme en HMAC, depuis le durcissement du
2026-12-14) : encodage binaire sans ambiguïté.

```
"PERIMETER-3\0"
|| len32be(version) || version
|| len32be(subject) || subject
|| flags_bitmask                 (1 octet : bit0 no-face, bit1 no-voice,
||                               bit2 no-identify, bit3 no-retain)
|| u64be(issued_at) || u64be(expires_at)
|| len32be(alg) || alg           ("ed25519" | "hmac-sha256" | "none")
|| presence_octet(public_key)    (0 absent ; 1 + 32 octets si présente)
|| u32be(nombre d'allow)
|| pour chaque allow triée par (scope, until, place_key_hash) :
     len32be(scope) || scope || u64be(until)
     || presence_octet(place_key_hash)  (0 absent ; 1 + len32be + hex)
```

Domaines séparés (`PERIMETER-3\0` signal,
`PERIMETER-4-RECEIPT\0` reçu §5.1,
`PERIMETER-3-SIGNAL-HASH\0` hash §5), longueurs préfixées :
aucune collision par séparateur, `issued_at` lié, tri des
`allow` total et spécifié, algorithme et clé présentée liés
(anti-downgrade). Les anciennes chaînes texte
(`PERIMETER-1|…`, `PERIMETER-2|…`) sont héritées : plus jamais
signées ni vérifiées ; les signatures antérieures au
durcissement sont invalides (§6).

Une signature de fenêtre **auto-signée** prouve seulement la
continuité du pseudonyme dans la fenêtre (le même émetteur
qu'au début de la fenêtre), rien d'autre : ni identité, ni
droit, ni présence physique prouvée. Un signal non signé reste
accepté en mode scène ; le niveau de preuve doit être affiché,
jamais masqué.

### 4.3 Clés : maîtresse jamais présentée, fenêtre présentée

- **Clé maîtresse d'appareil** (graine HKDF) : vit **30 jours
  maximum**, ne quitte jamais l'appareil (trousseau de l'OS :
  Keychain iOS/macOS, Keystore Android, DPAPI Windows), jamais
  dans un fichier, jamais dans le cloud, jamais dans un reçu —
  et **jamais présentée à un capteur**. Sa rotation (30 jours,
  grâce de vérification 7 jours pour les reçus anciens) ne
  concerne que l'appareil.
- **Clé de fenêtre présentée** : dérivée de la graine maîtresse
  par HKDF (sel `PERIMETER-3-WINDOW-KEY`, info époque ‖ nonce,
  §2.4), vit **15 minutes**, tourne avec `subject` et
  `ephemeral_id`, puis est détruite. C'est la seule clé qu'un
  capteur voit ; elle n'est reliée ni à la maîtresse ni à la
  fenêtre suivante sans la graine.
- Une clé compromise se révoque en la tournant et en arrêtant
  d'émettre (§7) : il n'y a pas de liste de révocation centrale,
  par design. La fenêtre présentée expire d'elle-même en
  ≤ 15 minutes.

### 4.4 EUDI Wallet — note, pas une intégration

Le règlement (UE) 2024/1183 prévoit au moins un portefeuille
par État membre au plus tard le 24 décembre 2026, et des
obligations d'acceptation limitées à certaines catégories de
parties utilisatrices, à la demande volontaire de
l'utilisateur. PERIMETER **ne s'intègre pas** à l'EUDI Wallet :
aucun code ne parle à un portefeuille, aucun attribut
d'identité n'entre dans le signal, aucun portefeuille ne
diffuse un signal « ne me capte pas ». Piste future seulement :
confier au portefeuille la garde de la graine maîtresse, sans
révéler d'identité aux capteurs — réponses techniques et
institutionnelles encore inexistantes (voir `EUDI.md`). Un mode
EUDI qui présenterait une identité ou un attribut serait un
**mode séparé et identifiant**, hors sémantique v1 : il ne doit
jamais être confondu avec le signal pseudonyme de fenêtre.

### 4.5 État de l'implémentation — honnête

**v0.3 (2026-12-07) : la cryptographie Ed25519 est réelle.**
`perimeter-core` 0.3.0 utilise `ed25519-dalek` 2.x (pur Rust,
sans OpenSSL) derrière le feature flag `ed25519`
(**désactivé par défaut**) :

```sh
cargo test --workspace      # suite complète de référence
```

Avec le flag, `sign_ed25519` / `verify_ed25519` signent et
vérifient vraiment la forme canonique v3 (tests : aller-retour,
signal modifié rejeté, mauvaise clé rejetée, signature modifiée
rejetée — graine de test fixe, déterministe). La clé secrète
(32 octets) est fournie par l'appelant (`Ed25519SecretKey`) :
sur un vrai appareil, elle vient du générateur aléatoire de
l'OS et vit dans le trousseau — jamais dans un fichier, jamais
dans un reçu. Sans le flag, les mêmes fonctions refusent
explicitement avec `Error::Ed25519NotAvailable` — jamais de
fausse signature.

**v0.2 : le format était réel et testé, la cryptographie ne
l'était pas encore.** Une vraie implémentation Ed25519 en pur
Rust sans dépendance demanderait d'écrire Curve25519 + SHA-512
+ l'algorithme de signature — plusieurs centaines de lignes de
cryptographie à risque, qu'il ne faut pas écrire soi-même.
C'est pour ça que la v0.2 fournissait l'interface complète
(types 32/64 octets, canonique, refus explicite) et que la
v0.3 branche la dépendance auditée, au lieu de code maison.

- **Ne jamais** « simuler » une signature Ed25519 avec un
  HMAC ou un hash et l'appeler Ed25519. C'est la ligne rouge
  de cette spec.

## 5. Reçu gradué par drapeau (`PERIMETER-3`)

Le reçu v0.1 (`cameras_seen / honoured / stored`, compteurs
déclarés par l'émetteur) et le reçu `PERIMETER-2` (horodatage,
`place_id`, hash du signal, signature optionnelle) déclaraient un
respect **global**. La doctrine anti-abus
(`../vision/abus/04-DOCTRINE-ANTI-ABUS.md` §3.3) exige mieux :
les drapeaux n'ont pas le même statut — `no-face` est un flou
**réversible**, `no-retain` est **destructeur de preuve
potentielle**, `no-identify` est **absolu**, `no-voice` suspend
l'audio de la scène — donc le reçu déclare, **drapeau par
drapeau**, ce qui a été honoré ou non. Un booléen global
« protégé » est non conforme : un capteur qui floute mais
retient, ou qui ne retient rien mais identifie, ne doit pas
pouvoir se déclarer simplement « respecté ».

Depuis le 2026-12-14, le reçu porte donc la version de fil
**`PERIMETER-3`** et un champ obligatoire `flags_honoured`.
Attention : `place_id` + horodatage peuvent révéler une
présence ; ils restent locaux et ne doivent pas être publiés en
série :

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
    "no-retain": "not-honoured"
  },
  "timestamp": 1798761600,
  "place_id": "cafe-lexemple",
  "signal_hash": "9f86d081… (SHA-256 hex, domaine + canonique v3 du signal)",
  "camera_signature": null,
  "clock": "untrusted",
  "place_key": "unverified"
}
```

| Champ | Type | Rôle |
|---|---|---|
| `version` | `"PERIMETER-3"` | Format du reçu gradué. Toute autre version — dont l'ancien `"PERIMETER-2"` sans graduation — est rejetée par les parseurs à jour (rupture pré-pilote, §6). |
| `pairing` | `"scene"` | Sémantique v1 (SPEC.md §7.1). Absent = `"scene"` ; toute autre valeur, dont `"person"`, est rejetée. |
| `cameras_seen` | entier | Nombre de caméras/capteurs de la scène que l'émetteur du reçu déclare avoir comptés. Déclaré, pas mesuré par un tiers. |
| `honoured` | entier | Parmi eux, combien déclarent avoir appliqué **tous** les drapeaux demandés (ou une exemption `allow` authentifiée, §5). Compteur global conservé pour compatibilité de lecture ; il ne remplace jamais `flags_honoured`. |
| `stored` | entier | Images/sons déclarés stockés de la scène protégée. Doit être 0 quand `no-retain` est demandé et déclaré honoré ; la vérification de référence exige `stored = 0` pour un verdict « ok », quel que soit le drapeau (comportement historique conservé, jamais assoupli par la graduation). |
| `flags_honoured` | objet, **obligatoire** | Statut déclaré de **chacun des 4 drapeaux**, exactement ces 4 clés, aucune autre (§5). Absent, incomplet, clé inconnue ou statut inconnu = reçu rejeté au parse, jamais interprété. |
| `timestamp` | entier Unix (s) | Quand le reçu a été émis ; vérifié dans `[issued_at, expires_at]` du signal (tolérance ±120 s, SPEC.md §3.1). |
| `place_id` | jeton fermé, optionnel | Identifiant du lieu **fourni par le lieu lui-même** (ex. `"cafe-lexemple"`), jeu `^[a-z0-9][a-z0-9-]{0,63}$`. Pas de coordonnées GPS ; avec l'horodatage, peut révéler une présence. Absent = lieu non nommé. |
| `signal_hash` | hex SHA-256 | `SHA-256("PERIMETER-3-SIGNAL-HASH\0" ‖ canonique v3 du signal présenté)`. Prouve la correspondance reçu↔signal, pas le respect effectif. Le `subject` de fenêtre (128 bits) rend l'oracle par force brute impraticable ; reste un **enregistrement de présence** : ne pas journaliser, ne pas publier brut (SPEC-TRANSPARENCY.md). Limite assumée : pas de nonce secret ajouté en v1. |
| `camera_signature` | hex Ed25519, optionnel | Signature du reçu par la caméra/le lieu sur la canonique v4 (§5.1). `null` = reçu non signé, affiché « non vérifiable ». |
| `clock` | `"trusted"` / `"untrusted"` | Déclaration d'horloge du capteur (I-17). Absent/`null` (reçu ancien) = `"untrusted"`, jamais silencieusement `"trusted"` ; toute autre valeur est rejetée. Liée dans la canonique v4. |
| `place_key` | `"verified"` / `"unverified"` | Déclaration de vérification de la clé du lieu (I-17). Absent/`null` = `"unverified"` ; toute autre valeur est rejetée. Liée dans la canonique v4. |

Le JSON complet d'un reçu gradué signé tient dans les bornes
existantes : ≤ 768 octets (`MAX_RECEIPT_JSON_BYTES`), donc dans
le framing GATT de 770 octets en-tête compris (SPEC-GATT.md).

### Statuts par drapeau — sémantique normative

Chaque drapeau reçoit exactement un statut, relatif au signal
lié par `signal_hash` (après règle d'or SPEC.md §4 : un drapeau
inconnu actif du signal vaut demande `no-retain`) :

| Statut | Sens | Drapeaux concernés |
|---|---|---|
| `"honoured"` | Le capteur déclare avoir appliqué ce drapeau à toute la scène (toutes les caméras comptées dans `cameras_seen`) pendant la fenêtre du reçu. | les 4 |
| `"not-honoured"` | Le drapeau était demandé et le capteur déclare ne **pas** l'avoir appliqué — non-honneur déclaré (sécurité, information, limite technique…) ou échec. La transparence est le mécanisme : le non-honneur légitime se déclare, il ne se cache pas (doctrine §3.4). Un reçu peut être une déclaration valide et attribuable tout en déclarant `"not-honoured"` ; il n'est alors jamais affiché « ok / respecté ». | les 4 |
| `"not-requested"` | Le drapeau n'était pas demandé par le signal lié. Ni honneur ni violation : le statut ne doit jamais gonfler un reçu en « honoré » pour un drapeau que personne n'a demandé. | les 4 |
| `"exempted"` | Le drapeau était demandé mais levé par une exception `allow` **authentifiée** du signal pour ce lieu (SPEC.md §5). Distinct de `"not-honoured"` : ce n'est pas un refus du capteur, c'est le consentement borné de l'émetteur. | `no-face` et `no-voice` **uniquement** — `"exempted"` sur `no-identify` ou `no-retain` est rejeté au parse : ces deux drapeaux ne sont jamais levés, par personne. |

Cohérence vérifiée contre le signal lié (un reçu incohérent
n'est jamais « ok », même signé — la signature attribue alors
une déclaration fausse) :

1. `"not-requested"` ⟺ drapeau non demandé ; `"honoured"`,
   `"not-honoured"` et `"exempted"` exigent un drapeau demandé.
   Cacher une demande en `"not-requested"` ou revendiquer un
   honneur non demandé rend le reçu incohérent.
2. `"exempted"` n'est compté comme respecté que si l'exemption
   est **vérifiée** : reçu signé par la clé du lieu
   (`camera_signature` valide, preuve de possession), signal
   portant une signature Ed25519 de fenêtre vérifiée et une
   entrée `allow` dont `place_key_hash` est l'empreinte de
   cette même clé avec `until ≥ timestamp` du reçu. Le `scope`
   n'est **pas** recopié dans le reçu (il peut révéler un
   contexte, ex. santé) : la vérification est sans scope, elle
   lie l'exemption à la clé, pas au mot. Sans clé du lieu ou
   sans signature, `"exempted"` reste une déclaration non
   vérifiée : affichée comme telle, jamais comptée « ok »
   (même logique anti-`allow`-forgé que SPEC.md §5).
3. `no-retain: "honoured"` avec `stored > 0` est contradictoire
   et jamais « ok ». Symétriquement, déclarer
   `no-retain: "not-honoured"` ne dispense pas de dire la
   vérité sur `stored`.
4. Verdict « ok » de la vérification de référence : les
   contrôles historiques (hash, fenêtre, `stored = 0`,
   `honoured = cameras_seen > 0`, horodatage non futur,
   signature présente valide) **plus** cohérence ci-dessus
   **plus** chaque drapeau demandé `"honoured"` ou
   `"exempted"`-vérifié. Un seul drapeau `"not-honoured"` —
   y compris si les trois autres sont honorés — suffit à
   refuser le verdict « ok », et le vérificateur nomme le(s)
   drapeau(x) en cause, `no-retain` distinctement (c'est lui
   qui détruit ou préserve la preuve).

Scène multi-signaux : le reçu reste lié à **un** signal par
`signal_hash` ; ses statuts sont relatifs à ce signal. Un lieu
qui honore l'union de plusieurs signaux émet un reçu par signal
lié, ou déclare les statuts de l'union dans chaque reçu en
gardant la cohérence du point 1 pour le signal lié — un drapeau
appliqué pour la scène mais non demandé par le signal lié se
déclare `"not-requested"` dans ce reçu-là, pas `"honoured"`.

Règles inchangées : le reçu est local. Il ne contient pas :
visage, photo, voix, nom, coordonnées GPS, adresse MAC,
`ephemeral_id`, ni identité d'émetteur — la graduation ne crée
aucune donnée par personne et n'identifie jamais qui a émis.
Le reçu déclare ; la signature attribue la déclaration : c'est
une **affirmation attribuable, pas la preuve qu'aucune autre
caméra n'a enregistré**. Aucun reçu ne prouve qu'une caméra
cachée ou malhonnête n'a rien stocké. Un contrôle `ok` exige
qu'une signature présente soit valide : signature invalide =
reçu rejeté, jamais « ok quand même ».

### 5.1 Reçu signé par le lieu

Un lieu peut signer ses reçus avec sa propre clé Ed25519, et
publier sa clé publique (voir `PLACE.md` §4). Le visiteur
vérifie alors que le reçu vient bien de ce lieu — pas seulement
qu'il parle du bon signal.

**Forme canonique v4 du reçu gradué** (c'est elle — et
seulement elle — qui est signée depuis la graduation du
2026-12-14) :

```
"PERIMETER-4-RECEIPT\0" || "scene" || 0x00
|| u32be(cameras_seen) || u32be(honoured) || u32be(stored)
|| u64be(timestamp)
|| presence_octet(place_id)   (0 absent ; 1 + len32be + place_id)
|| len32be(signal_hash) || signal_hash   (hex minuscule)
|| len32be(clock) || clock               ("trusted"|"untrusted")
|| len32be(place_key) || place_key       ("verified"|"unverified")
|| statut(no-face) || statut(no-voice)
|| statut(no-identify) || statut(no-retain)
     (1 octet chacun, ordre fixe :
      0 = not-requested, 1 = honoured,
      2 = not-honoured, 3 = exempted)
```

Retourner un statut après signature — par exemple
`no-retain: not-honoured` en `honoured`, ou `untrusted` en
`trusted` — invalide la signature du lieu et l'entrée de
chaîne d'audit. La chaîne Merkle de transparence hache cette
même forme v4 (SPEC-TRANSPARENCY.md). Les formes antérieures
(chaîne `PERIMETER-2-RECEIPT|…`, canonique v3
`PERIMETER-3-RECEIPT\0` sans statuts) sont héritées : plus
jamais signées ni vérifiées — accepter l'ancienne forme
permettrait de retirer la graduation d'un reçu signé et de le
faire vérifier quand même.

| Élément | Règle |
|---|---|
| Clé du lieu | Paire Ed25519 générée par le lieu, clé secrète dans le trousseau de son système, jamais publiée, jamais dans un reçu. Rotation recommandée : 30 jours, grâce de vérification 7 jours. Limite assumée (I-19) : la distribution/rotation de cette clé n'est pas résolue au-delà du manifeste `.well-known` ; une clé de lieu compromise ou usurpée rend les `allow` et reçus attribuables à l'usurpateur jusqu'à rotation publiée. |
| Clé publique | Publiée sur la page du lieu (`place.html`) et dans son `.well-known/perimeter` (champ `place_public_key`, hex 64 car.). Sans clé publiée, le reçu signé n'est pas vérifiable — il est affiché « signature non vérifiable ». |
| `camera_signature` | Signature Ed25519 (hex 128 car., 64 octets) de la forme canonique v4 ci-dessus. `null` = reçu non signé (toujours valable comme déclaration, vérifiable sur le hash et les statuts déclarés seulement ; une exemption déclarée n'y est jamais vérifiée, §5). C'est aussi la preuve de possession du secret derrière `place_key_hash` (SPEC.md §5). |
| Vérification | `verify_receipt_v2_signed` : les contrôles de `VERIFY.md` (dont cohérence et honneur par drapeau, §5) + `camera_signature_valid` (`Some(true)` = signature valide avec la clé du lieu, `Some(false)` = signature invalide, `None` = non signé ou crypto indisponible) + `exemptions_verified` (même logique à trois états). CLI : `verify-receipt <reçu> <signal> <clé-publique-du-lieu>`. Le nom `ReceiptV2`/`verify_receipt_v2*` du code est historique ; le format de fil est `PERIMETER-3`. |

**Ce que la signature du lieu prouve — et ne prouve pas :**
elle prouve que le reçu vient du lieu qui publie cette clé
et n'a pas été modifié après signature, statuts par drapeau
compris. Elle ne prouve pas qu'une caméra n'a pas menti : un
lieu peut signer un reçu faux. La signature rend le mensonge
**attribuable** (la clé est publique, le lieu est nommé) — elle
ne l'empêche pas. Voir `VERIFY.md` et `SECURITY.md`.

## 6. Compatibilité

- Un émetteur v0.2 parle à une caméra v0.1 : la caméra ignore
  les champs inconnus (`sig_alg`, `public_key`, `signature_v2`)
  et respecte les 4 drapeaux — c'est le comportement PERIMETER-1.
- Une caméra v0.2 reçoit un signal v0.1 : elle le traite comme
  en v0.1 (HMAC ou non signé), reçu v1.
- L'annonce BLE v0.2 (`version 0x02`) est ignorée par une caméra
  qui ne connaît que la v0.1 : c'est acceptable en brouillon,
  et une raison de plus de ne pas figer l'UUID (§2.1) avant
  discussion avec les standardisateurs.
- **Rupture du durcissement 2026-12-14, assumée avant tout
  pilote :** les signatures (signal et reçu) émises sur les
  anciennes chaînes à séparateurs sont invalides ; seuls la
  canonique v3, `issued_at` obligatoire, la durée ≤ 1 h,
  l'`allow` authentifié et le mode scène font foi. Aucun
  déploiement réel n'existait à casser.
- **Rupture de la graduation par drapeau (2026-12-14), assumée
  avant tout pilote :** le reçu passe en version de fil
  `PERIMETER-3` avec `flags_honoured` obligatoire et canonique
  signée v4 (§5). Concrètement, ce qui casse : (1) un reçu
  `PERIMETER-2` sans graduation est **rejeté** par les parseurs
  à jour, pas lu comme « honoré » ; (2) les signatures de reçu
  émises sur la canonique v3 ne vérifient plus, et la forme v3
  n'est plus acceptée en vérification (anti-retrait de la
  graduation) ; (3) les empreintes de chaîne d'audit et racines
  Merkle calculées sur la canonique v3 changent ; (4) un
  vérificateur **antérieur** à la graduation ignore
  `flags_honoured` et peut afficher « ok » sur un reçu déclarant
  un drapeau non honoré — il ne doit plus être utilisé. Le
  signal (`PERIMETER-1`, canonique v3, annonce BLE) ne change
  pas. Aucun adoptant, aucun pilote : aucun reçu réel n'existait
  à casser.

## 7. Hors scope en v0.2 (explicitement non fait)

- Révocation centralisée : **tranché, il n'y en aura pas en
  v1** (pas de serveur, pas de liste — une liste serait une base
  de présence). Révoquer = arrêter d'émettre + laisser expirer :
  identifiants présentés ≤ 15 min, signal ≤ 1 h, exception
  bornée par le signal (SPEC.md §8.8).
- Intégration EUDI Wallet (§4.4) — note seulement.
- Reconnaissance faciale, détection de visage dans
  `perimeter-core` — toujours le travail de la caméra, jamais
  de la crate (SPEC.md §7).
- BLE « connecté » / appairage (§3).
- Toute affirmation juridique nouvelle — SPEC.md §8 inchangé.

## 8. Historique des versions

- **PERIMETER-1 (2026-12-07)** : 4 drapeaux, `allow`, BLE +
  `.well-known` + QR/NFC, HMAC-SHA-256, reçu v1.
- **PERIMETER-2 (2026-12-07, v0.2)** : format BLE exact (10
  octets, UUID provisoire, rotation 15 min), Ed25519 en option
  (format réel, crypto à venir via `ed25519-dalek`, feature
  flag), rotation des clés 30 jours, reçu v2 signé.
- **v0.4 (2026-12-07)** : reçu signé par le lieu (§5.1, clé
  publique du lieu publiée), lecture GATT du signal complet
  (voir `SPEC-GATT.md`), interface UniFFI (`perimeter.udl`).
- **Durcissement 2026-12-14** : mode scène, rotation unifiée
  15 min (§2.4), clé de fenêtre présentée / maîtresse jamais
  présentée (§4.3), canonique v3 seule signée (§4.2),
  `allow` authentifié, durée bornée, `.well-known` réservé aux
  lieux, révocation par expiration (§7).
- **Graduation par drapeau 2026-12-14** : reçu `PERIMETER-3`,
  `flags_honoured` obligatoire (statut par drapeau :
  honoré / non honoré / non demandé / exempté authentifié),
  canonique de reçu v4 seule signée (§5, §5.1), rupture des
  reçus et signatures antérieurs (§6).
