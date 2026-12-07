# PERIMETER pour les lunettes connectées (v0.5)

**Statut :** spec de design — en discussion, pas un standard, et
**aucun accord avec aucune entreprise**. Ce document dit ce que
des lunettes devraient faire pour respecter PERIMETER ; il ne
prétend pas que Meta, Apple ou Google l'ont accepté, ni qu'une
de leurs lunettes le fait aujourd'hui. Aucun partenariat n'est
inventé ici.

## 1. Pourquoi les lunettes sont le cas le plus aigu

Les lunettes sont le capteur le plus discret qui existe : on ne
voit pas toujours qu'elles enregistrent, et la personne filmée
ne peut pas toujours savoir qu'elle l'est. C'est pour ça que
PERIMETER a commencé par elles — et que les chiffres cités dans
`README.md` comptent ici :

- **CNIL, janvier 2026, enquête n = 2 128** : 67 % disent que
  les lunettes connectées posent un risque pour la vie privée ;
  81 % disent que le risque d'être photographié/filmé sans
  consentement est *plus élevé avec des lunettes qu'avec un
  smartphone*.
- **Meta a vendu environ 7 millions de lunettes connectées en
  2025, soit plus de 3 fois plus qu'en 2024.**
- **États-Unis, août 2026, enquête n > 1 000** : 72 %
  s'inquiètent d'être enregistrés secrètement par des appareils
  portables ; 85 % soutiennent un indicateur visible
  d'enregistrement.

Une caméra de téléphone se voit ; des lunettes, beaucoup moins.
C'est donc sur les lunettes que le signal « ne me capte pas »
doit être le plus visible, le plus rapide et le plus vérifiable.

## 2. Ce que des lunettes doivent faire (règles communes)

Ces règles s'appliquent à toutes les lunettes, quel que soit le
fabricant. Elles reprennent SPEC.md §7 (« Respect côté caméra »),
adaptées à un capteur porté sur le visage :

1. **Écouter avant de capter.** Les lunettes scannent l'annonce
   BLE PERIMETER (10 octets, SPEC-V2.md §2) en continu, à faible
   rythme, quand la caméra est active. Portée visée : quelques
   mètres — les personnes proches seulement.
2. **Flouter dans le viseur, avant tout stockage.** Si le signal
   porte `no-face`, le visage de la personne est flouté **dans
   le flux affiché à l'utilisateur des lunettes**, avant la
   capture, avant l'envoi, avant tout stockage. Le floutage ne
   se fait jamais « après coup » sur une photo déjà prise.
3. **Ne pas identifier.** Si le signal porte `no-identify` :
   aucune reconnaissance faciale, aucun nom affiché, aucune
   recherche d'identité sur cette personne — même si les
   lunettes le feraient normalement pour d'autres personnes.
4. **Ne pas utiliser la voix.** Si le signal porte `no-voice` :
   la voix de cette personne n'est ni enregistrée ni transcrite.
   (Les lunettes ne savent pas toujours *de qui* vient une voix :
   en cas de doute, la règle d'or s'applique — on ne transcrit
   pas la voix d'une personne protégée quand on peut l'éviter,
   et on ne stocke pas l'audio brut.)
5. **Ne rien retenir.** Si le signal porte `no-retain` : aucune
   image, aucun son, aucun cadre de cette personne n'est écrit —
   ni sur les lunettes, ni dans le cloud du fabricant.
6. **Signaler visiblement.** Quand les lunettes enregistrent,
   un indicateur visible doit être allumé (c'est déjà la règle
   demandée par les régulateurs — CEPD, 13 octobre 2026 :
   l'enregistrement doit être clairement apparent). Quand
   PERIMETER est respecté, les lunettes l'indiquent aussi à
   leur utilisateur (icône discrète dans le champ de vision :
   « 1 personne protégée — floutée »).
7. **Donner un reçu.** La personne protégée reçoit un reçu
   (SPEC-V2.md §5) : sur son téléphone (via BLE / GATT, voir
   SPEC-GATT.md) ou affiché par les lunettes elles-mêmes si
   la personne le demande. Le reçu dit ce qui a été vu, ce qui
   a été respecté, ce qui a été stocké (0, normalement).

**Règle d'or (SPEC.md §4) :** en cas de doute, les lunettes
respectent le drapeau le plus protecteur. Une annonce BLE
non vérifiée suffit à flouter — le pire cas est un flou
inutile (SPEC-V2.md §2.5).

## 3. Par plateforme — ce qui est spécifique

Aucune de ces sections ne décrit un produit existant comme
« compatible PERIMETER » : elles disent ce que chaque
plateforme devrait faire, compte tenu de sa forme.

### 3.1 Lunettes à caméra discrète (ex. Ray-Ban Meta)

- **Le risque :** la caméra est petite, l'indicateur est petit,
  la personne filmée ne remarque pas toujours l'enregistrement.
- **Ce qu'il faut :** l'indicateur d'enregistrement doit être
  visible à quelques mètres et ne doit pas pouvoir être masqué
  sans que l'enregistrement s'arrête ; la détection BLE doit
  tourner dès que la caméra est armée (pas seulement quand
  l'utilisateur appuie sur le bouton) ; le floutage doit se
  faire dans le flux, avant que la photo ou la vidéo ne soit
  écrite dans la mémoire des lunettes.
- **Le reçu :** les lunettes ne peuvent pas afficher un reçu à
  la personne filmée — il est remis via le téléphone de la
  personne (lecture GATT du reçu, SPEC-GATT.md §2, ou QR
  affiché par l'utilisateur des lunettes sur demande).

### 3.2 Casques à affichage immersif (ex. Apple Vision Pro, Android XR)

- **Le risque :** le porteur voit le monde à travers les
  caméras — la capture est permanente, même quand il ne
  « prend » pas de photo.
- **Ce qu'il faut :** le floutage doit se faire dans le flux
  de passage (passthrough) lui-même, pas seulement dans les
  photos : une personne protégée apparaît floutée dans le
  champ de vision du porteur. L'écran extérieur (quand il
  existe) doit indiquer que le casque est en train de capter.
  La capture (photo, vidéo, enregistrement spatial) doit
  respecter les mêmes règles que §2 — le flux permanent ne
  dispense pas du reçu.
- **Le reçu :** le casque peut afficher le reçu à son
  utilisateur (« 1 personne protégée — floutée, rien stocké »)
  et le remettre à la personne protégée via son téléphone.

### 3.3 Lunettes sans écran, sans caméra de capture (audio seul)

- Si les lunettes n'ont pas de caméra, seul `no-voice` les
  concerne : pas d'enregistrement ni de transcription de la
  voix d'une personne protégée. Elles doivent quand même
  écouter l'annonce BLE, pour ne pas transcrire par erreur
  une voix protégée captée par leur micro.

## 4. Ce qui est hors scope (explicitement non fait)

- **Retrofitter du matériel qui ne peut pas flouter.** Si des
  lunettes ne peuvent pas flouter en direct (pas de puissance
  de calcul, pas d'accès au flux), elles ne peuvent pas
  prétendre respecter PERIMETER : elles doivent alors ne pas
  enregistrer du tout quand un signal est présent, ou le dire
  clairement. Flouter « après coup » sur une photo déjà prise
  ne compte pas.
- **Forcer un fabricant.** PERIMETER est volontaire
  (SPEC.md §8.2), comme `robots.txt`. Ce document est une
  proposition publique, pas une exigence.
- **Toute affirmation juridique.** PERIMETER est un signal
  technique, pas un droit (SPEC.md §8). Rien ici ne dit
  qu'un fabricant *doit* respecter le signal.
- **La détection de visage dans PERIMETER.** Comme partout
  ailleurs dans le projet, la détection reste le travail du
  fabricant (Vision, ML Kit, ou autre) — PERIMETER ne fournit
  que la décision (`honour()`, `sdk-web/honour.js`).

## 5. Comment tester (sans accord d'aucun fabricant)

Le test ne demande aucun partenariat : deux personnes, deux
téléphones, et des lunettes — ou, à défaut de lunettes, la
démo Web (`apps/demo/`) qui simule le viseur :

1. Personne A active PERIMETER sur son téléphone (les 4 drapeaux).
2. Personne B porte les lunettes (ou tient le téléphone-démo)
   et regarde A à 2–3 mètres.
3. **Attendu :** le visage de A est flouté dans le viseur, avant
   toute capture ; l'indicateur d'enregistrement est visible ;
   A reçoit un reçu (« 1 caméra vue, 1 a respecté, 0 stockée »).
4. A désactive PERIMETER : son visage réapparaît.
5. Refaire avec `no-face` seul, puis avec `no-voice` seul
   (vérifier que la voix de A n'est pas transcrite).

**Critère de réussite :** les 5 étapes passent sans explication,
et le reçu est vérifiable en local (voir `VERIFY.md`). Si une
étape échoue, le problème est noté dans `PROJECT.md` — on ne
prétend pas que les lunettes respectent PERIMETER tant que le
test n'a pas été fait sur de vraies lunettes.
