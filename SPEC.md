# PERIMETER-1 — Spécification

**Version :** PERIMETER-1 (v0.1, 2026-12-07)
**Statut :** brouillon ouvert — en discussion, pas un standard.
**Auteur :** Amadou, développeur solo. Licence : Apache-2.0.
**Principe :** petit, lisible par une personne, gratuit à respecter.
Comme `robots.txt` : un protocole, pas une app.

---

## 1. But

Donner à une personne un moyen **lisible par une machine** de dire,
dans le monde physique :

> « Ne capte pas mon visage. Ne m'identifie pas.
> Ne retiens rien de moi. N'utilise pas ma voix. »

…et donner à toute caméra, lunette ou robot un moyen simple de
respecter cette demande **en direct, sur l'appareil**, et de le
prouver par un reçu.

PERIMETER ne crée pas un droit. C'est un **signal technique**.

## 2. Ce que PERIMETER n'est pas

- Pas une app à ouvrir, pas un assistant, pas un vérificateur
  de vérité, pas une messagerie, pas un paiement.
- Pas une base de données de visages : aucun visage n'est
  uploadé, jamais.
- Pas un droit opposable aux caméras de sécurité / CCTV
  (voir §8).
- Pas une identité : le signal ne contient ni nom, ni photo,
  ni empreinte. L'identité, quand elle est nécessaire, vient
  de l'EUDI Wallet (voir §6), pas de PERIMETER.

## 3. Le signal

### 3.1 Format JSON

Exemple (voir aussi `.well-known/perimeter`) :

```json
{
  "version": "PERIMETER-1",
  "subject": "ephemeral-abc123",
  "flags": {
    "no-face": true,
    "no-voice": true,
    "no-identify": true,
    "no-retain": true
  },
  "allow": [
    { "scope": "doctor", "until": 1798765200 }
  ],
  "expires_at": 1798765200,
  "issued_at": 1798761600,
  "signature": "b5a288ab…"
}
```

| Champ | Type | Obligatoire | Rôle |
|---|---|---|---|
| `version` | chaîne | oui | Doit valoir exactement `"PERIMETER-1"`. Toute autre version est rejetée. |
| `subject` | chaîne | oui | Identifiant **éphémère et pseudonyme**, 1 à 128 caractères, sans espace. Il change à chaque session. Jamais un nom, jamais une photo. |
| `flags` | objet | oui | Les 4 drapeaux (§4). Absent = `false`. |
| `allow` | tableau | non | Exceptions explicites avec expiration (§5). Défaut : `[]`. |
| `expires_at` | entier Unix (s) | oui | Fin de validité du signal. Après, il est ignoré. |
| `issued_at` | entier Unix (s) | non | Émission. |
| `signature` | chaîne hex | non | HMAC-SHA-256 en v0.1 (voir §6). Absente = signal non signé, accepté mais non vérifiable. |

Règles de parse (implémentées dans `perimeter-core`) :
- les champs inconnus sont ignorés ;
- l'ordre des champs n'a pas d'importance ;
- `version` et `subject` manquants = signal invalide ;
- `subject` vide, > 128 caractères, ou avec un espace = invalide ;
- un signal expiré (`now > expires_at`) est **ignoré**, pas une erreur.

### 3.2 Chaîne canonique signée

C'est elle — et seulement elle — qui est signée :

```
PERIMETER-1|<subject>|<no-face 0/1>|<no-voice 0/1>|<no-identify 0/1>|<no-retain 0/1>|<expires_at>|<allow triés "scope:until" séparés par ",">
```

## 4. Les 4 drapeaux

| Drapeau | Demande | Comportement attendu de la caméra qui respecte |
|---|---|---|
| `no-face` | Ne pas enregistrer mon visage | Flouter le visage **dans le viseur, en direct**, avant tout stockage. |
| `no-voice` | Ne pas utiliser ma voix | Ne pas enregistrer / ne pas transcrire ma voix. |
| `no-identify` | Ne pas m'identifier | Ne pas lancer de reconnaissance faciale / d'identification sur moi. Ne pas me nommer. |
| `no-retain` | Ne rien retenir de moi | Ne pas stocker les images / sons me concernant. Effacer les images déjà prises dans la session, ou ne jamais les écrire. |

Tous à `false` = signal vide mais valide (aucun refus).
Au moins un à `true` = le cas normal.

**Règle d'or :** en cas de doute, la caméra respecte le drapeau
le plus protecteur. Un drapeau incompris est traité comme
`no-retain: true` pour la personne concernée.

## 5. Exceptions (`allow`) — avec expiration

Une personne peut autoriser un lieu / un usage précis, pour
une durée limitée :

```json
{ "scope": "doctor", "until": 1798765200 }
```

- `scope` : une chaîne libre, ex. `"doctor"`, `"school-camera"`,
  `"gym"`. Le lieu qui l'invoque doit afficher ce scope.
- `until` : fin de l'autorisation (Unix, secondes).
- Une autorisation **ne vaut que pour le scope nommé**, et
  jamais pour un tiers.
- Une autorisation **ne lève jamais `no-retain` pour un tiers** :
  le médecin peut voir le visage pendant la consultation, pas
  le revendre, ni le stocker après `until`.
- Après `until` (ou après `expires_at`), l'autorisation est
  caduque : le drapeau reprend le dessus.

## 6. Transports

Le même signal, trois façons de le diffuser. Une caméra qui
respecte PERIMETER doit en supporter au moins une.

### 6.1 BLE — diffusion Bluetooth Low Energy (prioritaire)

- Annonce BLE courte, émise par le téléphone ou un badge (~2 €).
- Contenu : `version` + `subject` + 4 bits de drapeaux +
  `expires_at` (forme compacte) ; le JSON complet est récupérable
  via le fichier `.well-known` du sujet si besoin.
- Portée : quelques mètres — c'est voulu : on ne signale que
  les capteurs proches.
- Identifiant éphémère : il change régulièrement, pour ne pas
  permettre le suivi d'une personne dans le temps.

### 6.2 Fichier `.well-known/perimeter`

```
https://<domaine-ou-appareil>/.well-known/perimeter
```

- Un fichier JSON (le format §3.1), servi en HTTPS, avec
  `Content-Type: application/json`.
- Pour les lieux (école, salle de sport, hôpital) : le lieu
  publie **sa** politique (« nos caméras respectent PERIMETER »)
  et la liste de ses caméras.
- Un exemple est fourni dans ce dépôt : `.well-known/perimeter`.

### 6.3 QR / NFC — repli

- Un QR code (ou un tag NFC) qui encode le JSON complet ou
  une URL vers le fichier `.well-known`.
- Utile quand le BLE est coupé, ou pour une personne sans
  téléphone (badge imprimé, bracelet).

### 6.4 Signature

- **v0.1 : HMAC-SHA-256** avec un secret d'appareil
  (implémenté dans `perimeter-core`, SHA-256 sans dépendance).
  Objectif : prouver que le signal vient bien de l'appareil
  qui l'émet, pas d'un tiers qui usurpe.
- **v0.2 (prévue) : Ed25519 via EUDI Wallet.** Le règlement
  (UE) 2024/1183 prévoit que chaque État membre offre au moins
  un portefeuille d'identité numérique européen gratuit au plus
  tard le 24 décembre 2026, et que banques, énergie, transports,
  santé, télécoms et grandes plateformes doivent l'accepter au
  plus tard le 24 décembre 2027. PERIMETER n'invente pas une
  identité : il s'appuie sur cet attribut, quand la personne
  choisit de le présenter.
- Un signal **non signé** est accepté, mais affiché comme
  « non vérifiable » dans le reçu.

## 7. Respect côté caméra — ce qu'une caméra doit faire

1. **Détecter** le signal (BLE, fichier ou QR) avant ou pendant
   la capture.
2. **Appliquer** : si `no-face`, flouter la région du visage
   **avant** tout stockage ou transmission ; si `no-identify`,
   ne pas lancer d'identification ; si `no-voice`, couper
   l'enregistrement vocal ; si `no-retain`, ne rien écrire.
3. **Ne jamais envoyer** le visage, la voix ou l'identifiant
   vers un serveur pour « vérifier » le signal. L'appariement
   est **local et éphémère** : il vit le temps de la session,
   puis il est oublié. La référence est open source et auditable.
4. **Donner un reçu** à la personne (voir §9) : ce qu'elle a
   vu, ce qu'elle a respecté, ce qu'elle a stocké (0, normalement).
5. **En cas de conflit** entre deux signaux, le plus protecteur
   gagne.

La fonction de référence `honour()` dans `perimeter-core`
décide *quoi* flouter à partir du signal et des régions de
visages détectées localement. La détection elle-même n'est
pas dans cette crate : c'est le travail de la caméra.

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
   « ne me capte pas » sous le RGPD / ePrivacy n'est pas
   établi ; la CNIL indique que le consentement est requis
   en principe et que l'exemption domestique pour les lunettes
   n'est pas tranchée. Un avis juridique est nécessaire avant
   d'affirmer que PERIMETER crée un droit. Le présent document
   affirme seulement qu'il crée un **signal technique** que
   les régulateurs ont appelé de leurs vœux (CNIL, janvier 2026 ;
   CEPD, 13 octobre 2026 : l'enregistrement doit être
   clairement apparent).
6. **Fatigue des bannières.** Si PERIMETER devient un pop-up
   à chaque coin de rue, il sera ignoré comme les bannières
   de cookies. Mitigation : réglé une fois, silencieux par
   défaut, vérifiable par le reçu — jamais un pop-up.

## 9. Le reçu

Après une rencontre avec des capteurs, la personne voit,
sur son téléphone :

```
2 caméra(s) vue(s), 2 ont respecté, 0 stockée(s)
```

Champs : `cameras_seen`, `honoured`, `stored`.
`stored` doit être 0 quand `no-retain` est actif.
Le reçu est local : il n'est envoyé à personne sans
consentement explicite.

## 10. Badge « Lieu qui respecte PERIMETER »

Un lieu (école, salle de sport, hôpital, espace de coworking)
peut afficher :

> « Nos caméras respectent PERIMETER. »

avec un lien vers sa politique `.well-known/perimeter` et
la liste de ses caméras. Les lieux adoptent en premier :
ils ont un devoir de vigilance et un panneau visible à
l'entrée — pas besoin d'attendre Meta, Google ou Apple.

## 11. Historique des versions

- **PERIMETER-1 (2026-12-07)** : version initiale. 4 drapeaux,
  `allow` avec expiration, BLE + `.well-known` + QR/NFC,
  signature HMAC-SHA-256, reçu.
- **PERIMETER-2 (prévue)** : signature Ed25519 via EUDI Wallet,
  révocation d'un signal, reçu signé par la caméra.

## Sources (chiffres utilisés dans ce projet)

- CNIL, janvier 2026, enquête n = 2 128 : 67 % disent que les
  lunettes connectées posent un risque pour la vie privée ;
  81 % disent que le risque est plus élevé avec des lunettes
  qu'avec un smartphone.
  https://www.cnil.fr/en/smart-glasses-cnil-calls-vigilance
- Meta, ~7 millions de lunettes connectées vendues en 2025,
  > 3× 2024 (EssilorLuxottica, via le rapport de recherche).
- États-Unis, août 2026, enquête n > 1 000 : 72 % s'inquiètent
  d'être enregistrés secrètement ; 85 % soutiennent un
  indicateur visible ; 4 % des propriétaires préviennent
  toujours quand ils enregistrent.
- Règlement (UE) 2024/1183 (EUDI Wallet) : portefeuille offert
  au plus tard le 24 décembre 2026 ; acceptation obligatoire
  au plus tard le 24 décembre 2027 (banques, énergie,
  transports, santé, télécoms, grandes plateformes).
- `robots.txt` : proposé par Martijn Koster, février 1994 ;
  standard de fait en juin 1994 ; RFC 9309 en 2022.
