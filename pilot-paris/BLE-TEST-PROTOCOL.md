# BLE-TEST-PROTOCOL — Test téléphone / BLE sur le Pixel 9 d'Amadou

**Date :** 2026-12-14 — **Statut : protocole prêt, aucun test encore
fait.** Il complète `../TEST-PHONE.md` (démo simulée) et prépare la
phase 0/2 de `PILOT-PLAN.md`. Remplir les grilles au fur et à
mesure ; un échec noté vaut mieux qu'un succès supposé.

---

## 0. Honnêteté préalable — ce qui peut et ne peut pas être testé

Vérifié dans le code le 2026-12-14, **après correction du câblage
Android** (même jour) :

- `PerimeterBleManager` est **branché** : activer PERIMETER dans l'app
  démarre l'émission, désactiver coupe la radio. Permissions runtime
  Android 12+ demandées à l'activation (`BLUETOOTH_ADVERTISE` requis
  pour émettre ; `BLUETOOTH_SCAN` mode scène et `BLUETOOTH_CONNECT`
  GATT optionnels). L'écran ne dit « Protégé — signal émis » qu'après
  confirmation de la pile Bluetooth ; permission refusée, Bluetooth
  coupé et code d'erreur d'annonce sont affichés, jamais masqués.
  Service de premier plan `connectedDevice` pour l'arrière-plan.
- **Taille d'annonce corrigée et verrouillée par tests** : paquet
  primaire de **31 octets exacts** (drapeaux Android 3 o + service
  data 128 bits 28 o : longueur 1 + type 0x21 1 + UUID 16 + charge
  utile 10 o `02 <flags> <expires_at LE u32> <ephemeral_id LE u32>`),
  réponse de scan de 18 octets portant l'UUID de service
  `50455249-4D45-5445-5200-000000000001`. L'estimation « 49 octets »
  supposait UUID et service data dans le même paquet ; ce n'est plus
  le cas. Ni nom d'appareil, ni puissance TX dans l'annonce.
- Scan **mode scène / protection par présence** codé : un signal
  PERIMETER « no-face » valide vu à proximité (fenêtre 15 s) floute la
  caméra simulée, sans stocker d'`ephemeral_id` vu.
- Serveur GATT codé : annonce connectable, caractéristique signal
  `...0002` en lecture seule servant le JSON courant (non signé tant
  que le pont UniFFI Ed25519 n'est pas branché), reçu `...0003` non
  servi en v1.
- **Rien de tout cela n'a tourné sur un téléphone.** Aucun APK n'existe
  encore dans le repo : il faut builder (Android Studio ou Gradle avec
  réseau pour les dépendances) puis installer sur le Pixel 9. Vérifié
  hors appareil seulement : 117 vérifications JVM du codec vertes,
  code radio compilé en JVM, écrans Compose type-vérifiés.

Le protocole a donc trois parties indépendantes :

- **Partie A** — démo simulée sur Pixel 9 (faisable aujourd'hui).
- **Partie B** — radio « substitut » avec nRF Connect et/ou une
  carte BLE : mesure portée/latence/batterie/faux positifs sans
  attendre le câblage de l'app. C'est elle qui dé-risque le pilote.
- **Partie C** — test de l'app réelle : câblage fait le 2026-12-14,
  reste build + installation sur le Pixel 9 (checklist §C.1), puis
  mesures. C'est maintenant la partie principale ; la partie B reste
  utile comme émetteur/récepteur de contrôle indépendant (nRF Connect).

Matériel : Pixel 9 d'Amadou ; un 2e appareil BLE (téléphone
Android/iPhone emprunté, ou carte XIAO nRF52840 / ESP32) ;
app **nRF Connect** (Nordic, gratuite, Play Store) sur les deux
téléphones si possible ; mètre ruban ; scotch de marquage au sol ;
chronomètre ; ce fichier imprimé ou ouvert pour les grilles.
Lieu de test : une pièce calme (domicile à Argenteuil suffit),
puis un couloir/espace plus grand si disponible. Noter à chaque
session : date, heure, lieu, appareils, versions Android/nRF
Connect, niveau de batterie de départ, Wi-Fi/Bluetooth des
autres appareils présents (environnement radio).

Règles de mesure (toutes parties) : un seul changement à la fois ;
20 essais quand on parle de pourcentage ; noter les échecs avec
le code d'erreur exact ; ne jamais « corriger » un chiffre après
coup — barrer et réécrire.

---

## Partie A — Démo simulée sur Pixel 9 (30 min)

Suivre `../TEST-PHONE.md` §1–2 (façon A ou B) puis §3 avec
3 personnes extérieures si possible. Reporter ici le résumé :

| Point | Résultat (OK / KO + détail) |
|---|---|
| Démo ouverte sur Pixel 9 (façon A/B/C, navigateur) | |
| 6 vérifications du test 10 s (`../TEST-PHONE.md` §2) | |
| Bonus drapeaux / autorisation médecin | |
| Testeurs extérieurs : compris en 10 s (x/3) | |
| Mots exacts / confusions notées | |

**Porte A :** 6/6 points OK sur le Pixel 9. Sinon, corriger la
démo avant tout contact lieu — c'est elle qu'on montrera.

## Partie B — Radio substitut (une soirée)

### B.1 Préparer l'émetteur substitut

Option B1 — **nRF Connect comme émetteur** (0 €) : sur le Pixel 9,
onglet *Advertiser* → créer un paquet avec le service UUID
PERIMETER provisoire et, si l'app le permet, la service data de
10 octets : `02 0F <expires_at LE u32> <ephemeral_id LE u32>`
(version `0x02`, drapeaux `0x0F` = les 4 drapeaux actifs).
Si nRF Connect refuse la taille ou la service data 128 bits,
**noter le refus exact** : c'est déjà un résultat (il confirme le
risque des 31 octets) ; replier sur UUID seul, puis sur une carte.

Option B2 — **carte BLE** (XIAO nRF52840 ~9–11,50 € ou ESP32-C3
~4,50–6,91 €, prix relevés le 2026-12-14, rien acheté) : sketch
d'annonce minimal reprenant UUID + charge 10 octets, puissance
faible. Le sketch n'existe pas encore dans le repo : à écrire
lors du câblage, pas avant l'achat décidé par Amadou.

Dans les deux cas, le **récepteur** est l'autre appareil avec
nRF Connect en scan, filtré si possible sur l'UUID PERIMETER.
Noter le RSSI affiché à chaque détection (indicatif, pas une
distance).

### B.2 Portée (vue directe, intérieur)

Marquer au sol : 0,5 / 1 / 2 / 3 / 5 / 8 / 10 m. Émetteur à
hauteur de poche (~1 m), récepteur tenu en main. À chaque
distance : démarrer l'émission, 20 essais de détection
(émission coupée/relancée entre essais, ou fenêtres de 10 s),
noter détecté oui/non + délai ressenti + RSSI.

| Distance | Détections /20 | RSSI min–max (dBm) | Notes (obstacles, orientation) |
|---|---|---|---|
| 0,5 m | /20 | | |
| 1 m | /20 | | |
| 2 m | /20 | | |
| 3 m | /20 | | |
| 5 m | /20 | | |
| 8 m | /20 | | |
| 10 m | /20 | | |

Refaire 3 m et 5 m dans trois conditions : téléphone en poche,
corps entre émetteur et récepteur, porte fermée entre les deux.

| Condition (3 m puis 5 m) | Détections /20 | Notes |
|---|---|---|
| Poche (tissu) | /20 · /20 | |
| Corps entre les deux | /20 · /20 | |
| Porte fermée | /20 · /20 | |

**Seuil pilote (cf. `PILOT-PLAN.md` §6) :** ≥ 95 % à 1–3 m,
≥ 80 % à 5 m en vue directe. En dessous : revoir puissance,
intervalle d'annonce, ou annoncer honnêtement une portée utile
plus courte (quelques mètres = l'intention de `../SPEC-GATT.md`
§5, donc un échec à 10 m n'est pas un échec du concept).

### B.3 Latence

À 1 m puis 3 m : chronométrer entre le démarrage de l'émission
et la première détection affichée, 20 fois par distance.
Attention au biais humain (~0,2 s) : garder le même opérateur,
et si nRF Connect horodate les paquets, préférer ses horodatages.

| Distance | Médiane (s) | Min | Max | Essais > 5 s |
|---|---|---|---|---|
| 1 m | | | | /20 |
| 3 m | | | | /20 |

**Seuil :** médiane ≤ 2 s, max ≤ 5 s à 3 m. Si le scan récepteur
est en mode économe (le code Android prévoit
`SCAN_MODE_LOW_POWER`), une latence de plusieurs secondes est
plausible : le noter comme un choix de design à arbitrer
(latence vs batterie), pas comme un bug caché.

### B.4 Faux positifs / faux négatifs

- **Faux positifs :** émetteur éteint, récepteur en scan filtré
  PERIMETER pendant **30 min** dans un lieu radio chargé
  (domicile avec box, voisins, ou lieu du pilote lors du
  repérage). Toute détection = faux positif à expliquer
  (UUID collision improbable ; plus probablement un autre
  émetteur de test resté allumé).
- **Faux négatifs :** émission continue à 3 m pendant 10 min,
  relever chaque perte de détection > 10 s (heure, durée,
  cause supposée : poche, corps, interférence Wi-Fi 2,4 GHz).

| Test | Durée | Événements | Détail |
|---|---|---|---|
| Contrôle émetteur éteint | 30 min | faux positifs : | |
| Émission continue 3 m | 10 min | pertes > 10 s : | |

**Seuil :** 0 faux positif ; ≤ 1 perte > 10 s par session.

### B.5 Batterie (Pixel 9 émetteur)

Deux sessions d'1 h, batterie de départ notée, écran éteint,
aucune autre app lourde ; une session app au premier plan,
une en arrière-plan. Refaire la même heure sans émission
(témoin) un autre moment comparable si possible.

| Session | Départ % | Fin % | Δ %/h | Conditions |
|---|---|---|---|---|
| Émission, premier plan, écran éteint | | | | |
| Émission, arrière-plan, écran éteint | | | | |
| Témoin sans émission | | | | |

**Seuil :** ≤ 3 %/h en émission. Noter aussi si Android tue
l'émission en arrière-plan (limites connues : throttling de
scan 5 démarrages/30 s, scan non filtré arrêté écran éteint,
service de premier plan type `connectedDevice` — implémenté dans
l'app le 2026-12-14, à vérifier sur le Pixel 9, sans garantie pour
d'autres marques).

### B.6 Rotation et arrêt

- Laisser émettre 20 min : l'`ephemeral_id` doit tourner à
  15 min (spec) — **non testable avec le substitut** si l'ID est
  figé dans le paquet nRF Connect ; à tester en partie C.
- Couper l'émission : la détection doit disparaître du scan
  (délai noté). Relancer : elle réapparaît. 5 cycles.

| Cycle arrêt/relance | Disparition (s) | Réapparition (s) |
|---|---|---|
| 1–5 | | |

**Porte B :** grilles B.2–B.5 remplies, seuils atteints ou
écarts écrits avec hypothèse. Sans porte B, pas de phase 2.

## Partie C — App réelle sur Pixel 9 (après câblage)

### C.1 État du câblage et build (à faire par Amadou, étape par étape)

Fait dans le code le 2026-12-14 (local, non testé sur téléphone) :

- [x] `PerimeterBleManager` branché sur le ViewModel (activer =
      émettre, désactiver = radio arrêtée, rotation 15 min +
      ré-émission, changement de drapeaux = rotation + ré-émission).
- [x] Demande runtime des permissions Android 12+ avec explication
      en français à l'écran avant la demande système.
- [x] Annonce ≤ 31 octets (31 o exacts + réponse de scan 18 o),
      code d'erreur d'annonce affiché à l'écran.
- [x] Scan mode scène + serveur GATT signal `...0002` + service de
      premier plan arrière-plan.
- [ ] **Build APK debug et installation sur le Pixel 9** — pas encore
      fait, aucun APK dans le repo. Étapes pour Amadou :
      1. Sur un ordinateur avec Android Studio : ouvrir
         `apps-native/android/`, laisser Gradle synchroniser
         (télécharge AGP/Kotlin/Compose la première fois).
      2. Pixel 9 en USB, débogage USB activé (Options développeur),
         autoriser l'ordinateur sur le téléphone.
      3. Run (▶) sur le Pixel 9 ; noter la version installée ici :
         __________ et la version Android du Pixel 9 : __________
      4. Alternative sans Android Studio : `./gradlew :app:assembleDebug`
         (wrapper à générer une fois par Android Studio, absent du
         repo) puis `adb install app/build/outputs/apk/debug/app-debug.apk`.
      5. Lancer aussi les tests JVM : `./gradlew :app:testDebugUnitTest`
         (117 vérifications du codec, déjà vertes hors Gradle).

Premier démarrage sur le Pixel 9, dans l'ordre :

1. Ouvrir PERIMETER : l'écran dit « Non protégé », « Rien n'est émis ».
2. Appuyer « Activer PERIMETER » : Android demande « Appareils à
   proximité » → **Autoriser**. (Refuser une fois exprès, vérifier le
   message « Permission Bluetooth manquante », puis ré-autoriser via
   le bouton « Autoriser et émettre » : c'est un cas de test C.2.)
3. L'écran doit passer à « Protégé — signal émis », avec l'ID
   éphémère affiché et une notification « PERIMETER émet ton signal
   de protection ». Sinon, noter le message exact (code d'erreur).
4. Sur le 2e appareil, nRF Connect → Scanner : chercher l'UUID
   `50455249-4D45-5445-5200-000000000001`. Ouvrir l'appareil vu :
   la service data doit faire 10 octets, commencer par `02`, deuxième
   octet = drapeaux (`0F` si les 4 sont actifs), 4 derniers octets =
   ID éphémère affiché dans l'app (ordre inversé, petit-boutiste).
5. Désactiver dans l'app : l'appareil disparaît du scan (noter le
   délai), la notification disparaît.

### C.2 Rejouer B.2–B.6 avec l'app comme émetteur

Mêmes grilles, mêmes seuils (≥ 95 % à 1–3 m, ≥ 80 % à 5 m ; latence
médiane ≤ 2 s, max ≤ 5 s à 3 m ; 0 faux positif en 30 min ; ≤ 3 %/h
de batterie), plus les vérifications propres à l'app corrigée.
Critère mesurable = case remplie avec chiffre ou message exact,
jamais « ça a l'air de marcher ».

| Vérification app | Résultat attendu | Résultat mesuré |
|---|---|---|
| Permission refusée → message clair, aucune émission vue par nRF Connect | « Permission Bluetooth manquante », 0 détection | |
| Permission accordée → émission confirmée | « Protégé — signal émis » + notification, détection nRF ≤ 5 s à 1 m | |
| Charge reçue conforme | 10 o, `02 0F …`, ID = celui affiché (petit-boutiste) | |
| Bluetooth coupé pendant l'émission → état lisible, pas de crash ; rallumé → émission repart seule | « Bluetooth coupé… » puis « Protégé » sans retoucher l'app | |
| Drapeau décoché (ex. no-voice) → octet `flags` passe de `0F` à `0D` et ID éphémère change | vu dans nRF Connect | |
| Rotation `ephemeral_id` à ~15 min | nouvel ID affiché et reçu, sans trou > 10 s | |
| App en arrière-plan 30 min, écran éteint → toujours détectable à 3 m (service de premier plan) | détections /20 + notification toujours là | |
| Bouton Arrêter de la notification → émission coupée, app repasse « Non protégé » | disparition du scan notée en s | |
| Fermer l'app (balayer des récentes) → plus d'émission | 0 détection après 30 s | |
| Redémarrage téléphone → aucune émission spontanée avant ouverture de l'app | 0 détection pendant 2 min | |
| Mode scène : 2e émetteur (nRF Connect ou 2e téléphone avec l'app) à 1–3 m, app du Pixel 9 activée | « Mode scène : signal détecté » + Léa floutée ; émetteur coupé → retour normal après ~15 s | |

### C.3 GATT (codé, à mesurer — hors pilote v1)

Le serveur GATT existe maintenant dans le code (annonce connectable,
caractéristique signal `...0002` lecture seule, JSON non signé,
reçu `...0003` non servi). À tester seulement après la porte C.2,
avec nRF Connect sur le 2e appareil : se connecter à l'appareil
PERIMETER (sans appairage), découvrir le service `...0001`, lire
`...0002` : la charge commence par la longueur u16 petit-boutiste
puis le JSON (même `subject`/ID éphémère que l'annonce en cours).
Seuils de `../SPEC-GATT.md` §3 : connexion ≤ 3 s, lecture ≤ 2 s,
session totale ≤ 5 s, déconnexion immédiate, aucun appairage proposé.
Noter aussi : lecture refusée proprement quand PERIMETER est
désactivé (service absent). Ne pas promettre ces chiffres avant de
les avoir mesurés.

## Grille de session (à copier à chaque session)

```
Date/heure :            Lieu :
Émetteur :              Récepteur :
Versions (Android, app, nRF Connect) :
Batterie départ/fin :   Environnement radio :
Objectif de la session :
Résultats (chiffres bruts) :
Échecs / codes d'erreur exacts :
Conclusion : porte franchie ? oui / non — pourquoi :
Prochaine action unique :
```

## Ce qu'Amadou doit faire en personne

1. Builder et installer l'app sur son Pixel 9 (§C.1, étapes 1–5) —
   c'est le seul blocage restant avant le premier vrai test radio.
2. Premier démarrage guidé §C.1 (permission, émission vue par
   nRF Connect sur un 2e appareil, arrêt).
3. Grilles C.2 puis B.2–B.5 avec l'app comme émetteur (une soirée,
   mètre ruban + scotch), partie A si pas encore faite.
4. Rapporter les grilles remplies, échecs et codes d'erreur exacts
   compris — Muse mettra à jour le plan avec les chiffres réels,
   quels qu'ils soient. Aucun contact lieu avant la porte C.2.
