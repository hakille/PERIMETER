# PERIMETER — état réel du projet (2026-12-14)

Arbre de travail unique : ce dépôt (arbre unifié)
(base v0.7.0 `070c380f` + pont UniFFI + vague du 2026-12-14, fusion documentée dans `MERGE.md`).
**Push GitHub effectué le 2026-12-14** (oui explicite d'Amadou) : 134 fichiers texte
poussés sur `hakille/PERIMETER`, branche `main`, commit
`dd42e433d40e98cf7869dee5d7b51d5266a833d6` (HEAD vérifié sur GitHub, au-dessus de
`070c380f`). Restent hors push : binaires `social/`, nouveau
`crates/perimeter-wasm/pkg/perimeter_wasm.wasm` (git classique uniquement), et le
doublon `crates/perimeter-core/src/perimeter.udl` à supprimer manuellement sur
GitHub (le push par snapshot ne supprime pas de fichiers). Aucun e-mail ni
publication dans cette vague.

## Décision fondatrice
Sémantique v1 = **mode scène / protection par présence** : un signal valide entendu
protège toute la scène (tous les visages détectés floutés, aucune identité retenue).
Protection par personne = feuille de route v2+, jamais promesse v1.
Raisonnement complet : `docs/vision/DECISION-SEMANTIQUE.md`.

## Réel et vérifié
- Rust : `cargo test --workspace` = **104 tests verts** (re-vérifié par le coordinateur le 2026-12-14 après passe d'attaque).
- SDK web : 14 checks + 32 tests verts ; parité Rust/JS épinglée bit à bit.
- Spec durcie : mode scène, rotation 15 min (plus d'identifiant stable), canonique
  signée v3, parseur JSON strict, `allow` authentifié, durée bornée 1 s–1 h.
  Rupture assumée : les signatures d'avant le durcissement sont invalides.
- Pont UniFFI : 23 fonctions, bindings Swift/Kotlin générées, **non compilées côté natif**.
- Android BLE : code branché, annonce 31 octets conforme, 117 vérifications JVM vertes.
  APK debug/release construits et vérifiés hors appareil le 2026-12-14, **jamais installés, aucun test téléphone/BLE réel.**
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
Push GitHub : fait le 2026-12-14, commit `dd42e433` (voir en-tête) ; contenu et
exclusions dans `MERGE.md` §5.

## 2026-12-14 après-midi — vague contributeurs exécutée (validation totale d'Amadou 14:12 CET)
- Builds revalidés par exécution : `cargo test --workspace` 88 verts (core 57+2+3+14+6, UniFFI 3, WASM 3), SDK web `npm test` vert (14 checks + 24 tests). Android 117 JVM = état consigné, non rejouable (pas de gradlew).
- Push docs commit `c6fd1649489e08c7d5c3eec0d2160cfc28bd1ed9` : README EN (ancien FR = README.fr.md), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY (EN + modèle de menaces FR conservé), ROADMAP, docs/ARCHITECTURE, docs/BUILD-AND-TEST (corrigé : démo depuis racine, mkdir pkg, Node 22), templates issue/PR, CHANGELOG corrigé. 14 fichiers. Coulisses non poussées (contributeurs/, ready-to-send/…) ; déjà publics sur GitHub depuis dd42e433 : ETAT-PROJET, HANDOFF, MERGE, legal/, msf-brief/, demo/, openxr/, pilot-paris/, spec-hardening/, verify/.
- Issues créées : #1 APK Android, #2 test BLE réel, #3 doublon UDL, #4 recherche v2+, #5 exemples SDK, #6 type-check TS, #7 accessibilité, #8 iOS/Xcode, #9 fuzz, #10 vecteurs parser, #11 CI native, #12 tolérance horloge, #13 Windows BLE, #14 clés de lieu, #15 rate-limit GATT, #16 budget latence. Labels appliqués (créés automatiquement par GitHub à la création des issues). Issues préparées 02 (templates) et 03 (README EN) devenues sans objet : faites par le push.
- Impossible via connecteur (aucun outil) : description/topics, Private Vulnerability Reporting, GitHub Discussions, épingler une issue → clics manuels Amadou (liste dans contributeurs/issues/CREATION-PLAN.md).
- Communautés : Monado = issue GitLab (compte freedesktop requis, canevas à réécrire) ; Frigate = GitHub Discussions mais AI_POLICY interdit texte IA → réécriture Amadou obligatoire. Rien envoyé. Lancement : contributeurs/lancement/A-REECRIRE-AMADOU.md prêt, rien posté, séquence janvier.
- Reste manuel Amadou : supprimer doublon crates/perimeter-core/src/perimeter.udl sur GitHub (ou via issue #3), settings ci-dessus, réécrire textes lancement/Monado/Frigate, appel Espace Cadet, vidéo, test Pixel 9.

## 2026-12-14 fin d'après-midi — vague « continue » (chef, 5 agents + intégration)
- **Android reproductible** : wrapper Gradle 8.9 (SHA épinglé), gradle.properties, versions documentées ; 117 checks JVM rejoués verts ; APK debug (9 512 767 o, SHA-256 850bead5…) et release non signée construits, rebuild frais bit à bit identique. Jamais installés, aucun test radio. Codec GATT Android resynchronisé 512 → 770 o (constante + tests, unit tests re-vérifiés verts par le coordinateur).
- **Sécurité** : passe d'attaque (security/ATTACK-PASS-2026-12-14.md) — `allow` forgé corrigé (exemption = Ed25519 vérifié), annonce expirant en 2106 rejetée, liaison annonce↔signal/reçu GATT, différentiels parseur alignés, rate-limit GATT core+JS (non câblé natif), fuzz déterministe 200 000 itérations sans panic, latence CPU mesurée localement (Ed25519 13,8 ms sur VM, à re-mesurer sur cible). Faux signal = déni visuel borné assumé.
- **Issues locales** : #5 exemples SDK (exécutés par npm test), #6 type-check TS strict (CI à brancher), #7 accessibilité démo/site, #9 fuzz rejouable, #10 vecteurs parseur partagés Rust/JS (65+16), #12 tolérance horloge ±120 s bornes incluses, #15 rate-limit, #16 latence mesurée. À ne fermer sur GitHub qu'après push.
- **Démo réparée** : plantait au chargement (issued_at manquant) sur démo/site/Lab 3D ; mode scène partout, service worker network-first, URL QR inventée et stat sans source supprimées ; vérifiée Chromium headless desktop/mobile, 0 exception, contrastes AA mesurés. Pas de vrai téléphone ni lecteur d'écran réel.
- **Spec/docs** : contradictions corrigées (GATT 770, DECISION §2.5 vs allow de scène, VIDEO-60S mode scène, outreach daté) ; recherche v2 protection par personne écrite (docs/vision/RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md, aucune promesse). Chiffres resynchronisés : 104 tests Rust, 14+32 JS.
- **Push** : manifest prêt (PUSH-MANIFEST-2026-12-14.md), rien poussé dans cette vague — validation Amadou + carte d'approbation requises. Binaires hors snapshot : gradle-wrapper.jar, APK, wasm.

## Vague doctrine anti-abus implémentée (2026-12-14 après-midi)
- **Graduation par drapeau** : reçu `PERIMETER-3`, champ obligatoire `flags_honoured`
  (honoured/not-honoured/not-requested/exempted ; exempted interdit sur
  no-identify/no-retain), canonique signée v4, parité Rust/JS bit à bit.
  Rupture pré-pilote : reçus PERIMETER-2 et signatures v3 rejetés.
- **Politique de lieu signée** `PERIMETER-PLACE-1` + révocation + non-honneur
  déclaré `PERIMETER-NON-HONOUR-1` + allow durci (scopes opaques, ≤ 900 s) :
  cœur Rust, `docs/specs/SPEC-PLACE-POLICY.md`. Parité SDK web non faite.
- **Transparence** : indicateur d'honneur démo web (55/55 contrôles Chromium)
  et app Android (carte branchée sur le scan réel) ; discours app aligné
  (« floutent la scène », caméra simulée floute les trois visages).
- **APK debug nouveau** : 9 512 767 o, SHA-256
  `71b910ffd383d4a9384c5d39f60e7f85513b2f6e9616066b8795a0668fb3dc7d`,
  127 vérifications JVM. Émission vérifiée sur Pixel 9 (ancien APK) ;
  détection 2 appareils toujours non testée ; nouvel APK non installé.
- **Pilote mesurable** : `pilot-paris/PROTOCOLE-MESURE.md` (critères
  pré-enregistrés chiffrés, journal d'abus agrégé sans identification).
- **Futur** : attestation d'honneur anonyme prototypée et testée
  (`docs/vision/attestation-honneur/`, 15 tests) — déclaration signée
  attribuable, jamais preuve de flou ; 7 critères avant promesse publique.
- **Tests re-vérifiés par le coordinateur** : `cargo test --workspace`
  119 verts, SDK 36 tests verts, mesure pilote + attestation verts.
- Démo : émet encore des reçus PERIMETER-2 (migration PERIMETER-3 en attente,
  dit dans l'UI). Zéro adoptant, zéro pilote, pas d'audit externe.
- Push : delta précédent programmé ~17h45 le 2026-12-14 (après 429 GitHub) ;
  delta de cette vague dans `PUSH-MANIFEST-DELTA2-2026-12-14.md`, à pousser
  après, en différenciant contre le HEAD alors en ligne.
