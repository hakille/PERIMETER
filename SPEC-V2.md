# PERIMETER-2 — Spécification (v0.2, brouillon)

**Version :** PERIMETER-2 (v0.2, 2026-12-07)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Auteur :** Amadou, développeur solo. Licence : Apache-2.0.
**Base :** PERIMETER-1 (`SPEC.md`). Ce document ne remplace pas
PERIMETER-1 : il ajoute ce qui manquait pour une vraie diffusion
radio (BLE), une signature vérifiable par un tiers (Ed25519) et
un reçu vérifiable (reçu v2). Un signal PERIMETER-1 reste valide ;
un signal PERIMETER-2 est un signal PERIMETER-1 + les champs §4.

**Principe inchangé :** petit, lisible par une personne, gratuit
à respecter, local d'abord, aucune donnée faciale, aucune base
centrale. PERIMETER-2 ne crée pas un droit — c'est un signal
technique (voir SPEC.md §8, qui reste applicable en entier).

---

## 1. Ce qui change par rapport à PERIMETER-1

| Sujet | PERIMETER-1 (v0.1) | PERIMETER-2 (v0.2) |
|---|---|---|
| Diffusion BLE | « annonce courte », non spécifiée | Format exact §2, 10 octets, UUID de service §2.1 |
| Signature | HMAC-SHA-256, secret d'appareil | Ed25519 en option (§4) ; HMAC reste accepté, affiché « vérifiable par l'appareil seulement » |
| Reçu | `cameras_seen / honoured / stored` | Reçu v2 (§5) : horodatage, `place_id`, hash du signal, signature optionnelle de la caméra — toujours sans donnée faciale |
| Identifiant éphémère | « change régulièrement » | Rotation toutes les 15 minutes + à chaque activation (§2.4) |
| Clés | secret unique, jamais tourné | Rotation des clés Ed25519 tous les 30 jours (§4.3) |

Rien d'autre ne change : les 4 drapeaux, `allow`, `expires_at`,
la règle d'or (« en cas de doute, le drapeau le plus protecteur
gagne ») et les limites de SPEC.md §8 sont identiques.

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
| 1 | `flags` | u8, masque de bits | bit 0 = `no-face`, bit 1 = `no-voice`, bit 2 = `no-identify`, bit 3 = `no-retain`. Bits 4–7 réservés, doivent valoir 0. Un bit réservé à 1 = annonce ignorée. |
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
`expires_at` passé, charge utile ≠ 10 octets.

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

### 2.4 Rotation de l'identifiant éphémère

- `ephemeral_id` : 4 octets aléatoires (générateur aléatoire
  de l'OS, jamais un compteur, jamais dérivé d'un identifiant
  stable).
- **Rotation toutes les 15 minutes**, et à chaque fois que
  PERIMETER est activé / désactivé, et à chaque changement de
  drapeaux.
- Conséquence honnête : deux annonces à 16 minutes d'intervalle
  ne sont pas reliables entre elles — c'est le but. Une caméra
  qui voit deux `ephemeral_id` différents doit les traiter
  comme deux personnes différentes, et flouter les deux si
  leurs drapeaux le demandent.

### 2.5 Signal complet : annonce = indice, GATT / `.well-known` = preuve

Une signature Ed25519 fait 64 octets : elle ne tient **pas**
dans une annonce BLE de 31 octets. Donc :

- **L'annonce (10 octets) est un indice non signé.** Une caméra
  qui la reçoit applique la règle d'or : en cas de doute, elle
  floute. Flouter sur un indice non vérifié est sans danger
  (le pire cas est un flou inutile) — l'inverse ne l'est pas.
- **Le signal complet signé** est récupérable par la caméra
  par l'un de ces deux moyens, au choix de l'émetteur :
  1. lecture GATT de la caractéristique du service PERIMETER
     (même UUID §2.1) : le JSON PERIMETER-2 complet (§4.2) ;
  2. fichier `.well-known/perimeter` (SPEC.md §6.2).
- **Un reçu signé (§5) exige le signal complet signé.** Un reçu
  basé sur la seule annonce porte `signature: null` et est
  affiché « non vérifiable ».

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

HMAC-SHA-256 (v0.1) prouve que le signal vient de l'appareil
qui détient le secret — mais personne d'autre ne peut le vérifier
sans le secret. Ed25519 (signature à clé publique) permet à
**n'importe quelle caméra** de vérifier le signal avec la seule
clé publique, sans secret partagé. C'est ce qu'il faut pour que
le signal soit vérifiable par un tiers, et pour brancher un jour
l'EUDI Wallet (§4.4).

En v0.2, Ed25519 est **optionnelle** : un signal sans signature
Ed25519 (HMAC ou non signé) reste valide, affiché « non
vérifiable par un tiers ». Rien ne casse la v0.1.

### 4.2 Format — champs JSON ajoutés

```json
{
  "version": "PERIMETER-1",
  "subject": "ephemeral-abc123",
  "flags": { "no-face": true, "no-voice": true, "no-identify": true, "no-retain": true },
  "allow": [],
  "expires_at": 1798765200,
  "issued_at": 1798761600,
  "signature": "b5a288ab…",
  "sig_alg": "ed25519",
  "public_key": "aabbcc… (64 caractères hex, 32 octets)",
  "signature_v2": "001122… (128 caractères hex, 64 octets)"
}
```

| Champ | Type | Obligatoire | Rôle |
|---|---|---|---|
| `sig_alg` | chaîne | non | `"ed25519"` ou `"hmac-sha256"`. Absent = `"hmac-sha256"` (compatibilité v0.1). Toute autre valeur = signal rejeté. |
| `public_key` | hex, 64 car. | si `sig_alg` = `"ed25519"` | Clé publique Ed25519 (32 octets). Jamais une identité : une clé tournante (§4.3), sans nom. |
| `signature_v2` | hex, 128 car. | si `sig_alg` = `"ed25519"` | Signature Ed25519 (64 octets) de la chaîne canonique v2 (§4.2). |

**Chaîne canonique v2** (c'est elle — et seulement elle — qui
est signée en Ed25519) :

```
PERIMETER-2|<subject>|<no-face 0/1>|<no-voice 0/1>|<no-identify 0/1>|<no-retain 0/1>|<expires_at>|<allow triés "scope:until" séparés par ",">|<public_key hex>
```

Elle reprend la canonique v0.1 (SPEC.md §3.2), avec le préfixe
`PERIMETER-2` et la clé publique en suffixe — pour qu'une
signature v2 ne soit jamais valable comme signature v0.1, et
inversement.

### 4.3 Rotation des clés

- Une clé Ed25519 vit **30 jours maximum**.
- **Deux clés actives au plus** : la courante et la précédente.
  L'ancienne clé est conservée **7 jours après rotation, pour
  vérification seulement**, puis effacée.
- La clé privée ne quitte **jamais** l'appareil : elle vit dans
  le trousseau de l'OS (Keychain iOS/macOS, Keystore Android,
  DPAPI Windows). Jamais dans un fichier, jamais dans le cloud,
  jamais dans un reçu.
- Une clé compromise se révoque en la tournant : l'ancienne
  clé cesse d'être acceptée après 7 jours. Il n'y a pas de
  liste de révocation centrale en v0.2 (hors scope, §7).

### 4.4 EUDI Wallet — note, pas une intégration

Le règlement (UE) 2024/1183 prévoit un portefeuille d'identité
numérique européen gratuit par État membre au plus tard le
24 décembre 2026. PERIMETER-2 **ne s'intègre pas** à l'EUDI
Wallet en v0.2 : il prévoit seulement que, le jour où une
personne choisit de présenter un attribut EUDI, la clé publique
Ed25519 du signal pourra être celle de son portefeuille, au lieu
d'une clé d'appareil. Aucune donnée d'identité n'entre dans le
signal : la clé reste un pseudonyme tournant (§4.3).
L'intégration réelle est un travail de v0.3, après retour des
régulateurs (voir `CONTACTS-MONDE.md`, vague 1).

### 4.5 État de l'implémentation — honnête

**v0.3 (2026-12-07) : la cryptographie Ed25519 est réelle.**
`perimeter-core` 0.3.0 utilise `ed25519-dalek` 2.x (pur Rust,
sans OpenSSL) derrière le feature flag `ed25519`
(**désactivé par défaut**) :

```sh
cargo test                  # 24 tests, zéro dépendance, refus explicite
cargo test --features ed25519  # 25 tests, signature + vérification réelles
```

Avec le flag, `sign_ed25519` / `verify_ed25519` signent et
vérifient vraiment la chaîne canonique v2 (tests : aller-retour,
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
(types 32/64 octets, canonique v2, refus explicite) et que la
v0.3 branche la dépendance auditée, au lieu de code maison.

- **Ne jamais** « simuler » une signature Ed25519 avec un
  HMAC ou un hash et l'appeler Ed25519. C'est la ligne rouge
  de cette spec.

## 5. Reçu v2

Le reçu v0.1 (`cameras_seen / honoured / stored`) reste valable.
Le reçu v2 ajoute ce qu'il faut pour le vérifier, sans ajouter
aucune donnée personnelle :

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

| Champ | Type | Rôle |
|---|---|---|
| `version` | `"PERIMETER-2"` | Format du reçu. |
| `cameras_seen / honoured / stored` | entiers | Comme en v0.1. `stored` doit être 0 quand `no-retain` est actif. |
| `timestamp` | entier Unix (s) | Quand le reçu a été émis. |
| `place_id` | chaîne opaque, optionnel | Identifiant du lieu **fourni par le lieu lui-même** (ex. `"cafe-lexemple"`). Jamais une position GPS, jamais une adresse. Absent = lieu non nommé. |
| `signal_hash` | hex SHA-256 | Hash de la chaîne canonique du signal : il prouve *quel* signal a été respecté, sans révéler le signal. Ne contient ni visage, ni nom. |
| `camera_signature` | hex Ed25519, optionnel | Signature du reçu par la caméra (même format §4.2). `null` = reçu non signé, affiché « non vérifiable ». |

Règles : le reçu est local, il n'est envoyé à personne sans
consentement explicite. Il ne contient **jamais** : visage,
photo, voix, nom, position, adresse MAC, `ephemeral_id`
(il est déjà tourné quand le reçu est lu).

### 5.1 Reçu signé par le lieu (v0.4)

En v0.4, un lieu peut signer ses reçus avec sa propre clé
Ed25519, et publier sa clé publique (voir `PLACE.md` §4).
Le visiteur vérifie alors que le reçu vient bien de ce lieu
— pas seulement qu'il parle du bon signal.

**Chaîne canonique signée par le lieu** (c'est elle — et
seulement elle — qui est signée) :

```
PERIMETER-2-RECEIPT|<cameras_seen>|<honoured>|<stored>|<timestamp>|<place_id ou "">|<signal_hash>
```

Exemple : `PERIMETER-2-RECEIPT|2|2|0|1798761600|cafe-lexemple|5ba013e1…`

| Élément | Règle |
|---|---|
| Clé du lieu | Paire Ed25519 générée par le lieu, clé secrète dans le trousseau de son système, jamais publiée, jamais dans un reçu. Rotation recommandée : 30 jours comme les clés de signal (§4.3). |
| Clé publique | Publiée sur la page du lieu (`place.html`) et dans son `.well-known/perimeter` (champ `place_public_key`, hex 64 car.). Sans clé publiée, le reçu signé n'est pas vérifiable — il est affiché « signature non vérifiable ». |
| `camera_signature` | Signature Ed25519 (hex 128 car., 64 octets) de la chaîne canonique ci-dessus. `null` = reçu non signé (toujours valable, vérifiable sur le hash seulement). |
| Vérification | `verify_receipt_v2_signed` (v0.4) : les 5 contrôles de `VERIFY.md` + `camera_signature_valid` (`Some(true)` = signature valide avec la clé du lieu, `Some(false)` = signature invalide, `None` = non signé ou crypto indisponible). CLI : `verify-receipt <reçu> <signal> <clé-publique-du-lieu>`. |

**Ce que la signature du lieu prouve — et ne prouve pas :**
elle prouve que le reçu vient du lieu qui publie cette clé
et n'a pas été modifié après signature. Elle ne prouve pas
qu'une caméra n'a pas menti : un lieu peut signer un reçu
faux. La signature rend le mensonge **attribuable** (la clé
est publique, le lieu est nommé) — elle ne l'empêche pas.
Voir `VERIFY.md` et `SECURITY.md`.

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

## 7. Hors scope en v0.2 (explicitement non fait)

- Révocation centralisée d'un signal ou d'une clé (pas de
  serveur, pas de liste) — la rotation (§4.3) et l'expiration
  courte (§2.4) sont les seules mitigations en v0.2.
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
- **v0.4 (2026-12-07)** : reçu signé par le lieu (§5.1,
  chaîne canonique `PERIMETER-2-RECEIPT|…`, clé publique du
  lieu publiée), lecture GATT du signal complet (voir
  `SPEC-GATT.md`), interface UniFFI (`perimeter.udl`).
