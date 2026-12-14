# PERIMETER — Couche de transparence cryptographique sans PII (v0.7, brouillon)

**Version :** PERIMETER-2 + Transparence v1 (v0.7.0, 2026-12-08)
**Statut :** brouillon technique — implémenté et testé en local et en CI (`perimeter-core`, `perimeter-wasm`, `sdk-web`), pas un standard.
**Base :** [`SPEC.md`](SPEC.md), [`SPEC-V2.md`](SPEC-V2.md) (§5 Reçus v2 et §5.1 Signature du lieu), [`VERIFY.md`](../guides/VERIFY.md) et [`SECURITY.md`](../../SECURITY.md).

**Principe inchangé :** rendre vérifiable qu'un lieu ou un maillage multi-caméras a respecté des signaux PERIMETER **sans jamais stocker ni visage, ni nom, ni position GPS, ni identifiant permanent**. La transparence porte sur les *engagements et reçus de respect*, jamais sur les personnes.

---

## 1. Objectif et modèle de sécurité

Un reçu gradué individuel signé par un lieu (`ReceiptV2`, format de fil `PERIMETER-3`, [`SPEC-V2.md`](SPEC-V2.md) §5–§5.1) prouve qu'un lieu a émis un reçu pour un `signal_hash` donné, mais ne suffit pas à détecter :

1. **La suppression ou la réécriture rétroactive** d'une partie de l'historique d'audit d'un lieu ;
2. **L'inclusion vérifiable** d'un reçu précis dans le journal publié d'un lieu multi-caméras sans télécharger tout l'historique ;
3. **La divulgation sélective *post-hoc*** : permettre à une personne de prouver, *uniquement si elle le choisit plus tard*, que son signal était présent dans une fenêtre de 15 minutes donnée, sans rendre deux visites corrélables entre elles.

La couche de transparence PERIMETER v0.7 combine quatre briques simples, toutes basées sur SHA-256 à séparation de domaine et Ed25519 optionnel :

```mermaid
flowchart LR
    R["Reçus v2 (caméras du lieu)"] --> C["ReceiptChain (seq, prev_hash, entry_hash)"]
    C --> M["Arbre de Merkle SHA-256 (racine + MerkleProof O(log N))"]
    S["Signal + salt 32 o (appareil)"] --> P["Engagement salé + Nullifier (époque 15 min)"]
    M --> B["VenueAuditBundle (signé Ed25519 du lieu, 0 PII)"]
    P --> B
```

---

## 2. Chaîne de reçus liée par hachage (`ReceiptChain`)

### 2.1 Structure d'un maillon (`ChainedReceipt`)

Chaque reçu gradué accepté dans le journal d'audit d'une session ou d'un lieu est scellé dans un maillon séquentiel :

| Champ | Type | Rôle |
|---|---|---|
| `seq` | `u64` | Indice strictement croissant à partir de `0` (`0, 1, 2, ...`) |
| `prev_hash` | `[u8; 32]` | Empreinte `entry_hash` du maillon précédent (`0x00 * 32` pour `seq = 0`, constante `GENESIS_PREV_HASH`) |
| `receipt` | `ReceiptV2` | Reçu gradué complet (`version: "PERIMETER-3"`, `pairing: "scene"`, `cameras_seen`, `honoured`, `stored`, `flags_honoured` par drapeau, `timestamp`, `place_id`, `signal_hash`, `camera_signature`, `clock`, `place_key`) |
| `entry_hash` | `[u8; 32]` | Empreinte SHA-256 à séparation de domaine de ce maillon |

### 2.2 Calcul canonique de `entry_hash`

Pour éviter toute collision entre protocoles ou toute ambiguïté de frontière entre champs, `entry_hash` utilise le préfixe de domaine `PERIMETER-CHAIN-ENTRY\0` et des entiers gros-boutistes (*big-endian*) :

```text
entry_hash = SHA-256(
    "PERIMETER-CHAIN-ENTRY\0"
    || be64(seq)
    || prev_hash                    // 32 octets
    || be32(len(canon_v4))
    || canon_v4                     // ReceiptV2::receipt_canonical_v4() (SPEC-V2 §5.1)
    || sig_tag                      // 0x01 si camera_signature présent, 0x00 sinon
    || [camera_signature_64_bytes]  // présent uniquement si sig_tag == 0x01
)
```

### 2.3 Invariants de vérification (`verify_chain`)

Une chaîne `ReceiptChain` n'est valide que si **toutes** les conditions suivantes tiennent pour chaque maillon `i` :

1. `entry.seq == i` (aucun trou, aucun réordonnancement).
2. `entry.prev_hash == expected_prev` (comparaison en temps constant `ct_eq` ; `GENESIS_PREV_HASH` pour `i = 0`, `entries[i - 1].entry_hash` sinon).
3. Monotonie des horodatages : `entry.receipt.timestamp >= entries[i - 1].receipt.timestamp`.
4. Intégrité du hachage : `ct_eq(entry.entry_hash, compute_chain_entry_hash(...))`.

Toute suppression, insertion, permutation ou altération d'un reçu (y compris d'un seul statut de `flags_honoured`, de `stored` ou de `camera_signature`) invalide immédiatement le maillon et tous les maillons suivants.

---

## 3. Arbre de Merkle binaire SHA-256 et preuves $O(\log N)$

### 3.1 Séparation de domaine feuilles / nœuds internes

Pour empêcher les attaques par seconde préimage (*second-preimage attack* entre feuilles et nœuds internes), les feuilles et les nœuds internes utilisent des préfixes distincts terminés par un octet nul :

```text
leaf_hash(entry_hash)   = SHA-256("PERIMETER-MERKLE-LEAF\0" || entry_hash)
node_hash(left, right)  = SHA-256("PERIMETER-MERKLE-NODE\0" || left || right)
```

### 3.2 Construction de la racine (`merkle_root`)

- Si la chaîne est vide (`N = 0`) : aucune racine (`None`).
- Niveau 0 : `level[i] = leaf_hash(entries[i].entry_hash)` pour `0 <= i < N`.
- Tant que `len(level) > 1` :
  - On regroupe les éléments par paires `(level[2k], level[2k + 1])`.
  - Si le nombre d'éléments du niveau courant est impair, le dernier élément est dupliqué comme fils droit : `(level[last], level[last])`.
  - Le niveau supérieur est composé des `node_hash(left, right)`.
- L'unique empreinte restante de 32 octets est `merkle_root`.

### 3.3 Preuve d'inclusion `MerkleProof`

Une preuve d'inclusion pour le maillon d'indice `leaf_index` ne nécessite que $\lceil \log_2 N \rceil$ empreintes sœurs :

```text
MerkleProof {
    leaf_index: usize,
    leaf_hash:  [u8; 32],
    siblings:   Vec<([u8; 32], is_right: bool)>, // de bas en haut
}
```

**Algorithme de vérification ($O(\log N)$) :**

1. Initialiser `current = proof.leaf_hash` (préalablement vérifié égal à `leaf_hash(entry.entry_hash)`).
2. Pour chaque `(sibling, is_right)` dans `proof.siblings` :
   - si `is_right == true` : `current = node_hash(current, sibling)`
   - sinon : `current = node_hash(sibling, current)`
3. Comparer `current` à `expected_root` en temps constant (`ct_eq`).

Une personne peut ainsi vérifier hors-ligne en quelques microsecondes que son reçu figure bien dans la racine Merkle publiée par un lieu, sans consulter les reçus des autres visiteurs.

---

## 4. Engagements de présence salés et nullifiers d'époque

### 4.1 Pourquoi un engagement salé non corrélable

Publier directement un `signal_hash` brut dans un journal public permettrait à un observateur ayant capté l'annonce BLE ou le signal d'une personne de vérifier sa présence dans le journal sans son consentement. L'engagement de présence salé (*Salted Presence Commitment*) protège contre cette corrélation tout en permettant une **divulgation sélective *post-hoc*** à l'initiative exclusive de la personne.

### 4.2 Fenêtre d'époque de 15 minutes

L'époque est alignée exactement sur la période de rotation de l'`ephemeral_id` BLE ([`SPEC-V2.md`](SPEC-V2.md) §2.4 : 900 secondes) :

```text
EPOCH_SECS = 900
epoch      = floor(timestamp_unix / 900)
```

### 4.3 Construction cryptographique

Deux préfixes de domaine distincts garantissent l'indépendance entre l'engagement et le nullifier :

- **Domaine engagement :** `PERIMETER-COMMIT-V1\0`
- **Domaine nullifier :** `PERIMETER-NULLIFIER-V1\0`

Entrées côté appareil de la personne :

| Paramètre | Format | Visibilité |
|---|---|---|
| `signal_hash` | 32 octets (ou 64 hex) | Connu de la personne et de la caméra locale |
| `place_id` | Jeton fermé `^[a-z0-9][a-z0-9-]{0,63}$` | Public (identifiant du lieu) |
| `epoch` | `u64` (`floor(now_unix / 900)`) | Public (granularité 15 min) |
| `salt` | 32 octets CSPRNG | **Strictement secret**, conservé uniquement sur l'appareil tant que la personne garde son reçu, zéroïsé à la destruction |

Calculs déterministes (SHA-256 à séparation de domaine) :

```text
commitment = SHA-256(
    "PERIMETER-COMMIT-V1\0"
    || signal_hash
    || "|"
    || place_id_utf8
    || "|"
    || be64(epoch)
    || salt                         // 32 octets aléatoires
)

nullifier = SHA-256(
    "PERIMETER-NULLIFIER-V1\0"
    || salt                         // 32 octets aléatoires
    || "|"
    || place_id_utf8
    || "|"
    || be64(epoch)
)
```

*(Note : toute implémentation conforme vérifie son encodage exact contre les vecteurs d'or produits par `perimeter vectors` et testés par `check_parity.mjs`.)*

### 4.4 Propriétés de sécurité et vie privée

- **Dissimulation (*Hiding*) :** sans le `salt` de 256 bits, `commitment` est indistinguable d'une chaîne aléatoire uniforme. Un tiers qui connaît `signal_hash`, `place_id` et `epoch` ne peut pas tester si une personne donnée correspond à une ligne du journal.
- **Engagement (*Binding*) :** grâce à la résistance aux collisions de SHA-256, personne ne peut trouver deux tuples `(signal_hash, place_id, epoch, salt)` distincts produisant le même `commitment`.
- **Non-corrélabilité inter-visites :** un `salt` frais est tiré à chaque visite/époque et `epoch` entre dans la dérivation du `nullifier`. Deux passages d'une même personne à des heures ou dans des lieux différents produisent des `commitment` et `nullifier` totalement indépendants.
- **Anti-double-comptage intra-époque :** dans une même fenêtre de 15 minutes et pour un même lieu, le `nullifier` permet de dédupliquer sans stocker d'identifiant utilisateur.
- **Divulgation sélective *post-hoc* :** si la personne souhaite prouver ultérieurement (ex. audit volontaire, médiation) qu'un engagement publié correspond bien à son signal, elle révèle `(signal_hash, place_id, epoch, salt)`. Le vérificateur recalcule `commitment` et `nullifier` localement et vérifie l'inclusion dans l'arbre de Merkle.

---

## 5. Journal de transparence multi-caméras (`VenueAuditBundle`)

Un lieu équipé de plusieurs caméras (entrée, comptoir, salle, terrasse — voir la simulation CLI `perimeter mesh-sim`) agrège périodiquement les reçus de ses capteurs en un **lot d'audit de lieu** (`VenueAuditBundle`) auto-portant et vérifiable hors-ligne :

| Champ logique | Contenu | PII |
|---|---|---|
| `place_id` | Identifiant canonique du lieu (ex. `cafe-lexemple`) | Non (lieu public) |
| `epoch` / fenêtre | Époque(s) couverte(s) par le lot | Non (granularité 15 min) |
| `cameras_count` | Nombre de caméras du maillage ayant contribué | Non |
| `receipt_chain` | Maillons `ChainedReceipt` vérifiés (`stored == 0`) | Non |
| `merkle_root` | Racine SHA-256 de la `ReceiptChain` (64 hex) | Non |
| `commitments` | Liste des engagements salés + nullifiers publiés (sans `salt`) | Non |
| `place_public_key` | Clé publique Ed25519 du lieu (si publiée) | Non (clé du lieu) |
| `bundle_signature` | Signature Ed25519 (`verify_strict`) du lieu sur la racine et les métadonnées | Non |

### 5.1 Invariants stricts de vie privée (lignes rouges)

Un `VenueAuditBundle` conforme **interdit absolument** la présence de :

- **Zéro donnée biométrique :** aucune image, aucun crop de visage, aucun vecteur d'embedding facial, aucun extrait audio ni empreinte vocale.
- **Zéro géolocalisation personnelle :** aucune coordonnée GPS, aucune trajectoire, aucun horodatage fin reliant une même personne entre plusieurs caméras.
- **Zéro identifiant permanent :** aucun nom, email, numéro de téléphone, adresse MAC Bluetooth, identifiant publicitaire ou clé publique statique non tournante.
- **Zéro secret :** aucun `salt` d'engagement et aucune clé privée Ed25519 ne doit jamais apparaître dans un reçu, un lot d'audit ou un journal.

### 5.2 Ce que la couche de transparence prouve — et ne prouve PAS

**Ce qu'elle prouve :**

- L'intégrité séquentielle d'un journal de reçus (aucune ligne modifiée, réordonnée ou supprimée après publication de la racine Merkle).
- L'inclusion compacte ($O(\log N)$) d'un reçu précis dans un lot d'audit multi-caméras.
- L'attribution cryptographique au lieu lorsque le lot / les reçus sont signés avec la clé publique Ed25519 publiée du lieu (`verify_strict`).
- La cohérence d'une divulgation sélective volontaire lorsque la personne révèle son `salt`.

**Ce qu'elle ne prouve PAS (honnêteté absolue) :**

- Qu'une caméra cachée ou non conforme n'a pas enregistré hors protocole.
- Qu'un lieu malhonnête n'a pas omis d'insérer un passage avant de signer son lot (la transparence rend le mensonge *attribuable* si la personne détient un reçu signé absent de la racine, mais n'empêche pas physiquement un capteur de mentir).
- Une conformité légale automatique au RGPD ou un audit de sécurité externe (aucun audit indépendant n'a encore été réalisé).

---

## 6. Implémentation de référence et vérifications (v0.7.0)

- **Rust (`crates/perimeter-core`) :** `ReceiptChain`, `ChainedReceipt`, `MerkleProof`, simulations CLI `perimeter chain-sim`, `perimeter mesh-sim`, `perimeter commitment-sim`, et vecteurs d'or `perimeter vectors`.
- **WebAssembly (`crates/perimeter-wasm`) :** export `perimeter_wasm_commitment_create` et `perimeter_wasm_vectors` exécutables en navigateur / Node.js / Edge ([`SPEC-WASM.md`](SPEC-WASM.md)).
- **SDK Web (`sdk-web`) :** construction et vérification d'arbres Merkle, vérification de chaînes de reçus et parité vérifiée en CI via `.github/scripts/check_parity.mjs`.

---

## 7. Historique

- **v0.7 (2026-12-08)** : première version de cette spécification. Formalisation de `ReceiptChain` (`PERIMETER-CHAIN-ENTRY\0`), de l'arbre de Merkle binaire SHA-256 (`PERIMETER-MERKLE-LEAF\0` / `PERIMETER-MERKLE-NODE\0`) et des preuves $O(\log N)$, des engagements de présence salés (`PERIMETER-COMMIT-V1\0`) + nullifiers d'époque 15 minutes (`PERIMETER-NULLIFIER-V1\0`), et du lot d'audit multi-caméras `VenueAuditBundle` sans PII.
