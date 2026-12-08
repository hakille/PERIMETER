# PERIMETER — Préparation boutiques (App Store / Play Store / Microsoft Store)

**Version :** v0.2 (2026-12-07) · **Statut : rien n'est publié,
aucun compte créé.** Ce fichier est la checklist pour le jour
où Amadou décidera de publier. Ne pas cocher une case sans
l'avoir vraiment faite.

---

## 1. Comptes (à créer par Amadou — jamais faits ici)

| Boutique | Compte | Coût | Statut |
|---|---|---|---|
| App Store (iOS / macOS) | Apple Developer Program | 99 $/an | ❌ non créé |
| Play Store (Android) | Compte développeur Google Play | 25 $ (unique) | ❌ non créé |
| Microsoft Store (Windows) | Compte partenaire Microsoft | gratuit (compte requis) | ❌ non créé |

Sans ces comptes : pas de TestFlight, pas de bêta fermée
Android, pas de publication. Ce sont les seules dépenses
obligatoires avant publication.

## 2. Ce qui est déjà prêt (v0.2)

- [x] Apps natives : iOS (SwiftUI), Android (Kotlin Compose),
      macOS (SwiftUI + barre de menus), Windows (Rust + Tauri),
      Web PWA — même flux, même copie française (voir
      `apps-native/APPS.md`).
- [x] Design system partagé (`apps-native/DESIGN.md`) : couleurs,
      typographie système, cibles 44 pt, accessibilité.
- [x] Politique de confidentialité (`PRIVACY.md`, FR + EN) :
      « aucune donnée collectée », locale d'abord.
- [x] Cœur Rust : 22 tests verts (`cargo test`), zéro dépendance.
- [x] Spec publiée : PERIMETER-1 (`SPEC.md`) + PERIMETER-2
      (`SPEC-V2.md`), dépôt public https://github.com/hakille/PERIMETER.
- [x] CI : `.github/workflows/ci.yml` (tests Rust + spec).

## 3. Ce qui manque encore avant soumission

### Toutes boutiques

- [ ] **Test sur vrai appareil** : iPhone + Android + Mac + PC,
      3 testeurs extérieurs (checklist `TEST-PHONE.md`) — la démo
      doit être comprise en 10 secondes sans explication.
- [ ] **BLE réel testé** : annonce visible à 2–3 m par un second
      appareil, rotation de l'`ephemeral_id` (15 min) vérifiée
      (SPEC-V2 §2, TODO dans chaque module BLE).
- [ ] **Pont `perimeter-core`** : XCFramework (Apple) et
      UniFFI/JNI (Android) — pour que les apps mobiles vérifient
      avec le vrai Rust, pas avec la logique portée.
- [ ] **Icônes par taille** : App Store (1024×1024), Play
      (512×512), Microsoft Store (300×300 + tuiles). L'icône SVG
      existe (`apps/demo/icon.svg`) ; les PNG 192/512 existent
      pour la PWA — il faut les décliner par boutique.
- [ ] **Captures d'écran en français** : 3–5 par boutique,
      téléphone réel, sans vrai visage non consentant à l'image
      (utiliser la démo simulée ou la caméra réelle floutée).
- [ ] **Descriptions** (FR + EN, courtes) : une phrase
      (« Règle une fois "ne me capte pas" — les caméras te
      floutent en direct et te donnent un reçu. »), puis 3–4
      lignes, sans promettre un droit légal (voir §5).
- [ ] **Catégorie / mots-clés** : Utilitaires / Vie privée.
- [ ] **Âge / contenu** : tout public, aucun contenu sensible.

### App Store (Apple) — spécifique

- [ ] Compte Apple Developer (99 $/an) + identifiant d'app
      `com.hakille.perimeter` (déjà dans `Info.plist`).
- [ ] TestFlight : bêta fermée, 3 testeurs extérieurs minimum.
- [ ] Justification des permissions dans `Info.plist` :
      Bluetooth (`NSBluetoothAlwaysUsageDescription` — déjà
      ajouté en v0.2). Pas de permission Caméra en v0.2
      (caméra simulée) — à ajouter avec justification le jour
      où la vraie caméra est utilisée.
- [ ] Vérifier la règle Apple sur les apps « utilitaires de
      confidentialité » : pas de promesse de protection absolue
      (PERIMETER est un signal volontaire, pas un bouclier).

### Play Store (Google) — spécifique

- [ ] Compte Google Play (25 $) + déclaration de confidentialité
      Play (formulaire « aucune donnée collectée », cohérent
      avec `PRIVACY.md`).
- [ ] Permissions BLE déclarées (`AndroidManifest.xml`, v0.2) :
      `BLUETOOTH_ADVERTISE` / `SCAN` / `CONNECT` (Android 12+)
      — Google exige une justification visible dans la fiche.
- [ ] Test de la bêta fermée (liste d'e-mails de testeurs).

### Microsoft Store — spécifique

- [ ] Compte partenaire Microsoft + certificat de signature de
      code (sinon avertissement SmartScreen sur l'installeur MSI).
- [ ] Paquet MSIX via Tauri (`npm run tauri build`).

## 4. Ordre recommandé

1. Tester sur appareils réels (téléphone + Mac + PC).
2. Brancher le BLE réel + le pont Rust (v0.2.1).
3. TestFlight / bêta fermée Android (3 testeurs extérieurs).
4. Icônes + captures + descriptions.
5. Soumettre une boutique à la fois (iOS d'abord : c'est là que
   le design Apple est le plus attendu), puis les autres.

## 5. Ce qu'il ne faut jamais promettre en boutique

- ❌ « Vous êtes invisible / intraçable / protégé à 100 %. »
- ❌ « PERIMETER vous donne un droit légal. »
- ❌ « Reconnaissance faciale bloquée partout. »
- ✅ « Un signal "ne me capte pas" que les caméras qui le
  respectent honorent en direct, avec un reçu. Volontaire,
  local, sans compte. »
- ✅ « Démo simulée » étiquetée partout où aucun visage réel
  n'est reconnu (voir `apps/demo/`, `DESIGN.md` §5).

Toute description de boutique doit être relue avec SPEC.md §8
(limites explicites) avant envoi.
