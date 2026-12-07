# Sécurité — modèle de menaces PERIMETER (v0.4)

**Statut :** modèle de menaces honnête, pas un audit.
Aucune revue de sécurité formelle n'a été faite, aucun audit
externe n'a été commandé, aucune prime aux bugs (bug bounty)
n'existe. Ce document dit ce qui est protégé, ce qui ne l'est
pas, et ce qui reste ouvert — pour que personne ne surestime
PERIMETER.

**Principe :** PERIMETER protège la vie privée d'une personne
face à des capteurs *qui jouent le jeu*. Il ne peut pas
empêcher physiquement une caméra malveillante d'enregistrer.
Un protocole volontaire ne remplace ni la loi, ni une caméra
conçue pour respecter, ni le contrôle physique d'un lieu.
Voir aussi SPEC.md §8 (limites juridiques) et VERIFY.md
(un reçu vérifié n'est pas une preuve qu'une caméra n'a pas
menti).

---

## 1. Ce que PERIMETER protège (et comment)

| Menace | Mitigation en place (v0.4) |
|---|---|
| **Usurpation du signal** — quelqu'un diffuse « ne me capte pas » au nom d'une autre personne, ou pour échapper à une caméra de sécurité légitime | Les drapeaux sont des *demandes*, pas des droits sur la sécurité / CCTV (SPEC.md §8). Un signal Ed25519 signé ne prouve que la possession d'une clé tournante, pas une identité. Les lieux gardent leurs caméras de sécurité ; PERIMETER ne les éteint pas. |
| **Suivi d'une personne via son signal** — corréler les annonces BLE pour suivre quelqu'un dans la rue | `ephemeral_id` aléatoire, rotation toutes les 15 min + à chaque activation (SPEC-V2 §2.4) ; adresse MAC aléatoire et tournante fournie par l'OS ; annonce de 10 octets seulement, sans nom ni visage ; portée de quelques mètres, puissance −12 dBm. |
| **Suivi via la clé Ed25519** — une clé publique stable devient un identifiant | Rotation des clés tous les 30 jours maximum, 2 clés actives au plus, ancienne clé effacée après 7 jours (SPEC-V2 §4.3). La clé publique n'est jamais liée à un nom. |
| **Faux reçu** — un lieu invente un reçu « 0 stockée » sans avoir respecté | Reçu v2 vérifiable localement (hash du signal, 5 contrôles, VERIFY.md). En v0.4, le reçu peut être **signé par la clé du lieu** (`camera_signature`, clé publique publiée) : un reçu signé par un autre lieu, ou modifié après signature, est détecté. Un lieu qui signe un faux reçu s'expose publiquement — sa clé est publique. |
| **Rejeu BLE** — rejouer une annonce captée pour faire flouter une caméra au mauvais endroit | L'annonce porte `expires_at` (court) et un `ephemeral_id` qui tourne ; le signal complet est horodaté et signé. Un rejeu hors délai est ignoré. Un rejeu dans le délai ne fait que flouter — le pire cas est un flou inutile, jamais une fuite de données. |
| **Perte / vol de clé** — clé Ed25519 de la personne ou du lieu compromise | La clé privée ne quitte jamais l'appareil (trousseau de l'OS : Keychain / Keystore / DPAPI). Une clé compromise se révoque en la tournant : l'ancienne cesse d'être acceptée après 7 jours. Il n'y a pas de liste de révocation centrale (voir §3). |
| **Détournement de l'appariement** — utiliser le signal pour identifier justement ceux qui ont refusé | Appariement local et éphémère, code ouvert et auditable, aucun visage envoyé, aucun serveur central. Le signal ne contient ni visage ni nom : il ne donne rien à apparier. |
| **Fausse signature** — une implémentation qui « simule » Ed25519 | Ligne rouge (SPEC-V2 §4.5) : sans le feature flag `ed25519`, `sign_ed25519` / `verify_ed25519` / `sign_with_place_key` **refusent explicitement** (`Ed25519NotAvailable`). La cryptographie vient de `ed25519-dalek` 2.x (bibliothèque auditée, pur Rust), jamais de code maison. |

## 2. Ce que PERIMETER ne protège PAS (limites honnêtes)

- **Une caméra malveillante qui enregistre quand même.**
  Aucun protocole volontaire ne peut l'empêcher. La
  protection vient du lieu qui s'engage publiquement
  (PLACE.md), du code ouvert et auditable, et de la loi —
  pas de la cryptographie.
- **Une caméra cachée ou non conforme.** Elle n'apparaît
  dans aucun reçu et ne lit aucun signal. PERIMETER ne la
  détecte pas.
- **La sécurité physique d'un lieu.** PERIMETER ne remplace
  pas les caméras de sécurité légitimes, et ne doit pas
  être utilisé pour les contourner (SPEC.md §8).
- **La confidentialité du signal lui-même.** Le signal est
  public par construction : n'importe quelle caméra à
  proximité peut le lire. Il ne contient rien de sensible
  (ni nom, ni visage), c'est pour ça que c'est acceptable.
- **Les métadonnées radio.** Une annonce BLE est visible
  par n'importe quel scanner à proximité. La rotation de
  l'`ephemeral_id` et de la MAC limite la corrélation, elle
  ne la rend pas impossible pour un attaquant qui observe
  en continu dans un lieu précis.

## 3. Risques ouverts (non résolus en v0.4)

| Risque | État |
|---|---|
| Pas de liste de révocation centrale : une clé compromise reste acceptée jusqu'à sa rotation (7 jours maximum après rotation) | Accepté en v0.4 : l'expiration courte (15 min pour l'annonce, 30 jours pour la clé) est la seule mitigation. Une révocation centralisée demanderait un serveur — hors scope volontairement. |
| La clé publique du lieu est publiée sans autorité de certification : n'importe qui peut publier une clé et prétendre être un lieu | Accepté en v0.4 : la confiance vient du lieu physique (panneau, page publique, contact) et de la cohérence entre la clé publiée et le lieu réel — pas d'une PKI. Une vérification de la clé par un tiers (ex. via le site du lieu en HTTPS) est recommandée mais non spécifiée. |
| Le reçu signé prouve l'origine, pas l'honnêteté : un lieu peut signer un reçu faux | Accepté : c'est dit dans VERIFY.md. La signature rend le mensonge attribuable (la clé du lieu est publique), elle ne l'empêche pas. |
| Aucun audit externe du code Rust, des apps natives, ni de la démo Web | Ouvert : le code est public et petit (une crate, des apps natives lisibles), mais personne ne l'a audité formellement. |
| Les apps iOS / Android / macOS n'ont pas été compilées ni testées sur appareil réel (pas de Xcode / Android Studio sur cette machine) | Ouvert : voir APPS.md. Le pont UniFFI est une définition d'interface seulement (v0.4). |
| La lecture GATT n'a jamais été testée entre deux appareils réels | Ouvert : format testé en Rust (31 tests avec le flag), radio non testée. |

## 4. Bonnes pratiques pour les implémentations

1. **Ne jamais mettre une clé secrète dans un fichier, un
   log, un reçu, une URL ou un dépôt.** La clé vit dans le
   trousseau de l'OS. La CLI `place-keygen` est une démo :
   en production, la clé est générée dans le trousseau.
2. **Ne jamais « simuler » une signature.** Sans le feature
   flag `ed25519`, refuser — jamais signer avec un HMAC et
   l'appeler Ed25519.
3. **Flouter par prudence.** En cas de doute (signal
   illisible, signature invalide, annonce sans signal
   complet), la caméra floute. Le pire cas est un flou
   inutile.
4. **Oublier vite.** `ephemeral_id`, adresse MAC, signal
   lu : effacés à la fin de la session, jamais journalisés,
   jamais corrélés entre deux rotations.
5. **Ne rien stocker quand `no-retain` est actif.** Pas
   d'image, pas de journal, pas de « juste au cas où ».
6. **Publier la clé publique du lieu, pas la secrète.**
   Clé publique sur `place.html` et `.well-known/perimeter` ;
   clé secrète dans le trousseau du système du lieu.
7. **Dépendances minimales.** `perimeter-core` est zéro
   dépendance sans le flag `ed25519` ; avec le flag, une
   seule dépendance auditée (`ed25519-dalek` 2.x). Ne pas
   ajouter de dépendance sans raison.

## 5. Signaler une vulnérabilité

**Aucun programme de bug bounty, aucun contact de sécurité
privé n'existe pour l'instant.** Pour signaler un problème :

1. **Ouvrir une issue publique** sur
   https://github.com/hakille/PERIMETER (préféré pour les
   problèmes de spec ou de code non sensibles).
2. Pour un problème sensible (ex. une faille qui permettrait
   de suivre des personnes), **ne pas publier les détails
   en clair** : ouvrir une issue avec un titre générique
   (« problème de sécurité — contact demandé ») et attendre
   un contact avant de détailler.
3. Indiquer : version concernée, ce qui se passe, ce qui
   devrait se passer, et si possible un test qui reproduit
   le problème.

Délai de réponse : aucun engagement formel — projet solo.
Les problèmes qui permettent de suivre des personnes ou de
falsifier des reçus sont traités en priorité. **Aucune
récompense n'est promise.**

## 6. Historique

- **v0.4 (2026-12-07)** : première version de ce document.
  Modèle de menaces, mitigations en place, risques ouverts,
  procédure de signalement. Aucun audit externe réalisé.
