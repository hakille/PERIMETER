> **État 2026-12-14 (durcissement appliqué) :** ce document
> décrit les cas limites visés ; les correctifs correspondants
> sont intégrés aux specs (`docs/specs/`) et au code de
> référence. Statut problème par problème : voir le tableau en
> tête de `SPEC-ISSUES.md`. Les lignes marquées « à spécifier »
> restent des limites assumées, pas des promesses.

# PERIMETER — Cas limites et comportement recommandé

**Date :** 2026-12-14 · Complète `THREAT-MODEL.md` et `SPEC-ISSUES.md`
(références I-xx). Vocabulaire normatif : **DOIT** = requis pour se dire
conforme, **DEVRAIT** = requis sauf raison documentée, **PEUT** = permis.
Règle mère, en cas de doute : **protéger plus, conserver moins, annoncer
honnêtement ce qui n'a pas pu être fait** — et l'absence de signal ne
vaut jamais consentement.

## 1. Révocation et retrait du consentement

| Cas | Comportement recommandé |
|---|---|
| La personne coupe PERIMETER en pleine session | Émission arrêtée immédiatement ; le capteur prolonge la protection 30 s (hystérésis, I-08), puis revient au normal sans journaliser la coupure comme événement nominatif. |
| Signal déjà lu en GATT / photographié (QR) puis réémis par un tiers | Borné par la durée max 1 h (I-06) ; au-delà, invalide. Le capteur DOIT rejeter tout signal dont `expires_at - issued_at > 3600`. |
| Erreur de drapeaux (ex. `allow` oublié) | Nouveau signal avec nouveaux identifiants de fenêtre ; l'ancien meurt par expiration courte. Aucune « correction » rétroactive promise. |
| Téléphone perdu/volé, clé compromise | Rotation immédiate sur le nouvel appareil ; l'ancienne clé de fenêtre meurt en ≤ 15 min ; pas de liste centrale (assumé, I-06). Le lieu dont la clé est compromise publie une nouvelle clé datée (I-19). |
| `.well-known` du lieu en cache après changement de politique | `max-age=300` max ; un capteur avec une politique de plus d'1 h la déclare périmée dans le reçu. |

## 2. Usurpation d'identité (émettre le signal d'un autre)

| Cas | Comportement recommandé |
|---|---|
| Copie exacte d'une annonce BLE | Indistinguable par construction (non signée) : elle ne peut déclencher que le floutage de prudence en mode scène, jamais un reçu « vérifié », jamais un `allow`. |
| Copie du signal JSON complet signé | Rejouable dans sa fenêtre (≤ 1 h, idéalement ≤ 15 min) ; le reçu DOIT indiquer qu'il prouve la présentation d'un signal, pas la présence d'une personne. |
| Usurpateur signe avec sa propre clé en se prétendant la victime | Signature valide, identité nulle : l'interface ne DOIT jamais afficher un nom ou « identité vérifiée » pour une clé auto-signée (I-13). |
| Signal affaibli au nom d'autrui (même `subject`, drapeaux à `false`) | Conflit = union la plus protectrice (I-16) ; un signal tout-à-`false` n'éteint jamais une protection en cours. |
| Faux lieu / fausse clé de lieu | Reçu affiché « lieu non vérifié » tant que la clé n'est pas ancrée (HTTPS du lieu ou TOFU assumé et dit) (I-19). |

## 3. Rejeu, relais, suppression

| Cas | Comportement recommandé |
|---|---|
| Rejeu différé (minutes/heures) | Rejeté par expiration courte + `issued_at` dans la canonique (I-03, I-06). |
| Relais temps réel (wormhole : signal capté ici, réémis là-bas) | Non résolu cryptographiquement sans preuve de distance : le capteur DEVRAIT borner par RSSI/plausibilité et le reçu ne DOIT pas servir de preuve de présence. À écrire dans SECURITY. |
| Amplification de portée (antenne directionnelle) | « Quelques mètres » est une intention, pas une garantie : ne jamais promettre une portée maximale. |
| Brouillage / cage de Faraday / BLE coupé par un tiers | Aucun signal vu = comportement normal du capteur, **sans** inférence de consentement ; un lieu conforme DEVRAIT détecter et signaler un brouillage persistant plutôt que filmer en silence. |
| Horloge du capteur fausse (hors-ligne, dérive) | Tolérance ±120 s ; au-delà, honorer sur annonce (prudence) mais refuser reçu signé et `allow` ; déclarer `clock: "untrusted"` (I-17). |

## 4. Vie privée du signal lui-même

| Cas | Comportement recommandé |
|---|---|
| Rotation des identifiants désynchronisée (MAC vs `ephemeral_id` vs `subject` vs clé) | Interdit : rotation unique et simultanée ≤ 15 min (I-02). |
| `expires_at` identique entre deux fenêtres | Interdit : arrondi à la fenêtre (I-02). |
| Combinaison de drapeaux rare = fingerprint | Assumé et minimisé : pas de champs libres émis en annonce ; l'interface DEVRAIT proposer le profil « tout protéger » par défaut pour homogénéiser. |
| Lecture GATT répétée par un inconnu (oracle de présence) | 1 connexion/min max, refus silencieux au-delà (I-10) ; aucune donnée stable servie (I-02). |
| `allow: doctor` lu par des tiers | Scope jamais en annonce BLE ; en GATT seulement lié à la clé du lieu (I-05) ; idéalement scope opaque (`scope_id` haché avec la clé du lieu) — à spécifier en v0.5. |
| Reçu partagé (plainte, réseau social) | Nonce anti-oracle (I-07) ; avertissement interface : le reçu révèle lieu et heure ; partage = choix explicite. |
| Personne seule à émettre dans un lieu | Le signal la désigne de fait : le dire honnêtement dans l'app (« dans un lieu vide, émettre peut vous rendre repérable ») plutôt que promettre l'anonymat. |

## 5. Déni de service (faux signaux en masse)

| Cas | Comportement recommandé |
|---|---|
| 1 000 annonces factices dans un événement | Mode scène (déjà flouté), plafond de traitement, `saturated: true` au reçu ; jamais de plantage ni d'arrêt du floutage (I-10). |
| Flood de connexions GATT vers un téléphone/badge | Limite de débit + refus silencieux ; la batterie de l'émetteur prime sur la vérification (I-10). |
| Flood visant à faire paraître un lieu non conforme | Compteurs bornés, sémantique stricte du reçu (I-07) ; un lieu PEUT publier ses seuils anti-abus dans sa politique. |
| Émetteur légitime noyé dans le flood | Le mode scène le protège quand même (tout est flouté) : c'est l'avantage honnête du mode par défaut I-01. |
| Abus pour échapper à une caméra de sécurité légitime | Drapeaux = demandes (SPEC §8) ; les caméras de sécurité d'un lieu ne sont pas éteintes par PERIMETER, et le lieu le publie. Ne pas vendre l'inverse. |

## 6. Mineurs et personnes vulnérables

| Cas | Comportement recommandé |
|---|---|
| Badge d'enfant | Aucun identifiant imprimé stable, rotation comme un adulte, pas d'`allow` permanent (I-14) ; le badge ne DOIT pas permettre de suivre l'enfant entre lieux. |
| École revendiquant `allow: school-camera` | Fenêtre bornée, liée à la clé de l'école, renouvelée par le représentant ; jamais levée de `no-identify`/`no-retain` (I-05). |
| Parent / conjoint / employeur imposant émission ou coupure | Le protocole ne peut pas l'empêcher ; il DOIT ne pas fournir d'outil de contrôle : pas d'historique consultable par un tiers, pas de preuve de présence exportable par défaut, pas de mode « supervisé » silencieux. |
| Victime localisée via son signal | Avertissement honnête (voir §4) ; coupure immédiate et totale (radio arrêtée) toujours à un geste. |
| Personne sans téléphone ni badge | Absence ≠ consentement (I-14) ; les lieux conformes gardent leurs obligations ordinaires (information, indicateurs). |

## 7. Conflits entre signaux

| Cas | Comportement recommandé |
|---|---|
| A refuse tout, B autorise le lieu (même image) | Le refus gagne en mode scène ; l'`allow` de B ne s'applique qu'à B si un appariement par-personne documenté existe (I-01, I-16). |
| Deux signaux contradictoires, même fenêtre | Union la plus protectrice ; conflit signalé au reçu (`conflict: true`). |
| Signal valide + annonce aux bits réservés | Bits inconnus = plus protecteur (I-09), pas ignorance. |
| `no-face` sans `no-retain` vs `no-retain` sans `no-face` (deux personnes) | Appliquer l'union en mode scène : flouter et ne rien conserver. |
| Groupe : un seul émetteur pour plusieurs personnes | Non spécifié = non promis : le signal ne couvre que son émetteur ; en mode scène, l'effet protège de fait le groupe, et le reçu le dit comme tel. |

## 8. Latence d'honorement

| Cas | Comportement recommandé |
|---|---|
| Capture démarrée avant la première annonce | Traitement rétroactif 10 s ou destruction (I-08) ; identification déjà lancée = résultats détruits, pas seulement masqués. |
| Scan d'arrière-plan bridé (iOS/Android, lunettes en veille) | Budget déclaré ; si non tenu, `latency: "unbounded"` au reçu au lieu d'une conformité de façade (I-08). |
| Rotation/expiration en pleine prise | Continuité de protection (hystérésis 30 s) ; la nouvelle fenêtre ne crée ni trou ni double comptage au reçu. |
| Lecture GATT lente ou échouée | Le floutage de prudence n'attend jamais GATT ; échec = reçu non vérifié, protection maintenue. |
| QR présenté après le début de l'enregistrement | Même règle rétroactive ; un QR ne vaut que pour la session et la scène présentes. |

## 9. Reçus falsifiés ou trompeurs

| Cas | Comportement recommandé |
|---|---|
| Lieu signe un reçu faux (« 0 stockée » mensonger) | Attribuable, pas empêchable : l'interface le dit ; la valeur est réputationnelle/juridique, pas cryptographique. |
| Signature présente mais invalide | Rejet, jamais « ok » (I-07) — corriger `ReceiptCheck::ok()`. |
| Reçu rejoué dans un autre lieu/moment | Nonce de la personne + `place_id` lié à la clé signataire ; sans nonce, reçu non vérifiable. |
| Compteurs incohérents (`honoured > cameras_seen`, négatifs, énormes) | Invalide au parse ; bornes spécifiées (I-18). |
| Caméra non vue / cachée | Le reçu ne parle que des capteurs ayant lu le signal ; phrase obligatoire dans l'interface (I-07). |
| Horodatage futur / très ancien | Futur au-delà de la tolérance = invalide ; ancien = affiché comme historique, pas comme preuve fraîche. |

## 10. Appareils hors-ligne et transports dégradés

| Cas | Comportement recommandé |
|---|---|
| Capteur sans réseau | Honore sur BLE/GATT ; clé du lieu non vérifiable = déclaré ; aucun envoi différé de métadonnées de signal à la reconnexion. |
| `.well-known` injoignable | Politique inconnue ≠ conforme ; le badge du lieu ne doit pas s'afficher comme vérifié (I-17). |
| Badge sans horloge | Émet en rotation ; expiration gérée par fenêtre relative côté capteur (première vue + durée max), jamais d'identifiant permanent. |
| MTU BLE faible / lectures fragmentées | Comportement normal à gérer par la pile BLE ; charge > 770 octets rejetée proprement, protection de prudence maintenue (I-18). |
| Batterie faible émetteur/capteur | Réduire l'intervalle d'annonce est permis si déclaré ; couper la protection en silence ne l'est pas : état visible pour la personne. |

## 11. Divers à ne pas oublier

- **`now == expires_at`** : valide (le code utilise `now > expires_at`) —
  l'écrire dans la spec et les vecteurs (I-21).
- **Signal tout-à-`false`** : ne pas émettre ; reçu = aucun refus demandé.
- **Drapeaux partiels** (`no-identify` seul) : gabarits interdits, image
  conservée seulement floutée (I-15).
- **Audio multi-locuteurs** : sans séparation fiable, tout couper (I-01).
- **Reflets, écrans, photos dans la scène** : hors promesse ; ne pas
  laisser croire que le floutage du visage direct couvre ses reflets.
- **Mise à jour de version en cours de session** : la règle « inconnu =
  plus protecteur » (I-09) couvre la transition.
