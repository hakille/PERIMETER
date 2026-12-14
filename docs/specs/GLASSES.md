# PERIMETER pour les lunettes connectées (v0.5)

**Statut :** spec de design — en discussion, pas un standard, et
**aucun accord avec aucune entreprise**. Ce document décrit ce
que des lunettes devraient faire **pour prétendre respecter
PERIMETER** ; il ne dit pas qu'un fabricant y est légalement
tenu, ni qu'un modèle actuel le fait. Un fabricant qui annonce
une compatibilité doit publier le périmètre exact (fonctions,
échecs possibles, traitement cloud ou local, conservation) et
se soumettre à des tests reproductibles. **Sémantique v1 (décision du coordinateur, 2026-12-14) : protection par présence / mode scène.** Un signal présent déclenche la protection de toute la scène — cadre entier masqué, tous les visages masqués, ou capture suspendue — sans identifier qui a émis. La protection ciblée par personne (ne flouter que l'émetteur parmi d'autres) est une feuille de route v2+, jamais une promesse v1. Aucun fabricant ni lieu n'a encore adopté PERIMETER.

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

## 2. Ce que des lunettes devraient faire pour prétendre respecter PERIMETER

Exigences du protocole pour qui revendique la compatibilité — pas des obligations légales des fabricants. Elles reprennent SPEC.md §7 (« Respect côté caméra »),
adaptées à un capteur porté sur le visage :

1. **Écouter avant de capter.** Les lunettes scannent l'annonce
   BLE PERIMETER (10 octets, SPEC-V2.md §2) en continu, à faible
   rythme, quand la caméra est active. Portée visée : quelques
   mètres — les personnes proches seulement.
2. **Protéger la scène avant tout stockage (v1).** Si un signal
   `no-face` est présent : cadre entier ou tous visages
   masqués, ou capture suspendue, dans le flux et avant envoi/
   stockage. Ne flouter que l'émetteur parmi d'autres est v2+.
   Jamais « après coup » sur une photo déjà prise.
3. **Ne pas identifier.** Si `no-identify` est présent : aucune
   identification sur la scène concernée. C'est une demande à
   laquelle un capteur compatible s'engage, pas un blocage chez
   un tiers.
4. **Ne pas utiliser la voix.** Si `no-voice` est présent :
   suspendre enregistrement/transcription audio de la scène,
   faute de pouvoir attribuer une voix sans identification.
5. **Ne rien retenir.** Si `no-retain` est présent : aucune
   image/son de la scène protégée écrit, ni sur les lunettes,
   ni dans le cloud du fabricant.
6. **Signaler visiblement.** Pour prétendre respecter
   PERIMETER, un indicateur d'enregistrement effectif devrait
   être allumé ; le CEPD recommande des indicateurs effectifs et
   difficiles à contourner — ce n'est pas une obligation de
   respecter PERIMETER, et la CNIL/CEPD n'ont ni approuvé ni
   demandé PERIMETER. Indicateur côté porteur : « signal
   présent — scène protégée (mode scène) », sans compter ni
   identifier les émetteurs.
7. **Émettre un reçu déclaratif** (SPEC-V2.md §5) déclarant
   caméras vues, respect déclaré et stockage déclaré. La
   signature attribue la déclaration, pas l'honnêteté.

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
- **Ce qu'il faudrait pour prétendre respecter PERIMETER :**
  indicateur visible à quelques mètres, non masquable sans
  arrêt de l'enregistrement ; écoute BLE dès que la caméra est
  armée ; protection de la scène dans le flux, avant écriture.
- **Le reçu :** les lunettes ne peuvent pas afficher un reçu à
  la personne filmée — la personne le lit sur le rôle lieu
  (lecture GATT du reçu dans une connexion séparée qu'elle
  initie, SPEC-GATT.md §2.3, ou QR affiché par l'utilisateur
  des lunettes sur demande). Jamais d'écriture sur l'appareil
  de la personne.

### 3.2 Casques à affichage immersif (ex. Apple Vision Pro, Android XR)

- **Le risque :** le porteur voit le monde à travers les
  caméras — la capture est permanente, même quand il ne
  « prend » pas de photo.
- **Ce qu'il faudrait :** protection de la scène dans le flux
  de passage (passthrough) lui-même en v1, pas seulement dans
  les photos ; écran extérieur indiquant la capture ; mêmes
  règles que §2 pour toute capture.
- **Le reçu :** déclaratif (« signal présent — scène protégée,
  stockage déclaré : 0 »), sans identifier l'émetteur.

### 3.3 Lunettes sans écran, sans caméra de capture (audio seul)

- Si les lunettes n'ont pas de caméra, seul `no-voice` les
  concerne : en v1, suspendre enregistrement/transcription dès
  qu'un signal est présent, sans attribuer de voix.

## 4. Ce qui est hors scope (explicitement non fait)

- **Retrofitter du matériel incapable de protéger la scène.**
  Si des lunettes ne peuvent ni masquer la scène ni suspendre
  la capture quand un signal est présent, elles ne peuvent pas
  prétendre respecter PERIMETER et doivent le dire clairement.
  Flouter « après coup » ne compte pas.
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
3. **Attendu (v1, mode scène) :** toute la scène est masquée
   ou la capture suspendue dans le viseur, avant toute capture ;
   l'indicateur est visible ; reçu déclaratif (« 1 caméra vue,
   1 a déclaré avoir respecté, 0 image déclarée stockée »).
   Ne masquer que A parmi d'autres serait un test v2+, pas v1.
4. A désactive PERIMETER : la scène réapparaît.
5. Refaire avec `no-face` seul, puis avec `no-voice` seul
   (vérifier que la voix de A n'est pas transcrite).

**Critère de réussite :** les 5 étapes passent sans explication,
et le reçu est vérifiable en local (voir `VERIFY.md`). Si une
étape échoue, le problème est noté dans `PROJECT.md` — on ne
prétend pas que les lunettes respectent PERIMETER tant que le
test n'a pas été fait sur de vraies lunettes.
