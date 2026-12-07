# PERIMETER — Design System (partagé, toutes plateformes)

**Standard visé : Apple Human Interface Guidelines.** Calme, protecteur,
lisible en 10 secondes. Une seule idée par écran. Aucune fioriture :
PERIMETER doit disparaître après adoption, comme `robots.txt`.

> Règle d'or : si une personne extérieure ne comprend pas l'écran
> en 10 secondes sans explication, on simplifie l'écran — jamais la spec.

---

## 1. Couleurs

| Rôle | Clair | Sombre |
|---|---|---|
| Fond | `#F2F2F7` (fond groupé iOS) | `#0B1220` |
| Surface / carte | `#FFFFFF` | `#111C33` |
| Texte principal | `#1C1C1E` | `#E8EEF7` |
| Texte secondaire | `#6B7280` | `#9FB0CC` |
| Accent (protégé) | `#16A34A` / `#34C759` (vert système iOS) | `#16A34A` / `#7DD3A8` |
| Alerte (non protégé) | `#DC2626` | `#F87171` |
| Avertissement (démo) | `#B45309` fond `#FEF3C7` | `#F59E0B` sur `#1A1200` |
| Bordure | `#E5E7EB` | `#22314F` |

**Pourquoi ce vert :** il dit « protégé » sans dire « sécurité militaire ».
Le rouge n'apparaît que quand PERIMETER est désactivé — l'état dangereux
doit être visible, pas l'état normal. **Contraste :** texte ≥ 4,5:1 (WCAG AA)
sur fond et sur surface, dans les deux thèmes. Pas de texte gris clair
sur fond clair, jamais.

## 2. Typographie

- **iOS / macOS :** SF Pro (police système, `system-ui`). **Android :**
  Roboto / police système. **Windows :** Segoe UI. **Web :** `system-ui`.
  Aucune police téléchargée : zéro dépendance, zéro suivi, lancement rapide.
- Échelle (pt) : titre 28 gras · titre de section 20 gras · corps 17 ·
  corps secondaire 15 · légende 13 · note 12. Interligne 1,3–1,5.
- **Dynamic Type partout :** les textes grandissent avec le réglage
  d'accessibilité de l'utilisateur, sans casser la mise en page
  (les cartes s'allongent, rien ne se coupe).

## 3. Espacement, rayons, cibles

- Grille 4 pt : marges 16/20, écarts 8/12, padding carte 16.
- Rayons : cartes 12, feuilles 16, boutons et interrupteurs 999 (pilule).
- **Cibles tactiles ≥ 44 pt** (Apple HIG) : boutons min. 44 de haut,
  interrupteurs 56 × 34 (même taille que dans la démo PWA), rangées
  de drapeaux pleine largeur. Aucun élément cliquable plus petit.
- Un seul appel à l'action par écran : le grand bouton
  « Activer PERIMETER » / « Désactiver PERIMETER ».

## 4. Mouvement

- Interrupteur : 150 ms, ease-out. Feuille / panneau : 200 ms.
- Aucun rebond, aucune animation décorative, aucun parallaxe.
- `prefers-reduced-motion` / « Réduire les animations » respecté :
  les transitions deviennent instantanées.
- Le floutage apparaît/disparaît en fondu court (150 ms) — jamais
  en clignotant, pour ne pas attirer l'œil sur la personne floutée.

## 5. Accessibilité

- Chaque interrupteur est un vrai contrôle accessible
  (`role="switch"` / `Toggle` natif) avec libellé vocal complet
  en français, ex. : « Ne pas enregistrer mon visage, activé ».
- Le reçu est annoncé par VoiceOver/TalkBack quand il change.
- La vue caméra simulée porte toujours le libellé
  « Démo simulée — aucun visage réel reconnu ».
- Mode sombre natif sur chaque OS, suivi du réglage système
  (pas de bascule forcée dans l'app).

## 6. Structure d'écran (identique sur tous les OS)

1. **En-tête :** PERIMETER + état (« Protégé » vert / « Non protégé » rouge).
2. **Grand interrupteur** activer / désactiver.
3. **Les 4 drapeaux** : `no-face`, `no-voice`, `no-identify`, `no-retain`
   — chacun : titre français, sous-titre avec le nom du drapeau en code,
   interrupteur à droite.
4. **Exception médecin (1 h)** : bouton secondaire, jamais activée par défaut.
5. **Vue caméra (simulée)** : trois personnes, Léa floutée quand
   PERIMETER est actif, avec l'étiquette « Démo simulée ».
6. **Reçu** : « 2 caméras vues, 2 ont respecté, 0 stockée »,
   avec l'heure. Le reçu ne quitte jamais l'appareil.
7. **Signal JSON** (repliable) : le JSON PERIMETER-1 exact émis.

Même ordre, mêmes mots, mêmes couleurs sur iOS, Android, macOS,
Windows et Web. Seule la coquille change (barre de navigation
iOS, barre d'outils Android, barre de menus macOS/Windows).

## 7. Copie française partagée (ne pas retraduire par plateforme)

| Clé | Texte |
|---|---|
| Activer | « Activer PERIMETER » |
| Désactiver | « Désactiver PERIMETER » |
| no-face | « Ne pas enregistrer mon visage » — « flouter en direct » |
| no-voice | « Ne pas utiliser ma voix » |
| no-identify | « Ne pas m'identifier » — « pas de reconnaissance faciale » |
| no-retain | « Ne rien retenir de moi » — « rien stocké » |
| Médecin | « Autoriser le médecin (1 h) » |
| Reçu | « 2 caméras vues, 2 ont respecté, 0 stockée » |
| Démo | « Démo simulée — aucun visage réel n'est reconnu, aucune photo n'est envoyée. » |

## 8. Performance (budgets, v0.1)

| Budget | Cible |
|---|---|
| Lancement à froid | < 1 s (écran d'accueil affiché) |
| Fréquence d'animation | 60 images/s, aucun blocage du thread principal |
| Parse / validation d'un signal | < 1 ms (code Rust partagé, zéro dépendance) |
| Floutage | GPU / vue native, jamais sur le thread UI |
| Réseau au lancement | zéro — tout est local ; aucun suivi, aucune télémétrie |
| Taille | app native légère : pas de SDK d'IA embarqué en v0.1 |

**Choix justifié :** PERIMETER est un signal, pas un modèle.
La détection de visages appartient à la caméra, pas à l'app :
l'app ne fait que décider *quoi* flouter, avec `perimeter-core`.
C'est ce qui rend l'app rapide, petite, et vérifiable.

## 9. Ce qu'on ne fait pas (design)

- Pas de flux d'inscription, pas de compte, pas d'onboarding
  en 5 écrans : l'app s'ouvre sur l'interrupteur.
- Pas de badge, pas de gamification, pas de notification
  pour ramener l'utilisateur : PERIMETER est silencieux par défaut.
- Pas de pop-up de consentement à chaque coin de rue :
  réglé une fois, vérifiable par le reçu.
- Pas de photo réelle dans la démo : personnages dessinés,
  visages simulés — pour ne jamais montrer un vrai visage
  sans consentement, même en démo.

## 10. Nettoyage de la démo Web existante (`apps/demo/`)

La démo PWA suivait déjà ce système (fond sombre `#0B1220`,
vert `#16A34A`, interrupteurs 56 × 34, cibles 44 px).
Nettoyages appliqués en v0.1 native : `color-scheme: dark`,
lissage de police, contour de focus visible au clavier
(`:focus-visible`), mêmes libellés français que les apps
natives. Aucun changement de comportement : la démo reste
une simulation, étiquetée comme telle.
