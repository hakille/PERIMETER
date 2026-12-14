> **État 2026-12-14 (durcissement appliqué) :** ce modèle de
> menace décrit l'état **avant** correctifs (clé présentée
> stable 30 jours, `allow` non authentifié, durées non bornées,
> `.well-known` personne/lieu confondus). Ces points sont
> corrigés dans les specs (`docs/specs/`) et le code de
> référence : rotation unifiée 15 min, clé de fenêtre présentée,
> `allow` lié à l'empreinte de la clé du lieu, durée ≤ 1 h,
> `.well-known` réservé aux lieux, mode scène. Statut problème
> par problème : voir le tableau en tête de `SPEC-ISSUES.md`.
> Les risques résiduels nommés ici (présence annoncée, rejeu
> dans la fenêtre, coercition, faux signaux) restent assumés.

# PERIMETER — Modèle de menace durci (spec-hardening)

**Date :** 2026-12-14 · **Périmètre relu en entier :** `SPEC.md` (PERIMETER-1),
`SPEC-V2.md`, `SPEC-GATT.md`, `SECURITY.md`, `PRIVACY.md`, avec vérification
croisée dans l'implémentation de référence
`crates/perimeter-core/src/lib.rs` (parseur, canoniques, BLE, GATT, reçu).
**Statut :** proposition. Ce document ne modifie aucune spec existante ;
les correctifs prêts à insérer sont dans `SPEC-ISSUES.md`, les comportements
recommandés dans `EDGE-CASES.md`.

**Phrase honnête de départ** (à garder dans toute communication) :
PERIMETER est un *signal de demande* lu par des capteurs coopératifs.
Il ne peut ni empêcher un capteur malveillant d'enregistrer, ni prouver
qu'un capteur coopératif a dit vrai, ni — en l'état des specs — dire
*quel* visage dans une foule est celui de l'émetteur. Tout le reste de ce
document découle de ces trois limites.

---

## 1. Actifs à protéger

| # | Actif | Pourquoi c'est sensible |
|---|---|---|
| A1 | Visage, voix, identité de la personne | L'objet même du protocole (SPEC §1, §4). |
| A2 | **Présence et trajectoire** de la personne | Le signal dit « quelqu'un qui refuse d'être capté est ici, maintenant ». Pour une victime, un témoin, un patient, un mineur, la présence elle-même est l'information sensible. |
| A3 | Le fait d'avoir refusé | Refuser peut être lu comme suspect (« il a quelque chose à cacher »). Le signal ne doit devenir ni un marqueur de suspicion, ni un fingerprint (leçon Do Not Track, §7). |
| A4 | Contexte des exceptions (`allow`) | `scope: "doctor"` révèle une consultation. C'est une donnée de santé par inférence. |
| A5 | Clé privée de la personne / du lieu | Sa compromission permet d'émettre ou de signer au nom d'un pseudonyme — sans révocation possible en v0.2/v0.4. |
| A6 | Intégrité du reçu | Le reçu est la seule « preuve » offerte à la personne ; un faux reçu détruit la confiance dans tout le protocole. |
| A7 | Disponibilité du capteur et de l'émetteur | Batterie du téléphone/badge, capacité de la caméra à filmer ce qu'elle a le droit de filmer (journalisme, preuve, sécurité légitime). |
| A8 | Non-émission | L'absence de signal ne doit jamais valoir consentement (personne sans téléphone, batterie vide, mineur, BLE coupé). |

## 2. Attaquants et acteurs

| Acteur | Capacités réalistes | Objectif typique |
|---|---|---|
| **Capteur malveillant / non coopératif** | Enregistre tout, lit le signal, le journalise, l'ignore | Identifier, suivre, revendre. PERIMETER ne peut rien contre lui techniquement (SECURITY §2, correct). |
| **Capteur coopératif mais curieux** | Respecte le floutage, mais journalise `subject`, `public_key`, MAC, horodatages, RSSI | Construire un historique de présence « au cas où », analytics, revente de métadonnées. C'est l'attaquant le plus probable, car il est *invité* à lire le signal. |
| **Observateur radio passif** | Scanner BLE bon marché, plusieurs points d'écoute, antenne directionnelle (portée ≫ « quelques mètres » malgré −12 dBm) | Suivre une personne via les identifiants émis, corréler les rotations. |
| **Émetteur malveillant (Sybil)** | Émet 1 à 10 000 signaux, signés avec ses propres clés (Ed25519 est optionnel et auto-signé : signer ne prouve rien sur la personne) | Flouter toute une scène (déni de service visuel), échapper à une caméra légitime, fausser les compteurs d'un lieu. |
| **Usurpateur / rejeu** | Copie une annonce BLE ou un signal JSON complet (GATT est lisible sans authentification), le réémet ailleurs/plus tard, relais radio (wormhole) | Faire croire qu'une personne était là (reçu, alibi inversé), lever une protection via un `allow` rejoué, flouter à distance. |
| **Faux lieu** | Publie une clé Ed25519 et un `place_id`, signe de faux reçus « 0 stockée » | Réputation usurpée ; aucune PKI ne lie clé ↔ lieu réel (SECURITY §3, correct mais sans mitigation spécifiée). |
| **Tiers revendiquant un `scope`** | Toute caméra peut prétendre être `"doctor"`, `"school-camera"`… : le scope est une chaîne libre non authentifiée | Lever les drapeaux d'une personne sans y avoir droit. |
| **Proche / autorité coercitive** | Parent, école, employeur, conjoint violent : impose l'émission, l'interdit, impose un `allow`, ou lit la présence du signal | Suivre un mineur, contrôler un salarié, localiser une victime. Le protocole ne doit pas créer d'outil de contrôle. |
| **Attaquant réseau** | Héberge/observe le `.well-known`, voit qui le récupère, quand, depuis quelle IP | Relier une personne (domaine stable) à un lieu/une caméra ; SSRF/tracking via l'URL d'un QR. |
| **Implémentation fautive** | Parseur différent, horloge fausse, flou réversible, buffer pré-signal conservé | Fuite silencieuse malgré de bonnes intentions. Les divergences de parseur sont un vecteur d'attaque (voir SPEC-ISSUES I-04). |

Hors modèle (à dire explicitement) : État avec moyens légaux/techniques
d'interception, compromission de l'OS du téléphone, caméra cachée.
PERIMETER ne prétend rien contre eux.

## 3. Surfaces d'attaque

1. **Annonce BLE 10 octets** (SPEC-V2 §2.2) : non signée, `expires_at` et
   `ephemeral_id` choisis par l'émetteur, aucune borne de durée de vie,
   aucun anti-rejeu, présence même du service UUID = marqueur.
2. **Lecture GATT du signal complet** (SPEC-GATT) : sans authentification,
   sans limite de débit — n'importe qui à portée récolte `subject`,
   `public_key` (stable 30 jours), `allow` (contexte médical), et peut
   répéter les connexions (oracle de présence + drain de batterie).
3. **Fichier `.well-known/perimeter`** : double usage non distingué —
   signal d'une *personne* (SPEC §6.1) et politique d'un *lieu* (SPEC §6.2,
   format jamais spécifié) ; récupération = fuite d'IP/horodatage vers
   l'hébergeur ; cache non spécifié (révocation impossible).
4. **QR/NFC imprimé** : permanent par nature, photographiable, rejouable
   indéfiniment si `expires_at` est lointain ; badge d'enfant = balise.
5. **Chaînes canoniques signées** (SPEC §3.2, SPEC-V2 §4.2, §5.1) :
   champs libres (`subject`, `scope`, `place_id`) sans restriction de
   charset alors que `|`, `,` et `:` sont les séparateurs → collisions
   construites, transplantations de signature (SPEC-ISSUES I-03).
6. **Parseur de référence** : recherche de sous-chaînes, pas un vrai
   parseur JSON → divergences entre implémentations (clés dupliquées,
   `\uXXXX`, types) exploitables en différentiel (SPEC-ISSUES I-04).
7. **Appariement signal ↔ visage/voix** : *non spécifié*. C'est la surface
   centrale — et elle est vide (SPEC-ISSUES I-01).
8. **Reçu** : compteurs auto-déclarés, `signal_hash` non salé d'une
   canonique à faible entropie, `place_id` + `timestamp` = enregistrement
   de présence partageable (SPEC-ISSUES I-07).
9. **Horloge** : toute la validité repose sur l'heure murale des deux
   appareils ; aucun écart toléré spécifié, aucun temps de confiance
   hors-ligne.
10. **Cycle de vie des clés** : rotation 30 j / ancienne clé vérifiable
    7 j, mais une caméra qui voit une clé pour la première fois n'a aucun
    moyen de connaître son âge ni une éventuelle compromission.

## 4. Frontières de confiance

```
[Personne] --BLE adv (non signé)--> [Capteur coopératif] --> stockage ?
    |  \--GATT read (public)------>        |
    |  \--QR / .well-known-------->        +--> reçu --> [Personne]
    +-- clé privée (trousseau OS)          +--> clé du lieu publiée (sans PKI)
```

- Rien n'est authentifié dans le sens capteur → personne, sauf la clé du
  lieu publiée sans autorité. Rien n'est authentifié dans le sens
  personne → capteur, sauf une clé auto-signée qui ne prouve que la
  continuité d'un pseudonyme.
- Le capteur est *dans* la frontière pour le floutage, *hors* pour la
  journalisation : la spec lui demande d'oublier (SPEC-V2 §2.3) sans
  aucun moyen de vérification. C'est un engagement, pas un contrôle.

## 5. Menaces × mitigations présentes / absentes

Légende : ✅ présente et spécifiée · ⚠️ partielle ou contredite ·
❌ absente.

| Menace | Mitigation présente | Manque |
|---|---|---|
| Suivi via `ephemeral_id` | ✅ rotation 15 min + activation (SPEC-V2 §2.4) | ⚠️ rotation non synchronisée avec la MAC (liaison triviale si les deux tournent à des instants différents) ; `expires_at` constant entre rotations = corrélateur ; intervalle/puissance d'annonce = fingerprint |
| Suivi via `subject` | ⚠️ « change à chaque session » (SPEC §3.1) | ❌ « session » non définie, aucune durée max, aucune obligation de rotation alignée sur l'`ephemeral_id` |
| Suivi via `public_key` | ⚠️ rotation 30 j (SPEC-V2 §4.3) | ❌ 30 jours de pseudonyme stable lisible par tout GATT ; contredit PRIVACY « aucun identifiant stable » ; âge de clé invérifiable par un tiers |
| Suivi via le reçu | ⚠️ pas d'`ephemeral_id`/MAC (SPEC-V2 §5) | ❌ `signal_hash` non salé = oracle de confirmation ; `place_id`+`timestamp` = preuve de présence |
| Usurpation du signal d'autrui | ⚠️ drapeaux = demandes, pas droits (SPEC §8) | ❌ annonce et signal copiables tels quels ; signature auto-signée ne distingue pas la victime de l'usurpateur qui signe avec *sa* clé |
| Rejeu / relais | ⚠️ `expires_at` | ❌ aucune durée max (un signal peut expirer en 2106), pas de nonce/défi, `issued_at` hors canonique donc modifiable, pas de preuve de proximité ; SECURITY sous-estime l'impact (« flou inutile » — faux : faux reçu, fausse présence, DoS, `allow` rejoué) |
| Révocation / retrait du consentement | ⚠️ arrêter d'émettre | ❌ tout signal déjà lu/imprimé/caché reste valable jusqu'à `expires_at` ; SPEC §11 promettait une révocation en PERIMETER-2, SPEC-V2 §7 la déclare hors scope — contradiction à trancher |
| `allow` revendiqué par un tiers | ⚠️ « le lieu doit afficher ce scope » (SPEC §5) | ❌ aucune authentification du scope, aucun lien scope ↔ clé du lieu ; sémantique (quels drapeaux levés ?) non définie ; `honour()` de référence ignore `allow` |
| Déni de service (faux signaux en masse) | ❌ | Aucun plafond, aucune priorisation (RSSI ?), aucune dégradation gracieuse, aucun signalement de saturation dans le reçu ; connexions GATT illimitées vers l'émetteur |
| Brouillage / suppression du signal | ❌ | Caméra qui ne voit rien enregistre : aucun comportement « doute » spécifié ; l'absence doit être neutre, jamais un consentement |
| Latence d'honorement | ⚠️ « détecter avant ou pendant » (SPEC §7) | ❌ aucun budget de latence, aucun traitement des images pré-signal (pré-roll, identification déjà lancée), scan BLE d'arrière-plan bridé par les OS non mentionné |
| Conflit entre signaux | ⚠️ « le plus protecteur gagne » (SPEC §7) | ❌ non défini : par personne ou pour toute l'image ? `allow` de A contre refus de B ? même `subject`, drapeaux contradictoires (usurpation affaiblissante) ? |
| Faux reçu | ⚠️ hash + signature du lieu, mensonge attribuable (SPEC-V2 §5.1) | ❌ compteurs et sémantique non définis ; `ReceiptCheck::ok()` reste vrai même si `camera_signature_valid == Some(false)` (vérifié dans le code) |
| Mineurs / coercition | ❌ | Rien : qui émet pour un enfant, qui peut imposer un `allow`, badge = balise pour tiers, école/employeur |
| Appareils hors-ligne / horloge fausse | ❌ | Aucune tolérance d'écart, aucun repli ; `.well-known` inaccessible = fail-open ou fail-closed non dit |
| Qualité du flou | ⚠️ flouter avant stockage (SPEC §4) | ❌ aucune exigence minimale (rayon 3 de référence potentiellement réversible / reconnaissable) ; dérivés (embedding, transcription, miniature, sauvegarde) non traités par `no-retain` |
| Différentiel de parseur | ⚠️ champs inconnus ignorés | ❌ clés dupliquées, types, tailles max (hors GATT), profondeur : non spécifiés ; trois modes d'échec contradictoires selon le champ (voir I-09) |

## 6. Ce que les specs affirment et que l'analyse contredit

À corriger dans les docs (détail et textes dans `SPEC-ISSUES.md`) :

1. SPEC-GATT §4 : « une caméra qui a lu l'ancien signal ne peut pas le
   relier au nouveau » — **faux** tant que `subject` et `public_key`
   ne tournent pas avec l'`ephemeral_id`.
2. SECURITY §1 (rejeu) : « le pire cas est un flou inutile » — **faux**
   (faux reçu/présence, DoS visuel, `allow` rejoué).
3. SECURITY §3 : « expiration courte (15 min pour l'annonce) » —
   **inexact** : 15 min est la rotation de l'identifiant ; `expires_at`
   n'a aucune borne dans les specs.
4. PRIVACY : « aucun identifiant stable » — **contredit** par
   `public_key` 30 j et `subject` de durée indéfinie ; politique datée
   v0.2, antérieure au GATT et au reçu signé.
5. SPEC-GATT §2.2/§3 : la caractéristique « reçu » est en lecture seule,
   mais le flux suppose que la caméra y *écrit* son reçu sur l'appareil
   de la personne, puis que la personne le relit avant déconnexion —
   **impossible tel qu'écrit** (deux serveurs GATT opposés confondus :
   celui de la personne pour le signal, celui du lieu pour le reçu).
6. SPEC-V2 §2.2 : « le décodage rejette `expires_at` passé » et
   SPEC-GATT §2.2 : « parse et valide » — **le code ne le fait pas**
   (`BleAdvertisement::decode` n'a pas d'horloge ; `decode_gatt_signal`
   appelle `from_json` sans `validate`).

## 7. Travaux comparables — ce qu'ils enseignent

- **robots.txt (RFC 9309)** : protocole volontaire, « not a form of
  access authorization ». Il a marché parce que les crawlers dominants
  avaient intérêt à coopérer et qu'un écosystème (search) sanctionnait
  socialement. Leçon : PERIMETER doit viser d'abord des lieux avec un
  devoir de vigilance et une réputation à perdre (déjà la stratégie
  SPEC §10) — et ne jamais se présenter comme une protection technique.
- **Do Not Track (échec)** : signal volontaire sans obligation, sémantique
  disputée, et effet pervers — le signal rare devenait un fingerprint ;
  Apple l'a retiré de Safari pour cette raison. Leçons directes :
  (a) définir la sémantique des drapeaux sans ambiguïté *avant* adoption ;
  (b) minimiser l'entropie émise (drapeaux + expirations exactes =
  fingerprint) ; (c) un signal sans conséquence pour qui l'ignore meurt.
- **Global Privacy Control (GPC)** : même idée qu'DNT, mais adossée à des
  lois (Californie et une douzaine d'États US) qui obligent à honorer,
  avec règles précises : le signal prime sur un réglage contradictoire,
  l'absence ultérieure de signal ne vaut pas ré-adhésion, l'honorement
  doit être *affiché*. Ce sont trois règles que PERIMETER devrait copier
  telles quelles (conflit, absence ≠ consentement, reçu visible).
- **Exposure Notification (Apple/Google, DP-3T)** : identifiants de
  proximité tournants 10–20 min **synchronisés avec la rotation MAC**,
  dérivés cryptographiquement, métadonnées chiffrées. PERIMETER tourne
  l'`ephemeral_id` sans exiger la synchronisation MAC ni traiter les
  métadonnées (RSSI, intervalle) — c'est le standard minimal à atteindre
  pour prétendre « non traçable ».
- **BLE LE Privacy (RPA)** : la rotation d'adresse ne protège que si la
  charge utile ne contient rien de stable — « privacy without payload
  discipline is theatre ». Or la charge utile GATT de PERIMETER contient
  précisément du stable (`subject`, `public_key`). La littérature montre
  aussi la ré-identification par métadonnées d'annonce malgré la rotation.
- **Bystander privacy / indicateurs d'enregistrement** : la recherche
  (CHI 2026, Glasgow/Otago) montre que la LED seule est mal comprise,
  manquée, et contournée ; les régulateurs européens (CEPD, oct. 2026)
  exigent des indicateurs réellement perceptibles et refusent le
  consentement *après* capture. Leçon : PERIMETER complète l'indicateur,
  ne le remplace pas ; et « filmer d'abord, flouter après lecture GATT
  (jusqu'à 5 s) » est exactement le schéma rejeté — d'où le budget de
  latence et le traitement pré-signal (I-08).

Sources web consultées le 2026-12-14 (recherche courte) :
GPC — https://www.optoutdeck.com/tools/global-privacy-control-checker ;
bystander — https://arxiv.org/html/2603.04930v1 ,
https://www.gla.ac.uk/news/headline_1308052_en.html ;
BLE privacy — https://learn.espilon.net/learn/wiki/protocol/ble-privacy ,
https://arxiv.org/html/2609.26079v2 ;
Exposure Notification — https://en.wikipedia.org/wiki/Apple/Google_Exposure_Notification_system ;
DNT — https://secureprivacy.ai/blog/do-not-track-dnt ;
robots.txt — https://geo.wiki/robots-txt .
Ces sources situent les choix ; aucune n'est une preuve pour PERIMETER.

## 8. Risques résiduels assumés (à écrire noir sur blanc)

Même après durcissement, resteront vrais — et doivent figurer dans
SECURITY.md plutôt qu'être découverts par un tiers :

1. Un capteur non coopératif enregistre ; un capteur coopératif peut
   journaliser en secret. Le reçu rend le mensonge attribuable, pas
   impossible.
2. Émettre, c'est annoncer une présence. La rotation borne le suivi,
   elle ne l'annule pas face à un observateur continu dans un lieu.
3. Sans appariement signal↔personne fiable, le choix est entre
   sur-flouter (toute l'image) et sous-flouter (fausse promesse).
   Le protocole doit choisir, documenter, et afficher ce choix.
4. Toute exception (`allow`) non authentifiée est une porte ouverte ;
   toute exception authentifiée crée une identité. Il n'y a pas de
   troisième voie gratuite.

## 9. Addendum passe d'attaque 2026-12-14

Rapport complet : `security/ATTACK-PASS-2026-12-14.md`. Par rapport
aux lignes ci-dessus (état pré-durcissement) :

- **Rejeu / relais** : durée bornée ≤ 1 h, `issued_at` lié dans la
  canonique v3, annonce rejetée si expiration > now + 1 h. Reste :
  rejeu/relais possible dans la fenêtre (pas de challenge-réponse),
  au pire floutage — un `allow` rejoué/injecté sans signature Ed25519
  vérifiée ne lève plus rien.
- **`allow` revendiqué par un tiers** : lié à l'empreinte de la clé
  du lieu **et** à une signature Ed25519 de fenêtre vérifiée du
  signal ; ne lève que `no-face`/`no-voice`, scène entière seulement
  si toutes les sources actives exemptent.
- **DoS / faux signaux** : rate-limit GATT implémenté dans la
  référence (1/min/pair + 30/min global) ; faux signal anonyme =
  déni visuel assumé, borné par portée + expiration.
- **Latence** : coût CPU parse+vérification mesuré localement
  (bench, chiffres dans le rapport) ; aucun budget bout-en-bout
  sans matériel réel — I-08 reste ouvert sur ce point.
- **Énumération/présence** : inchangé et assumé — signal public,
  lecture GATT sans appairage, corrélation intra-fenêtre 15 min.
