# PERIMETER — Problèmes de spécification, priorisés, avec correctifs prêts à insérer

**Date :** 2026-12-14 · Relu : `SPEC.md`, `SPEC-V2.md`, `SPEC-GATT.md`,
`SECURITY.md`, `PRIVACY.md` + `crates/perimeter-core/src/lib.rs`.
Chaque problème : sévérité, preuve (fichier §), impact, correctif, et
**texte de remplacement prêt à insérer** (à valider par Amadou / l'audit
doc global — rien n'a été modifié dans les specs d'origine).

Sévérités : **P0** = casse la promesse centrale ou crée un risque pour les
personnes · **P1** = exploitable ou contradictoire, à corriger avant tout
pilote réel · **P2** = ambiguïté/robustesse, à corriger avant standardisation.

---

## Statut au 2026-12-14 — durcissement appliqué (local, aucun push)

Décision du coordinateur appliquée partout : **mode scène /
protection par présence** en v1 ; la protection par personne est
une feuille de route v2+, jamais une promesse v1. Correctifs
intégrés aux specs (`docs/specs/`) **et** au code de référence
(Rust `crates/` + SDK `sdk-web/`), avec tests des deux côtés et
vecteurs croisés Rust/JS épinglés. Rupture assumée avant tout
pilote : les signatures émises sur les anciennes chaînes à
séparateurs sont invalides (canonique v3 seule signée).

| # | Statut | Détail |
|---|---|---|
| I-01 | **Corrigé + testé** | Mode scène écrit (SPEC §7.1), `PairingMode::Scene`/`pairing:"scene"`, `"person"` rejeté au parse, agrégation de scène Rust + SDK, indicateur « scene protected ». Par-personne = roadmap v2+. |
| I-02 | **Corrigé + testé** | Rotation unifiée 15 min (MAC, `ephemeral_id`, `subject` 128 bits, clé de fenêtre présentée ; maîtresse 30 j jamais présentée), `expires_at` arrondi à la fenêtre, ne pas journaliser. Limite assumée : émettre annonce une présence à portée radio ; corrélation par contexte possible. |
| I-03 | **Corrigé + testé** | Canonique v3 binaire (domaines séparés, longueurs préfixées) seule signée/vérifiée, lie `issued_at`, algorithme, clé présentée, `allow` triées/comptées ; charset fermé `^[a-z0-9][a-z0-9-]{0,63}$` pour `subject`/`scope`/`place_id`. Anciennes chaînes héritées, plus jamais signées. |
| I-04 | **Corrigé + testé** | Parseur JSON strict RFC 8259 des deux côtés (Rust déjà strict ; SDK : nouveau `src/json.js`, doublons rejetés à tout niveau), plafond 768 octets, entiers stricts. |
| I-05 | **Corrigé + testé** | `allow` authentifié par `place_key_hash` (SHA-256 de la clé du lieu) ; sans empreinte = jamais honoré, mot seul = rien ; lève `no-face`/`no-voice` seulement, jamais `no-identify`/`no-retain` ; borné par le signal ; refus d'autrui gagne. Preuve de possession = reçu signé par le lieu. |
| I-06 | **Corrigé + testé** | `issued_at` obligatoire, durée 1 s–1 h, `allow` borné par le signal, révocation = arrêt d'émission + expiration courte (SPEC §8.8, SPEC-V2 §7), aucune liste centrale. |
| I-07 | **Partiel** | Corrigé : définitions des compteurs, `pairing`, hash domaine+v3, `ok()` exclut signature invalide, `honoured_all_seen` exige `cameras_seen > 0`, « affirmation attribuable, pas preuve ». Limite assumée : pas de nonce secret ; `signal_hash` reste un enregistrement de présence à ne pas journaliser/publier brut. |
| I-08 | **Limite assumée (spec)** | Exigence écrite (protéger dès la 1re annonce, hystérésis locale) ; aucun budget de latence chiffré ni mesuré sur matériel réel. |
| I-09 | **Partiel** | Modes d'échec alignés sur le mode scène (annonce = protection de prudence). Limite assumée : bits réservés BLE toujours rejetés au parse, pas de floutage de prudence sur annonce future inconnue. |
| I-10 | **Partiel** | Faux signaux = DoS visuel assumé, borné par la portée et l'expiration ≤ 1 h ; limite de débit GATT **implémentée** dans la référence (1/min/pair + 30/min global, Rust + JS, passe d'attaque 2026-12-14), non câblée dans les apps natives ni testée sur radio. |
| I-11 | **Corrigé (spec)** | Deux rôles GATT distincts personne (signal) / lieu (reçu) ; reçu lu en connexion séparée initiée par la personne ou QR ; jamais d'écriture sur l'appareil de la personne. Non testé sur radio réelle. |
| I-12 | **Corrigé + testé** | `.well-known` réservé aux lieux ; parseurs rejettent tout document avec `subject` ; QR/NFC n'encode jamais un signal de personne ; badge sans identifiant imprimé stable. |
| I-13 | **Partiel** | Anti-downgrade structurel (clé/signature sans `sig_alg="ed25519"` = invalide, algorithme lié dans la canonique v3, niveau de preuve affiché) ; HMAC déprécié comme preuve tierce. Limite assumée : signal non signé toujours accepté en mode scène (choix délibéré). |
| I-14 | **Spec seulement** | Mineurs/coercition/absence ≠ consentement écrits (SPEC §8.7). Aucun mécanisme technique ne distingue un refus libre d'un refus forcé : limite assumée. |
| I-15 | **Spec seulement** | Sémantique scène des drapeaux et des dérivés écrite (SPEC §4) ; règle d'or étendue aux drapeaux inconnus, pas aux autres champs (limite assumée). |
| I-16 | **Partiel** | Corrigé + testé : refus d'autrui gagne, `allow` d'autrui ne lève rien, intersection authentifiée en fusion. Non traité : même `subject` contradictoire signalé ; signal tout-à-`false` non émis (côté émetteur). |
| I-17 | **Partiel** | Bornes et fenêtres de validité testées (`now == expires_at` valide). Non traité : tolérance d'horloge ±120 s normative, déclaration `clock:"untrusted"`/`place_key:"unverified"` dans le reçu. |
| I-18 | **Partiel** | Bornes numériques corrigées (u32 rejeté jamais tronqué, plafond 768/770 mesuré, MTU fragmenté = normal en spec). Non testé : radio/MTU réels entre appareils. |
| I-19 | **Non résolu (limite assumée)** | Distribution/rotation de la clé du lieu au-delà du manifeste `.well-known` non résolue ; risque d'usurpation documenté (SPEC-V2 §5.1). |
| I-20 | **Partiel** | `docs/specs/` réalignées (8 fichiers) + copies archivées `wave-v05-docs/` bandeautées. **Hors périmètre de ce chantier, non réalignés :** `PRIVACY.md`, `SECURITY.md`, README racine et guides — à traiter par le coordinateur. |
| I-21 | **Partiel** | Vecteurs dorés régénérés et épinglés des deux côtés (canonique v3, hash, signatures, Merkle, rotation Rust/JS identiques) ; pas de suite de vecteurs de parse normative publiée séparément pour un tiers. |


---

## P0 — À trancher avant tout pilote avec de vraies personnes

### I-01 · P0 · L'appariement signal ↔ visage/voix n'est pas spécifié

**Preuve.** SPEC §7 : « appliquer : si `no-face`, flouter la région du
visage » ; `honour(signal, now, face_regions)` de référence retourne
*toutes* les régions passées, sans lien avec l'émetteur. Aucune règle :
distance/RSSI, direction, nombre de personnes, voix parmi d'autres voix.
**Impact.** Dans une foule, une caméra conforme doit choisir entre
flouter tout le monde (déni de service visuel, incitation à ignorer le
protocole), ne flouter personne de façon fiable (fausse promesse), ou
identifier pour apparier (contraire à `no-identify`, SPEC §8.4).
C'est le problème central du protocole ; les specs le contournent.
**Correctif.** Assumer un mode par défaut sûr et explicite, et nommer les
modes avancés comme non résolus.

> **Texte à insérer (SPEC.md, nouveau §7.1) :**
> ### 7.1 Appariement — limite connue et comportement par défaut
> PERIMETER ne sait pas, à lui seul, *quel* visage ou *quelle* voix
> appartient à l'émetteur d'un signal. Tant qu'un mécanisme d'appariement
> respectueux (proximité mesurée, direction, geste de la personne) n'est
> pas spécifié et évalué, une caméra conforme applique le **mode sûr** :
> si au moins un signal valide demande `no-face`, **tous les visages du
> champ sont floutés** ; si `no-voice` est demandé et que les voix ne
> peuvent pas être séparées de façon fiable, **tout l'audio de la scène
> est coupé/non transcrit**. Le reçu indique le mode appliqué
> (`pairing: "scene"`). Un mode par-personne (`pairing: "person"`) ne
> peut être revendiqué que si le mécanisme est documenté, local,
> éphémère, et n'utilise ni reconnaissance faciale ni empreinte vocale.
> Ne jamais annoncer une protection par-personne en mode scène.

### I-02 · P0 · Le signal est un identifiant traçable (subject, clé 30 j, expirations)

**Preuve.** `subject` : « change à chaque session » sans définition ni
durée max (SPEC §3.1) ; `public_key` stable 30 jours, lisible par
n'importe quel client GATT (SPEC-V2 §4.3, SPEC-GATT §2.3) ;
`expires_at` à la seconde, sans borne, constant entre rotations ;
rotation `ephemeral_id` non synchronisée avec la MAC (SPEC-V2 §2.3–2.4) ;
`allow.scope` en clair. Contredit PRIVACY « aucun identifiant stable »
et SPEC-GATT §4 (« ne peut pas relier »).
**Impact.** Suivi d'une personne entre lieux et jours par tout capteur
curieux ou scanner passif ; révélation de contexte (`doctor`).
**Correctif.** Tout ce qui est émis tourne ensemble, vite ; rien de stable
ne sort de l'appareil par défaut.

> **Texte à insérer (SPEC-V2.md, remplace §2.4 et complète §4.3) :**
> Tous les identifiants émis tournent **ensemble, au même instant** :
> adresse MAC (via l'OS), `ephemeral_id`, `subject`, et — si une clé
> Ed25519 est présentée — la clé présentée. Période maximale :
> **15 minutes**, et à chaque activation/désactivation et changement de
> drapeaux. `subject` est aléatoire (≥ 128 bits, encodé hex), jamais
> choisi par l'utilisateur, jamais réutilisé. `expires_at` est arrondi
> à la fin de la fenêtre de rotation courante afin de ne pas corréler
> deux fenêtres. La clé Ed25519 de 30 jours ne quitte jamais l'appareil :
> ce qui est présenté aux capteurs est une **clé de fenêtre** dérivée ou
> éphémère, détruite à la rotation. Un capteur ne doit journaliser aucun
> de ces identifiants au-delà de la session. Émettre reste annoncer une
> présence : la rotation borne le suivi, elle ne le supprime pas face à
> un observateur continu (voir SECURITY.md).

*Note d'implémentation :* une clé de fenêtre auto-signée ne prouve que la
continuité dans la fenêtre — c'est exactement le niveau de preuve honnête
d'un signal anonyme. Si une preuve plus forte est voulue (EUDI), elle doit
être un mode séparé, explicite, assumé comme identifiant.

### I-03 · P0 · Collisions dans les chaînes canoniques (injection de séparateurs)

**Preuve.** Canoniques SPEC §3.2 / SPEC-V2 §4.2 / §5.1 : champs séparés
par `|`, `allow` par `,` et `scope:until`. Or `subject` n'interdit que
les espaces ; `scope` et `place_id` sont des chaînes libres sans charset
ni longueur max. Un `scope` contenant `|`, `,` ou `:` rend la canonique
ambiguë : deux signaux différents peuvent produire la même chaîne signée
(transplantation de signature, `allow` forgé). `issued_at` est hors
canonique (modifiable sans invalider la signature). Le tri des `allow`
(chaînes `"scope:until"` triées lexicographiquement dans le code) n'est
pas spécifié : une autre implémentation triant par `(scope, until)`
produira des signatures incompatibles. `signal_hash` utilise la canonique
v1 même pour un signal Ed25519 : il ne lie ni `public_key` ni `sig_alg`.
**Impact.** Signatures et reçus contournables sans casser Ed25519.
**Correctif.** Restreindre les charsets *et* préfixer par les longueurs ;
spécifier le tri ; lier le hash à la canonique réellement signée.

> **Texte à insérer (SPEC.md §3.2, remplace le paragraphe) :**
> `subject`, chaque `scope` et `place_id` matchent
> `^[a-z0-9][a-z0-9-]{0,63}$` ; tout autre contenu rend le signal/reçu
> invalide. La chaîne canonique préfixe chaque champ variable par sa
> longueur en octets : `PERIMETER-1|<len>:<subject>|<0/1>|…`. Les
> entrées `allow` sont triées par `(scope, until)` croissants, doublons
> interdits. `issued_at`, s'il est présent, fait partie de la canonique.
> Le `signal_hash` d'un reçu est le SHA-256 de la canonique du mode de
> signature effectivement présenté (v1 ou v2), préfixée par `sig_alg`.

### I-04 · P0 · Parseur de référence ≠ JSON : différentiel exploitable

**Preuve (code).** `get_str_field` cherche la première occurrence de
`"subject"` n'importe où (y compris dans une valeur ou un objet inconnu) ;
clés dupliquées = première gagne (JSON usuel : dernière) ; `\uXXXX` est
décodé en `uXXXX` littéral ; `get_bool_field` accepte `truex` ;
`get_u64_field` tronque `123.9` en `123` et rejette les négatifs en
« champ manquant » ; `escape_json` n'échappe pas les caractères de
contrôle. `decode_gatt_signal` ne valide pas (contraire à SPEC-GATT
§2.2) ; `BleAdvertisement::decode` ne rejette pas l'expiré (contraire à
SPEC-V2 §2.2). `subject.len()` compte des octets, la spec dit
« caractères ». Aucune taille max hors GATT (`allow` non borné).
**Impact.** Deux caméras conformes peuvent comprendre deux signaux
différents du même JSON ; un attaquant fabrique un signal « protecteur »
pour le vérificateur et « permissif » pour la caméra (ou l'inverse).
**Correctif.** Spécifier un parse strict et l'implémenter (vrai parseur
JSON ou sous-ensemble normatif testé par vecteurs).

> **Texte à insérer (SPEC.md §3.1, règles de parse) :**
> Le signal est du JSON strict (RFC 8259). Sont **invalides** : clés
> dupliquées, types incorrects (`flags` non booléens, dates non entières
> ou négatives), `allow` de plus de 8 entrées, JSON de plus de 512 octets
> quel que soit le transport, caractères de contrôle non échappés.
> Les champs inconnus sont ignorés, mais ne doivent pas contenir de clés
> dupliquant un champ connu à un autre niveau. Toute implémentation
> publie ses résultats sur les vecteurs de test de parse du dépôt.
> Décoder n'est pas valider : un signal décodé mais non validé
> (expiration, charset, signature) ne doit produire ni honneur par
> personne ni reçu signé — seulement, le cas échéant, le floutage de
> prudence en mode scène.

### I-05 · P0 · `allow` non authentifié et sémantique indéfinie

**Preuve.** SPEC §5 : `scope` libre, « le lieu qui l'invoque doit afficher
ce scope » — aucune preuve que la caméra est ce lieu. Quels drapeaux un
`allow` lève-t-il ? Non dit. `honour()` ignore `allow` ; `allows()` existe
mais n'est relié à aucune décision. Un `allow` rejoué/copié vaut pour
quiconque prononce le mot `doctor`.
**Impact.** La protection tombe dès qu'un capteur revendique le bon mot ;
et inversement l'exception légitime (médecin) ne fonctionne pas dans la
référence.
**Correctif.** Lier l'exception à la clé du lieu et borner son effet.

> **Texte à insérer (SPEC.md §5, remplace la liste) :**
> Une entrée `allow` nomme un `scope` **et** l'empreinte de la clé
> publique du lieu autorisé (`place_key_hash`, SHA-256 hex). Elle n'est
> honorée que par un capteur prouvant la possession de cette clé (reçu
> signé, SPEC-V2 §5.1) et affichant le scope à la personne. Elle ne lève
> que `no-face` et `no-voice` **pendant** la fenêtre `until` ; elle ne
> lève jamais `no-identify` ni `no-retain`, pour personne, y compris le
> lieu nommé. Sans `place_key_hash` (signaux anciens), l'entrée est
> ignorée. Durée maximale d'un `allow` : 24 h.

### I-06 · P0 · Aucune révocation, aucune borne de durée de vie

**Preuve.** SPEC §11 promet « révocation d'un signal » en PERIMETER-2 ;
SPEC-V2 §7 la déclare hors scope. `expires_at` sans maximum (BLE u32 :
valide jusqu'en 2106 ; JSON u64 tronqué silencieusement en u32 à
l'encodage BLE, `expires_at as u32`). QR imprimé, signal lu en GATT,
`.well-known` en cache : tous rejouables jusqu'à expiration.
**Impact.** Retirer son consentement ou corriger une erreur est
impossible ; un badge d'enfant photographié reste une balise.
**Correctif.** Durées courtes obligatoires plutôt qu'une liste centrale.

> **Texte à insérer (SPEC.md §3.1 + SPEC-V2 §7) :**
> Durée de vie maximale d'un signal : **1 heure** (`expires_at -
> issued_at ≤ 3600`, `issued_at` obligatoire). Un signal plus long est
> invalide, pas seulement ignoré. Les transports imprimés (QR/NFC)
> n'encodent jamais un signal : ils encodent un pointeur éphémère ou
> rien ; un badge sans horloge émet en BLE avec rotation et ne porte
> aucun identifiant imprimé stable. Il n'y a pas de liste de révocation
> centrale : la révocation, c'est l'expiration courte + l'arrêt
> d'émission. Tout document affirmant le contraire est à corriger.

---

## P1 — Avant tout pilote réel

### I-07 · P1 · Reçu : sémantique floue, hash-oracle, `ok()` trompeur

**Preuve.** `cameras_seen/honoured/stored` non définis (qu'est-ce qu'une
caméra « vue » ? honoré par drapeau ou tout-ou-rien ? `stored` inclut-il
buffer, miniature, embedding, transcription, sauvegarde, journal ?).
`signal_hash` non salé sur canonique à faible entropie (16 combinaisons
de drapeaux) = oracle de confirmation de présence. `place_id`+
`timestamp` = enregistrement de présence. Code : `ReceiptCheck::ok()`
ignore `camera_signature_valid == Some(false)`.
**Correctif.**

> **Texte à insérer (SPEC-V2.md §5) :**
> `cameras_seen` compte les capteurs ayant lu le signal complet ;
> `honoured` ceux ayant appliqué **tous** les drapeaux demandés en mode
> déclaré (`pairing`) ; `stored` compte tout artefact dérivé conservé
> après la session (image, son, miniature, embedding, transcription,
> journal nominatif) — 0 est la seule valeur conforme si `no-retain`.
> Le reçu contient un `nonce` aléatoire de 128 bits fourni par
> l'appareil de la personne ; `signal_hash` est calculé avec ce nonce
> (HMAC) pour ne pas servir d'oracle. Un reçu dont la signature est
> présente mais invalide est **rejeté**, jamais affiché « ok ». Le reçu
> est une affirmation attribuable du lieu, pas une preuve qu'aucune
> autre caméra n'a enregistré : cette phrase figure dans l'interface.

### I-08 · P1 · Latence : capture avant signal, images pré-signal

**Preuve.** Annonce 200–500 ms + scan d'arrière-plan bridé par iOS/Android
(non mentionné) + GATT jusqu'à 5 s (SPEC-GATT §3) ; SPEC §7 « avant ou
pendant » sans budget ni sort des images déjà captées/identifiées.
Rotation/expiration en pleine session non traitées.
**Correctif.**

> **Texte à insérer (SPEC.md §7) :**
> Budget d'honorement : le floutage de prudence (mode scène) s'applique
> dès la première annonce valide, sans attendre la lecture GATT.
> Toute image/son capté dans les **10 secondes** précédant la détection
> et concernant la scène est traité comme s'il avait été capté après
> (flouté, non identifié, non conservé si `no-retain`) ou détruit.
> À la disparition du signal, la protection se prolonge **30 secondes**
> (hystérésis) avant retour au comportement normal. Une caméra qui ne
> peut pas tenir ce budget le déclare dans son reçu
> (`latency: "unbounded"`) au lieu de se dire conforme.

### I-09 · P1 · Trois modes d'échec contradictoires

**Preuve.** Drapeau incompris → traité `no-retain` (SPEC §4) ; champ
inconnu → ignoré (SPEC §3.1) ; bit réservé BLE → annonce ignorée
(SPEC-V2 §2.2) ; version inconnue → rejetée ; signal expiré → ignoré
« pas une erreur » mais `validate()` rend `Err(Expired)`.
**Impact.** Un futur drapeau protecteur serait ignoré par les anciennes
caméras exactement là où il compte ; un attaquant joue sur les écarts.
**Correctif.** Une seule règle : inconnu = plus protecteur, jamais moins.

> **Texte à insérer (SPEC.md §4, règle d'or étendue) :**
> Tout élément incompris — drapeau, bit réservé, champ de protection
> inconnu, version future lisible — est traité dans le sens le plus
> protecteur pour la personne (au minimum : floutage scène + rien de
> conservé), jamais ignoré. Seul un signal illisible ou expiré est
> ignoré, et son absence ne vaut jamais consentement.

*Conséquence assumée :* changer le rejet des bits réservés BLE en
floutage de prudence rend les futurs drapeaux rétro-protecteurs.

### I-10 · P1 · Déni de service : faux signaux en masse, GATT illimité

**Preuve.** Émission gratuite et anonyme, aucun plafond spécifié ;
connexions GATT sans authentification ni limite (SPEC-GATT §2.3, §4) :
drain de batterie de l'émetteur, oracle de présence par reconnexion.
**Correctif.**

> **Texte à insérer (SPEC-GATT.md §3 + SPEC.md §7) :**
> Un émetteur accepte au plus **1 connexion GATT par minute** et ne sert
> le signal complet qu'à un client ayant d'abord vu l'annonce courante ;
> au-delà, il refuse silencieusement. Un capteur borne le nombre de
> signaux traités par fenêtre (au-delà : mode scène, saturation déclarée
> dans le reçu `saturated: true`) et ne doit ni planter ni cesser de
> flouter sous flood. Émettre de faux signaux pour rendre une scène
> inutilisable est un abus documenté : les lieux peuvent exiger le mode
> scène plutôt que par-personne, mais ne peuvent pas exiger l'absence
> de signal comme condition d'accès sans le dire publiquement.

### I-11 · P1 · Flux GATT du reçu impossible tel qu'écrit

**Preuve.** SPEC-GATT §2.2–2.3 : caractéristique reçu en lecture seule,
« la caméra écrit son dernier reçu, la personne le lit » ; §3 étape 7 :
lecture du reçu avant déconnexion… de l'appareil de la personne, où
aucune écriture n'est permise et où le reçu n'existe pas encore. Deux
serveurs (personne/lieu) sous le même UUID, non distingués.
**Correctif.** Choisir un sens et l'écrire : recommandé — le lieu est
serveur GATT pour le reçu, la personne est cliente ; ou remise du reçu
par QR affiché. Ne jamais écrire sur l'appareil de la personne.

> **Texte à insérer (SPEC-GATT.md §1) :**
> Il y a deux rôles GATT distincts, jamais confondus : l'appareil de la
> **personne** sert le signal (lecture seule) ; l'appareil du **lieu**
> sert le reçu (lecture seule). Aucun capteur n'écrit jamais sur
> l'appareil d'une personne. La lecture du reçu est une connexion
> séparée, initiée par la personne, ou une remise hors BLE (QR).

### I-12 · P1 · `.well-known` : personne et lieu confondus, fuite réseau

**Preuve.** SPEC §6.1 (signal du sujet récupérable) vs §6.2 (politique du
lieu, format absent) ; `place_public_key` apparaît en SPEC-V2 §5.1 sans
schéma ; récupération par la caméra = IP + horodatage chez l'hébergeur,
cache/révocation non spécifiés, domaine = identifiant stable.
**Correctif.**

> **Texte à insérer (SPEC.md §6.2) :**
> `/.well-known/perimeter` est réservé aux **lieux** (politique + clé
> publique + liste des capteurs ; schéma en annexe). Une personne ne
> publie jamais son signal à une URL stable. Un capteur ne récupère
> aucun fichier au nom d'une personne détectée. Réponses du lieu :
> `Cache-Control: max-age=300`, HTTPS obligatoire, aucun journal
> d'accès nominatif conservé.

### I-13 · P1 · Signature optionnelle, downgrade, HMAC sans vérificateur

**Preuve.** HMAC avec secret d'appareil : aucun tiers ne peut vérifier
(SPEC §6.4 affirme le contraire) ; Ed25519 optionnelle et auto-signée ;
retirer `sig_alg/public_key/signature_v2` dégrade un signal signé en
signal accepté non vérifiable ; rotation de clé invérifiable par un
capteur qui découvre la clé (aucune date de naissance de clé signée).
**Correctif.**

> **Texte à insérer (SPEC-V2.md §4.1) :**
> Une signature auto-signée prouve la continuité d'un pseudonyme dans sa
> fenêtre, rien d'autre : ni identité, ni unicité, ni honnêteté.
> Le HMAC v0.1 est un contrôle d'intégrité local, pas une preuve pour un
> tiers ; il est déprécié. Un reçu ne peut revendiquer « signal vérifié »
> que si la signature de fenêtre a été vérifiée ; tout downgrade est
> affiché comme tel. Brancher une clé d'identité (EUDI) est un mode
> séparé, opt-in, présenté comme identifiant.

### I-14 · P1 · Mineurs, coercition, absence de signal

**Preuve.** Aucune mention dans les 5 documents, alors que les lieux
visés incluent les écoles (SPEC §5, §10) et le badge ~2 € (SPEC §6.1).
**Correctif.**

> **Texte à insérer (SPEC.md §8, nouveaux points) :**
> 7. **Mineurs.** Un signal émis pour un mineur l'est sous la
>    responsabilité de son représentant ; il ne contient aucun
>    identifiant imprimé, tourne comme celui d'un adulte, et ne peut pas
>    porter d'`allow` permanent (école incluse : fenêtre bornée,
>    renouvelée). Le signal d'un enfant ne doit servir ni à le suivre ni
>    à prouver sa présence.
> 8. **Absence ≠ consentement.** Ne pas émettre (pas d'appareil,
>    batterie, choix, interdiction subie) ne vaut jamais autorisation
>    d'identifier ou de conserver. Émettre ne vaut jamais suspicion.
>    Un lieu qui interdit le signal ou impose une exception le publie
>    dans sa politique `.well-known`.

### I-15 · P1 · Sémantique des drapeaux et dérivés

**Preuve.** `no-identify` sans `no-retain` : visage conservé net,
identifiable demain. `no-voice` : enregistrement, transcription,
empreinte vocale non distingués. `no-retain` : dérivés (embedding,
miniature, sauvegarde, journal) non listés ; « effacer les images déjà
prises dans la session » (SPEC §4) invérifiable et sans borne.
Qualité de flou non spécifiée (référence : box blur rayon 3).
**Correctif.**

> **Texte à insérer (SPEC.md §4) :**
> `no-identify` implique l'interdiction de créer ou conserver tout
> gabarit (embedding visage/voix) et, si l'image est conservée, elle
> l'est floutée. `no-voice` interdit enregistrement, transcription et
> empreinte vocale. `no-retain` couvre l'original et tout dérivé,
> journaux nominatifs inclus, sauvegardes comprises ; la seule trace
> admise est le reçu remis à la personne. Le floutage doit rendre le
> visage non reconnaissable par un humain et par les modèles courants
> (pixelisation forte ou masque opaque ; un flou léger réversible
> n'est pas conforme).

---

## P2 — Avant standardisation

- **I-16 · Conflits fins.** Même `subject`, drapeaux contradictoires :
  retenir l'union la plus protectrice et le signaler ; `allow` de A ne
  lève jamais la protection de B dans la même scène (mode scène :
  le refus gagne). Signal tout-à-`false` : ne pas émettre (présence
  divulguée pour rien).
- **I-17 · Horloges et hors-ligne.** Tolérance d'écart spécifiée
  (±120 s), `issued_at` dans le futur au-delà = invalide ; capteur
  hors-ligne : il honore sur annonce + GATT sans réseau, et déclare
  `place_key: "unverified"` s'il n'a pas pu vérifier la clé du lieu ;
  `.well-known` injoignable = politique inconnue, jamais « conforme ».
- **I-18 · Bornes numériques.** `expires_at` JSON > u32 rejeté (pas
  tronqué) ; compteurs de reçu bornés et monotones par session ;
  `place_id` charset restreint (voir I-03) ; MTU GATT : corriger
  SPEC-GATT §6 (lecture fragmentée = comportement normal, pas une
  hypothèse ≥ 515 octets) et tester sur appareils réels avant toute
  affirmation radio.
- **I-19 · Clé du lieu.** Publication : TOFU assumé ou ancrage HTTPS du
  domaine du lieu ; rotation avec chevauchement signé par l'ancienne
  clé ; compromission = publication d'une nouvelle clé + mention datée
  dans `.well-known` ; sans cela, reçu affiché « lieu non vérifié ».
- **I-20 · Docs à réaligner.** PRIVACY à réécrire en v0.4 (GATT, reçu,
  clé de fenêtre, présence annoncée) ; SECURITY §1/§3 à corriger
  (rejeu, « 15 min ») ; SPEC §11 vs SPEC-V2 §7 (révocation) à trancher
  dans le sens I-06 ; nommage des versions (JSON `PERIMETER-1` dans un
  signal « PERIMETER-2 ») à clarifier avant qu'un tiers implémente.
- **I-21 · Vecteurs de test.** Publier des vecteurs normatifs : parse
  (I-04), canoniques (I-03), BLE, reçu, conflits, expirations limites
  (`now == expires_at` : valide — le dire), pour que « conforme » soit
  testable par un tiers sans lire le Rust.

## Ordre de traitement recommandé

1. Trancher I-01 (mode scène assumé) — tout le discours public en dépend.
2. I-02 + I-06 (rotation unifiée, durées courtes) — avant tout pilote.
3. I-03 + I-04 + I-21 (canoniques, parse strict, vecteurs).
4. I-05, I-07, I-08, I-11 (allow, reçu, latence, GATT).
5. Le reste en P1/P2, puis réalignement des docs (I-20).
