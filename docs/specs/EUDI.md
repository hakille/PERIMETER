# PERIMETER et l'EUDI Wallet — note de design (v0.4)

**Statut : note de design, pas une intégration.**
PERIMETER ne s'intègre **pas** à l'EUDI Wallet en v0.4 :
aucun code ne parle à un portefeuille, aucun attribut
n'est lu, aucune donnée d'identité n'entre dans le signal.
Ce document dit comment ça *pourrait* marcher un jour, et
ce qu'il faudra demander à l'équipe EUDI — pour préparer
la discussion (voir `CONTACTS-MONDE.md`, vague 3 : EUDI),
pas pour prétendre que c'est fait.

## 1. Rappel : ce qu'est l'EUDI Wallet

Le règlement (UE) 2024/1183 prévoit un portefeuille
d'identité numérique européen gratuit par État membre, au
plus tard le 24 décembre 2026. Une personne y conserve ses
attributs d'identité (nom, âge, permis, diplômes…) et peut
les présenter sélectivement : prouver qu'elle a plus de
18 ans sans révéler sa date de naissance, par exemple.
Le portefeuille vit sur le téléphone de la personne ; les
données restent sous son contrôle.

Source à vérifier avant toute affirmation : règlement (UE)
2024/1183 et la page Press Kit officielle de la Commission
(contact d'information publié : DG CNECT, voir
`CONTACTS-MONDE.md`).

## 2. Comment PERIMETER pourrait utiliser l'EUDI Wallet

**Idée en une phrase :** la **graine maîtresse** d'appareil
(jamais présentée, SPEC-V2 §4.3) serait gardée par le
portefeuille au lieu du trousseau de l'OS — et rien d'autre ne
change. La clé présentée aux capteurs reste la clé de fenêtre
de 15 minutes dérivée de cette graine ; un mode qui présenterait
une identité EUDI serait un mode séparé et identifiant, hors
sémantique v1.

| Élément PERIMETER | Aujourd'hui (v0.4) | Avec EUDI (futur) |
|---|---|---|
| Graine maîtresse (jamais présentée) | Générée par l'app, vit dans le trousseau de l'OS | Conservée par le portefeuille |
| Signature du signal | `ed25519-dalek`, feature flag | Même cryptographie, clé du portefeuille |
| Identité dans le signal | Aucune (clé tournante, pseudonyme) | Toujours aucune : la clé reste un pseudonyme tournant, **aucun attribut d'identité n'entre dans le signal** |
| Rotation | Maîtresse 30 jours, fenêtre présentée 15 min (SPEC-V2 §4.3) | Idem, graine gérée par le portefeuille |
| Vérification par une caméra | Avec la seule clé publique | Idem — la caméra n'a pas besoin de savoir que la clé vient d'un portefeuille |

**Ce qui ne change pas :** le signal reste un pseudonyme
tournant. Présenter un attribut EUDI ne veut pas dire
révéler son nom à une caméra : la caméra vérifie une
signature, elle ne reçoit pas d'identité. Si un jour un
attribut EUDI devait être présenté (par exemple pour
prouver qu'on est bien la personne qui a activé le
signal), ce serait une présentation **séparée**, explicite,
et jamais dans l'annonce BLE.

## 3. Ce qui n'est PAS intégré (et pourquoi)

- **Aucune API EUDI n'est appelée.** Il n'y a pas de
  bibliothèque EUDI dans `perimeter-core`, pas de code
  de portefeuille dans les apps natives, pas de test
  d'intégration.
- **Aucun attribut n'est défini ni disponible.** Aucun
  portefeuille ne diffuse un signal « ne me capte pas » ; le
  signal PERIMETER de personne est diffusé par BLE/GATT
  (`.well-known` et QR sont réservés aux lieux, SPEC.md §6),
  hors EUDI. Définir un attribut EUDI
  officiel serait un travail de standardisation, pas de
  code — à discuter avec la Commission et les États
  membres, pas à décider seul.
- **Aucune donnée d'identité ne transite.** C'est le point
  le plus important : brancher l'EUDI Wallet ne doit
  jamais transformer PERIMETER en système d'identification.
  Le jour où un attribut d'identité entrerait dans le
  signal, PERIMETER cesserait d'être ce qu'il est.
- **Calendrier inconnu.** Le déploiement des portefeuilles
  par les États membres est en cours ; les API de
  présentation d'attributs ne sont pas figées. Il est trop
  tôt pour coder une intégration — d'où cette note, et pas
  du code.

## 4. Ce qu'il faudra demander à l'équipe EUDI

(Questions préparées pour la vague 3 de `CONTACTS-MONDE.md` —
à poser quand le premier lieu et les premiers retours
régulateurs existeront, pas avant.)

1. Existe-t-il un mécanisme pour qu'un portefeuille garde une
   graine et en dérive/signe de petits messages arbitraires
   (ici : la forme canonique v3, SPEC-V2 §4.2) avec une clé de
   fenêtre tournante, sans révéler d'attribut d'identité ?
2. Une graine de portefeuille peut-elle être tournée tous les
   30 jours comme l'exige SPEC-V2 §4.3, l'ancienne restant
   vérifiable 7 jours, pendant que les clés présentées tournent
   toutes les 15 minutes ?
3. Y a-t-il un cadre pour définir un attribut « signal de
   refus de captation » — ou faut-il au contraire *éviter*
   de définir un tel attribut, pour que le signal reste un
   pseudonyme ?
4. Quelles sont les API de présentation sélective
   disponibles pour une app tierce (iOS / Android), et
   leurs contraintes de certification ?
5. Qui est le bon interlocuteur technique côté Commission
   pour un protocole ouvert comme PERIMETER ?

## 5. Ordre de travail (si la discussion aboutit)

1. **Retour des régulateurs d'abord** (vague 1 :
   CNIL / EDPB / W3C / IETF) — sans eux, pas de sens à
   brancher un portefeuille d'État.
2. **Prototype hors production** : une app de test qui
   signe un signal PERIMETER avec une clé de portefeuille
   de test, vérifiée par la CLI Rust — jamais avec de
   vraies données d'identité.
3. **Spec** : un paragraphe dans SPEC-V2 (ou SPEC-V3)
   décrivant le branchement, sans changer le format du
   signal.
4. **Jamais** : stocker un attribut EUDI dans un reçu,
   dans une annonce BLE, ou dans `.well-known/perimeter`.

## 6. Historique

- **v0.4 (2026-12-07)** : première version de cette note.
  Aucune intégration réalisée, aucune discussion engagée.
