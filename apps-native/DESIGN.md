# PERIMETER — Design System v0.6 « Obsidian Optical Precision »

**Standard visé : Apple Human Interface Guidelines + précision optique sombre.**
Calme, protecteur, lisible en 10 secondes. Une seule idée par écran.
Aucune fioriture : PERIMETER doit disparaître après adoption, comme `robots.txt`.

> Règle d'or : si une personne extérieure ne comprend pas l'écran
> en 10 secondes sans explication, on simplifie l'écran — jamais la spec
> ([`SPEC.md`](../docs/specs/SPEC.md)).

---

## 1. Couleurs — Dark-First Obsidian & parité claire WCAG AA

L'esthétique **Obsidian Optical Precision** privilégie un fond sombre en couches
fines (`#070a10` → `#0d121c` → `#131a28`) pour réduire la fatigue visuelle en
condition réelle (café, transports, soirée) tout en garantissant une parité
complète en mode clair (`@media (prefers-color-scheme: light)`, contraste
texte ≥ 4,5:1 — WCAG AA).

| Rôle | Sombre (Obsidian, défaut) | Clair (parité WCAG AA) |
|---|---|---|
| Fond principal (`canvas`) | `#070a10` | `#f4f6fa` |
| Surface / carte (`surface`) | `#0d121c` | `#ffffff` |
| Surface élevée (`elevated`) | `#131a28` | `#edf1f7` |
| Surface code / hex (`code`) | `#05080d` | `#0b1120` |
| Bordure 1 px (`hairline`) | `rgba(148, 163, 184, 0.16)` | `rgba(15, 23, 42, 0.11)` |
| Texte principal (`ink`) | `#f1f5f9` | `#0f172a` |
| Texte secondaire | `#94a3b8` | `#475569` |
| Accent émeraude (protégé) | `#10b981` / `#34d399` | `#059669` / `#047857` |
| Alerte cramoisi (non protégé / échec) | `#ef4444` / `#f87171` | `#dc2626` / `#b91c1c` |
| Information bleu ciel (vérifié non signé) | `#38bdf8` | `#0284c7` |
| Avertissement ambre (démo / sig. invalide) | `#f59e0b` (texte `#fde68a`) | `#b45309` (fond `#fef3c7`) |

**Pourquoi cet émeraude :** il indique « protégé » sans tonalité militaire.
Le rouge n'apparaît que lorsque PERIMETER est désactivé ou qu'un contrôle de
reçu échoue — l'état exposé doit être immédiatement lisible.

## 2. Typographie & iconographie

- **Polices système natives uniquement :**
  - iOS / macOS : SF Pro (`system-ui`) · SF Mono
  - Android : Roboto (`system-ui`) · `FontFamily.Monospace`
  - Windows : Segoe UI · Cascadia Code / Consolas
  - Web : `system-ui` · `ui-monospace`
  - Zéro police téléchargée : aucun appel réseau, zéro suivi, démarrage instantané.
- **Échelle (pt / px) :** titre 24–28 gras · titre de section 15–20 semi-gras ·
  corps 15–17 · légende 12–13 · lecture hexadécimale / JSON 12 monospace.
- **Dynamic Type / polices système partout :** les cartes s'adaptent sans
  tronquer les libellés.
- **Iconographie vectorielle nette :** icônes SF Symbols (Apple), vecteurs
  Compose/Android, SVG inline (Windows/Web). **Aucun emoji brut** dans les
  contrôles, badges ou boutons d'action.

## 3. Espacement, rayons, cibles & interrupteurs

- Grille 4 pt : marges 16–20, écarts 8–16, padding carte 14–16.
- Rayons : cartes `14 px` (ou `12 pt` natif iOS), blocs internes `10 px`,
  boutons et interrupteurs `999 px` (pilule).
- **Cibles tactiles ≥ 44 pt / 48 dp** (Apple HIG & Material 3) :
  - Bouton principal : hauteur min. `52–56 pt/dp`.
  - **Interrupteurs pilules `56 × 34`** (Web / Windows) et `Toggle`/`Switch`
    natifs pleine largeur sur iOS, macOS et Android.
  - Contour `:focus-visible` `2.5 px` émeraude sur tous les contrôles clavier.

## 4. Mouvement & `prefers-reduced-motion`

- Interrupteurs et changements d'état : `150 ms ease-out`.
- Panneaux repliables : `150–200 ms`.
- Aucun rebond, aucun parallaxe, aucune animation décorative en boucle.
- **`@media (prefers-reduced-motion: reduce)` obligatoire** (et respect du
  réglage système « Réduire les animations » sur iOS/macOS/Android) : toutes
  les durées d'animation et de transition deviennent quasi instantanées (`0.01 ms`).
- Le floutage apparaît/disparaît en fondu court (`150 ms`) — jamais en
  clignotant. Sur Android API 26–30 (où `Modifier.blur` est sans effet),
  un masque pixélisé opaque + bordure émeraude garantit la lisibilité visuelle.

## 5. Composants protocole v0.6

### 5.1 Pilule de télémétrie BLE & budget GATT

Affichée sur la console bureau (Windows Tauri) et prévue sur mobile une fois
la radio testée sur matériel réel ([`SPEC-V2.md`](../docs/specs/SPEC-V2.md),
[`SPEC-GATT.md`](../docs/specs/SPEC-GATT.md)) :

- **Annonce BLE (10 octets)** : lecture hexadécimale espacée (`02 0F ...`),
  affichage du suffixe d'UUID (`…0001`), de l'`ephemeral_id` courant et du
  compte à rebours de rotation (15 min = `900 s`).
- **Jauge de budget GATT (`…0002`)** : barre de progression `N / 512 octets`
  (vert < 80 %, ambre ≥ 80 %, rouge si rejet > 512 o).
- **Statut radio honnête** : indique toujours si la radio est active, simulée
  ou non branchée sur la plateforme courante.

### 5.2 Badges 4 états du Reçu v2

Alignés sur `ReceiptCheck` dans `perimeter-core` et [`VERIFY.md`](../docs/guides/VERIFY.md) :

| État (`state`) | Badge FR | Couleur | Signification |
|---|---|---|---|
| `verified_signed` | **Vérifié & signé** | Émeraude (`badge-ok`) | 5/5 contrôles locaux OK **et** signature Ed25519 du lieu valide |
| `verified_unsigned` | **Vérifié (non signé)** | Bleu ciel (`badge-info`) | 5/5 contrôles locaux OK ; reçu non signé ou clé du lieu non fournie |
| `invalid_signature` | **Signature invalide** | Ambre (`badge-warn`) | Signature présente mais invalide (reçu altéré ou mauvaise clé) |
| `failed` | **Échec** | Cramoisi (`badge-danger`) | Au moins un des 5 contrôles échoue (`stored > 0`, hash différent, expiré, futur) |

Sous le badge, 5 pastilles de contrôle indiquent individuellement : `hash`,
`signal valide`, `0 stocké`, `toutes respectées`, `horodatage`.

### 5.3 Exception explicite (ex. médecin 1 h)

- Jamais activée par défaut (`aria-pressed="false"`).
- État actif nettement distinct : fond teinté émeraude, bordure émeraude,
  pastille « Autorisé (1 h) » et annonce d'état vocalisée.

## 6. Accessibilité

- Chaque drapeau est un seul contrôle `switch` accessible (`role="switch"` /
  `Toggle` iOS / `Modifier.toggleable(role = Role.Switch)` Android avec
  `Switch(onCheckedChange = null)` pour éviter toute double annonce TalkBack).
- Le reçu et les résultats de vérification utilisent une région `aria-live="polite"`
  ou les annonces d'accessibilité natives.
- La vue caméra simulée porte toujours un libellé explicite précisant qu'aucun
  visage réel n'est reconnu.
- Thème clair/sombre suivi automatiquement du système.

## 7. Structure d'écran (identique sur tous les OS)

1. **En-tête :** PERIMETER + version + bandeau « Démo simulée » honnête.
2. **Carte d'état + grand interrupteur** activer / désactiver (sous-titre dynamique).
3. **Les 4 drapeaux** : `no-face`, `no-voice`, `no-identify`, `no-retain`.
4. **Exception médecin (1 h)** : bouton secondaire avec état actif explicite.
5. **Télémétrie BLE (10 o) & budget GATT (512 o)** (bureau / mode avancé).
6. **Vue caméra (simulée)** : trois personnes, Léa floutée quand actif.
7. **Reçu local & vérificateur v2** : compteurs + badge 4 états + 5 pastilles.
8. **Signal JSON** (repliable `<details>` / `DisclosureGroup`, monospace).

## 8. Spécifications WebView bureau (Windows Tauri 2)

- Fenêtre par défaut : `1060 × 740` (min. `760 × 540`), fond initial `#070a10`
  pour éviter tout flash blanc au démarrage.
- `withGlobalTauri: true` avec `capabilities/default.json` (`core:default` uniquement).
- CSP stricte : `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'`
  — aucune requête réseau externe autorisée.
- Grille 2 colonnes au-dessus de `780 px`, pile 1 colonne en dessous.
- Persistance locale via `localStorage` (aucun serveur, aucun compte).

## 9. Copie française partagée (ne pas retraduire par plateforme)

| Clé | Texte |
|---|---|
| Activer | « Activer PERIMETER » |
| Désactiver | « Désactiver PERIMETER » |
| no-face | « Ne pas enregistrer mon visage » — « flouter en direct » |
| no-voice | « Ne pas utiliser ma voix » |
| no-identify | « Ne pas m'identifier » — « pas de reconnaissance faciale » |
| no-retain | « Ne rien retenir de moi » — « rien stocké » |
| Médecin | « Autoriser le médecin (1 h) » |
| Reçu | « 2 caméras vues, 2 ont déclaré respecter, 0 stockée déclarée » |
| Démo | « Démo simulée — aucun visage réel n'est reconnu, aucune photo n'est envoyée. » |

## 10. Budgets de performance

| Budget | Cible |
|---|---|
| Lancement à froid | < 1 s (écran d'accueil affiché) |
| Fréquence d'animation | 60 images/s, aucun blocage du thread principal |
| Parse / validation / encodage BLE & GATT | < 1 ms (`perimeter-core` Rust) |
| Floutage | GPU / vue native, jamais sur le thread UI |
| Réseau au lancement | zéro — tout est local ; aucun suivi, aucune télémétrie |
