# PERIMETER-1 — Spécification

**Version :** PERIMETER-1 (v0.1, 2026-12-07 ; durcissement du
2026-12-14 : mode scène, rotation unifiée 15 min, canonique v3,
`allow` authentifié, durée bornée — voir §11)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Auteur :** Amadou, développeur solo. Licence : Apache-2.0.
**Principe :** petit, lisible par une personne. Licence du protocole gratuite ; mise en œuvre (intégration, tests, panneau, droits) à la charge de l'adoptant.
Comme `robots.txt` : un protocole, pas une app.

---

## 1. But

Donner à une personne un moyen **lisible par une machine** de dire,
dans le monde physique :

> « Ne capte pas mon visage. Ne m'identifie pas.
> Ne retiens rien de moi. N'utilise pas ma voix. »

…et donner à une caméra, des lunettes ou un robot **configurés
pour le respecter** un moyen de répondre à cette demande sur
l'appareil et d'émettre un reçu **déclarant** ce qu'ils ont fait.
Le reçu déclare ; la signature attribue la déclaration. Aucun
reçu ne prouve qu'une caméra cachée ou malhonnête n'a rien
enregistré.

**Sémantique v1 (décision du coordinateur, 2026-12-14) : protection par présence / mode scène.** Un signal présent déclenche la protection de toute la scène — cadre entier masqué, tous les visages masqués, ou capture suspendue — sans identifier qui a émis. La protection ciblée par personne (ne flouter que l'émetteur parmi d'autres) est une feuille de route v2+, jamais une promesse v1. Aucun fabricant ni lieu n'a encore adopté PERIMETER.

PERIMETER ne crée pas un droit. C'est un **signal technique
volontaire**, qui ne remplace ni le consentement, ni le RGPD, ni
le droit à l'image, et ne s'impose ni aux caméras de sécurité,
ni aux capteurs qui ne l'ont pas adopté.

## 2. Ce que PERIMETER n'est pas

- Pas une app à ouvrir, pas un assistant, pas un vérificateur
  de vérité, pas une messagerie, pas un paiement.
- Pas une base de données de visages : aucun visage n'est
  uploadé, jamais.
- Pas un droit opposable aux caméras de sécurité / CCTV
  (voir §8).
- Pas une identité : le signal ne contient ni nom, ni photo,
  ni empreinte. L'EUDI Wallet n'est pas intégré (voir §6.4) et
  aucune identité n'entre dans le signal.

## 3. Le signal

### 3.1 Format JSON

Exemple (signal de fenêtre éphémère, jamais publié à une URL
stable — `.well-known/perimeter` est réservé aux lieux, §6.2) :

```json
{
  "version": "PERIMETER-1",
  "subject": "ephemeral-b4add7b7adfe70b07b22657c9f61cab1",
  "flags": {
    "no-face": true,
    "no-voice": true,
    "no-identify": true,
    "no-retain": true
  },
  "allow": [
    { "scope": "doctor", "until": 1798765200,
      "place_key_hash": "e0e77a507412b120f6ede61f62295b1a7b2ff19d3dcc8f7253e51663470c888e" }
  ],
  "issued_at": 1798761600,
  "expires_at": 1798765200,
  "signature": null
}
```

| Champ | Type | Obligatoire | Rôle |
|---|---|---|---|
| `version` | chaîne | oui | Doit valoir exactement `"PERIMETER-1"`. Toute autre version est rejetée. |
| `subject` | chaîne | oui | Pseudonyme **éphémère de fenêtre** : un émetteur conforme génère `ephemeral-` + 128 bits hex, tourné toutes les 15 min avec l'annonce BLE et la clé présentée (SPEC-V2 §2.4). Le parseur de référence n'impose que le jeu de caractères fermé `^[a-z0-9][a-z0-9-]{0,63}$` (les fixtures de test à `subject` court parsent donc, sans être des émetteurs conformes). Jamais un nom, jamais une photo, jamais stable. |
| `flags` | objet | oui | Les 4 drapeaux (§4). Drapeau absent = `false` ; l'objet `flags` lui-même est obligatoire. |
| `allow` | tableau | non | Exceptions authentifiées avec expiration (§5), 8 entrées maximum. Défaut : `[]`. |
| `issued_at` | entier Unix (s) | **oui** | Émission. Obligatoire : sans lui, la durée de vie ne peut pas être bornée. |
| `expires_at` | entier Unix (s) | oui | Fin de validité. `1 ≤ expires_at − issued_at ≤ 3600` (1 h maximum) et `expires_at ≤ 2^32−1`. |
| `signature` | chaîne hex ou `null` | non | HMAC-SHA-256, intégrité locale seulement (§6.4). Présente = 64 hex exactement. |
| `sig_alg` / `public_key` / `signature_v2` | chaînes | non | Ed25519 (SPEC-V2 §4) : les trois ensemble ou aucun ; une clé présentée sans `sig_alg="ed25519"` est invalide (anti-downgrade). |

Règles de parse (implémentées dans `perimeter-core` et le SDK
web, parseur JSON strict RFC 8259 des deux côtés) :
- document ≤ **768 octets** ; clés JSON dupliquées rejetées à
  tout niveau ; queue parasite, virgules traînantes, contrôles
  non échappés et nombres mal formés rejetés ;
- les champs inconnus sont ignorés ; l'ordre des champs n'a pas
  d'importance ;
- `version`, `subject`, `flags`, `issued_at`, `expires_at`
  manquants = signal invalide ;
- `subject`, `allow[].scope` et `place_id` (reçu) : jeu de
  caractères fermé `^[a-z0-9][a-z0-9-]{0,63}$` — aucun
  séparateur, aucun contrôle, aucun Unicode ambigu ;
- entiers stricts (pas de flottant, pas de négatif, pas de
  chaîne) ; `expires_at > 2^32−1` rejeté, jamais tronqué ;
- un signal expiré (`now > expires_at`) ou pas encore valide
  (`now < issued_at`) est **ignoré** par la politique, pas une
  erreur de parse. **Tolérance d'horloge (I-17, 2026-12-14)** :
  la politique applique par défaut une tolérance de **±120 s,
  bornes incluses** (±120 valide, ±121 ignoré) à `issued_at` et
  `expires_at`, pour absorber les horloges d'appareils décalées.
  Elle n'élargit jamais la durée de vie maximale (1 h), jamais
  l'exemption `allow` (`until` exact) et jamais la vérification
  de signature ; un appelant peut exiger l'exactitude
  (`maxSkewSecs: 0` / `validate_at(now, 0)`), et aucune tolérance
  supérieure à 120 s n'est acceptée.

### 3.2 Forme canonique signée (v3)

Depuis le durcissement du 2026-12-14, **seule la forme canonique
v3 est signée et vérifiée** (HMAC comme Ed25519) : encodage
binaire sans ambiguïté, domaines séparés, chaînes préfixées par
leur longueur (u32 BE), entiers u64 BE, drapeaux en 1 octet
bitmask (bit0 `no-face`, bit1 `no-voice`, bit2 `no-identify`,
bit3 `no-retain`).
Elle lie `version`, `subject`, les 4 drapeaux, `issued_at`,
`expires_at`, l'algorithme effectif, la clé publique présentée
(ou son absence) et les entrées `allow` triées par
`(scope, until, place_key_hash)` avec leur nombre. Aucune
collision par séparateur n'est possible : deux signaux distincts
ne partagent jamais la même forme canonique.

Les anciennes chaînes texte à séparateurs
(`PERIMETER-1|<subject>|…`, `PERIMETER-2|…`) sont **héritées** :
conservées en lecture pour diagnostic, **plus jamais signées ni
vérifiées**. Rupture assumée, avant tout pilote : les signatures
émises avant le durcissement sont invalides. Détail normatif :
SPEC-V2 §4.2.

## 4. Les 4 drapeaux

| Drapeau | Demande | Comportement attendu de la caméra qui respecte |
|---|---|---|
| `no-face` | Ne pas enregistrer mon visage | En v1 (mode scène) : masquer toute la scène / tous les visages, ou suspendre la capture, avant tout stockage — sans identifier l'émetteur. Le floutage ciblé du seul émetteur est v2+. |
| `no-voice` | Ne pas utiliser ma voix | En v1 : ne pas enregistrer/transcrire l'audio de la scène, ou le suspendre, faute de pouvoir attribuer une voix sans identification. |
| `no-identify` | Ne pas m'identifier | Demande de ne pas identifier ; un capteur compatible s'engage à ne lancer aucune identification sur la scène concernée. |
| `no-retain` | Ne rien retenir de moi | Ne pas écrire d'image/son de la scène protégée ; pas de journal des personnes ayant émis un signal (journaux d'accès opérateurs légaux exceptés, sans leur identifiant). |

Tous à `false` = signal vide mais valide (aucun refus).
Au moins un à `true` = le cas normal.

**Règle d'or :** en cas de doute, protéger toute la scène ou ne
pas enregistrer. Un drapeau inconnu à `true` est traité comme
`no-retain: true` pour la scène concernée (un drapeau inconnu à
`false` ne déclenche rien). L'extension de la règle aux valeurs
inconnues des autres champs n'est pas spécifiée en v1 : les
champs inconnus sont ignorés au parse (§3.1), limite assumée.

**Graduation par drapeau (doctrine anti-abus, 2026-12-14) :**
les drapeaux n'ont pas le même statut — `no-face` est un flou
réversible, `no-retain` détruit de la preuve potentielle,
`no-identify` est absolu, `no-voice` suspend l'audio — et le
reçu le déclare drapeau par drapeau (`flags_honoured`, SPEC-V2
§5), jamais par un booléen global « protégé ». Borner l'effet,
jamais l'émetteur : aucun statut ne nomme ni n'identifie qui a
émis le signal.

Sémantique des dérivés : les drapeaux portent sur la **scène**,
donc sur tout dérivé de la scène protégée (transcription,
résumé, plongement, miniature, journal). `no-retain` interdit
d'écrire le dérivé comme l'original ; `no-identify` interdit
d'identifier à partir d'un dérivé. Une exception `allow` ne lève
que `no-face`/`no-voice` (§5) : elle n'autorise ni
l'identification ni la rétention, dérivés compris.

## 5. Exceptions (`allow`) — authentifiées, avec expiration

Une exception ne vaut que pour **un lieu authentifié**, jamais
pour un mot. Chaque entrée lie le `scope` à l'empreinte de la clé
publique du lieu :

```json
{ "scope": "doctor", "until": 1798765200,
  "place_key_hash": "e0e77a507412b120f6ede61f62295b1a7b2ff19d3dcc8f7253e51663470c888e" }
```

- `scope` : jeton du jeu fermé (§3.1), ex. `"doctor"`,
  `"school-camera"`, `"gym"`. Le lieu qui l'invoque doit
  l'afficher. Attention : le `scope` peut révéler un contexte
  (ex. santé) à tout capteur qui lit le signal ; c'est un coût
  assumé de l'exception, à peser avant de l'émettre.
- `place_key_hash` : SHA-256 hex (64 hex minuscules) des 32
  octets de la clé publique Ed25519 du lieu, telle que publiée
  dans son manifeste `.well-known/perimeter` (§6.2).
  **Une entrée sans `place_key_hash` n'est jamais honorée** : le
  mot seul (`"doctor"`) ne prouve rien et ne lève rien. Elle est
  tolérée au parse pour compatibilité de lecture, ignorée par la
  politique.
- `until` : fin de l'autorisation, bornée par le signal :
  `issued_at ≤ until ≤ expires_at`. Une exception ne survit
  jamais au signal qui la porte, donc **1 h maximum** en
  pratique, renouvelable en réémettant un signal de fenêtre.
- Effet : l'exception ne lève que **`no-face` et `no-voice`**
  pour ce lieu, pendant la fenêtre. Elle ne lève **jamais**
  `no-identify` ni `no-retain` : le médecin peut voir le visage
  pendant la consultation, pas identifier, pas stocker, pas
  revendre.
- Scène : l'exemption de scène n'a lieu que si **toutes** les
  sources actives de la scène portent une exception authentifiée
  pour ce lieu. Le refus d'une autre personne présente gagne
  toujours. Une annonce BLE seule (sans signal complet) bloque
  l'exemption : on ne sait pas si son émetteur a consenti.
- Preuve de possession : vérifier l'empreinte lie l'exception à
  une clé ; le lieu prouve qu'il détient le secret en signant le
  reçu avec cette clé (SPEC-V2 §5). Un capteur qui présente la
  clé publique sans le secret ne peut pas produire ce reçu.
- **Signal signé obligatoire pour exempter** (passe d'attaque
  2026-12-14) : `place_key_hash` est l'empreinte d'une clé
  *publique*, donc publique — sans signature du signal, n'importe
  quel relais peut injecter une entrée `allow` nommant le lieu
  (ou dégrader un signal signé en signal non signé augmenté d'un
  `allow`) et lever le floutage. Une exemption n'est donc honorée
  que si le signal porte une **signature Ed25519 de fenêtre
  vérifiée** (canonique v3, §3.2) en plus de l'empreinte du lieu.
  Signal non signé ou signé HMAC (invérifiable par un tiers) :
  protection honorée, exemption jamais. Une implémentation sans
  Ed25519 n'accorde aucune exemption (fail-safe : flouter).
- 8 entrées maximum, doublons interdits ; en pratique la forme
  signée complète tient moins d'entrées authentifiées sous le
  plafond de 768 octets (§3.1), limite effective assumée.

---

## 6. Transports

Le même signal, trois façons de le diffuser. Une caméra qui
respecte PERIMETER doit en supporter au moins une.

### 6.1 BLE — diffusion Bluetooth Low Energy (prioritaire)

- Annonce BLE courte (10 octets, SPEC-V2 §2.2), émise par le
  téléphone ou un badge (~2 €) : version, 4 bits de drapeaux,
  `expires_at`, `ephemeral_id` 32 bits. **Aucun `subject` dans
  l'annonce.**
- Le signal JSON complet se lit en GATT sur l'appareil de la
  personne (SPEC-GATT.md), pour la fenêtre courante seulement —
  jamais via une URL stable.
- Portée : quelques mètres — c'est voulu : on ne signale que
  les capteurs proches.
- Rotation unifiée toutes les 15 minutes : adresse MAC BLE,
  `ephemeral_id`, `subject` (128 bits) et clé publique présentée
  tournent ensemble (SPEC-V2 §2.4) ; `expires_at` est arrondi à
  la fin de fenêtre. Aucun identifiant présenté ne vit plus
  d'une fenêtre. Limite assumée : émettre annonce une présence
  « quelqu'un refuse » à portée radio ; c'est le principe même
  du protocole, pas un défaut corrigeable sans le vider.

### 6.2 Fichier `.well-known/perimeter`

```
https://<domaine-ou-appareil>/.well-known/perimeter
```

- **Réservé aux lieux.** Le manifeste publie la politique du
  lieu (caméras concernées nommées, caméras de sécurité
  explicitement exclues, contact droits) et sa clé publique
  `place_public_key`, celle que les exceptions `allow` lient par
  empreinte (§5). Aucun lieu ne l'a encore fait.
- **Une personne ne publie jamais son signal à une URL stable** :
  ce serait un identifiant traçable permanent, l'inverse du
  protocole. Les parseurs de référence rejettent tout document
  `.well-known` contenant un `subject`.

### 6.3 QR / NFC — repli

- Un QR/NFC **n'encode jamais un signal de personne** : un code
  imprimé est stable, photographiable et traçable. Il peut
  pointer vers le manifeste d'un **lieu**, ou porter un pointeur
  éphémère de fenêtre régénéré à l'écran (jamais imprimé).
- Badge sans téléphone : le badge émet en BLE avec rotation
  (§6.1) ; aucun identifiant stable n'est imprimé dessus. Un
  badge purement imprimé ne peut pas émettre un signal PERIMETER
  conforme en v1 — limite assumée, pas un contournement.

### 6.4 Signature

- **HMAC-SHA-256 : intégrité locale, déprécié comme preuve
  tierce.** Avec un secret d'appareil, il ne prouve pas l'origine
  à une caméra tierce, qui ne peut vérifier sans partager le
  secret. Il reste pour l'intégrité locale (même appareil, même
  secret) et signe la canonique v3 (§3.2) ; ne jamais le
  présenter comme une authentification envers un tiers.
- **Ed25519** prouve la continuité d'un pseudonyme de fenêtre
  (clé présentée tournée toutes les 15 min, SPEC-V2 §4.3), pas
  une identité. La clé maîtresse d'appareil (30 jours) n'est
  jamais présentée.
- **EUDI Wallet : non intégré.** Aucun code ne parle à un
  portefeuille, aucun attribut d'identité n'entre dans le signal,
  aucun portefeuille ne diffuse un signal « ne me capte pas ». Le
  règlement (UE) 2024/1183 prévoit au moins un portefeuille par
  État membre au plus tard le 24 décembre 2026, et des
  obligations d'acceptation limitées à certaines catégories de
  parties utilisatrices, à la demande volontaire de
  l'utilisateur. Piste future seulement : garde d'une clé
  pseudonyme tournante, sans révéler d'identité (voir
  `EUDI.md`).
- Un signal **non signé** est accepté en mode scène (refuser
  sans signature rendrait le refus dépendant d'une clé), mais
  affiché comme « non vérifiable » : le reçu et l'interface
  doivent montrer le niveau de preuve, jamais le masquer
  (anti-downgrade silencieux).

## 7. Respect côté caméra — ce qu'une caméra doit faire

1. **Détecter** le signal (BLE, fichier ou QR) avant ou pendant
   la capture.
2. **Appliquer (v1, mode scène)** : si un signal est présent,
   protéger toute la scène avant tout stockage/transmission
   (cadre entier ou tous visages masqués, capture ou audio
   suspendus selon les drapeaux) ; si `no-retain`, ne rien
   écrire. Aucun appariement signal↔visage n'est requis en v1 ;
   l'appariement par personne (v2+) est à démontrer, et en cas
   de doute on protège toute la scène ou on n'enregistre pas.
3. **Exigence pour prétendre respecter PERIMETER :** ne jamais
   envoyer visage, voix ou identifiant vers un serveur pour
   « vérifier » le signal. C'est une exigence de design, pas un
   fait garanti chez un tiers.
4. **Donner un reçu** (voir §9) déclarant caméras vues,
   respect déclaré et stockage déclaré.
5. **En cas de conflit** entre deux signaux, le plus protecteur
   gagne : fusion des drapeaux (OU), exceptions en intersection
   authentifiée seulement ; le refus d'une personne présente
   lève toute exemption d'une autre.
6. **Latence et hystérésis (limite assumée v1) :** aucun budget
   de latence normatif n'est fixé ni mesuré sur matériel réel.
   Exigence de conformité : protéger dès la première annonce
   valide entendue, et maintenir la protection tant que le
   signal est présent plus une marge d'hystérésis locale (perte
   radio brève ≠ départ). Les valeurs chiffrées viendront de
   mesures sur appareils réels, pas d'une promesse de spec.

### 7.1 Mode scène — sémantique v1 (décision du 2026-12-14)

Quand un appareil entend un signal PERIMETER valide, il protège
**toute la scène** tant que le signal est présent : tous les
visages masqués (ou cadre entier masqué, ou capture suspendue),
aucune identité retenue dans la scène. Il ne cherche pas à
savoir quel visage appartient à l'émetteur.

- C'est la seule sémantique implémentable honnêtement
  aujourd'hui : apparier un signal radio à un visage exigerait
  une localisation ou une identification que le protocole refuse
  de créer.
- Elle est plus protectrice : les personnes sans signal
  bénéficient de la protection par défaut.
- Elle évite de créer un identifiant par personne.
- Le reçu déclare `"pairing":"scene"` (§9). Toute valeur autre,
  dont `"person"`, est rejetée par les parseurs v1.
- **Feuille de route v2+ (jamais une promesse v1) :** protection
  par personne, si un appariement signal↔visage sans
  identification devient démontrable. Aucune interface v1 ne doit
  afficher « N personnes protégées » ni promettre un floutage
  ciblé du seul émetteur.

La fonction de référence `honour()` dans `perimeter-core`
retourne toutes les régions de la scène ; la détection de
visages n'est pas dans cette crate.

## 8. Limites explicites — à lire avant d'adopter

1. **Demandes, pas droits.** Les drapeaux sont des *demandes*.
   Ils ne rendent pas une personne invisible aux systèmes de
   sécurité / CCTV, et ne s'opposent pas à une obligation
   légale de conservation. `no-identify` ≠ « invisible pour
   la sécurité ».
2. **Volontaire.** Comme `robots.txt`, PERIMETER vit ou meurt
   par l'adoption volontaire. Aucune autorité centrale ne
   peut forcer une caméra à respecter.
3. **Usurpation / abus.** Quelqu'un peut diffuser « ne me
   capte pas » pour échapper à une caméra légitime. C'est
   pourquoi les drapeaux sont des demandes (§8.1) et que les
   lieux sensibles (écoles, hôpitaux, lieux de travail) sont
   les premiers adoptants visés, pas les plateformes.
4. **Détournement de l'appariement.** Un appariement facial
   local mal conçu pourrait servir à identifier justement les
   personnes qui ont refusé. Mitigation : appariement local,
   éphémère, code ouvert et auditable, visage jamais envoyé.
5. **Statut juridique non établi.** Le statut d'une diffusion
   « ne me capte pas » sous le RGPD / ePrivacy n'est pas établi.
   En 2026, la CNIL a appelé à la vigilance sur les lunettes
   connectées et le CEPD a publié une première déclaration
   soulignant les défis de transparence et encourageant des
   mesures de minimisation, comme flouter les passants sur
   l'appareil et limiter le stockage par défaut. **La CNIL et le
   CEPD n'ont ni approuvé ni demandé PERIMETER.** Un avis
   juridique est nécessaire avant d'affirmer que PERIMETER crée
   un droit ; ce document décrit seulement un **signal
   technique volontaire**.
6. **Fatigue des bannières.** Si PERIMETER devient un pop-up
   à chaque coin de rue, il sera ignoré comme les bannières
   de cookies. Mitigation : réglé une fois, silencieux par
   défaut, vérifiable par le reçu — jamais un pop-up.
7. **Mineurs, coercition, absence de signal.** Un signal peut
   être émis sous contrainte (employeur, école, proche) ou par
   un mineur sans discernement éclairé : PERIMETER ne sait pas
   distinguer un refus libre d'un refus forcé, et ne doit pas
   prétendre le contraire. Surtout : **l'absence de signal ne
   vaut jamais consentement** à être capté, identifié ou retenu.
   Les obligations légales existantes s'appliquent avec ou sans
   signal ; un capteur ne peut pas invoquer « aucun signal
   entendu » pour élargir ce qu'il capte.
8. **Révocation.** Il n'y a ni liste de révocation ni autorité
   centrale : révoquer = **arrêter d'émettre** et laisser expirer
   (fenêtre ≤ 15 min pour les identifiants présentés, signal
   ≤ 1 h, exception bornée par le signal). Un signal déjà capté
   par un tiers reste vérifiable jusqu'à son expiration — c'est
   le prix assumé de l'absence de base centrale, borné par les
   durées courtes.

## 9. Le reçu

Exemple de reçu **déclaré par l'émetteur**, gradué par drapeau :

```
2 caméra(s) vue(s), 2 ont déclaré avoir respecté,
0 image déclarée stockée ;
no-face honoré, no-voice honoré, no-identify honoré,
no-retain NON honoré (déclaré)
```

Champs : `version` (`"PERIMETER-3"`), `pairing` (`"scene"`,
§7.1), `cameras_seen`, `honoured`, `stored` (déclarés),
`flags_honoured` (statut de chaque drapeau : `"honoured"`,
`"not-honoured"`, `"not-requested"` ou `"exempted"` authentifié
pour `no-face`/`no-voice` seulement), `timestamp`, `place_id`,
`signal_hash`, `clock`, `place_key`, signature du lieu
optionnelle. Définitions, cohérence avec le signal lié et
canonique v4 du reçu : SPEC-V2 §5 et §5.1. Un seul drapeau
demandé déclaré non honoré suffit à refuser le verdict
« respecté », et le vérificateur nomme le drapeau — `no-retain`
distinctement, car c'est lui qui préserve ou détruit la preuve.
Un reçu vérifié prouve la correspondance avec un signal et,
s'il est signé, l'origine et l'intégrité de la déclaration,
statuts compris. Il ne prouve pas qu'une caméra cachée, non
compatible ou malhonnête n'a rien enregistré. Le reçu est
local ; `signal_hash` est un enregistrement de présence : ne
pas le journaliser ni le publier brut (SPEC-TRANSPARENCY.md).

## 10. Badge « Lieu qui respecte PERIMETER »

Un lieu adoptant (aucun à ce jour) devrait afficher un panneau
nommant les caméras concernées, excluant explicitement ses
caméras de sécurité (régies par leur autorisation/politique,
PERIMETER ne les éteint pas), avec un contact droits réel et un
lien vers sa politique `.well-known/perimeter`. Modèle honnête :
`legal/FORMULATIONS.md` §2.5. Les lieux sont les adoptants visés
en premier :
ils ont un devoir de vigilance et un panneau visible à
l'entrée — pas besoin d'attendre Meta, Google ou Apple.

## 11. Historique des versions

- **PERIMETER-1 (2026-12-07)** : version initiale. 4 drapeaux,
  `allow` avec expiration, BLE + `.well-known` + QR/NFC,
  signature HMAC-SHA-256, reçu.
- **PERIMETER-2** : signature Ed25519 (clé d'appareil tournante,
  pas via EUDI Wallet — non intégré), reçu signé par le lieu.
- **Durcissement 2026-12-14** (mêmes versions de fil, sémantique
  resserrée) : mode scène (§7.1), rotation unifiée 15 min des
  identifiants présentés, `issued_at` obligatoire et durée
  ≤ 1 h, canonique v3 seule signée (rupture des signatures
  antérieures, avant tout pilote), `allow` authentifié par
  empreinte de clé du lieu, parse JSON strict des deux côtés,
  `.well-known` réservé aux lieux, QR/NFC sans signal de
  personne, révocation par expiration courte (§8.8).
- **Graduation par drapeau 2026-12-14** : reçu `PERIMETER-3`
  avec `flags_honoured` obligatoire et canonique de reçu v4
  (SPEC-V2 §5) ; rupture assumée des reçus `PERIMETER-2` et des
  signatures de reçu antérieures, avant tout pilote. Le signal
  PERIMETER-1 ne change pas.

## Sources (chiffres utilisés dans ce projet)

- CNIL, janvier 2026, enquête n = 2 128 (risque perçu, pas une
  illégalité constatée ; distinguer date du sondage et date de
  publication) : 67 % disent que les lunettes connectées posent
  un risque pour la vie privée ; 81 % disent que le risque est
  plus élevé avec des lunettes qu'avec un smartphone.
  https://www.cnil.fr/en/smart-glasses-cnil-calls-vigilance
- Meta, ~7 millions de lunettes connectées vendues en 2025,
  > 3× 2024 (EssilorLuxottica, via le rapport de recherche).
- États-Unis, août 2026, enquête n > 1 000 : 72 % s'inquiètent
  d'être enregistrés secrètement ; 85 % soutiennent un
  indicateur visible ; 4 % des propriétaires préviennent
  toujours quand ils enregistrent.
- Règlement (UE) 2024/1183 (EUDI Wallet) : au moins un
  portefeuille par État membre au plus tard le 24 décembre 2026 ;
  obligations d'acceptation limitées à certaines catégories de
  parties utilisatrices, à la demande volontaire de
  l'utilisateur. EUDI non intégré à PERIMETER.
- `robots.txt` : proposé par Martijn Koster, février 1994 ;
  standard de fait en juin 1994 ; RFC 9309 en 2022.


## Politique de lieu, non-honneur déclaré, allow durci

Voir `SPEC-PLACE-POLICY.md` (2026-12-14) : politique de lieu signée `PERIMETER-PLACE-1` avec plancher protocolaire (warn-only n'est pas honorer), révocation signée, déclaration de non-honneur `PERIMETER-NON-HONOUR-1`, scopes `allow` opaques et portée minimale. Doctrine : `docs/vision/abus/04-DOCTRINE-ANTI-ABUS.md`.
