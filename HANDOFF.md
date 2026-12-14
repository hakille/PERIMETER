# HANDOFF — reprendre PERIMETER à froid (2026-12-14)

1. Lis `ETAT-PROJET.md` (une page, état réel), puis `MERGE.md` (fusion des arbres,
   décisions UDL/BRIDGE/validate_signal, contenu exact d'un futur push).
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
