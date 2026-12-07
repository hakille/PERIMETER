# Démo PWA — deux téléphones

**Démo simulée.** Aucun visage réel n'est reconnu, aucun modèle
d'IA, aucune photo envoyée. Les trois personnes sont dessinées
sur un canvas. La démo montre le comportement attendu d'une
caméra qui respecte PERIMETER-1.

## Lancer

```sh
python3 -m http.server 8000
# ouvrir http://localhost:8000
```

Ou ouvrir `index.html` directement dans un navigateur.

## Ce que montre la démo

- **Téléphone 1 (à gauche) :** Léa active PERIMETER, règle les
  4 drapeaux, peut autoriser le médecin 1 h. Le signal JSON
  PERIMETER-1 s'affiche en direct.
- **Téléphone 2 (à droite) :** la caméra de l'autre, dans un café.
  Quand PERIMETER est actif pour Léa : son visage est pixellisé
  en direct, son nom devient « Personne inconnue », le micro est
  coupé, rien n'est stocké. Quand il est désactivé, elle réapparaît.
- **Reçu :** « 2 caméras vues, 2 ont respecté, 0 stockée. »
  Quand PERIMETER est désactivé : « 2 vues, 0 ont respecté,
  2 stockées. »

Fichiers : `index.html` (tout le code), `manifest.json`,
`sw.js` (cache local), `icon.svg`, `icon-192.png`,
`icon-512.png` (icônes PWA, générées depuis le SVG).
