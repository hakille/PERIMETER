# PERIMETER — Lecture GATT du signal complet (v0.4, brouillon)

**Version :** PERIMETER-2 + GATT (v0.4, 2026-12-07)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Base :** SPEC-V2.md §2.5 (« annonce = indice, GATT /
`.well-known` = preuve »). Ce document précise la partie GATT
que SPEC-V2 laissait ouverte. Il ne remplace ni SPEC.md ni
SPEC-V2.md.

**Principe inchangé :** petit, local d'abord, aucune donnée
faciale, aucune base centrale, pas d'appairage. PERIMETER ne
crée pas un droit — c'est un signal technique (SPEC.md §8).

---

## 1. Pourquoi GATT, pourquoi maintenant

Une signature Ed25519 fait 64 octets : elle ne tient **pas**
dans une annonce BLE de 31 octets. L'annonce de 10 octets
(SPEC-V2 §2.2) est donc un indice non signé — suffisant pour
flouter par prudence, insuffisant pour un reçu signé.

La caméra qui veut **vérifier** le signal (et pas seulement
flouter) doit lire le signal complet signé. Deux moyens :
`.well-known/perimeter` (quand le lieu le publie) ou la
lecture GATT directe sur l'appareil de la personne. Ce
document spécifie le second.

**Ce que GATT n'est pas :** pas une connexion persistante,
pas un canal de discussion, pas un moyen de suivre quelqu'un.
Une lecture, puis déconnexion.

## 2. Service et caractéristiques

### 2.1 UUID

| Élément | UUID | Rôle |
|---|---|---|
| Service PERIMETER | `50455249-4D45-5445-5200-000000000001` | Même UUID que l'annonce (SPEC-V2 §2.1), provisoire, non attribué par le Bluetooth SIG |
| Caractéristique « signal » | `50455249-4D45-5445-5200-000000000002` | Signal complet signé, lecture seule |
| Caractéristique « reçu » | `50455249-4D45-5445-5200-000000000003` | Dernier reçu v2 du lieu, lecture seule |

Les trois UUID partagent le même préfixe (ASCII `PERIMETER`
+ `00`) ; seuls les 4 derniers chiffres changent (`0001` /
`0002` / `0003`). Comme l'UUID de service, ils sont
**provisoires** : à valider avant toute standardisation.

### 2.2 Format de la charge (les deux caractéristiques)

```
[0..2]  longueur du JSON, u16 petit-boutiste (LE)
[2..]   JSON UTF-8 (signal PERIMETER-2 ou reçu v2)
```

- **Taille maximale : 512 octets au total** (longueur + JSON).
  Un signal PERIMETER-2 complet (drapeaux, `allow`, clé
  publique, signature Ed25519) tient largement dedans
  (~350 octets). Au-delà : la charge est rejetée, la lecture
  échoue — jamais tronquée silencieusement.
- **Signal** : le JSON exact de `Signal::to_json` (SPEC-V2
  §4.2), avec `sig_alg: "ed25519"`, `public_key` et
  `signature_v2`. La caméra vérifie la signature avec
  `verify_ed25519_signal` avant de faire confiance au
  signal — sinon, elle le traite comme un signal v0.1
  (floutage par prudence, reçu non signé).
- **Reçu** : le JSON exact de `ReceiptV2::to_json`
  (SPEC-V2 §5, v0.4 §5.1 : avec `camera_signature` quand
  le lieu signe ses reçus). Lecture seule : la caméra
  (le lieu) écrit son dernier reçu, la personne le lit.

Implémentation de référence : `encode_gatt_signal` /
`decode_gatt_signal` et `encode_gatt_receipt` /
`decode_gatt_receipt` dans `perimeter-core` (v0.4). Le
décodage rejette : charge de moins de 2 octets, longueur
annoncée > 510 octets, longueur annoncée ≠ octets reçus,
JSON non UTF-8, JSON qui n'est pas un signal / reçu valide.

### 2.3 Propriétés GATT

| Caractéristique | Propriétés | Sécurité |
|---|---|---|
| Signal | Read | Aucun appairage, aucune authentification, aucune autorisation — le signal est fait pour être lu par n'importe quelle caméra proche. |
| Reçu | Read (+ Notify en option) | Idem. Notify seulement si la caméra le propose ; la personne n'est pas obligée de s'y abonner. |

Pas de Write, pas d'Indicate, pas de descripteur
modifiant le comportement. **Aucune écriture de la caméra
vers l'appareil de la personne, jamais.**

## 3. Flux de lecture (côté caméra)

```
1. Scanner : annonce BLE PERIMETER vue (10 octets, §2.2 SPEC-V2)
   -> la caméra sait qu'une personne protégée est à proximité.
2. Connexion : connexion GATT sans appairage, sans code PIN,
   sans demande d'autorisation à la personne (le signal est
   public par construction : il ne contient ni nom ni visage).
   Délai maximum de connexion : 3 secondes.
3. Découverte : service PERIMETER (UUID ...0001) + caractéristique
   signal (...0002). Si absente : la caméra floute sur la seule
   annonce et s'arrête là (reçu non signé).
4. Lecture : lecture de la caractéristique signal.
   Délai maximum : 2 secondes.
5. Vérification : parse + validation + vérification Ed25519
   du signal (côté caméra, local). En cas d'échec : floutage
   par prudence, reçu non signé.
6. Déconnexion : immédiate après la lecture. Durée totale
   d'une session GATT : 5 secondes maximum.
7. (Optionnel) Lecture du reçu : si la personne veut son reçu
   tout de suite, lecture de la caractéristique reçu (...0003)
   avant la déconnexion — sinon, le reçu est remis par un
   autre moyen (affichage, QR — voir VERIFY.md).
```

**Règles :**

- Une seule lecture par annonce vue : pas de relecture en
  boucle du même `ephemeral_id`.
- Après la déconnexion, la caméra **oublie** l'`ephemeral_id`
  et l'adresse MAC vus (comme pour l'annonce, SPEC-V2 §2.3).
- Si la personne désactive PERIMETER pendant la session,
  le serveur GATT disparaît : la lecture échoue proprement,
  la caméra floute par prudence si elle a déjà vu l'annonce.
- Aucun journal de connexion conservé côté lieu : ni
  `ephemeral_id`, ni adresse MAC, ni horodatage de visite
  par personne (voir SECURITY.md).

## 4. Côté émetteur (téléphone / badge de la personne)

- Le serveur GATT n'existe **que quand PERIMETER est activé**.
  Désactivé = pas de service, pas de caractéristique, radio
  arrêtée (SPEC-V2 §3).
- Le serveur ne sert que le signal courant : un seul signal,
  celui qui correspond à l'annonce en cours (même
  `ephemeral_id`, mêmes drapeaux, même expiration).
- Le serveur répond à n'importe quel client BLE proche, sans
  authentification : le signal est public par construction.
  Il ne sert **jamais** autre chose que le signal et, pour
  un lieu, le reçu — pas de fichiers, pas de contacts, pas
  de données personnelles.
- Rotation : à chaque rotation de l'`ephemeral_id` (15 min,
  SPEC-V2 §2.4), le signal servi est régénéré. Une caméra
  qui a lu l'ancien signal ne peut pas le relier au nouveau.

## 5. Vie privée — ce que GATT ne doit jamais faire

- **Pas d'appairage / pas de bonding.** L'appairage créerait
  un lien persistant et traçable entre une caméra et une
  personne — exclu, comme en SPEC-V2 §3.
- **Pas de suivi.** L'adresse MAC est celle, aléatoire et
  tournante, fournie par l'OS. Le serveur GATT ne logue pas
  qui s'est connecté.
- **Pas de données en plus du signal.** La caractéristique
  signal ne contient que le signal ; la caractéristique reçu
  ne contient que le reçu. Aucun champ « nom », « photo »,
  « position » n'existe dans ces charges.
- **Pas de lecture à distance.** Portée visée : quelques
  mètres (SPEC-V2 §2.3). Un lecteur à 50 mètres ne devrait
  pas voir l'annonce, donc pas le service.
- **Le signal servi est le signal public.** Une personne qui
  ne veut pas être lue en GATT peut diffuser par
  `.well-known/perimeter` ou QR/NFC à la place (SPEC.md §6)
  — la caméra doit accepter les trois transports.

## 6. Compatibilité et limites

- Une caméra qui ne connaît pas GATT ignore le service et
  fonctionne comme en v0.2 : floutage sur l'annonce, reçu
  non signé. Rien ne casse.
- Un émetteur qui ne propose pas de serveur GATT (badge BLE
  simple, ~2 €) reste valide : annonce seule, reçu non signé.
- La taille de 512 octets suppose un MTU BLE négocié ≥ 515
  octets (MTU par défaut 23 octets = lectures fragmentées
  par le système, gérées par la pile BLE de l'OS, pas par
  PERIMETER). Si le MTU ne peut pas être négocié, la caméra
  lit par morceaux via la pile BLE — le contenu reste le
  même.
- La lecture GATT ne remplace pas `.well-known/perimeter`
  pour les lieux fixes : un café publie son fichier, une
  personne mobile diffuse en BLE. Les deux transports
  servent le même signal.

## 7. Hors scope (explicitement non fait en v0.4)

- GATT « connecté » persistant, notifications continues,
  écriture côté caméra (voir §2.3 : interdit).
- Révocation centralisée, liste de révocation (voir
  SPEC-V2 §7).
- Chiffrement de la lecture GATT : le signal est public par
  construction, le chiffrer n'ajouterait rien et compliquerait
  la vérification par un tiers.
- Test radio réel : le format est testé en Rust
  (`encode_gatt_signal` / `decode_gatt_signal`, 31 tests
  avec le flag Ed25519), mais aucune lecture GATT entre deux
  appareils réels n'a été faite — à tester sur de vrais
  téléphones (voir TEST-PHONE.md).

## 8. Historique

- **v0.4 (2026-12-07)** : première version de cette spec.
  Format de charge (longueur u16 LE + JSON, 512 octets max),
  UUID des caractéristiques `...0002` (signal) et `...0003`
  (reçu), flux de lecture en 7 étapes, délai de session
  5 secondes, implémentation de référence en Rust testée.
