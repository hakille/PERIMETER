# Kit pilote 1 jour — premier lieu qui respecte PERIMETER (v0.5)

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

**Pour :** un café, une salle de sport, un coworking, une maison
de quartier — le premier lieu qui accepte d'essayer PERIMETER
pendant une journée. **But :** prouver en une journée qu'un lieu
peut respecter le signal, donner des reçus, et recueillir des
avis — sans installer de serveur, sans collecter de données.

**Ce kit est un modèle.** Tous les chiffres, noms et adresses
sont des exemples, étiquetés comme tels. Un lieu remplace
`cafe-lexemple` par son identifiant, et ses chiffres par les
siens — ou les retire. Ne jamais inventer de chiffres.

La page imprimable : `apps/site/pilot.html` (bouton « Imprimer »,
mise en page prévue pour l'impression : le panneau, la fiche de
comptage et le formulaire tiennent sur 3 pages A4).

## 1. Ce qu'il faut imprimer (3 pages)

| Page | Contenu | Fichier |
|---|---|---|
| 1 | **Le panneau** « Nos caméras respectent PERIMETER » + ce que ça veut dire + QR vers la démo | `apps/site/pilot.html` §1 |
| 2 | **La fiche de comptage** — tableau papier, rempli à la main : heure / caméras vues / respectées / stockées | `apps/site/pilot.html` §2 |
| 3 | **Le formulaire d'avis** — 5 questions papier pour les visiteurs et l'équipe | `apps/site/pilot.html` §3 |

**Le QR code :** la page imprimable laisse un cadre vide
« Collez ici le QR code vers la démo » avec l'URL en clair
(`https://github.com/hakille/PERIMETER` et la démo locale).
Ne pas imprimer un QR code factice qui ne scanne pas :
générer un vrai QR (par exemple avec un générateur hors
ligne) pointant vers la page du lieu (`place.html`) ou vers
la démo, puis le coller dans le cadre. L'URL en clair suffit
si le QR n'est pas prêt le jour J.

## 2. Publier `.well-known/perimeter` (10 minutes)

Copier l'exemple du dépôt (`.well-known/perimeter`) sur le site
du lieu, en remplaçant `place_id`, `policy_url` et `contact` :

```json
{
  "version": "PERIMETER-1",
  "place_id": "cafe-lexemple",
  "honours": ["no-face", "no-voice", "no-identify", "no-retain"],
  "policy_url": "https://cafe-lexemple.fr/perimeter",
  "contact": "bonjour@cafe-lexemple.fr"
}
```

Sans site web : la page `apps/site/place.html` (statique, sans
backend) suffit — le lieu la copie telle quelle et adapte les
noms. Voir `PLACE.md` §1.

## 3. Compter les reçus — sans traquer personne

**Un simple compteur, rien de plus.** Le lieu note, à la main
sur la fiche de comptage, à chaque heure :

- caméras vues (celles qui se sont signalées) ;
- caméras qui ont respecté ;
- images stockées de personnes ayant refusé (doit être 0).

**Interdit :** liste de reçus, `signal_hash` publiés en série,
corrélation entre deux visites, horodatage par personne. Le
compteur est un total du jour, pas un fichier de suivi —
voir `PLACE.md` §3. En fin de journée, le lieu publie un seul
chiffre, par exemple : « 47 reçus émis aujourd'hui, 0 image
stockée » — un chiffre réel, compté à la main, ou rien.

## 4. Checklist de la journée (1 jour)

### La veille
- [ ] Choisir un `place_id` (ex. `"cafe-lexemple"`).
- [ ] Publier `.well-known/perimeter` (ou copier `place.html`).
- [ ] Imprimer les 3 pages du kit (`pilot.html` → Imprimer).
- [ ] Générer le QR vers la démo / la page du lieu, le coller sur le panneau.
- [ ] Afficher le panneau à l'entrée et près des caméras.
- [ ] Briefer l'équipe (5 minutes) : ce que PERIMETER veut dire,
      quoi répondre si un visiteur demande (panneau honnête
      `legal/FORMULATIONS.md` §2.5 : caméras concernées nommées,
      sécurité exclue, mode scène v1, reçu déclaratif, contact
      droits).

### Le jour J
- [ ] Vérifier que les caméras concernées protègent bien toute la scène en v1 (test avec
      la démo `apps/demo/` sur un téléphone, avant l'ouverture).
- [ ] Remplir la fiche de comptage à chaque heure (ou à chaque reçu).
- [ ] Noter chaque problème rencontré (caméra qui ne floute pas,
      visiteur confus, question sans réponse) sur la fiche.
- [ ] Distribuer le formulaire d'avis aux visiteurs volontaires
      (papier, anonyme, aucune donnée personnelle demandée).

### Le soir
- [ ] Compter les reçus du jour (total seulement, pas de liste).
- [ ] Relire les avis, noter les 3 problèmes les plus cités.
- [ ] Décider : continuer une semaine ? arrêter ? quoi corriger ?
- [ ] Envoyer le bilan à Amadou (le total du jour + les 3 problèmes
      + les avis, sans aucune donnée par personne).

## 5. Formulaire d'avis (papier, anonyme)

Les 5 questions de `pilot.html` §3, à remplir sur papier :

1. Avez-vous compris ce que fait PERIMETER en moins de 10 secondes ?
   (oui / non — sinon, qu'est-ce qui n'était pas clair ?)
2. Vous êtes-vous senti·e plus à l'aise avec les caméras ici
   aujourd'hui ? (oui / non / sans avis)
3. Avez-vous reçu un reçu ? Était-il clair ?
   (oui, clair / oui, pas clair / non)
4. Qu'est-ce qui vous a gêné, s'il y a lieu ?
   (champ libre — une phrase suffit)
5. Recommanderiez-vous ce lieu à quelqu'un qui tient à sa vie
   privée ? (oui / non / sans avis)

**Aucune donnée personnelle demandée** : ni nom, ni e-mail, ni
téléphone. Les formulaires papier sont lus le soir même par le
lieu, puis jetés ou gardés dans un tiroir — jamais numérisés
dans un fichier de suivi. Si le lieu veut un formulaire en
ligne, il doit être hébergé par le lieu lui-même, sans
traqueur, et le dire.

## 6. Ce qui fait un pilote réussi — et ce qui ne le fait pas

**Réussi :** le panneau est compris sans explication, les
caméras concernées protègent la scène (v1), les reçus déclaratifs sont émis et vérifiables (correspondance/origine, pas honnêteté)
(voir `VERIFY.md`), au moins 3 visiteurs ont donné leur avis,
le lieu sait ce qu'il doit corriger.

**Pas réussi :** personne ne comprend le panneau, les caméras
ne floutent pas, les reçus ne sont pas émis, ou le lieu a
collecté des données personnelles « pour le pilote ». Dans ce
cas, on arrête et on corrige — on n'étend pas un pilote qui
ne respecte pas ses propres règles (voir `PLAN.md`, critères
d'arrêt).

## 7. Après le pilote

- Si le pilote est réussi : le lieu devient le **premier lieu
  qui respecte PERIMETER** — il garde le panneau, publie sa
  page (`place.html`) avec ses vrais chiffres, et signe ses
  reçus avec sa clé de lieu (v0.4, `PLACE.md` §4).
- Le bilan du pilote (total du jour + 3 problèmes + avis, sans
  aucune donnée par personne) est ajouté à `PROJECT.md` et, si
  le lieu est d'accord, cité dans `PRESS.md` — avec son nom
  réel, jamais inventé.
