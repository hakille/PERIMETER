# PERIMETER — Préparation boutiques (App Store / Play Store / Microsoft Store)

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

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
      périmètre honnête (signal diffusé = identifiant éphémère
      + drapeaux + expiration ; tiers non contrôlés), locale
      d'abord. Ne jamais écrire « aucune donnée collectée » sans
      périmètre.
- [x] Cœur Rust : workspace 88 tests verts au 2026-12-14
      (`cargo test --workspace` : cœur 76, pont UniFFI 3, WASM 3),
      zéro dépendance par défaut dans le cœur.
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
- [ ] **Pont UniFFI** : crate `crates/perimeter-uniffi` intégrée et
      liaisons Swift/Kotlin générées (`apps-native/bindings/`), mais
      XCFramework (Apple) et `.so` JNI (Android) non produits,
      liaisons non compilées côté natif et non intégrées aux apps —
      les apps mobiles ne vérifient pas encore avec le vrai Rust.
- [ ] **Icônes par taille** : App Store (1024×1024), Play
      (512×512), Microsoft Store (300×300 + tuiles). L'icône SVG
      existe (`apps/demo/icon.svg`) ; les PNG 192/512 existent
      pour la PWA — il faut les décliner par boutique.
- [ ] **Captures d'écran en français** : 3–5 par boutique,
      téléphone réel, sans vrai visage non consentant à l'image
      (utiliser la démo simulée ou la caméra réelle floutée).
- [ ] **Descriptions** (FR + EN, courtes) : une phrase
      (« Règle une fois "ne me capte pas" — un signal que les
      caméras configurées pour le respecter traduisent, en v1,
      par la protection de toute la scène, avec un reçu
      déclaratif. Aucun fabricant ne l'a encore adopté. »),
      puis 3–4 lignes, sans promettre un droit légal (voir §5).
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
      Play, cohérente avec le périmètre honnête de `PRIVACY.md`
      (pas de « aucune donnée collectée » sans périmètre).
- [ ] Formulaire Play : ne pas cocher « aucune donnée
      collectée » sans vérifier le périmètre exact (signal
      diffusé, journaux de l'hébergeur/boutique) avec
      `PRIVACY.md` corrigée et un contact privé créé.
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
- ✅ « Un signal "ne me capte pas" : en v1, sa présence
  déclenche la protection de toute la scène sur un capteur
  configuré pour le respecter, avec un reçu déclaratif.
  Volontaire, local, sans compte. Aucun fabricant ne l'a encore
  adopté ; protection par personne = feuille de route v2+. »
- ❌ « dans votre EUDI Wallet » au présent, « approuvé/demandé
  par la CNIL, le CEPD, l'UE, Meta, Apple, Google », « 0 stockée »
  sans « déclaré par l'émetteur », « conforme RGPD/AI Act » sans
  traitement précis évalué, « bloque la reconnaissance faciale ».
- ✅ « Démo simulée » étiquetée partout où aucun visage réel
  n'est reconnu (voir `apps/demo/`, `DESIGN.md` §5).

Toute description de boutique doit être relue avec SPEC.md §8
(limites explicites) avant envoi.
