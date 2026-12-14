# Passe d'attaque — format signé v3 et mode scène (2026-12-14)

Mission sécurité : examiner en lisant le code réel (`crates/`, `sdk-web/`)
les attaques contre le format signé v3 et la sémantique v1 **mode scène**
(signal valide → flouter tous les visages), prouver par tests, corriger
ce qui peut l'être proprement, documenter honnêtement le reste.
Aucun envoi, aucun post, aucun push. Ceci n'est **pas un audit externe**.

Résumé : **5 failles corrigées** (dont 1 critique : `allow` forgé),
**3 limites assumées bornées** (faux signal, relais/rejeu, énumération),
rate-limit GATT implémenté (#15), fuzzing rejouable mis en place (#9),
coût CPU mesuré localement (#16, pas de budget bout-en-bout sans matériel).

---

## 1. `allow` forgé — CRITIQUE, corrigé

**Attaque.** `place_key_hash` est l'empreinte SHA-256 d'une clé
**publique** : elle est publique. `Signal::allows_authenticated` (Rust)
et `allowsAuthenticated`/`decide` (JS) honoraient une entrée `allow`
nommant la bonne empreinte **sans vérifier aucune signature du signal**.
Un relais pouvait donc :

- fabriquer un signal non signé avec `allow: [{scope:"doctor",
  place_key_hash: <empreinte publique du lieu>}]` → exemption accordée
  (prouvé avant correction : `allowsAuthenticated = true`,
  `decide(...).blur = false`) ;
- ou dégrader un signal signé capturé en signal non signé augmenté
  d'un `allow` (downgrade), même résultat ;
- un signal signé HMAC par l'attaquant passait aussi (HMAC invérifiable
  par un tiers).

**Correction.** L'exemption exige désormais, en plus de l'empreinte du
lieu, une **signature Ed25519 de fenêtre vérifiée** sur la canonique v3
du signal (`SPEC.md` §5) :

- Rust : `allows_authenticated` vérifie `verify_ed25519_signal() == Ok(true)` ;
  sans le feature `ed25519`, aucune exemption (fail-safe : flouter).
  Tous les consommateurs héritent du correctif (`PolicyEngine`,
  `honour_with_authenticated_scope`, OpenXR, mesh, audit interne).
- JS : WebCrypto étant asynchrone, `allowsAuthenticated` devient un
  contrôle de liaison documenté comme **insuffisant seul** ;
  `allowsAuthenticatedVerified` + `decideVerified` font le contrôle
  complet ; `decide` n'exempte qu'avec `opts.signalVerified === true` ;
  `mergeSignals` ne conserve l'`allow` que des signaux Ed25519 ;
  `evaluateOpenXrFrame` exige `obs.signalVerified`.
- Preuves : `crates/perimeter-core/tests/attack_pass.rs`
  (`forged_allow_in_unsigned_or_hmac_signal_lifts_nothing`),
  tests unitaires/intégration mis à jour (positif seulement avec
  feature `ed25519` + signature réelle), test JS
  « Attack: forged unsigned allow… » (signé vérifié = exempté,
  altéré après signature = refusé).

**Reste assumé.** Un attaquant peut toujours émettre *son propre*
signal signé portant un `allow` pour le lieu : en mode scène anonyme,
rien ne distingue « une personne consentante » d'un attaquant qui
prétend consentir. La protection tient alors à la règle de scène :
l'exemption n'a lieu que si **toutes** les sources actives exemptent ;
le refus (ou la simple annonce) d'une autre personne présente bloque.
Un capteur qui n'écouterait que le signal exempté en ignorant les
annonces voisines réintroduirait la faille — c'est une exigence de
conformité (SPEC.md §5), pas quelque chose que la crypto peut fermer
sans identité.

## 2. Faux signal = déni visuel (DoS) — assumé, borné

**Exploitable, par construction.** Émettre est gratuit et anonyme :
n'importe qui à portée radio émet un signal valide (signé ou non) et
la scène est floutée. Aucune signature ne distingue un refus légitime
d'un refus forgé sans créer d'identité — le contraire du protocole.

**Bornes en place / ajoutées :**

- durée de vie du signal ≤ 1 h, `issued_at` obligatoire et lié dans la
  canonique v3 ; après expiration + tolérance d'horloge (120 s), plus rien ;
- **annonce BLE bornée des deux côtés** (nouveau) : une annonce forgée
  expirant en 2106 (u32 max) était acceptée par `decode_at`/le scanner
  JS — déni visuel persistant chez un capteur qui la met en cache.
  Désormais rejet si `expires_at > now + 3600 + skew`, et une annonce
  sans drapeau actif n'ouvre aucune connexion GATT ;
- rate-limit GATT (§7) contre le churn de connexions ;
- le pire cas reste un flou inutile, jamais une fuite ; les lieux
  gardent leurs caméras de sécurité (le signal est une demande, pas
  un droit d'extinction).

Preuve : `fake_signal_blurs_scene_but_only_within_bounded_window`,
`ble_advertisement_expiring_in_2106_is_rejected` (+ équivalent JS).

## 3. Relais / amplification / rejeu dans la fenêtre — assumé, borné

**Exploitable dans la fenêtre.** Pas de challenge-réponse en v1 : un
signal capturé (annonce + JSON GATT lisible sans appairage) peut être
rejoué ou relayé (wormhole) ailleurs jusqu'à `expires_at` (≤ 1 h,
+120 s de tolérance d'horloge côté capteur qui honore). L'amplification
est celle du mode scène : un signal relayé floute toute la scène du
lieu d'arrivée.

**Ce qui borne :** expiration courte, rotation 15 min des identifiants
présentés, `ReplayCache` (une lecture GATT par `ephemeral_id`, fenêtre
15 min), liaison annonce ↔ signal (§4), rate-limit (§7). Le rejeu ne
peut que flouter : modifier le signal casse la signature, injecter un
`allow` dans un rejeu non signé ne lève rien (§1).

**Non corrigé (choix v1 documenté) :** preuve de proximité /
distance-bounding, nonce de session signé par l'émetteur. Ce serait un
changement de protocole (émetteur interactif, badge passif exclu) —
à décider explicitement, pas à glisser dans un correctif.

Preuve : `replay_within_window_only_blurs_and_dies_at_expiry`.

## 4. Bait-and-switch annonce ↔ signal, reçu étranger — corrigé

**Attaque.** `GattSession::on_signal_read` ne comparait pas le signal lu
à l'annonce qui avait déclenché la session : un pair usurpant
l'`ephemeral_id` d'une victime (ou relayant son annonce) puis servant
un signal vide/exempté faisait conclure « honorer ce signal » — donc
lever le floutage. Côté JS, le scanner acceptait en outre un signal à
signature Ed25519 **invalide** (`signalVerified: false` mais
`source: 'gatt'`). Et un reçu lu dans la session n'était lié ni au
signal (`signal_hash`) ni à sa fenêtre : reçu d'une autre visite
présenté comme preuve de celle-ci.

**Correction (Rust + JS).** Drapeaux et `expires_at` du signal lu =
ceux de l'annonce, sinon repli sur l'annonce (flouter). Signature
Ed25519 invalide = repli. Reçu retenu seulement si
`signal_hash` correspond et timestamp dans `[issued_at, expires_at]`.

Preuves : `gatt_signal_inconsistent_with_advertisement_falls_back_to_blur`,
`gatt_receipt_for_another_signal_is_discarded`.

## 5. Énumération / présence — assumé (signal public)

**Exploitable à portée radio, par construction.** L'annonce diffuse en
clair drapeaux + expiration + `ephemeral_id` ; la lecture GATT sans
appairage livre `subject` (128 bits, stable dans la fenêtre),
clé publique de fenêtre et entrées `allow` — dont le `scope`
(`"doctor"` révèle un contexte de santé par inférence, SPEC.md §5).
Un observateur peut donc énumérer « quelqu'un ici refuse », suivre le
pseudonyme **dans** la fenêtre de 15 min entre capteurs, et corréler
les rotations par timing/RSSI/MAC si l'OS ne tourne pas la MAC en
synchronie. Le rate-limit borne la reconnexion en boucle (oracle de
présence), pas la première lecture.

**Non corrigeable sans changer le modèle** (signal lisible par tout
capteur anonyme = le principe). Mitigations existantes : rotation
unifiée 15 min, aucun nom/photo/template, puissance faible recommandée,
`allow` à émettre en connaissance du coût. À écrire noir sur blanc
pour les utilisateurs : émettre, c'est annoncer une présence.

## 6. Canonique v3 et parseur — différentiels corrigés

**Canonique v3 : pas de collision trouvée.** Domaine séparé, chaînes
préfixées par longueur u32 BE, entiers u64 BE, drapeaux 1 octet,
`allow` triées et comptées, lie version/subject/drapeaux/`issued_at`/
`expires_at`/algorithme/clé présentée. Injectivité testée sur
2 000 signaux générés (fuzz) + cas d'injection de séparateurs hérités.
Les canoniques v1/v2 à séparateurs ne sont plus signées ni vérifiées.

**Différentiels trouvés et corrigés :**

| Cas | Avant | Après |
|---|---|---|
| Casse hex (`public_key`/`signature_v2`/`signature` en majuscules) | Rust acceptait et produisait une autre canonique/`signal_hash` que JS (qui normalise) | Normalisation minuscules au parse Rust (parité JS), rejet en validation directe, canonique normalisée en défense en profondeur |
| Profondeur JSON | JS acceptait 33 conteneurs, Rust 32 | 32 des deux côtés |
| Entier géant (`9`×100) | Rust rejette (i128), JS acceptait en flottant approché | JS rejette les littéraux entiers > 39 chiffres |
| Taille de document | `parse_json`/`parseJsonStrict` sans plafond ; reçu sans plafond hors GATT | `MAX_JSON_BYTES` = 65 536 (Rust + JS) ; reçu ≤ 768 octets tout transport (Rust + JS) |
| Tolérance d'horloge | `validate_at(now, skew)` acceptait un skew énorme → signal expiré « ressuscité » par un appelant fautif | Skew plafonné à 120 s dans le cœur |

Déjà solides et re-vérifiés par tests : clés dupliquées rejetées y
compris via échappement unicode (`"a"` vs `"\u0061"`), surrogates non
appariés, contrôles non échappés, zéros de tête, `1e999`, `NaN`,
`__proto__` inoffensif, contrebande de champs dans les chaînes,
longueur GATT mensongère/troncature, charset fermé des jetons
canoniques, `allow` borné par le signal, doublons d'`allow` rejetés.

Preuves : `parser_attack_surface`, `canonical_v3_no_separator_collision_and_hex_case_normalized`,
`huge_clock_skew_cannot_resurrect_expired_signal`, test JS
« Attack: parser differentials ».

## 7. Issue #15 — rate-limit GATT : implémenté (core + JS)

`GattRateLimiter` (Rust) / `createGattRateLimiter` (JS), temps injecté,
fenêtre glissante 60 s :

- **1 session/min/pair** (SPEC-GATT §3) — la première lecture légitime
  n'est jamais refusée par cette borne ;
- **30 débuts de session/min global** — borne l'inondation à
  `ephemeral_id` tournants (test : 10 000 pairs → 30 acceptés) ;
- table bornée (256 pairs), refus propre avec `retry_after`, clés de
  pair oubliées après la fenêtre (aucun identifiant stable retenu) ;
- sous refus, la protection d'annonce continue (flouter) : refuser ne
  crée pas de fuite ;
- câblé dans le scanner JS (`createBleScanner`) ; **pas encore câblé
  dans les apps natives, aucun test radio réel** — limite honnête.

## 8. Issue #9 — fuzzing rejouable : en place (substitut déterministe)

`cargo-fuzz` exige nightly, absent ici (stable uniquement, vérifié).
Substitut rejouable sans dépendance : `tests/fuzz_replay.rs`
(PRNG seedé, corpus muté, invariants : jamais de panic, round-trip des
entrées acceptées, aucune exemption sans signature vérifiée,
injectivité canonique v3). Voir `fuzz/README.md`.

- Campagne exécutée : 20 000 itérations (suite normale) +
  **200 000 itérations en release** — aucun panic, aucun échec.
- Reste à faire (contribution) : cibles cargo-fuzz natives sous
  nightly, corpus persistant, fuzz différentiel Rust ↔ JS.

## 9. Issue #16 — budget de latence : coût CPU mesuré, pas de promesse bout-en-bout

Bench local `crates/perimeter-core/examples/bench_latency.rs`
(médiane de 5 lots × 5 000, release). Machine : voir ci-dessous.
**Ne mesure pas** : scan BLE, connexion GATT (bornée à 5 s par la
spec), pipeline caméra, images pré-signal. Aucun budget
« annonce → premier frame flouté » n'est revendiqué sans matériel.

Mesures du 2026-12-14, VM partagée (AMD EPYC 9D25, CPU partagé
1,5 cœur, autres agents actifs — chiffres à re-mesurer sur appareil
cible, surtout Ed25519 dont le coût mesuré ici est anormalement élevé
par rapport au parse) :

| Opération | ns/op (médiane) | µs |
|---|---:|---:|
| Décodage annonce BLE bornée (10 octets) | 5 | 0,01 |
| `Signal::from_json` (parse strict + structure, 405 o) | 16 175 | 16,2 |
| parse + `validate_at` | 17 668 | 17,7 |
| canonique v3 + `signal_hash` (SHA-256) | 2 778 | 2,8 |
| HMAC-SHA-256 verify (canonique v3) | 5 090 | 5,1 |
| `honour` mode scène (4 visages) | 897 | 0,9 |
| `PolicyEngine::evaluate` (1 signal, allow) | 2 605 | 2,6 |
| Ed25519 `verify_strict` (canonique v3, 500/lot) | 13 795 707 | 13 796 |
| parse + validate + Ed25519 verify (572 o) | 8 445 506 | 8 446 |

Même en prenant le chiffre Ed25519 de cette VM au pied de la lettre
(~14 ms), la décision CPU complète reste ≪ 1 frame caméra et ≪ le
délai de session GATT (5 s). Sur matériel cible, la vérification
Ed25519 doit être re-mesurée : si elle y coûtait réellement > 10 ms,
la borne rate-limit (30 sessions/min) la rendrait non amplifiable en
DoS CPU (≤ 0,5 vérification/s en moyenne par capteur).

Lecture honnête : le coût CPU de la décision (parse + validation +
vérification) est négligeable devant les délais radio/OS ; le budget
réel se jouera sur l'intervalle de scan BLE et le pipeline caméra,
à mesurer sur appareils nommés (protocole deux appareils) — I-08
reste ouvert sur ce point.

## 10. Expiration — vérifiée

`issued_at` obligatoire, `1 ≤ expires_at − issued_at ≤ 3600`,
`allow.until ∈ [issued_at, expires_at]`, annonce rejetée si expirée
ou > now + 1 h, tolérance d'horloge plafonnée à 120 s et n'élargissant
jamais une exemption (`until` exact). Révocation = cesser d'émettre ;
le dernier signal meurt en ≤ 1 h (+120 s de tolérance capteur).
Pas de liste de révocation centrale (choix v1, SECURITY.md §3).

## Limites restantes (résumé)

1. Faux signal anonyme = déni visuel, borné (portée, ≤ 1 h, rate-limit).
2. Relais/rejeu dans la fenêtre, pas de preuve de proximité.
3. Énumération de présence + corrélation intra-fenêtre (15 min).
4. Exemption `allow` : un attaquant émettant son propre signal signé
   consentant n'est distinguable que par la règle de scène (toutes
   les sources doivent exempter) — exigence d'implémentation capteur.
5. Pré-empoisonnement du `ReplayCache` (diffuser l'`ephemeral_id`
   d'autrui avant lui) : au pire floutage sans reçu/allow, jamais de
   fuite ; l'éviction sous inondation rouvre un rejeu borné à flouter.
6. Rate-limit et liaison annonce↔signal non câblés/testés sur les
   apps natives ni sur radio réelle ; zéro adopteur, aucun audit externe.
