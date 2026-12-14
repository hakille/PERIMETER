# PERIMETER — Lecture GATT du signal complet (v0.4, brouillon)

**Version :** PERIMETER-2 + GATT (v0.4, 2026-12-07 ;
durcissement 2026-12-14 : plafond 770 octets, deux rôles GATT
distincts, signal de fenêtre seulement)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Base :** SPEC-V2.md §2.5 (« annonce = indice de prudence,
GATT = signal »). Ce document précise la partie GATT. Il ne
remplace ni SPEC.md ni SPEC-V2.md.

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
protéger la scène) lit le signal complet de la fenêtre courante
par GATT sur l'appareil de la personne. `.well-known/perimeter`
est réservé aux lieux (SPEC.md §6.2) : une personne ne publie
jamais son signal à une URL stable. Ce document spécifie la
lecture GATT.

**Ce que GATT n'est pas :** pas une connexion persistante,
pas un canal de discussion, pas un moyen de suivre quelqu'un.
Une lecture, puis déconnexion.

## 2. Service et caractéristiques

### 2.1 UUID

| Élément | UUID | Rôle |
|---|---|---|
| Service PERIMETER | `50455249-4D45-5445-5200-000000000001` | Même UUID que l'annonce (SPEC-V2 §2.1), provisoire, non attribué par le Bluetooth SIG |
| Caractéristique « signal » | `50455249-4D45-5445-5200-000000000002` | Signal complet signé, lecture seule |
| Caractéristique « reçu » | `50455249-4D45-5445-5200-000000000003` | Dernier reçu gradué `PERIMETER-3` du lieu, lecture seule |

Les trois UUID partagent le même préfixe (ASCII `PERIMETER`
+ `00`) ; seuls les 4 derniers chiffres changent (`0001` /
`0002` / `0003`). Comme l'UUID de service, ils sont
**provisoires** : à valider avant toute standardisation.

### 2.2 Format de la charge (les deux caractéristiques)

```
[0..2]  longueur du JSON, u16 petit-boutiste (LE)
[2..]   JSON UTF-8 (signal PERIMETER-1/2 ou reçu gradué `PERIMETER-3`)
```

- **Taille maximale : 770 octets au total** (2 octets de
  longueur + JSON ≤ 768 octets, SPEC.md §3.1). Mesuré : la forme
  complète durcie (`subject` 128 bits, une entrée `allow`
  authentifiée, clé de fenêtre + signature Ed25519) fait
  ~580 octets en JSON compact ; l'ancien plafond de 512 la
  rendait impossible. Au-delà : la charge est rejetée, la
  lecture échoue — jamais tronquée silencieusement.
- **Signal** : le JSON exact de `Signal::to_json` (SPEC-V2
  §4.2), avec `sig_alg: "ed25519"`, `public_key` et
  `signature_v2`. La caméra vérifie la signature avec
  `verify_ed25519_signal` avant de faire confiance au
  signal — sinon, elle le traite comme un signal v0.1
  (floutage par prudence, reçu non signé).
- **Reçu** : le JSON exact de `ReceiptV2::to_json` (format de fil `PERIMETER-3`, `flags_honoured` obligatoire, SPEC-V2 §5 ; tient dans les 768 octets, pire cas vérifié par test)
  (SPEC-V2 §5, v0.4 §5.1 : avec `camera_signature` quand
  le lieu signe ses reçus). Lecture seule : la caméra
  (le lieu) écrit son dernier reçu, la personne le lit.

Implémentation de référence : `encode_gatt_signal` /
`decode_gatt_signal` et `encode_gatt_receipt` /
`decode_gatt_receipt` dans `perimeter-core` (v0.4). Le
décodage rejette : charge de moins de 2 octets, longueur
annoncée > 768 octets, longueur annoncée ≠ octets reçus,
JSON non UTF-8, JSON qui n'est pas un signal / reçu valide
(parse strict, clés dupliquées rejetées).

### 2.3 Propriétés GATT

| Caractéristique | Propriétés | Sécurité |
|---|---|---|
| Signal | Read | Aucun appairage, aucune authentification, aucune autorisation — le signal est fait pour être lu par n'importe quelle caméra proche. |
| Reçu | Read (+ Notify en option) | Idem. Notify seulement si la caméra le propose ; la personne n'est pas obligée de s'y abonner. |

Pas de Write, pas d'Indicate, pas de descripteur
modifiant le comportement. **Aucune écriture de la caméra
vers l'appareil de la personne, jamais.**

**Deux rôles GATT distincts, jamais confondus :**

- **Rôle personne** (téléphone/badge de l'émetteur) : sert
  uniquement la caractéristique **signal** (`...0002`), en
  lecture, pour la fenêtre courante. Il n'expose pas de
  caractéristique reçu et n'accepte aucune écriture.
- **Rôle lieu** (caméra/capteur du lieu) : sert uniquement la
  caractéristique **reçu** (`...0003`), en lecture. La personne
  lit son reçu sur le lieu, dans une **connexion séparée
  initiée par la personne** (ou par QR affiché par le lieu) —
  jamais dans la session où la caméra a lu le signal, et jamais
  par une écriture sur l'appareil de la personne.

## 3. Flux de lecture (côté caméra)

```
1. Scanner : annonce BLE PERIMETER vue (10 octets, §2.2 SPEC-V2)
   -> la caméra sait qu'une personne ayant émis un signal est à proximité.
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
7. Fin de session côté caméra. Le reçu n'est **pas** remis dans
   cette session : la personne le lit ensuite, si elle le veut,
   sur la caractéristique reçu du **lieu** (...0003) dans une
   connexion séparée qu'elle initie, ou par QR affiché par le
   lieu (voir VERIFY.md).
```

**Règles :**

- Une seule lecture par annonce vue : pas de relecture en
  boucle du même `ephemeral_id`.
- **Limite de débit (implémentée dans la référence depuis la
  passe d'attaque 2026-12-14, issue #15) :** au plus
  **1 connexion GATT par minute et par pair**, et au plus
  **30 débuts de session par minute tous pairs confondus**
  (fenêtre glissante de 60 s ; `GattRateLimiter` Rust /
  `createGattRateLimiter` JS). Le plafond global borne
  l'inondation à `ephemeral_id` tournants, qui contournerait la
  limite par pair. Au-delà : refus propre avec délai de réessai,
  et la protection de scène sur la seule annonce (§3 étape 1)
  continue — elle ne dépend jamais d'une lecture GATT réussie.
  Les clés de pair ne sont conservées que le temps de la fenêtre.
  Non encore câblé dans les apps natives (aucun test radio réel) :
  l'exigence de conformité reste de l'appliquer côté émetteur
  comme côté capteur.
- **Liaison annonce ↔ signal** (passe d'attaque 2026-12-14) :
  le signal lu en GATT doit porter les mêmes drapeaux et la même
  expiration que l'annonce qui a déclenché la session ; sinon
  repli sur l'annonce (flouter). Sans cela, un pair usurpant
  l'`ephemeral_id` d'une victime puis servant un signal vide ou
  exempté levait le floutage de scène. De même, un reçu lu dans
  la session n'est retenu que s'il est lié à ce signal
  (`signal_hash`) et daté dans sa fenêtre.
- **Fenêtre d'annonce bornée des deux côtés** : une annonce
  expirée, ou dont `expires_at` est à plus d'1 h dans le futur
  (ex. forgée en 2106), est rejetée ; une annonce sans drapeau
  actif n'ouvre aucune connexion.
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
- Le serveur ne sert que le signal **de la fenêtre courante** :
  un seul signal, celui qui correspond à l'annonce en cours
  (même époque de rotation, mêmes drapeaux, expiration arrondie
  à la fin de fenêtre). Aucun historique, aucun signal futur.
- Le serveur répond à n'importe quel client BLE proche, sans
  authentification : le signal de fenêtre est lisible sans
  authentification, mais borné (identifiants ≤ 15 min, signal
  ≤ 1 h) — c'est ce bornage, pas un secret, qui empêche d'en
  faire un identifiant stable. Il ne sert **jamais** autre
  chose que le signal — pas de fichiers, pas de contacts, pas
  de données personnelles, pas de reçu (rôle lieu, §2.3).
- Rotation unifiée (15 min, SPEC-V2 §2.4) : MAC, `ephemeral_id`,
  `subject` et clé présentée tournent ensemble ; le signal
  servi est régénéré. Une caméra qui a lu l'ancien signal ne
  peut pas le relier au nouveau par les identifiants.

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
- **Le signal servi est le signal de fenêtre.** Une personne
  qui ne veut pas être lue en GATT émet l'annonce seule : la
  caméra protège la scène sur l'annonce (reçu non signé). Il
  n'existe pas de repli `.well-known`/QR pour un signal de
  personne (SPEC.md §6.2–6.3) : ces transports sont réservés
  aux lieux.

## 6. Compatibilité et limites

- Une caméra qui ne connaît pas GATT ignore le service et
  fonctionne comme en v0.2 : floutage sur l'annonce, reçu
  non signé. Rien ne casse.
- Un émetteur qui ne propose pas de serveur GATT (badge BLE
  simple, ~2 €) reste valide : annonce seule, reçu non signé.
- **MTU fragmenté = comportement normal, pas un cas d'erreur.**
  Le MTU BLE par défaut est de 23 octets (20 octets utiles par
  paquet ATT) : une charge de 770 octets se lit en ~39 morceaux
  via la pile BLE de l'OS (lecture longue) ou le découpage ATT
  de la référence. Négocier un MTU plus grand est une
  optimisation, jamais une condition. **Non testé sur matériel
  réel** (§7) : les chiffres sont ceux du codec de référence.
- `.well-known/perimeter` reste le transport des **lieux**
  (politique + clé publique) ; GATT/BLE est celui des
  **personnes**. Ils ne servent pas le même document.

## 7. Hors scope (explicitement non fait en v0.4)

- GATT « connecté » persistant, notifications continues,
  écriture côté caméra (voir §2.3 : interdit).
- Révocation centralisée, liste de révocation (voir
  SPEC-V2 §7).
- Chiffrement de la lecture GATT : le signal est public par
  construction, le chiffrer n'ajouterait rien et compliquerait
  la vérification par un tiers.
- Test radio réel : le format est testé en Rust et dans le SDK
  web (codec + découpage ATT), mais aucune lecture GATT entre
  deux appareils réels n'a été faite — à tester sur de vrais
  téléphones (voir TEST-PHONE.md). La limite de débit §3 est
  implémentée dans la référence (Rust + JS, tests déterministes)
  mais pas encore câblée ni mesurée sur radio réelle.

## 8. Historique

- **v0.4 (2026-12-07)** : première version de cette spec.
  Format de charge (longueur u16 LE + JSON), UUID des
  caractéristiques `...0002` (signal) et `...0003` (reçu),
  flux de lecture, délai de session 5 secondes, implémentation
  de référence en Rust testée.
- **Durcissement 2026-12-14** : plafond 770 octets (JSON
  ≤ 768), deux rôles GATT distincts personne/lieu, reçu lu dans
  une connexion séparée initiée par la personne, signal de
  fenêtre seulement, limite de débit 1/min en exigence de
  conformité, MTU fragmenté = normal.
- **Passe d'attaque 2026-12-14** : limite de débit implémentée
  (1/min/pair + 30/min global), liaison annonce ↔ signal et
  reçu ↔ signal, fenêtre d'annonce bornée (rejet 2106).
