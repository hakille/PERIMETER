# Appel Miguel Seabra Melo — trame 15 minutes

Préparation interne, décembre 2026. Miguel Seabra Melo est vice-président du Metaverse Standards Forum (et lié à Silicon Notation) ; Emily Stearns (Khronos, directrice exécutive du Forum) a fait l'introduction après en avoir parlé avec lui à UnitedXR. Amadou a déjà écrit : appel court ou résumé écrit à faire circuler. Ce document suppose qu'il accepte l'appel. **Rien n'est envoyé sans le oui explicite d'Amadou.**

Objectif de l'appel : pas vendre, pas demander une standardisation. Obtenir (1) un avis de cadrage — le sujet a-t-il sa place dans l'Ecosystem Working Group ? (2) un routage — quel organisme pour quelle pièce ? (3) une critique — où ça casse ? Succès = il propose lui-même la prochaine étape (faire circuler le brief, un use case, un contact runtime). Échec acceptable = un « non, parce que… » clair.

Rappel de contexte vérifié : le Forum n'écrit pas de standards lui-même ; il recueille les besoins, construit le consensus et accélère les SDO concernés. Les propositions circulent par le Domain Group Process : sujets priorisés par les membres → Exploratory Group → charte de Working Group → livrables pragmatiques (use cases, exigences, lignes directrices, prototypes, plugfests, registre). L'ancien groupe Privacy, Cybersecurity & Identity a été replié dans l'Ecosystem Working Group (avec Ethical Principles et Education) — donc l'Ecosystem WG est bien la porte d'entrée actuelle pour la vie privée des bystanders, pas un groupe séparé.

---

## Avant l'appel (5 min)

- [ ] Relire `BRIEF-1PAGE.md` — c'est exactement ce qui peut circuler après.
- [ ] Avoir sous la main, sans les montrer sauf demande : `BRIEF-TECH-3PAGES.md`, `QA-FORUM.md`.
- [ ] Vérifier le lien repo : https://github.com/hakille/PERIMETER
- [ ] Préparer une phrase d'ouverture et une phrase de clôture (ci-dessous), en anglais.
- [ ] Ne pas préparer de démo live BLE : jamais testée sur appareils réels. Si démo demandée, proposer la démo web simulée en la nommant « simulated ».

## Trame minute par minute

**0:00–1:00 — Merci + cadre.**
> “Thank you for taking the time, and thanks to Emily for the introduction. I'll keep this short: what PERIMETER is, where it honestly stands, and the specific advice I'm hoping for. I'm not asking the Forum to standardise anything.”

**1:00–4:00 — Le problème, sobrement.**
- Les capteurs se multiplient (lunettes, robots, caméras de lieux) ; le bystander n'a aucun moyen lisible par machine de dire « ne me capte pas » une fois pour toutes.
- Les indicateurs d'enregistrement informent, ils ne permettent pas de répondre, et ne laissent aucune trace.
- Régulateurs : CNIL jan. 2026 (67 % / 81 %, n = 2 128) ; EDPB Statement 1/2026 du 13 oct. 2026 (préliminaire, non contraignant) : signaux combinés, flouter les bystanders, traitement sur l'appareil, limiter la rétention.
- Phrase clé : “Indicators tell the bystander capture is happening. There is no reply channel.”

**4:00–8:00 — La proposition, en 4 temps.**
1. Réglé une fois : `no-face`, `no-voice`, `no-identify`, `no-retain` + exceptions avec expiration.
2. Diffusé à proximité : BLE 10 octets, signal complet signé via GATT / `.well-known/perimeter` / QR-NFC. Aucun nom, aucune photo, identifiant éphémère rotatif 15 min.
3. Honoré sur l'appareil, **mode scène** (sémantique v1 décidée le 2026-12-14) : signal entendu ⇒ tous les visages détectés de la scène floutés avant stockage, aucune identification, rien retenu, aucune identité conservée, en cas de doute le plus protecteur gagne. Ne jamais dire « seul ton visage est flouté » : la protection par personne est v2+, pas une promesse.
4. Reçu vérifiable localement, signable par le lieu — rend le mensonge attribuable, ne le rend pas impossible.
- Modèle `robots.txt` : volontaire, gratuit à respecter, pas d'autorité centrale, pas de base de visages.
- Mentionner le mapping OpenXR en une phrase : l'honneur doit vivre dans le runtime, pas dans l'app ; brouillon discuté dans l'issue OpenXR #216, aucun accord.

**8:00–10:00 — État honnête (ne pas sauter cette partie, c'est la crédibilité).**
> “Where it stands, honestly: open draft specs, a Rust reference core and a Web SDK with tests, real Ed25519 behind a flag, place-signed receipts verified in simulation. What is not done: no real-device BLE test, no runtime integration, no adopting place yet, no legal opinion, no security audit, and the BLE UUID is provisional. One design point is decided: a nearby signal doesn't say which face is yours, and binding it to one face would mean identifying exactly the people who asked not to be — so v1 protects the whole scene, all detected faces blurred, and per-person protection is v2+ research, not a promise.”

**10:00–13:00 — Les 3 demandes (questions à poser, puis écouter).**
1. “Does a bystander opt-out signal fit the Ecosystem Working Group's scope — as a use case and requirements input?”
2. “How would you route the pieces: runtime behaviour, web/place signalling, broadcast format?”
3. “Where does this break, in your view — scene-mode over-blurring, abuse, performance, governance?”
- Questions de relance si le temps le permet :
  - “Is the Use Case Register the right first artefact, and what would a good entry need?”
  - “Who is the one runtime implementer whose mapping note would settle the most?”
  - “Is there adjacent work I should align with rather than duplicate?”

**13:00–15:00 — Clôture + prochaine étape proposée, pas imposée.**
> “If it's useful, I can send a one-page brief you can circulate, and a three-page technical version. The smallest step I'd value is one runtime implementer's mapping note — what's already possible, what's missing. No code, no commitment. What would you suggest as the next step?”
- Laisser Miguel nommer la prochaine étape. Noter mot pour mot ce qu'il propose, les noms cités, et tout délai.
- Remercier, confirmer ce qui sera envoyé et à qui — et ne rien envoyer avant le oui d'Amadou.

## Ce qu'il ne faut PAS promettre

- ❌ Aucun droit légal / conformité RGPD : signal technique volontaire, statut juridique non établi, avis juridique nécessaire.
- ❌ Aucun partenariat : ni Khronos, ni Forum, ni Meta/Google/Apple, ni lieu adoptant. L'issue #216 est une discussion, pas un accord.
- ❌ Aucune démo « réelle » BLE/GATT entre appareils : jamais testée. La démo web est simulée, le dire.
- ❌ Aucun chiffre de performance (latence, batterie, portée fiable) : non mesuré.
- ❌ Aucune date de v1.0, de pilote, de publication store, d'audit : rien n'est engagé.
- ❌ Aucune exclusivité, aucun transfert de gouvernance promis sur le champ : si un organisme prend une pièce, sa gouvernance s'applique — à discuter, pas à signer en appel.
- ❌ Ne pas présenter les prévisions d'expédition de lunettes comme des faits, ni les enquêtes comme des preuves d'adoption.
- ❌ Ne pas dire que le reçu « prouve » le floutage : il prouve le signal visé et rend la déclaration attribuable.
- ❌ Ne pas promettre la protection par personne (« seul ton visage flouté »), ni une exception `allow` qui dé-flouterait sélectivement quelqu'un : v1 = mode scène, par personne = v2+ sans date.

## Si ça dérape

- **« C'est déjà fait par X »** → “That's exactly the duplication I want to avoid — can you point me to it? Alignment beats a competing draft.”
- **« Les vendors ne voudront jamais »** → revenir aux lieux d'abord (écoles, hôpitaux, gyms) et à la pression régulatoire ; adoption actuelle = zéro, assumé.
- **« C'est un sujet juridique, pas technique »** → les deux ; PERIMETER ne revendique aucun droit, il fournit le mécanisme technique que les régulateurs appellent de leurs vœux, sans préjuger du droit.
- **Silence / pas de suite** → proposer le brief écrit d'une page à faire circuler, remercier, ne pas relancer plus d'une fois sans avis d'Amadou.

## Après l'appel

- [ ] Noter : décision de cadrage, routage conseillé, noms cités, prochaine étape exacte, qui envoie quoi à qui.
- [ ] Mettre à jour ce dossier (pas d'autre fichier sans instruction) si Miguel demande une version adaptée du brief.
- [ ] Aucun envoi de suivi sans le oui explicite d'Amadou.
