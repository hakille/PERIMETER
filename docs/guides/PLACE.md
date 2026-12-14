# PERIMETER pour un lieu (v0.6)

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

**Pour :** un café, une salle de sport, un coworking, une école,
une maison de quartier — n'importe quel lieu avec des caméras
qui veut dire à ses visiteurs : « ici, on vous respecte ».

**En une phrase :** un lieu adoptant (aucun à ce jour)
publierait son engagement, afficherait le panneau §1c, et ses
caméras concernées émettraient un reçu déclarant ce qu'elles
ont fait. **Sémantique v1 (décision du coordinateur, 2026-12-14) : protection par présence / mode scène.** Un signal présent déclenche la protection de toute la scène — cadre entier masqué, tous les visages masqués, ou capture suspendue — sans identifier qui a émis. La protection ciblée par personne (ne flouter que l'émetteur parmi d'autres) est une feuille de route v2+, jamais une promesse v1. Aucun fabricant ni lieu n'a encore adopté PERIMETER. Le signal diffusé contient un
identifiant éphémère tournant ; ne pas dire « aucune donnée
collectée » sans périmètre.

## 1. Ce que le lieu publie (3 choses, statiques)

### a) Un manifeste de lieu `/.well-known/perimeter`

Le fichier `https://ton-lieu.fr/.well-known/perimeter` déclare,
en JSON lisible par une machine, que **le lieu** respecte PERIMETER
(avec optionnellement sa clé publique Ed25519 pour vérifier les
reçus signés, voir §4) :

```json
{
  "version": "PERIMETER-1",
  "place_id": "cafe-lexemple",
  "honours": ["no-face", "no-voice", "no-identify", "no-retain"],
  "policy_url": "https://cafe-lexemple.fr/perimeter",
  "contact": "bonjour@cafe-lexemple.fr"
}
```

- `place_id` : identifiant opaque **choisi par le lieu**
  (ex. `"cafe-lexemple"`). Pas de coordonnées GPS ni d'adresse
  postale dans ce fichier ; dans un reçu, `place_id` +
  horodatage peuvent révéler une présence.
- `honours` : les drapeaux que les caméras du lieu respectent.
  Ne mettre que ce qui est vraiment respecté.
- `policy_url` : la page publique du lieu (voir §1b).
- `contact` : un moyen de joindre le lieu pour signaler un
  non-respect. Un lieu sans contact ne peut pas être tenu
  responsable — c'est le minimum.

> **Attention à ne pas confondre deux formats :** le fichier
> [`.well-known/perimeter`](../../.well-known/perimeter) à la racine
> de ce dépôt est un exemple de **signal de personne** PERIMETER-1
> (`subject`, `flags`, `allow`, `expires_at`, tel que spécifié dans
> [`SPEC.md`](../specs/SPEC.md) §2). Un **lieu**, lui, publie le
> **manifeste de lieu** ci-dessus (`place_id`, `honours`,
> `policy_url`, `contact`, et optionnellement `place_public_key`) à
> l'URL `https://ton-lieu.fr/.well-known/perimeter`.

### b) Une page publique : `apps/site/place.html`

Une page statique, sans backend, que le lieu copierait sur son
site : caméras concernées nommées, caméras de sécurité
exclues, contact droits, comment vérifier un reçu (voir
`VERIFY.md`). Modèle fourni : `apps/site/place.html` —
remplacer `cafe-lexemple` par ton identifiant ; aucun chiffre
n'est pré-rempli : n'afficher un compteur que mesuré et déclaré
par le lieu, sinon le retirer.

### c) Le panneau sur place

Texte suggéré, à afficher à l'entrée et près des caméras :

> **Ici, certaines caméras respectent PERIMETER.**
> Si vous avez activé le signal « ne me capte pas », les
> caméras [préciser : accueil / salle, hors caméras de
> sécurité] sont configurées pour protéger toute la scène
> (mode scène v1) avant stockage, ne pas identifier et ne pas
> retenir d'image ou de son de la scène. Vous pouvez demander
> un reçu déclarant ce qui a été fait.
>
> Les caméras de sécurité de ce lieu restent régies par
> [l'autorisation de vidéoprotection / notre politique de
> vidéosurveillance] : elles peuvent enregistrer et conserver
> des images dans les conditions affichées à l'entrée.
> PERIMETER ne les éteint pas.
>
> Une question, un non-respect, exercer vos droits :
> [contact réel]. Détails : [URL]. PERIMETER est un signal
> volontaire, pas un droit nouveau.

## 2. Ce que les caméras concernées devraient faire pour prétendre respecter PERIMETER

1. **Écouter le signal** (BLE, `.well-known`, QR/NFC) —
   voir `SPEC.md` §6 et `SPEC-V2.md` §2.
2. **Protéger toute la scène (v1)** dès qu'un signal `no-face`
   est présent : cadre entier ou tous visages masqués, ou
   capture suspendue, avant tout enregistrement. Le floutage
   ciblé par personne est v2+.
3. **Ne pas identifier** la scène concernée si `no-identify`
   est présent — demande à laquelle un capteur compatible
   s'engage ; PERIMETER ne « bloque » pas la reconnaissance
   chez un tiers.
4. **Ne rien retenir** si `no-retain` est actif — pas
   d'image/son retenu, pas de journal des personnes ayant émis
   un signal ; journaux d'accès opérateurs légaux exceptés,
   sans leur identifiant.
5. **Émettre un reçu déclaratif** (voir `VERIFY.md`) : caméras
   vues, respect déclaré, stockage déclaré, horodatage,
   `place_id`, hash du signal. La signature attribue la
   déclaration, elle ne prouve pas l'honnêteté.

## 3. Compter les reçus — sans traquer personne

Un lieu ne publie un compteur que s'il l'a réellement mesuré,
formulé comme déclaré par le lieu (ex. « reçus émis ce mois-ci :
[N mesuré] ; images déclarées stockées : [N mesuré] ») — jamais
de chiffre d'exemple présenté comme réel, et simple compteur
agrégé : pas de liste de reçus, pas de `signal_hash` publiés en
série, pas de corrélation entre deux visites. Le compteur est mis à jour par le lieu
lui-même, à la main ou par son système de caisse —
PERIMETER ne fournit **aucun** backend de comptage, et
c'est voulu : un compteur centralisé deviendrait vite un
fichier de suivi.

Dans le modèle `place.html`, aucun chiffre n'est pré-rempli
(compteur désactivé par défaut, champs vides) — un lieu
n'active le compteur qu'avec ses chiffres mesurés.
Ne jamais inventer de chiffres.

## 4. Clé publique du lieu : signer ses reçus (v0.4, implémenté)

Depuis la v0.4, un lieu peut signer ses reçus avec sa propre
clé Ed25519 (champ `camera_signature`, SPEC-V2.md §5.1).
Les visiteurs vérifient alors que le reçu vient bien de ce
lieu — et un reçu modifié après signature est détecté.

**En 3 étapes (démo avec la CLI Rust, feature `ed25519`) :**

```sh
cd crates/perimeter-core
# 1. Générer la paire de clés du lieu (une fois).
#    La clé secrète est affichée une seule fois : en production,
#    elle est générée et conservée dans le trousseau du système
#    du lieu, jamais dans un fichier ni un terminal.
cargo run --features ed25519 -- place-keygen
#    → clé secrète (hex, À GARDER SECRÈTE) + clé publique (hex)

# 2. Signer un reçu avec la clé secrète du lieu.
cargo run --features ed25519 -- place-sign-receipt '<receipt-json>' <place-secret-hex-64>
#    → reçu signé (camera_signature remplie) + clé publique

# 3. Vérifier côté visiteur, avec la clé publique du lieu.
cargo run --features ed25519 -- verify-receipt '<receipt-json>' '<signal-json>' '<place-public-key-hex>'
#    → « REÇU VÉRIFIÉ ET SIGNÉ PAR LE LIEU » si tout passe.
```

**Publier la clé publique (jamais la secrète) :**

- Sur la page du lieu (`apps/site/place.html`) : une ligne
  « Clé publique PERIMETER du lieu : `<hex 64 car.>` ».
- Dans le `.well-known/perimeter` du lieu : champ
  `"place_public_key": "<hex 64 car.>"` (en plus de
  `place_id`, `honours`, `policy_url`, `contact` — voir §1a).

**Règles :**

- Rotation recommandée : 30 jours comme les clés de signal
  (SPEC-V2 §4.3) ; l'ancienne clé reste vérifiable 7 jours.
- Un reçu non signé (`camera_signature: null`) reste valable
  et vérifiable sur le hash (voir `VERIFY.md`) — la signature
  est une preuve d'origine en plus, pas une obligation.
- La signature prouve l'origine, pas l'honnêteté : un lieu
  peut signer un reçu faux. Elle rend le mensonge
  attribuable — la clé est publique, le lieu est nommé.
  Voir `VERIFY.md` et `SECURITY.md`.

## 5. Ce que le lieu ne doit JAMAIS faire

- Stocker une image d'une personne qui a refusé, « juste
  au cas où ».
- Publier une liste de personnes qui ont activé PERIMETER.
- Utiliser le signal pour identifier justement ceux qui
  ont refusé (détournement de l'appariement — voir
  `PLAN.md`, risques).
- Prétendre respecter PERIMETER sans le faire : un reçu signé
  faux se vérifie cryptographiquement — la signature rend le
  mensonge attribuable, elle ne prouve pas l'honnêteté (voir
  `VERIFY.md`). La confiance et les droits existants sont les
  mécanismes d'application, en attendant un avis juridique
  (SPEC.md §8).

## 6. Checklist de mise en place (1 journée)

- [ ] Choisir un `place_id` (ex. `"cafe-lexemple"`).
- [ ] Publier `.well-known/perimeter` (copier l'exemple).
- [ ] Copier `apps/site/place.html` sur le site du lieu,
      adapter les noms et les chiffres.
- [ ] Afficher le panneau à l'entrée.
- [ ] Configurer les caméras concernées : protection de scène v1 + reçu déclaratif (voir §2), caméras de sécurité exclues et dites.
- [ ] Tester avec la démo (`apps/demo/`) et la CLI
      (`cargo run -- verify-receipt …`) — voir `VERIFY.md`.
- [ ] Indiquer un contact pour signaler un non-respect.
