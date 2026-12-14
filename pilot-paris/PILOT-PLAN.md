# PILOT-PLAN — Pilote réel PERIMETER à Paris

**Date :** 2026-12-14 — **Statut : préparation locale uniquement.**
Aucun lieu contacté, aucun achat, aucun push. Ce plan complète
`../PARIS.md`, `../PILOT.md`, `../PLACE.md`, `../TEST-PHONE.md`
et `../SPEC-GATT.md` sans les remplacer. En cas de contradiction,
la section 2 ci-dessous fait foi pour le pilote réel, parce
qu'elle part de l'état vérifié du code.

---

## 1. Objectif (et non-objectifs)

**Objectif :** prouver, dans un lieu parisien réel et avec des
volontaires, trois choses mesurables — rien de plus :

1. **Le signal radio passe** : un Pixel 9 émet l'annonce BLE
   PERIMETER-2 (10 octets, UUID provisoire
   `50455249-4D45-5445-5200-000000000001`) et un récepteur
   indépendant la détecte de façon fiable à distance d'une pièce.
2. **Les gens comprennent** : un panneau + une démo de 10 secondes
   suffisent à expliquer « ne me capte pas » sans explication orale.
3. **Un lieu peut dire oui sans risque** : 2 heures en salle fermée,
   zéro euro pour le lieu, zéro image stockée, zéro donnée
   personnelle collectée, bilan écrit remis au lieu.

**Non-objectifs explicites (à dire au lieu, jamais l'inverse) :**

- PERIMETER est un **signal technique volontaire**, pas un droit
  opposable (cf. `../PARIS.md`, rappel d'honnêteté).
- Le pilote ne branche **aucune caméra du lieu**, ne modifie pas
  sa vidéoprotection de sécurité, et ne prétend pas que « les
  caméras du lieu respectent PERIMETER » tant que ce n'est pas
  techniquement vrai. Le panneau du kit `../PILOT.md` §1 ne
  s'affiche donc qu'en phase 3 (voir §5), pas avant.
- Aucune reconnaissance faciale, aucun floutage réel de personnes
  réelles en v1 : la « caméra » du pilote est la démo simulée
  (`../TEST-PHONE.md` : personnages dessinés) et/ou un récepteur
  BLE qui affiche « signal reçu → je flouterais ».
- Aucun test sur des passants non volontaires, aucun mineur,
  aucune photo/vidéo publiée sans accord écrit (voir §7).

## 2. État réel vérifié le 2026-12-14 (base du plan)

| Élément | État vérifié | Conséquence pour le pilote |
|---|---|---|
| Démo web `apps/demo/` | Simulée, vérifiée statiquement, test réel sur téléphone encore à faire (`../TEST-PHONE.md` §4–5) | Étape 0 obligatoire sur le Pixel 9 d'Amadou |
| Code BLE Android `apps-native/android/` | **Branché le 2026-12-14** : activer = émettre (permissions runtime Android 12+, état réel affiché, service de premier plan), scan mode scène / protection par présence, serveur GATT signal. Mais **jamais tourné sur un téléphone**, aucun APK dans le repo | Reste : builder + installer sur le Pixel 9, puis mesurer (`BLE-TEST-PROTOCOL.md` partie C). Le substitut nRF Connect (partie B) reste le contrôle indépendant |
| Taille de l'annonce codée | **Corrigée : 31 octets exacts** en paquet primaire (drapeaux 3 o + service data 128 bits 28 o dont charge 10 o) + réponse de scan 18 o portant l'UUID. L'ancien calcul « 49 o » supposait UUID et service data dans le même paquet. Verrouillé par 117 vérifications JVM du codec | À confirmer sur radio réelle : aucun `ADVERTISE_FAILED_DATA_TOO_LARGE` (code 1) attendu ; si le code 1 apparaît sur le Pixel 9, le noter tel quel, c'est un résultat |
| GATT (`../SPEC-GATT.md`) | Serveur Android codé le 2026-12-14 (annonce connectable, caractéristique signal `...0002` lecture seule, JSON **non signé** faute de pont UniFFI, reçu `...0003` non servi) ; **aucune lecture GATT entre deux appareils réels** | GATT = mesure après la porte annonce (`BLE-TEST-PROTOCOL.md` §C.3). Le pilote v1 ne promet que l'annonce (indice), pas la preuve signée |
| Kit pilote 1 jour (`../PILOT.md`) | Panneau, fiche de comptage, formulaire 5 questions : prêts à imprimer | Réutilisés tels quels en phase 3 ; formulaire réutilisable dès la phase 2 |
| Lieux (`../PARIS.md`) | 5 lieux vérifiés le 2026-12-07, **personne contacté** ; Espace Cadet : site signalé en panne 503 par le passé, mais la recherche web du 2026-12-14 le montre de nouveau indexé et actif (5 rue Marguerite de Rochechouart, 75009, tél 06 10 78 80 13) | Revérifier le site le jour du contact ; téléphone en repli. Voir `CONTACTS-PARIS.md` |

## 3. Lieu type recherché (par ordre de préférence)

1. **Tiers-lieu / fablab / coworking associatif** (décision rapide,
   culture tech, une salle fermée suffit) — cible n° 1.
2. **Espace culturel numérique** (Gaîté Lyrique, CENTQUATRE) —
   prestige et public adapté, mais décision lente (Ville de
   Paris) : à contacter en parallèle, pas en chemin critique.
3. **Lieu de vie quotidienne de `../PARIS.md`** (café, sport,
   escalade, maison de quartier) — parfait pour la phase 3
   « panneau + journée », trop tôt pour le premier test radio :
   on n'y va qu'avec une démo qui marche déjà.

Critères éliminatoires : pas de salle fermée ou de créneau calme ;
obligation de filmer le public ; décision renvoyée à un siège
sans interlocuteur local ; demande de paiement pour 2 h de test.

## 4. Matériel et budget estimé

Prix relevés par recherche web le 2026-12-14 (DigiKey FR, TME) —
**estimations à revérifier avant tout achat ; rien n'a été acheté.**

| Poste | Option 0 € | Option recommandée | Prix indicatif |
|---|---|---|---|
| Émetteur | Pixel 9 d'Amadou | Pixel 9 d'Amadou | 0 € |
| Récepteur indépendant | 2e téléphone emprunté + app nRF Connect (gratuite) | 2e téléphone + nRF Connect, **plus** 1 carte Seeed XIAO nRF52840 (récepteur fixe du « lieu ») | ~9–11,50 € la carte |
| Émetteur de secours / badge | — | 1 carte XIAO nRF52840 ou ESP32-C3 (annonce sans téléphone) | ~4,50–11,50 € |
| Câbles USB-C, piles/batterie, scotch, mètre ruban | déjà à la maison | idem | 0–10 € |
| Impressions (panneau A3, fiches, formulaires du kit) | impression maison / bibliothèque | copy-shop Paris | 5–15 € |
| Transport Argenteuil ↔ Paris (repérage + jour J) | — | Navigo / tickets selon abonnement d'Amadou | à chiffrer par Amadou |
| **Total** | **0 €** (hors transport) | **~25–60 €** | plafond conseillé : **60 €** |

Notes matériel : le nRF52840 est le choix BLE sobre et fiable
(portée intérieure typique annoncée 10–40 m en PHY 1 Mbps selon
l'environnement — à mesurer, pas à croire) ; l'ESP32-C3/S3 est
moins cher mais plus gourmand. Utiliser uniquement des cartes/
modules du commerce non modifiés (antenne d'origine, puissance
faible `ADVERTISE_TX_POWER_LOW` déjà codée) : pas de bricolage
radio, pas d'amplificateur.

## 5. Calendrier en étapes (relatif, à caler par Amadou)

Chaque phase a une **porte de sortie** : on ne passe à la suivante
que si le critère est rempli. Durées = temps d'Amadou, hors
attentes de réponse des lieux.

### Phase 0 — Banc d'essai à la maison (1 soirée, 0 €)
- [ ] Test démo sur Pixel 9 selon `../TEST-PHONE.md` §2 (6 points).
- [ ] Protocole radio substitut : `BLE-TEST-PROTOCOL.md` parties A–C
      (nRF Connect émetteur/récepteur, portée, latence, batterie).
- [x] Câblage `PerimeterBleManager` dans l'app (fait le 2026-12-14,
      local, non testé sur téléphone).
- [ ] Build + installation sur le Pixel 9 et grilles
      `BLE-TEST-PROTOCOL.md` §C.2 remplies **avant** tout contact lieu.
- **Porte :** démo comprise sur le Pixel 9 ; portée/latence
  mesurées au moins une fois ; liste des échecs notée.

### Phase 1 — Contacts (1 semaine, en parallèle)
- [ ] Amadou choisit 3 lieux dans `CONTACTS-PARIS.md`, envoie les
      messages prêts (lui seul envoie — voir §8).
- [ ] Objectif de l'échange : visite de 30 min, puis créneau de
      2 h en salle fermée. Pas de demande « journée panneau »
      au premier message.
- **Porte :** 1 lieu dit oui à une visite. Après 10 lieux sans
  aucun oui : pivoter plutôt que coder plus (critère déjà posé
  dans `../PARIS.md` / `OUTREACH.md` §4).

### Phase 2 — Pilote fermé 2 h (le « vrai » premier pilote)
- 5 à 10 volontaires adultes recrutés par le lieu ou Amadou,
  informés par écrit (fiche d'information §7), salle fermée.
- Déroulé : panneau testé à froid (compréhension < 10 s) →
  démo 10 s → émission BLE Pixel 9, récepteur indépendant affiche
  les détections → reçu simulé expliqué → formulaire 5 questions
  du kit (`../PILOT.md` §5) → débrief avec le responsable du lieu.
- Comptage **agrégé uniquement** (totaux, jamais par personne —
  `../PLACE.md` §3). Aucune image stockée : il n'y a pas de caméra.
- **Porte :** critères §6 atteints ou écarts compris et corrigibles.

### Phase 3 — Journée panneau (seulement si phase 2 réussie)
- Kit 1 jour complet de `../PILOT.md`, dans le même lieu ou un
  lieu de vie quotidienne de `../PARIS.md`.
- Panneau affiché uniquement avec une formulation vraie : tant
  qu'aucune caméra réelle ne floute, le panneau dit « pilote
  PERIMETER aujourd'hui : démo et avis » — pas « nos caméras
  respectent PERIMETER ».
- **Porte :** bilan écrit remis au lieu ; décision continuer/arrêter.

### Phase 4 — Après (hors périmètre de ce plan)
GATT réel entre deux appareils, floutage réel sur caméra de test
appartenant à Amadou, `.well-known/perimeter` du lieu, clé de lieu
signant les reçus (`../PLACE.md` §4). Chaque étape rouvre la
question légale §7.

## 6. Critères de succès mesurables

| # | Critère | Seuil de réussite | Comment on mesure |
|---|---|---|---|
| 1 | Détection BLE à 1 m / 3 m / 5 m (vue directe, intérieur) | ≥ 95 % des essais à 1–3 m ; ≥ 80 % à 5 m | 20 essais par distance, grille `BLE-TEST-PROTOCOL.md` |
| 2 | Latence émission → détection | médiane ≤ 2 s, max ≤ 5 s à 3 m | chronomètre / horodatages nRF Connect, 20 essais |
| 3 | Faux positifs | 0 détection PERIMETER pendant 30 min émetteur éteint | session de contrôle, même pièce |
| 4 | Faux négatifs en conditions réelles | ≤ 1 perte > 10 s par session de 10 min à 3 m, corps entre les appareils inclus | session continue journalisée à la main |
| 5 | Batterie Pixel 9 (émission) | ≤ 3 %/h écran éteint, app en avant-plan puis arrière-plan notés séparément | relevé % début/fin sur 1 h, deux fois |
| 6 | Compréhension panneau + démo | ≥ 70 % des volontaires expliquent correctement en < 10 s sans aide | question 1 du formulaire kit + observation |
| 7 | Avis recueillis | ≥ 5 formulaires remplis (phase 2), ≥ 3 problèmes concrets listés ou « aucun » explicite | formulaires papier anonymes |
| 8 | Zéro donnée | 0 image stockée, 0 nom/e-mail/téléphone collecté, 0 journal par personne | checklist de fin de session signée par Amadou |
| 9 | Lieu | responsable présent au débrief ; réponse écrite : continuer / arrêter / conditions | note de débrief datée |
| 10 | Reçu expliqué | ≥ 70 % trouvent le reçu clair (question 3 du kit) | formulaire kit |

Échec franc = un critère 1, 3, 6 ou 8 manqué : on corrige et on
re-teste en phase 0/2, on n'étend pas (esprit de `../PILOT.md` §6).

## 7. Cadre légal et éthique (préparation, pas un avis juridique)

Recherche web du 2026-12-14. **Ce n'est pas un avis d'avocat.**
Le design du pilote vise à rester dans la zone la plus simple ;
tout écart doit être re-vérifié, idéalement avec un professionnel
ou la CNIL.

**Le choix structurant : salle privée fermée, volontaires, aucune
caméra installée, aucune image.** C'est ce qui évite les régimes
lourds ci-dessous.

- **Vidéoprotection (lieux ouverts au public / voie publique)** :
  Code de la sécurité intérieure, art. L.251-1 et suivants ;
  installation soumise à **autorisation préfectorale préalable**
  (à Paris : préfet de police), valable 5 ans, dossier Cerfa
  n° 13806, information du public par panneaux, conservation des
  images en général quelques jours, **1 mois maximum**. → Le
  pilote n'installe aucune caméra filmant un lieu ouvert au
  public et ne touche pas aux caméras existantes du lieu : ce
  régime ne devrait pas être déclenché. Si un jour une vraie
  caméra de test filme un espace ouvert au public, ce régime
  s'applique **avant** la mise en service.
- **Lieux non ouverts au public** (bureaux, salle fermée) :
  pas d'autorisation préfectorale, mais RGPD + loi Informatique
  et Libertés : registre des traitements, information des
  personnes, proportionnalité ; information/consultation du CSE
  si des salariés sont concernés ; analyse d'impact (AIPD) si
  surveillance systématique à grande échelle d'une zone accessible
  au public (RGPD art. 35). → Pilote fermé, volontaire, sans
  image : risque minimal, mais fiche d'information quand même.
- **Droit à l'image** : art. 9 du Code civil — une personne
  reconnaissable peut s'opposer à la diffusion de son image,
  y compris prise dans un lieu public si elle y est isolée ;
  art. 226-1 du Code pénal — enregistrer l'image d'une personne
  dans un lieu privé sans son consentement est une infraction.
  Accord pour être filmé ≠ accord pour publier. Mineurs :
  autorisation des titulaires de l'autorité parentale. → Aucune
  photo/vidéo par défaut ; si Amadou veut une image du pilote
  pour communiquer, accord écrit séparé précisant support,
  finalité, durée ; pas de mineurs dans le pilote.
- **RGPD et signal BLE** : une image identifiable est une donnée
  personnelle ; un identifiant éphémère BLE ou une adresse MAC
  peuvent le devenir s'ils permettent de relier des visites.
  → Rotation 15 min déjà spécifiée, aucun journal par personne,
  compteurs agrégés uniquement (`../PLACE.md` §3), récepteur qui
  oublie les identifiants en fin de session (`../SPEC-GATT.md` §3).
- **Espace public parisien** : tout stand/événement sur le domaine
  public exige une autorisation d'occupation temporaire de la
  Ville de Paris, demande **au minimum 2 mois avant**
  (evenements@paris.fr, dossier PDF, structure identifiée
  RNA/SIRET) **et** accord de la Préfecture de Police sur
  l'ordre public. → Disproportionné pour un premier pilote :
  **pas d'espace public en v1.** Un simple test radio en marchant
  (sans stand, sans filmer, sans gêner) n'est pas un événement,
  mais dès qu'il y a panneau, attroupement ou distribution, on
  bascule — à éviter.
- **Accord du lieu** : écrit simple (e-mail de confirmation
  suffit pour la phase 2) précisant date, salle, horaires,
  nombre de volontaires, absence de caméra et de collecte,
  remise en état, et qui est responsable sur place. Vérifier
  assurance/ERP du lieu si le lieu le demande ; ne pas obstruer
  les sorties ; pas de câbles au sol traversants.
- **Fiche d'information volontaire (1 page, à préparer avant la
  phase 2)** : qui organise, but, ce qui est émis (signal BLE
  anonyme tournant), ce qui n'est **pas** collecté, durée,
  droit de partir à tout moment, contact d'Amadou.

## 8. Ce qu'Amadou doit faire en personne

1. Phase 0 sur son Pixel 9 (démo + protocole radio) — personne
   d'autre ne peut le faire.
2. Choisir les 3 premiers lieux et **envoyer lui-même** les
   messages de `CONTACTS-PARIS.md` (ou dire explicitement à Muse
   d'envoyer, lieu par lieu). Rien n'est envoyé automatiquement.
3. Appeler Espace Cadet au **06 10 78 80 13** si le formulaire du
   site ne répond pas (site en panne 503 par le passé, de nouveau
   indexé le 2026-12-14 — à revérifier le jour même).
4. Décider de l'achat éventuel de cartes BLE (plafond conseillé
   60 €) — ou valider l'option 0 € téléphone emprunté.
5. Être présent physiquement à la visite et au pilote, signer la
   checklist « zéro donnée », remettre le bilan au lieu.

## Sources (recherche du 2026-12-14)

- Lieux : sites officiels via résultats de recherche (Villette
  Makerz, AGECA, Quera Fablab, Gaîté Lyrique, CENTQUATRE,
  Espace Cadet) — détail dans `CONTACTS-PARIS.md`.
- Vidéoprotection / RGPD : synthèses du Code de la sécurité
  intérieure (art. L.251-2, L.252-1), Cerfa 13806, recommandations
  CNIL (information, conservation ≤ 1 mois, AIPD art. 35 RGPD).
- Droit à l'image : art. 9 Code civil, art. 226-1 Code pénal,
  fiches service-public.fr / CNIL.
- Espace public Paris : mairie10.paris.fr et procédure Ville de
  Paris (AOT, délai 2 mois, evenements@paris.fr, Préfecture de
  Police).
- Matériel : DigiKey FR / TME (XIAO nRF52840 ~8,89–11,50 €,
  XIAO ESP32-C3 ~4,49–6,91 €, relevés du 2026-12-14).
- BLE Android : limites connues (throttling de scan 5 démarrages/
  30 s, scan filtré requis écran éteint, service de premier plan
  type `connectedDevice` Android 14+) — à confirmer sur le Pixel 9.
