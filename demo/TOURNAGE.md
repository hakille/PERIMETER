# TOURNAGE — Ce qu'Amadou doit filmer avec son Pixel 9

Objectif : rapporter **5 plans bruts** (total ~4 minutes de rushes)
qui permettent de monter la vidéo de `DEMO-60S-SCRIPT.md`. Durée
totale estimée : **30–45 minutes**, seul, chez toi ou dans un coin de
café. Aucune autre personne nécessaire. Aucun visage d'inconnu à
l'image.

---

## Plan 0 — Test avant tournage (5 min, obligatoire)

1. Ouvre la démo sur le Pixel 9 (fichier `apps/demo/index.html`
   transféré sur le téléphone, ou page servie en local — voir
   `TEST-PHONE.md`). Vérifie : bandeau orange « Démo simulée »
   visible, bouton « Activer PERIMETER » répond, Léa se pixellise,
   reçu passe à 2/2/0, désactivation la fait réapparaître.
2. Teste le bouton « 📷 Caméra réelle ». En fichier local ou HTTP
   simple, le navigateur peut refuser (il faut HTTPS ou localhost) :
   si le message « Caméra réelle indisponible » apparaît, **ce n'est
   pas un échec** — on tournera sans le plan 4 (voir script). Note
   le résultat, ne force rien.
3. Charge ≥ 80 %, mode Ne pas déranger activé, luminosité écran au
   maximum, notifications coupées. Nettoie la lentille.

## Réglages Pixel 9 (tous les plans)

- Vidéo **verticale 9:16**, 1080p, 30 i/s. Tiens le téléphone à deux
  mains ou pose-le (pile de livres) — pas de zoom numérique.
- **Lumière** : journée, face à une fenêtre (lumière sur la table et
  l'écran, jamais fenêtre derrière l'écran = contre-jour et reflets).
  Évite les plafonniers jaunes seuls le soir.
- Son : pièce calme. La voix off sera réenregistrée proprement
  (plan 5) ; le son des plans 1–4 ne sert que d'ambiance.

## Les 5 plans à rapporter

### Plan 1 — Le problème (réel, 15 s brutes → 10 s utiles)
- Table propre près d'une fenêtre : un téléphone posé écran allumé
  (ou lunettes si tu en as), une tasse. Aucun visage, aucun client.
- Caméra fixe, léger travelling avant à la main sur 10 s, puis 5 s
  immobile. Deux prises.

### Plan 2 — Enregistrement d'écran de la démo (le cœur, 60–90 s brutes)
- Démarre l'**enregistreur d'écran intégré** du Pixel 9 (tuile
  « Enregistrement d'écran »), micro coupé.
- Ouvre la démo, attends 3 s (bandeau visible), puis lentement :
  montre les 4 interrupteurs → touche « 🛡 Activer PERIMETER » →
  laisse le JSON visible 3 s → défile jusqu'au panneau caméra →
  laisse Léa pixellisée + reçu visibles 5 s → remonte → touche
  « Désactiver PERIMETER » → redescends, Léa réapparaît, 4 s.
- Gestes **lents**, pauses franches entre chaque action : le montage
  coupera dans les pauses. Deux prises complètes.

### Plan 3 — Le reçu en gros plan (15 s brutes)
- Toujours en enregistrement d'écran : PERIMETER actif, cadre sur le
  reçu « 2 / 2 / 0 », immobile 5 s. Puis section « Vérifier un reçu »
  → « Remplir avec un exemple » → « Vérifier le reçu » → laisse
  « REÇU VÉRIFIÉ ✓ » visible 4 s. (Optionnel au montage, utile en
  bonus ou en capture pour les posts.)

### Plan 4 — Caméra réelle (seulement si le plan 0 l'a validée, 30 s brutes)
- Enregistrement d'écran, mode « 📷 Caméra réelle », caméra pointée
  vers la table (pas de visage, pas d'inconnu). PERIMETER désactivé :
  image nette 4 s → active PERIMETER (remonte toucher le bouton,
  redescends) : tout le cadre flou 5 s → désactive : net à nouveau.
- Si l'encadré vert `FaceDetector` apparaît, tant mieux ; sinon le
  flou plein cadre suffit et reste la vérité à dire.

### Plan 5 — Voix off (audio seul, 3 prises)
- Pièce calme, téléphone à ~20 cm de la bouche, lis le texte exact
  de `DEMO-60S-SCRIPT.md` (« Texte exact à lire ») **lentement**,
  une phrase par respiration. 3 prises complètes, sans t'arrêter sur
  une petite erreur : on garde la meilleure.
- Plus une prise de la seule dernière phrase, posée :
  « PERIMETER. Ne me capte pas. La spec est ouverte. »

## Texte à lire (copie de travail)

> « Aujourd'hui, tout le monde peut te filmer. Et toi, tu n'as aucun
> moyen de dire non. 67 % des gens trouvent que les lunettes
> connectées posent un risque pour la vie privée. PERIMETER, c'est un
> signal que tu règles une fois : pas mon visage, pas ma voix, pas
> d'identification, rien de retenu. Ton téléphone diffuse le signal.
> Ici, la diffusion est simulée — c'est une démo. Une caméra qui
> respecte le signal te floute en direct, avant de stocker quoi que
> ce soit. Et elle te donne un reçu : deux vues, deux respectées,
> zéro stockée. Tu désactives — tu réapparais. C'est tout.
> PERIMETER. Ne me capte pas. La spec est ouverte. »

## Checklist de fin de tournage

- [ ] Plan 1 : 2 prises, aucun inconnu reconnaissable.
- [ ] Plan 2 : 2 prises, bandeau « Démo simulée » lisible, floutage
      et réapparition visibles **sur l'enregistrement**, pas seulement
      en vrai (revoir chaque prise sur place).
- [ ] Plan 3 : reçu 2/2/0 net et immobile.
- [ ] Plan 4 : fait, ou explicitement abandonné après le plan 0.
- [ ] Plan 5 : 3 prises de voix + phrase de fin.
- [ ] Aucune notification, aucun nom, aucune adresse visible sur les
      enregistrements d'écran.
- [ ] Fichiers renommés ou notés : `plan1-probleme`, `plan2-demo`,
      `plan3-recu`, `plan4-camera-reelle`, `plan5-voix` (+ numéro de
      prise), puis transmis à Muse pour montage.

## Ce qu'il ne faut pas filmer / dire

- Pas de client de café, pas d'écran d'une autre personne, pas de
  plaque, pas de document personnel dans le champ.
- Ne dis pas « ça bloque les caméras », « notre caméra reconnaît les
  visages », « c'est un droit ». Dis : « la caméra respecte son
  signal », « elle la floute », « c'est un signal technique »,
  « ici, la diffusion est simulée ».
- Le teaser IA (`video/perimeter-teaser-10s.mp4`) ne remplace aucun
  plan ; s'il est montré un jour, c'est étiqueté « maquette animée
  générée par IA ».
