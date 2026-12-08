# PERIMETER pour un lieu (v0.6)

**Pour :** un café, une salle de sport, un coworking, une école,
une maison de quartier — n'importe quel lieu avec des caméras
qui veut dire à ses visiteurs : « ici, on vous respecte ».

**En une phrase :** le lieu publie qu'il respecte PERIMETER,
affiche le panneau, et ses caméras donnent un reçu à chaque
personne qui a activé le signal. Aucun serveur, aucun backend,
aucune donnée collectée.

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
  (ex. `"cafe-lexemple"`). Jamais une position GPS, jamais
  une adresse postale dans ce fichier.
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

Une page statique, sans backend, que le lieu copie sur son
site : « Nos caméras respectent PERIMETER », ce que ça veut
dire concrètement, et comment vérifier un reçu (voir
`VERIFY.md`). Modèle fourni : `apps/site/place.html` —
remplacer `cafe-lexemple` par ton identifiant, et les
chiffres d'exemple par les tiens (ou les retirer).

### c) Le panneau sur place

Texte suggéré, à afficher à l'entrée et près des caméras :

> **Nos caméras respectent PERIMETER.**
> Si vous avez activé « ne me capte pas », votre visage est
> flouté en direct, vous n'êtes pas identifié, rien n'est
> stocké — et vous recevez un reçu. Renseignez-vous :
> cafe-lexemple.fr/perimeter

## 2. Ce que les caméras du lieu doivent faire

1. **Écouter le signal** (BLE, `.well-known`, QR/NFC) —
   voir `SPEC.md` §6 et `SPEC-V2.md` §2.
2. **Flouter en direct** toute personne dont le signal porte
   `no-face`, avant tout enregistrement.
3. **Ne pas identifier** une personne dont le signal porte
   `no-identify` — pas de reconnaissance faciale sur elle.
4. **Ne rien retenir** si `no-retain` est actif — pas de
   stockage, pas de journal.
5. **Donner un reçu** (voir `VERIFY.md`) : caméras vues,
   respectées, stockées, horodatage, `place_id`, hash du
   signal. Le reçu est local : il est montré à la personne,
   pas envoyé à un serveur.

## 3. Compter les reçus — sans traquer personne

Un lieu peut publier un compteur, par exemple
« 2 431 reçus émis ce mois-ci, 0 image stockée » — **à
condition que ce soit un simple compteur**, sans aucune
donnée par personne : pas de liste de reçus, pas de
`signal_hash` publiés en série, pas de corrélation entre
deux visites. Le compteur est mis à jour par le lieu
lui-même, à la main ou par son système de caisse —
PERIMETER ne fournit **aucun** backend de comptage, et
c'est voulu : un compteur centralisé deviendrait vite un
fichier de suivi.

Dans le modèle `place.html`, les chiffres sont des
**exemples clairement étiquetés comme tels** — un lieu
doit les remplacer par ses vrais chiffres, ou les retirer.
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
- Prétendre respecter PERIMETER sans le faire : un reçu
  falsifié se vérifie (voir `VERIFY.md`), et un lieu pris
  en flagrant délit perd la confiance — c'est le seul
  mécanisme d'application en v0.3, en attendant un avis
  juridique (SPEC.md §8).

## 6. Checklist de mise en place (1 journée)

- [ ] Choisir un `place_id` (ex. `"cafe-lexemple"`).
- [ ] Publier `.well-known/perimeter` (copier l'exemple).
- [ ] Copier `apps/site/place.html` sur le site du lieu,
      adapter les noms et les chiffres.
- [ ] Afficher le panneau à l'entrée.
- [ ] Configurer les caméras : floutage + reçu (voir §2).
- [ ] Tester avec la démo (`apps/demo/`) et la CLI
      (`cargo run -- verify-receipt …`) — voir `VERIFY.md`.
- [ ] Indiquer un contact pour signaler un non-respect.
