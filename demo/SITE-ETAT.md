# SITE-ETAT — État vérifié du site et de la démo PERIMETER

**Vérifié le 2026-12-14** (lecture du code + serveur local + contrôle
syntaxique JS). Aucune publication, aucun push. Ce document dit ce qui
est réel, ce qui est simulé, et ce qu'il faut corriger **avant** toute
mise en ligne publique.

---

## 1. Ce qui existe vraiment

| Élément | Fichier | Nature |
|---|---|---|
| Page vitrine FR/EN | `apps/site/index.html` (158 lignes, ~12 Ko) | HTML statique, 1 script inline (bascule FR/EN) |
| Page lieu modèle | `apps/site/place.html` | HTML statique, « Café L'Exemple » fictif |
| Kit pilote imprimable | `apps/site/pilot.html` | HTML statique, modèle à remplir |
| Démo deux téléphones | `apps/demo/index.html` (524 lignes, ~29 Ko) | 1 fichier autonome + `manifest.json`, `sw.js`, icônes |

**Il n'y a aucun build** : pas de `package.json`, pas de bundler, pas de
dépendance externe (aucun CDN, aucune police distante). « Builder »
= servir les fichiers tels quels.

## 2. Ce qui a été vérifié (et comment)

- Serveur local `python3 -m http.server` à la racine du repo :
  `apps/site/`, `place.html`, `pilot.html`, `apps/demo/`,
  `manifest.json`, `sw.js`, `icon.svg`, `icon-192.png`, `SPEC.md`
  répondent tous **HTTP 200** avec les bons types.
- Syntaxe des deux scripts inline contrôlée par `node --check` :
  **OK** pour le site et pour la démo.
- Lecture complète du code de la démo (voir §3).
- **Non vérifié** : rendu visuel réel dans un navigateur, mode caméra
  réelle, `FaceDetector`, installation PWA sur le Pixel 9. Ces points
  exigent un vrai téléphone — voir `TOURNAGE.md`, plan 0 (test avant
  tournage). Aucun hébergement public n'a été constaté ni créé.

## 3. La démo : réel vs simulé (honnêteté)

**Simulé (et étiqueté comme tel dans la page, bandeau orange) :**

- Léa, Marc, Sam sont **dessinés sur un canvas** ; aucun visage réel
  n'est reconnu, aucun modèle d'IA.
- Le bouton « Activer PERIMETER » déclenche localement la
  pixellisation de Léa, le changement d'étiquette, le « micro coupé »
  et le reçu « 2 vues · 2 respectées · 0 stockée » (chiffres codés en
  dur, pas mesurés). La « diffusion BLE » est un texte : **aucun
  Bluetooth n'est émis**.
- Le signal JSON affiché est statique : sujet fixe
  `ephemeral-lea-7f3a`, `signature: null`, expiration figée au
  2027-01-01. C'est un exemple conforme au format PERIMETER-1, pas un
  signal vivant.
- Les deux « téléphones » sont **deux panneaux d'une même page** :
  sur mobile ils s'empilent (émetteur en haut, caméra en bas). Il n'y
  a pas de mode « un téléphone = un rôle ».

**Réel (dans le navigateur, rien n'est envoyé) :**

- Mode « Caméra réelle » optionnel : `getUserMedia` (HTTPS ou
  localhost requis), et quand PERIMETER est actif, **tout le cadre**
  est flouté en CSS — jamais un visage seul. Refus de caméra →
  retour propre à la scène simulée avec message.
- Si le navigateur expose l'API `FaceDetector` (Chrome/Android), les
  visages sont **encadrés** en vert, sur l'appareil. Détection ≠
  identification ; le flou reste sur tout le cadre. Si l'API est
  absente, la page le dit et garde le repli.
- Vérificateur de reçu : SHA-256 réel via `crypto.subtle`, même
  chaîne canonique que la crate Rust. Il prouve que le reçu parle de
  ce signal et que ses chiffres sont cohérents — **pas** qu'une
  caméra n'a pas menti (la page le dit, renvoi à `VERIFY.md`).
  L'exemple intégré est généré par la page elle-même : c'est un test
  de format, pas un reçu émis par une vraie caméra.

## 4. Correctifs nécessaires AVANT toute publication

Rien n'a été modifié dans `apps/site` ni `apps/demo` (aucun build
cassé ; périmètre de cette mission). Par ordre de gravité :

1. **Chemin local exposé** — le pied de page de la démo affiche
   un chemin local de la machine de développement. À retirer avant mise en ligne.
2. **Liens relatifs fragiles du site** — `../../SPEC.md`,
   `../../PLAN.md`, `../../crates/perimeter-core/` ne fonctionnent
   que si tout le repo est servi tel quel. Si `apps/site/` devient la
   racine d'un hébergement, ils cassent. Remplacer par les URL GitHub
   (comme `place.html` le fait déjà) ou décider explicitement de
   servir le repo entier. Le lien `../demo/` suppose la même
   structure.
3. **Chiffres d'exemple de `place.html`** — « 2 431 reçus, 0 stockée,
   100 % » sont étiquetés « chiffres d'exemple », mais une capture
   d'écran les rendrait trompeurs. Avant publication : retirer les
   chiffres ou les mettre à zéro avec la mention « aucun pilote en
   cours ». Idem : `cafe-lexemple.fr` et `bonjour@cafe-lexemple.fr`
   sont fictifs ; `pilot.html` contient un emplacement QR vide
   (honnêtement signalé, mais à ne pas publier tel quel comme page
   d'un vrai lieu).
4. **Contradictions de chiffres de tests** — le site annonce « 30
   tests (31 avec Ed25519) », `README.md` dit 32 (34 avec le flag),
   `VIDEO-60S.md` dit 13. Aligner sur le chiffre réel du jour de la
   publication (à revérifier par `cargo test` ce jour-là).
5. **Statistiques du site à sourcer ou retirer** — 67 % CNIL et
   ~7 M Meta sont sourcés (PRESS.md). En revanche « 81 % » (même
   enquête CNIL, non repris dans PRESS.md) et « 72 % des Américains,
   août 2026 » n'ont qu'une source vague (« enquête américaine »).
   Ajouter la référence exacte ou retirer ces deux cartes.
6. **Mode un-rôle-par-téléphone pour la démo** — pour filmer ou
   montrer la démo sur deux vrais téléphones, ajouter un paramètre
   du type `?role=emitter` / `?role=camera` qui n'affiche qu'un
   panneau (et, idéalement, synchronise via un canal local explicite
   étiqueté simulé). Sans cela, chaque téléphone montre les deux
   panneaux et le script vidéo « téléphone 1 / téléphone 2 » est
   infilmable tel quel. Voir `DEMO-60S-SCRIPT.md` (plan B actuel :
   enregistrement d'écran d'un seul téléphone).
7. **Service worker cache-first** — `sw.js` sert le cache
   `perimeter-demo-v1` sans revalidation : après une mise à jour de
   la démo, les visiteurs déjà venus garderont l'ancienne version.
   Versionner le nom du cache à chaque changement, ou passer en
   network-first pour `index.html`.
8. **Finitions vitrine** — pas de favicon, pas de balises Open
   Graph/Twitter (aperçu vide quand on partage le lien sur Bluesky),
   pas de navigation vers `place.html`/`pilot.html` depuis l'accueil,
   `place.html` et `pilot.html` uniquement en français. Le teaser
   vidéo IA (`video/perimeter-teaser-10s.mp4`) n'est ni lié ni
   étiqueté sur le site : si on l'ajoute, mention « maquette animée
   générée par IA » obligatoire à côté.
9. **PRESS.md périmé sur un point** — ses notes disent que le premier
   lot de contacts « n'a pas encore été envoyé » ; l'outreach a en
   fait été envoyé et a reçu des réponses (Khronos, IETF, noyb…).
   Mettre à jour avant tout envoi presse, sans sur-vendre : aucun
   soutien, aucun partenariat, aucune couverture à ce jour.

## 5. Ce qui est déjà bien (à garder)

- Bandeau « Démo simulée » visible d'emblée, textes honnêtes partout
  (caméra réelle, FaceDetector, reçu, « signal technique, pas un
  droit légal »).
- Zéro ressource externe : la démo fonctionne hors-ligne en fichier
  local ; rien n'est envoyé, par construction.
- Accessibilité correcte : rôles `switch`, focus visibles, cibles
  tactiles ≥ 44 px, responsive une colonne sur mobile.
- Bascule FR/EN du site sans ressource externe.

## 6. Décision d'hébergement (à prendre par Amadou, non faite ici)

Aucun site public n'existe à ce jour dans ce périmètre. Options
simples le jour venu : GitHub Pages sur le repo (les liens relatifs
actuels survivraient), ou hébergement statique de `apps/site` +
`apps/demo` après correction des liens (§4.2). Dans les deux cas,
HTTPS est requis pour le mode caméra réelle et le vérificateur
SHA-256. **Ne pas annoncer d'URL publique dans les posts tant qu'elle
n'existe pas** — voir `POSTS-PRETS.md`, qui ne lie que le repo GitHub.
