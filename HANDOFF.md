# HANDOFF — reprendre PERIMETER à froid (2026-12-14)

1. Lis `ETAT-PROJET.md` (une page, état réel), puis `MERGE.md` (fusion des arbres,
   décisions UDL/BRIDGE/validate_signal, contenu du push du 2026-12-14 :
   commit `dd42e433d40e98cf7869dee5d7b51d5266a833d6` sur `hakille/PERIMETER`
   main, 134 fichiers texte ; sync record adjacent à cet arbre).
2. Décision fondatrice : mode scène / protection par présence en v1 —
   `docs/vision/DECISION-SEMANTIQUE.md`. Ne promets jamais la protection par
   personne en v1.
3. Arbre unique : ce dossier. Les anciens arbres `perimeter/` (v0.5 + vague) et
   `perimeter-port-v07/` (v0.7.0 + pont) sont supersédés ; ne travaille plus dedans.
4. Tests : `cargo test --workspace` (88 verts au 2026-12-14 ; cargo dans
   `~/.cargo/bin`), SDK web `npm test` dans `sdk-web/`.
5. Spec : `docs/specs/` fait foi ; statut des 21 problèmes dans
   `spec-hardening/SPEC-ISSUES.md`. Canonique signée v3 seule valable.
6. UDL : source unique `crates/perimeter-uniffi/src/perimeter.udl` (23 fonctions).
   `apps-native/BRIDGE.md` corrigé le 2026-12-14 selon le contrat réel
   (5 métadonnées, fonctions faillibles, 17 erreurs, build sur
   `perimeter-uniffi`) ; en cas d'écart, l'UDL fait foi.
7. Android : BLE branché dans le code, annonce 31 octets, aucun APK ni test
   téléphone. Protocole Pixel 9 : `pilot-paris/BLE-TEST-PROTOCOL.md`.
8. Externe : Emily Stearns (Khronos) a présenté Amadou à Miguel Seabra Melo
   (VP Metaverse Standards Forum) ; e-mails envoyés le 2026-12-14, réponse de
   Miguel en attente. Brief prêt non envoyé : `msf-brief/`.
9. RÈGLE ABSOLUE : aucun push, aucun e-mail, aucune publication, aucun
   commentaire sans le oui explicite d'Amadou pour chaque envoi.
   Paquet prêt : `ready-to-send/INDEX.md`.
10. Honnêteté : zéro adoptant, zéro pilote, zéro test radio réel. Toute
    formulation publique suit `legal/FORMULATIONS.md`.

## MAJ 2026-12-14 après-midi
HEAD GitHub : c6fd1649 (docs EN contributeurs). 16 issues ouvertes (#1–#16, labels appliqués). Builds vérifiés par exécution (88 Rust + SDK verts). Détail : ETAT-PROJET.md, section du 2026-12-14 après-midi. Prochaines étapes : settings manuels Amadou (PVR, description/topics, Discussions), réécritures lancement janvier, approches Monado/Frigate après réécriture, réponses Miguel/McGill/Villette/AGECA en attente.

## Vague 2026-12-14 après-midi (doctrine anti-abus implémentée)
Reçu gradué PERIMETER-3 (canonique v4, parité Rust/JS), politique de lieu
signée + non-honneur déclaré + allow durci (Rust, SPEC-PLACE-POLICY.md,
parité SDK à faire), indicateur d'honneur démo + Android, APK debug
9 512 767 o SHA-256 71b910ff…, pilote mesurable pré-enregistré, prototype
attestation d'honneur anonyme testé. 119 tests Rust, 36 SDK verts
(re-vérifiés coordinateur). Détection 2 appareils non testée, zéro
adoptant/pilote. Push delta2 : voir PUSH-MANIFEST-DELTA2-2026-12-14.md,
après le push programmé ~17h45 du delta précédent.
