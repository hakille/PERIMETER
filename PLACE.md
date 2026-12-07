# PERIMETER pour un lieu (v0.3)

**Pour :** un café, une salle de sport, un coworking, une école,
une maison de quartier — n'importe quel lieu avec des caméras
qui veut dire à ses visiteurs : « ici, on vous respecte ».

**En une phrase :** le lieu publie qu'il respecte PERIMETER,
affiche le panneau, et ses caméras donnent un reçu à chaque
personne qui a activé le signal. Aucun serveur, aucun backend,
aucune donnée collectée.

## 1. Ce que le lieu publie (3 choses, statiques)

### a) Une page `.well-known/perimeter`

Le fichier `https://ton-lieu.fr/.well-known/perimeter` dit,
en JSON lisible par une machine, que le lieu respecte PERIMETER :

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
- `policy_url` : la page publique du lieu (voir §2).
- `contact` : un moyen de joindre le lieu pour signaler un
  non-respect. Un lieu sans contact ne peut pas être tenu
  responsable — c'est le minimum.

Exemple complet dans le dépôt : `.well-known/perimeter`
(à adapter avec ton `place_id`).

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

## 4. Plus tard : clé publique du lieu (v0.4)

Quand un lieu voudra signer ses reçus (champ
`camera_signature`, SPEC-V2.md §5), il publiera sa clé
publique Ed25519 sur sa page `place.html` et dans son
`.well-known/perimeter`. Les visiteurs pourront alors
vérifier que le reçu vient bien de ce lieu. En v0.3, ce
n'est pas encore implémenté : les reçus portent
`camera_signature: null` et sont affichés « non signés »,
ce qui ne les empêche pas d'être vérifiés sur le hash
(voir `VERIFY.md`).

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
