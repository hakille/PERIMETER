# PERIMETER — état réel du projet (2026-12-14)

Arbre de travail unique : ce dépôt (arbre unifié)
(base v0.7.0 `070c380f` + pont UniFFI + vague du 2026-12-14, fusion documentée dans `MERGE.md`).
**Rien n'a été poussé, envoyé ni publié dans cette vague.**

## Décision fondatrice
Sémantique v1 = **mode scène / protection par présence** : un signal valide entendu
protège toute la scène (tous les visages détectés floutés, aucune identité retenue).
Protection par personne = feuille de route v2+, jamais promesse v1.
Raisonnement complet : `docs/vision/DECISION-SEMANTIQUE.md`.

## Réel et vérifié
- Rust : `cargo test --workspace` = **88 tests verts** (re-vérifié par le coordinateur).
- SDK web : 14 checks + 24 tests verts ; parité Rust/JS épinglée bit à bit.
- Spec durcie : mode scène, rotation 15 min (plus d'identifiant stable), canonique
  signée v3, parseur JSON strict, `allow` authentifié, durée bornée 1 s–1 h.
  Rupture assumée : les signatures d'avant le durcissement sont invalides.
- Pont UniFFI : 23 fonctions, bindings Swift/Kotlin générées, **non compilées côté natif**.
- Android BLE : code branché, annonce 31 octets conforme, 117 vérifications JVM vertes.
  **Aucun APK, aucun test téléphone/BLE réel.**
- Formulations légales : ~308 occurrences corrigées dans 50 fichiers
  (`legal/CORRECTIONS-APPLIQUEES.md`) + balayage final du coordinateur.
- Site : servi en local (HTTP 200), syntaxe JS vérifiée, rendu visuel non confirmé.

## Pas encore réel
- Zéro adoptant, zéro pilote, zéro test radio entre appareils réels.
- iOS/macOS/Windows : jamais compilés ici (pas de Xcode/Android SDK).
- Limites assumées documentées : latence non mesurée, DoS visuel par faux signaux,
  clé de lieu non résolue au-delà de `.well-known`, présence révélée à portée radio.

## En attente du oui d'Amadou, un par un (rien n'est envoyé)
Voir `ready-to-send/INDEX.md` : brief Miguel (msf-brief/, en attente de sa réponse),
Mark McGill, 3 lieux parisiens, Bluesky, YouTube (vidéo à tourner d'abord),
relance OpenXR #216, remerciement noyb (texte à retrouver).
Push GitHub : contenu exact et exclusions recommandées dans `MERGE.md` §5.
