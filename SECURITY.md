# Security

**Status: honest threat model, not an audit.** No independent external
audit has been performed, no bug-bounty programme exists, and no venue,
manufacturer or runtime honours PERIMETER yet (zero adopters, 2026-12-14).
Internal hardening is documented in the threat model; it does not replace
an independent review — which is an explicitly wanted contribution.

Core principle: in v1 (scene mode), PERIMETER asks sensors configured to
honour it to protect the whole scene when a valid signal is present. It
cannot physically stop a malicious or hidden camera, it is not a legal
right, and a verified receipt proves a signed claim, not that a camera
told the truth.

## Reporting a vulnerability

Please use **GitHub Private Vulnerability Reporting** for this repository
(Security tab → "Report a vulnerability") for anything sensitive — e.g. a
flaw that would let someone track people via their signal, forge receipts,
or bypass verification. Do not post sensitive details in a public issue.

For non-sensitive spec or code problems, a public issue is fine.

Include: affected version/commit, what happens, what should happen, and a
reproducing test if you have one. Solo maintainer, no formal response SLA
and no reward promised; tracking/receipt-forgery issues are prioritised.

## Threat model and implementation rules

The binding rules for implementers are:

1. Never put a secret key or presence-commitment salt in a public file,
   log, receipt, audit bundle, URL or repository.
2. Never "simulate" a signature: without `--features ed25519`, Ed25519
   operations refuse explicitly.
3. Fail safe: on any doubt (unreadable signal, invalid signature, GATT
   timeout), blur. Worst case is an unnecessary blur.
4. Forget fast: ephemeral ids, MAC addresses and read signals are erased
   at session end, never logged, never correlated across rotations.
5. Retain nothing when `no-retain` is set; no log of who emitted a signal.
6. Minimal dependencies: `perimeter-core` / `perimeter-wasm` stay
   zero-dependency except `ed25519-dalek` behind the `ed25519` feature.

---

## Full threat model (French, v0.7.0 — English translation wanted)

## 1. Ce que PERIMETER protège (et comment)

| Menace | Mitigation en place (v0.7.0) |
|---|---|
| **Usurpation du signal** — quelqu'un diffuse « ne me capte pas » au nom d'une autre personne, ou pour échapper à une caméra de sécurité légitime | Les drapeaux sont des *demandes*, pas des droits sur la sécurité / CCTV ([`SPEC.md`](docs/specs/SPEC.md) §8). Un signal Ed25519 signé ne prouve que la possession d'une clé tournante, pas une identité. Les lieux gardent leurs caméras de sécurité ; PERIMETER ne les éteint pas. |
| **Contrebande de champs JSON (*field smuggling*)** — envoyer un JSON ambigu (clés dupliquées, échappements malformés, caractères résiduels) interprété différemment par le vérificateur et la caméra | **v0.6.0+ :** parseur JSON strict conforme RFC 8259 dans `perimeter-core` et `perimeter-wasm` (rejet des clés dupliquées, chaînes/nombres invalides et données résiduelles après l'objet racine). |
| **Injection de délimiteurs dans la chaîne canonique** — glisser `\|`, `:` ou `,` dans `subject` ou `allow[].scope` pour forger une collision de signature ou de `signal_hash` | **v0.6.0+ :** validation stricte des champs canoniques dans `perimeter-core`, `perimeter-wasm` et `sdk-web` — tout caractère de contrôle, espace ou délimiteur (`\|`, `:`, `,`) dans `subject` ou `scope` est rejeté dès le parsing. |
| **Dépassement d'entier (`u32` wraparound) sur les compteurs de reçu** — fabriquer des valeurs de `cameras_seen` / `honoured` / `stored` qui bouclent lors des contrôles | **v0.6.0+ :** arithmétique vérifiée / bornes strictes `u32` sur les compteurs de reçus (`honoured <= cameras_seen`, `stored == 0`, aucune somme susceptible de déborder). |
| **Malléabilité de signature Ed25519 & fuites de clé en mémoire** — exploiter des signatures non canoniques ou lire une clé secrète résiduelle en RAM | **v0.6.0+ (`--features ed25519`) :** vérification stricte `verify_strict` (rejet des signatures malléables et points d'ordre faible via `ed25519-dalek` 2.x) ; zéroïsation mémoire de `Ed25519SecretKey` au `Drop` ; lecture strictement bornée à 32 octets depuis `/dev/urandom` dans `place-keygen`. |
| **Suivi d'une personne via son signal** — corréler les annonces BLE pour suivre quelqu'un dans la rue | `ephemeral_id` aléatoire, rotation toutes les 15 min + à chaque activation ([`SPEC-V2.md`](docs/specs/SPEC-V2.md) §2.4) ; adresse MAC aléatoire et tournante fournie par l'OS ; annonce de 10 octets seulement, sans nom ni visage ; portée visée de quelques mètres, puissance suggérée −12 dBm par la spec (SPEC-V2.md §2.3 ; le code Android règle `ADVERTISE_TX_POWER_LOW`, valeur exacte dépendante de l'OS et de l'appareil, non mesurée sur matériel réel). |
| **Corrélation de visites via les journaux de transparence** — relier un `signal_hash` ou un passage d'une personne dans un `VenueAuditBundle` public | **v0.7.0 ([`SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md)) :** engagements de présence salés à séparation de domaine (`PERIMETER-COMMIT-V1\0`) + nullifiers d'époque de 15 minutes (`PERIMETER-NULLIFIER-V1\0`). Le sel de 32 octets reste **strictement sur l'appareil**, est zéroïsé dès qu'il n'est plus nécessaire et n'apparaît jamais dans le journal publié ; divulgation sélective *post-hoc* uniquement à l'initiative de la personne. |
| **Suivi via la clé Ed25519** — une clé publique stable devient un identifiant | Rotation des clés tous les 30 jours maximum, 2 clés actives au plus, ancienne clé effacée après 7 jours ([`SPEC-V2.md`](docs/specs/SPEC-V2.md) §4.3). `KeyRing` supporte les preuves de rotation signées sans lier la clé à un nom. |
| **Faux reçu ou altération d'historique** — un lieu invente ou modifie un reçu déclarant « 0 stockée » après coup | Reçu v2 vérifiable localement (hash du signal, 5 contrôles, [`VERIFY.md`](docs/guides/VERIFY.md)) + 6e contrôle sur la signature Ed25519 du lieu (`camera_signature`, clé publique publiée). `ReceiptChain` (`PERIMETER-CHAIN-ENTRY\0`), arbre de Merkle à séparation de domaine (`PERIMETER-MERKLE-LEAF\0` / `PERIMETER-MERKLE-NODE\0`) et `VenueAuditBundle` détectent toute altération rétroactive. |
| **Exfiltration ou effets de bord dans le navigateur (WASM)** — un module WebAssembly accédant au réseau, au stockage ou à l'horloge | **v0.7.0 ([`SPEC-WASM.md`](docs/specs/SPEC-WASM.md)) :** `perimeter-wasm` s'exécute en bac à sable pur sans `wasm-bindgen` : zéro import réseau, zéro système de fichiers, zéro horloge ambiante (`now_unix` passé explicitement), zéro accès DOM. Toute réponse transite par mémoire linéaire allouée/libérée (`perimeter_alloc` / `perimeter_dealloc`). |
| **Rejeu BLE / GATT** — rejouer une annonce captée pour perturber une caméra | L'annonce porte `expires_at` borné des deux côtés (rejet si > 1 h dans le futur, ex. forgée en 2106) et un `ephemeral_id` qui tourne ; le signal complet est horodaté, durée ≤ 1 h. Un `ReplayCache` en mémoire borné bloque les relectures immédiates côté récepteur. **Limite assumée :** pas de challenge-réponse en v1, un signal capturé reste rejouable/relayable jusqu'à expiration (+ tolérance d'horloge 120 s) — au pire il floute, jamais il ne lève une protection (toute modification casse la signature ; un `allow` injecté dans un rejeu non signé ne lève rien). |
| **Déni de service / troncature GATT** — connexion bloquée, MTU réduit, paquet corrompu pour contourner le floutage | Machine à états `GattSession` sans-I/O avec découpage/réassemblage ATT MTU, limite stricte 770 octets (JSON ≤ 768, SPEC-GATT.md §2.2), délai de session 5 s, **limite de débit implémentée** (1 connexion/min/pair + 30/min global, `GattRateLimiter`), liaison annonce ↔ signal (drapeaux/expiration identiques, sinon repli) et **repli sûr « floutage par prudence »** : toute erreur, troncature ou dépassement de délai déclenche le floutage par défaut. **Limite assumée :** un faux signal anonyme valide floute la scène — aucune signature ne distingue un refus légitime d'un refus forgé sans identité ; bornes = portée radio, expiration ≤ 1 h, limite de débit. |
| **Perte / vol de clé** — clé Ed25519 de la personne ou du lieu compromise | La clé privée ne quitte jamais l'appareil (trousseau de l'OS : Keychain / Keystore / DPAPI). Une clé compromise se révoque en la tournant : l'ancienne cesse d'être acceptée après 7 jours. Il n'y a pas de liste de révocation centrale (voir §3). |
| **Détournement de l'appariement** — utiliser le signal pour identifier justement ceux qui ont refusé | En v1 (mode scène), aucun appariement signal↔visage n'est requis : la présence d'un signal protège toute la scène. Tout appariement par personne (v2+) reste à démontrer ; exigence alors : local, éphémère, auditable, aucun visage envoyé, et en cas de doute protéger toute la scène ou ne pas enregistrer. |
| **Fausse signature** — une implémentation qui « simule » Ed25519 | Ligne rouge ([`SPEC-V2.md`](docs/specs/SPEC-V2.md) §4.5) : sans le feature flag `ed25519`, `sign_ed25519` / `verify_ed25519` / `sign_with_place_key` **refusent explicitement** (`Ed25519NotAvailable`). La cryptographie vient de `ed25519-dalek` 2.x (bibliothèque auditée, pur Rust), jamais de code maison. |

### Passe d'attaque du 2026-12-14 (format signé v3 + mode scène)

Rapport complet, attaque par attaque, avec preuves par tests :
[`security/ATTACK-PASS-2026-12-14.md`](security/ATTACK-PASS-2026-12-14.md).
Failles trouvées et corrigées (Rust + SDK web, tests des deux côtés) :

1. **`allow` forgé** — l'empreinte du lieu est publique : un relais
   injectait une exemption dans un signal non signé et levait le
   floutage. Désormais l'exemption exige une signature Ed25519 de
   fenêtre vérifiée sur le signal (SPEC.md §5).
2. **Annonce expirant en 2106** acceptée (déni visuel persistant) —
   fenêtre d'annonce bornée à now + 1 h.
3. **Bait-and-switch GATT** — signal lu incohérent avec l'annonce
   (vide/exempté) accepté ; désormais repli floutage. Reçu d'un autre
   signal écarté.
4. **Différentiels de parseur** — profondeur JS 33 vs Rust 32, entier
   géant accepté en JS, casse hex changeant la canonique v3 côté Rust,
   documents/reçus sans plafond de taille. Alignés et bornés.
5. **Tolérance d'horloge non plafonnée** dans `validate_at` — plafonnée
   à 120 s, un skew énorme ne ressuscite plus un signal expiré.
6. **Rate-limit GATT** (issue #15) implémenté ; **fuzzing rejouable**
   (issue #9, harnais déterministe seedé, cargo-fuzz absent/stable) ;
   **coût CPU mesuré** (issue #16, bench local — pas de budget
   bout-en-bout revendiqué sans matériel).

Restent assumés et documentés dans le rapport : faux signal = déni
visuel borné, relais/rejeu dans la fenêtre (≤ 1 h + 120 s), énumération
de présence à portée radio (signal public par construction, lecture
GATT sans appairage), corrélation intra-fenêtre (15 min) par
`subject`/clé présentée, pré-empoisonnement du `ReplayCache`
(au pire : floutage sans reçu).

## 2. Ce que PERIMETER ne protège PAS (limites honnêtes)

- **Une caméra malveillante qui enregistre quand même.**
  Aucun protocole volontaire ne peut l'empêcher. La
  protection vient du lieu qui s'engage publiquement
  ([`docs/guides/PLACE.md`](docs/guides/PLACE.md)), du code ouvert
  et auditable, et de la loi — pas de la cryptographie.
- **Une caméra cachée ou non conforme.** Elle n'apparaît
  dans aucun reçu et ne lit aucun signal. PERIMETER ne la
  détecte pas.
- **La sécurité physique d'un lieu.** PERIMETER ne remplace
  pas les caméras de sécurité légitimes, et ne doit pas
  être utilisé pour les contourner
  ([`docs/specs/SPEC.md`](docs/specs/SPEC.md) §8).
- **La confidentialité du signal lui-même.** Le signal est
  public par construction : n'importe quelle caméra à
  proximité peut le lire. Il ne contient rien de sensible
  (ni nom, ni visage), c'est pour ça que c'est acceptable.
- **Les métadonnées radio.** Une annonce BLE est visible
  par n'importe quel scanner à proximité. La rotation de
  l'`ephemeral_id` et de la MAC limite la corrélation, elle
  ne la rend pas impossible pour un attaquant qui observe
  en continu dans un lieu précis.
- **L'isolation mémoire vis-à-vis de l'hôte JavaScript en WASM.**
  La mémoire linéaire de `perimeter-wasm` est lisible par le
  contexte JavaScript qui l'instancie : le bac à sable WASM
  protège l'hôte du module (zéro import réseau/FS/horloge dans
  l'implémentation actuelle, à re-vérifier à chaque build),
  mais **ne remplace pas** le trousseau matériel de l'OS pour
  des clés privées longue durée, et n'accorde aucun accès BLE
  périphérique.

## 3. Risques ouverts (non résolus en v0.7.0)

| Risque | État |
|---|---|
| Pas de liste de révocation centrale : une clé compromise reste acceptée jusqu'à sa rotation (7 jours maximum après rotation) | Accepté en v0.7.0 : l'expiration courte (15 min pour l'annonce, 30 jours pour la clé) et la rotation `KeyRing` sont les seules mitigations. Une révocation centralisée demanderait un serveur — hors scope volontairement. |
| La clé publique du lieu est publiée sans autorité de certification : n'importe qui peut publier une clé et prétendre être un lieu | Accepté en v0.7.0 : la confiance vient du lieu physique (panneau, page publique, contact) et de la cohérence entre la clé publiée et le lieu réel — pas d'une PKI. Une vérification de la clé via le site HTTPS du lieu (`/.well-known/perimeter`) est recommandée mais non imposée. |
| Le reçu signé prouve l'origine, pas l'honnêteté : un lieu peut signer un reçu faux ou omettre une visite de son lot Merkle | Accepté : c'est dit dans [`VERIFY.md`](docs/guides/VERIFY.md) et [`SPEC-TRANSPARENCY.md`](docs/specs/SPEC-TRANSPARENCY.md). La signature et l'arbre de Merkle rendent le mensonge attribuable et vérifiable, elles ne l'empêchent pas physiquement. |
| **Aucun audit externe indépendant** du code Rust (`perimeter-core`, `perimeter-wasm`), du SDK Web, des apps natives, ni de la démo Web | Ouvert : les durcissements v0.6.0 / v0.7.0 et `perimeter audit` vérifient des invariants internes, mais aucune personne extérieure indépendante n'a audité formellement le dépôt. |
| Les apps iOS / Android / macOS / Windows n'ont pas été testées sur appareils réels | Ouvert : voir [`apps-native/APPS.md`](apps-native/APPS.md). `perimeter.udl` (canonique : `crates/perimeter-uniffi/src/perimeter.udl`) est validé avec `uniffi` 0.28.3 et les liaisons Swift/Kotlin sont générées dans `apps-native/bindings/`, mais non compilées côté natif ni intégrées aux apps ([`apps-native/BRIDGE.md`](apps-native/BRIDGE.md)). |
| La diffusion BLE et la lecture GATT n'ont jamais été testées entre deux appareils physiques | Ouvert : format, découpage ATT MTU et `GattSession` testés en Rust et en CI, radio physique non testée. |

## 4. Bonnes pratiques pour les implémentations

1. **Ne jamais mettre une clé secrète ou un sel d'engagement
   dans un fichier public, un log, un reçu, un `VenueAuditBundle`,
   une URL ou un dépôt.** La clé vit dans le trousseau de l'OS.
   La CLI `place-keygen` est une démo : en production, la clé
   est générée dans le trousseau et zéroïsée en mémoire dès
   qu'elle n'est plus nécessaire. De même, le sel de 32 octets
   d'un engagement de présence (`PERIMETER-COMMIT-V1\0`) doit
   être généré par CSPRNG, conservé uniquement sur l'appareil
   de la personne et zéroïsé dès suppression ou fin de besoin.
2. **Ne jamais « simuler » une signature.** Sans le feature
   flag `ed25519`, refuser — jamais signer avec un HMAC et
   l'appeler Ed25519.
3. **Flouter par prudence (*fail-safe blur-on-doubt*).** En cas
   de doute (signal illisible, signature invalide, dépassement
   de délai GATT 5 s, annonce sans signal complet), la caméra
   floute. Le pire cas est un flou inutile.
4. **Oublier vite.** `ephemeral_id`, adresse MAC, signal
   lu : effacés à la fin de la session, jamais journalisés,
   jamais corrélés entre deux rotations. Le `ReplayCache`
   reste strictement en mémoire vive, borné et éphémère.
5. **Ne rien retenir quand `no-retain` est actif.** Pas
   d'image/son retenu, pas de journal des personnes ayant émis
   un signal ; les journaux d'accès opérateurs requis par la
   loi/sécurité restent, sans identifiant de ces personnes.
6. **Hygiène mémoire WebAssembly.** Tout appelant de
   `perimeter-wasm` doit libérer les tampons d'entrée et de
   sortie via `perimeter_dealloc`, fournir explicitement
   `now_unix`, et ne pas exposer de clés secrètes de production
   dans une page Web publique.
7. **Publier la clé publique du lieu, pas la secrète.**
   Clé publique sur `place.html` et le `.well-known/perimeter`
   du lieu ; clé secrète dans le trousseau du système du lieu.
8. **Dépendances minimales.** `perimeter-core` et
   `perimeter-wasm` restent zéro dépendance hors `ed25519-dalek`
   2.x derrière le flag `ed25519` (zéro `wasm-bindgen`). Ne pas
   ajouter de dépendance sans raison forte.

## 5. Historique

- **v0.7.0 (2026-12-08)** : ajout du modèle de bac à sable
  WebAssembly (`perimeter-wasm` sans `wasm-bindgen`, zéro
  réseau / FS / horloge ambiante, limites vis-à-vis de la
  mémoire JS hôte et absence d'accès BLE périphérique) et des
  garanties de la couche de transparence sans PII (engagements
  salés `PERIMETER-COMMIT-V1\0`, nullifiers d'époque 15 min
  `PERIMETER-NULLIFIER-V1\0`, zéroïsation du sel 32 octets,
  `VenueAuditBundle`). Toujours aucun audit externe indépendant.
- **v0.6.0 (2026-12-08)** : mise à jour du modèle de menaces
  avec les durcissements internes v0.6.0 (parseur JSON RFC 8259,
  anti-injection de délimiteurs, bornes `u32`, `verify_strict`
  Ed25519, zéroïsation de `Ed25519SecretKey`, correctif
  `place-keygen` `/dev/urandom`, `ReplayCache` en mémoire,
  `GattSession` fail-safe blur-on-doubt, `KeyRing` et
  `ReceiptChain`/Merkle). Toujours aucun audit externe indépendant.
- **v0.4.0 (2026-12-07)** : première version de ce document.
  Modèle de menaces, mitigations en place, risques ouverts,
  procédure de signalement. Aucun audit externe réalisé.
