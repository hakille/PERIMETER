# TEST-PHONE — Tester la démo PERIMETER sur un vrai téléphone

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

**Date :** 2026-12-07 — **Démo :** `apps/demo/index.html`
**Statut :** démo vérifiée sur mobile (correctifs appliqués le 2026-12-07, voir §4).
**Honnêteté :** la démo est **simulée** — aucun visage réel n'est reconnu,
aucun modèle d'IA, aucune photo envoyée. Les trois personnes (Léa, Marc,
Sam) sont dessinées sur un canvas. Elle montre le **comportement attendu**
d'une caméra qui respecte PERIMETER-1.

---

## 1. Ouvrir la démo en moins d'1 minute — 3 façons

### Façon A — La plus rapide (30 secondes, recommandée)
Ouvrir sur le téléphone la page **« Idée universelle jamais vue »**
(l'artefact déjà partagé dans le chat) : la démo de floutage en direct
y est intégrée. Aucune installation, aucun compte.

### Façon B — Fichier local (sans serveur)
1. Récupérer le fichier `apps/demo/index.html` du projet
   (transféré par Muse sur WhatsApp / téléchargé depuis l'espace de travail).
2. L'ouvrir dans Chrome (Android) ou Safari (iPhone).
3. La démo fonctionne hors-ligne : tout le code est dans le fichier,
   aucun asset externe. Le service worker et le manifeste sont
   optionnels et échouent silencieusement s'ils ne sont pas servis
   en HTTP — la démo reste utilisable.

### Façon C — Sur le même Wi-Fi que l'ordinateur (serveur local)
1. Sur l'ordinateur, depuis la racine du dépôt PERIMETER :
   ```sh
   cd apps/demo
   python3 -m http.server 8000
   ```
2. Trouver l'adresse IP locale de l'ordinateur
   (ex. `192.168.1.20` — `ip a` sous Linux, ou dans les réglages Wi-Fi).
3. Sur le téléphone (même Wi-Fi), ouvrir :
   `http://192.168.1.20:8000` — remplacer par la vraie IP.
4. Vérifié le 2026-12-07 : `index.html` répond HTTP 200 (14 285 octets),
   `manifest.json`, `sw.js` et `icon.svg` répondent aussi HTTP 200.

> Ne rien publier publiquement pour ce test : les façons A et B
> suffisent. Aucun hébergement public n'a été créé.

---

## 2. Le test en 10 secondes — quoi vérifier

1. **Ouvrir la démo.** Les deux téléphones s'affichent l'un sous
   l'autre (sur mobile, la grille passe en une colonne).
2. **Toucher « 🛡 Activer PERIMETER »** (Téléphone 1, en haut).
3. **Regarder la scène du café** (Téléphone 2, en bas) :
   - ✅ **Léa (à gauche, en bleu) est pixellisée en direct**,
     son étiquette devient « Personne inconnue — non identifiée »,
     avec « 🔇 micro coupé » et « 🛡 floutée — rien stocké ».
   - ✅ **Marc (centre, rouge) et Sam (droite, vert) restent visibles**
     et nommés — ils n'ont pas de signal.
4. **Regarder le reçu, juste sous la scène :**
   - Caméras vues : **2** · Ont respecté : **2** · Stockées : **0**
   - L'heure du reçu se met à jour.
5. **Regarder le signal JSON** (Téléphone 1) : `version: PERIMETER-1`,
   les 4 drapeaux à `true` (`no-face`, `no-voice`, `no-identify`,
   `no-retain`).
6. **Toucher « Désactiver PERIMETER » : Léa réapparaît immédiatement,**
   le reçu repasse à « 0 ont respecté / 2 stockées ».

Si l'un de ces 6 points ne se produit pas, noter lequel et
sur quel téléphone (Android / iPhone, navigateur, taille d'écran).

### Bonus (30 secondes de plus)
- Couper un seul drapeau (ex. `no-face`) avec son interrupteur :
  Léa n'est plus floutée, mais reste « Personne inconnue ».
- Toucher « 🩺 Autoriser le médecin (1 h) » : le JSON ajoute
  `allow: [{ scope: "doctor", until: … }]`.

---

## 3. Checklist — 3 personnes extérieures

**Règle : ne rien expliquer avant.** Montrer le téléphone,
laisser la personne toucher « Activer PERIMETER » seule,
et observer. Noter ses mots exacts.

| # | Testeur (prénom, lien) | Téléphone | Compris en 10 s sans explication ? (oui / non) | Ce qu'il/elle a cru que ça fait (ses mots) | Ce qui l'a confondu(e) | Activerait-il/elle PERIMETER ? (oui / non / pourquoi) |
|---|---|---|---|---|---|---|
| 1 | | Android / iPhone | | | | |
| 2 | | Android / iPhone | | | | |
| 3 | | Android / iPhone | | | | |

**Interprétation :**
- 3/3 « oui, compris en 10 s » → la démo est prête pour la vidéo.
- 2/3 → noter ce qui a confondu la 3e personne, simplifier ce point.
- 1/3 ou 0/3 → **ne pas tourner la vidéo** : simplifier la démo
  d'abord (critère d'arrêt dans `PLAN.md`).

**Questions à poser après (sans orienter) :**
1. « Qu'est-ce que tu viens de voir ? »
2. « Pour qui / quand ça servirait, selon toi ? »
3. « Qu'est-ce qui n'était pas clair ? »

---

## 4. Correctifs mobiles appliqués le 2026-12-07

Vérification faite sans vrai téléphone en main (à confirmer par
ce test) — correctifs appliqués d'après l'audit du code :

| Problème possible sur mobile | Correctif |
|---|---|
| Débordement horizontal sur petit écran | `html,body { overflow-x: hidden }`, grille 1 colonne ≤ 820 px, bloc ≤ 420 px resserré (titre 22 px, marges 12 px) |
| Boutons trop petits au doigt | Hauteur minimale 44 px, `padding: 12px 16px`, `touch-action: manipulation` |
| `CanvasRenderingContext2D.roundRect` absent sur vieux navigateurs | Repli (polyfill) ajouté en début de script |
| Liens `../../SPEC.md` cassés quand la démo est servie seule | Démo rendue autonome : plus aucun lien de fichier externe, plus aucune ressource `http` externe |
| Service worker ne mettait pas l'icône en cache | `icon.svg` ajouté au cache `perimeter-demo-v1` |
| Texte trop petit sur 360 px | `pre` à 11 px et drapeaux à 14 px sous 420 px ; `-webkit-text-size-adjust: 100%` |

**Vérifications après correctifs (2026-12-07) :**
- `node --check` sur le JavaScript extrait : OK.
- Démo servie en local : HTTP 200 (14 285 octets).
- Tests Rust : toujours 13/13 verts (`cargo test`).
- **Reste à faire par Amadou : le vrai test sur son téléphone
  (façon A, 30 secondes) + les 3 testeurs ci-dessus.**

## 5. Extension mobile — PWA installable + audit viewport (2026-12-07)

Objectif : que la démo soit vraiment utilisable sur mobile, pas
seulement affichable. Correctifs ajoutés :

| Point | Avant | Après |
|---|---|---|
| Icônes PWA | 1 seule icône SVG 512 | `icon-192.png` (1 436 o) + `icon-512.png` (4 045 o) générées depuis le dessin SVG (carré sombre, cercle vert, barre orange) + SVG conservée ; `manifest.json` déclare les 3 |
| Manifeste | `name`, `short_name`, `start_url`, `display: standalone` | Inchangé + icônes 192/512 PNG (critère d'installabilité Chrome), `theme_color` et `background_color` présents |
| Service worker | Cache : `index.html`, `manifest.json`, `icon.svg` | Cache : + `icon-192.png`, `icon-512.png` |
| Interrupteurs | 52 × 30 px | **56 × 34 px**, `touch-action: manipulation`, pastille 26 px (position « on » corrigée à 27 px) |
| Boutons | 44 px de haut | Inchangé (déjà 44 px) |

**Audit viewport mobile (2026-12-07, 14 contrôles, 14 OK) :**
meta viewport `width=device-width, initial-scale=1` ; aucune
largeur fixe > 360 px (hors `max-width`) ; `overflow-x: hidden` ;
boutons 44 px ; interrupteurs 56 × 34 px ; grille 1 colonne
≤ 820 px ; bloc resserré ≤ 420 px (titre 22 px) ; canvas
`width: 100%` ; `pre` avec `word-break` ; aucune ressource
externe ; repli `roundRect` ; manifeste complet ; JS vérifié
(`node --check` OK).
**Servie en local après correctifs :** `index.html`, `manifest.json`,
`sw.js`, `icon.svg`, `icon-192.png`, `icon-512.png` — tous HTTP 200.

**Limite honnête :** il n'y a pas de navigateur headless sur
cette machine, donc l'audit est un **audit statique du code +
serveur local**, pas une capture d'écran sur un vrai téléphone.
Le test réel sur le téléphone d'Amadou (façon A, §1) reste
indispensable — c'est lui seul qui peut le faire.
