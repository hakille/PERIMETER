# PROJECT — Suivi PERIMETER

**Projet unique :** PERIMETER
**Statut :** 🟢 En cours
**Version :** v0.1 en construction (PERIMETER-1)
**Développeur :** Amadou, solo — Rust + TypeScript
**Démarré :** 2026-12-07
**Dépôt :** local uniquement (`~/workspace/projects/perimeter/`) —
pas de dépôt GitHub créé, rien publié, personne contacté.
**GitHub (2026-12-07) :** création du dépôt public `hakille/PERIMETER`
tentée via l'app GitHub connectée (écriture approuvée) — **échec :
`403 Resource not accessible by integration`**. L'app GitHub ne peut
pas créer de dépôt ; le dépôt n'existe pas (vérifié par recherche :
0 résultat). **Action requise par Amadou :** créer lui-même le dépôt
vide public `PERIMETER` sur github.com/hakille (licence Apache-2.0),
puis le sélectionner dans l'installation de l'app GitHub, puis dire
à Muse de pousser. Tout est prêt pour le push (voir « GitHub —
snapshot prêt » ci-dessous).

## L'idée en une phrase

Un « ne me capte pas » lisible par les machines : tu règles une
fois que tu ne veux pas être enregistré / identifié / retenu, et
les caméras, lunettes et robots qui te croisent te floutent en
direct et te donnent un reçu.

## Étapes

- [x] Choisir le projet unique (PERIMETER, après deux recherches
      poussées ; REAL mis de côté)
- [x] Vision en une page (`README.md`)
- [x] Spec PERIMETER-1 (`SPEC.md`)
- [x] Crate Rust `perimeter-core` — compile, 13 tests verts
- [x] CLI `perimeter example / verify / blur / receipt`
- [x] Démo PWA deux téléphones (`apps/demo/`) — floutage simulé
- [x] Site statique (`apps/site/`)
- [x] Feuille de route 8 semaines (`PLAN.md`)
- [x] Préparer le test de la démo sur un vrai téléphone
      (2026-12-07) — correctifs mobiles appliqués dans
      `apps/demo/index.html` (cibles tactiles 44 px, pas de
      débordement, repli `roundRect`, démo autonome), JS vérifié
      (`node --check` OK), démo servie en local HTTP 200.
      Guide complet : `TEST-PHONE.md`.
      **Reste à faire par Amadou : le vrai test sur son téléphone
      (façon A, 30 secondes).**
- [x] Préparer le test avec 3 personnes extérieures (2026-12-07)
      — checklist dans `TEST-PHONE.md` §3 (comprise en 10 secondes,
      sans explication ? + mots exacts). **Tests à faire par Amadou.**
- [x] Vidéo 60 secondes — script + storyboard complets
      (2026-12-07) : `VIDEO-60S.md` (4 plans 0–10 / 10–30 / 30–50 /
      50–60 s, voix off exacte, checklist de tournage).
      Teaser concept généré par IA : `video/perimeter-teaser-10s.mp4`
      (~10 s) + `video/perimeter-teaser-still.webp`, avec
      `video/README.md` qui dit honnêtement que c'est une maquette
      animée, pas un enregistrement de la vraie démo.
      **Reste à faire par Amadou : tourner la vraie vidéo avec
      2 téléphones dans un café.**
- [x] Préparer le premier lieu qui respecte PERIMETER (2026-12-07)
      — `OUTREACH.md` : 10 types de lieux en France par ordre de
      priorité, pitch d'une page en français, message court
      (95 mots) prêt à envoyer, tableau de suivi.
      Aucun lieu réel contacté, aucun nom inventé, aucun accord.
      **Reste à faire par Amadou : choisir sa ville / son quartier
      et contacter les 5 premiers lieux (salle de sport, coworking,
      maison de quartier, café, escalade).**
- [x] Rendre la démo vraiment utilisable sur mobile (2026-12-07)
      — icônes PWA 192/512 PNG, manifeste complet, interrupteurs
      56 × 34 px, audit viewport 14/14 OK, tous les assets HTTP 200.
      Détails : `TEST-PHONE.md` §5.
- [x] Préparer les contacts des 10 premiers lieux (2026-12-07) —
      `OUTREACH.md` : liste, pitch, message de 95 mots, tableau de
      suivi. **Personne contacté. En attente de la ville d'Amadou
      pour personnaliser et envoyer.**
- [ ] GitHub : créer le dépôt public `hakille/PERIMETER` —
      **bloqué** (2026-12-07) : l'app GitHub connectée ne peut pas
      créer de dépôt (`403 Resource not accessible by integration`).
      Snapshot prêt (20 fichiers, manifeste
      `/tmp/perimeter-push-manifest.bin`). Action par Amadou :
      créer le dépôt vide lui-même, le sélectionner dans l'app,
      puis dire à Muse de pousser.
- [ ] Soumettre la spec à la conversation CNIL / CEPD et aux
      attributs EUDI Wallet

## Outils utilisés

- Rust (cargo 1.100.1, édition 2021) — `perimeter-core`, zéro
  dépendance externe
- TypeScript / JavaScript vanilla + HTML / CSS — démo PWA et site
  (aucun framework, aucun build, aucune donnée envoyée)
- Python 3 (`http.server`) — pour servir la démo et le site en local
- Recherche : rapport `universal-never-seen-idea-20261207-1025`

## Décisions prises

1. **Projet unique : PERIMETER.** Abandon des projets dispersés
   (Hakille, Aulomi, etc.) pour se concentrer sur un seul.
2. **Un protocole, pas une app.** Comme `robots.txt` : spec +
   bibliothèque de référence. L'utilisateur n'ouvre jamais
   PERIMETER.
3. **Local d'abord, sans compte, sans cloud par défaut.**
   Aucun visage uploadé, appariement local et éphémère.
4. **Signature v0.1 en HMAC-SHA-256** (secret d'appareil),
   Ed25519 via EUDI Wallet prévue en v0.2 — sans prétendre
   être une identité d'État en v0.1.
5. **Démo simulée, étiquetée honnêtement.** Aucun vrai modèle
   de reconnaissance faciale : canvas + formes, avec la mention
   « démo simulée » visible.
6. **Lieux d'abord, pas plateformes.** Premier adoptant visé :
   un lieu avec un devoir de vigilance (école, hôpital, salle
   de sport), pas Meta / Google / Apple.
7. **Ce que PERIMETER ne fera pas :** assistant, chat, paiement,
   score de vérité, base centrale de visages, app à ouvrir.

## Risques suivis

Voir `PLAN.md` : géants qui ignorent, usurpation, fatigue des
bannières, détournement de l'appariement, standard régulateur
incompatible. Mitigations dans le plan.

## GitHub — snapshot prêt (en attente de la création du dépôt par Amadou)

- **À pousser :** 20 fichiers UTF-8, 115,2 Ko au total (limites :
  2 000 fichiers / 16 Mio) — `LICENSE` (Apache-2.0), `README.md`,
  `SPEC.md`, `PLAN.md`, `PROJECT.md`, `TEST-PHONE.md`, `VIDEO-60S.md`,
  `OUTREACH.md`, `.well-known/perimeter`, la crate
  `perimeter-core` (Cargo.toml, Cargo.lock, README, src/lib.rs,
  src/main.rs), la démo (`index.html`, `manifest.json`, `sw.js`,
  `icon.svg`, README) et le site (`index.html`).
- **Manifeste prêt :** `/tmp/perimeter-push-manifest.bin`
  (NUL-delimited, hors du dossier source, vérifié le 2026-12-07).
  Commande prévue une fois le dépôt vide créé et sélectionné :
  `github push-files --owner hakille --repo PERIMETER --branch main
  --message "PERIMETER-1 v0.1 : spec, crate Rust, démo, site"
  --source-dir ~/workspace/projects/perimeter
  --paths-file /tmp/perimeter-push-manifest.bin`
  (re-vérifier que le dépôt est toujours vide juste avant).
- **Exclus du snapshot (raison technique) :** `apps/demo/icon-192.png`
  et `icon-512.png` (PNG binaire — `push-files` exige du contenu
  UTF-8 et rejetterait tout le snapshot) et tout `video/`
  (`perimeter-teaser-10s.mp4`, `.webp`, métadonnées temporaires).
  À ajouter ensuite par un `git push` classique depuis la machine
  d'Amadou. Le manifeste de la démo les référence : en leur absence
  ils répondent 404 sans casser la démo (l'icône SVG reste).
- **Aucun enregistrement de synchro créé** (aucun push confirmé).

## Comment lancer

```sh
cd ~/workspace/projects/perimeter/crates/perimeter-core
cargo test
cargo run -- example

cd ~/workspace/projects/perimeter/apps/demo
python3 -m http.server 8000
# http://localhost:8000

cd ~/workspace/projects/perimeter/apps/site
python3 -m http.server 8001
# http://localhost:8001
```
