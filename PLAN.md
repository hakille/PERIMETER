# PLAN — Feuille de route solo, 8 semaines

**Projet :** PERIMETER — couche « ne me capte pas » lisible par
les machines. **Développeur :** Amadou, solo (Rust + TypeScript).
**Début :** semaine du 7 décembre 2026. **Objectif v0.1 :**
une spec publiée, une crate Rust qui compile et passe ses tests,
une démo qui montre la magie en 60 secondes, et un premier lieu
qui respecte PERIMETER.

> Règle d'or : ne pas construire une app, une base de données,
> un assistant, un chat ou un paiement. Le jour où PERIMETER
> devient une app à ouvrir, il perd ce qui fait gagner une couche :
> invisibilité, coût marginal nul, confiance.

---

## Semaines 1–2 — Spec + « pourquoi »

- [x] Spec PERIMETER-1 rédigée (`SPEC.md`) : transports, 4 drapeaux,
      `allow` avec expiration, signature, limites explicites.
- [x] README en une page avec les chiffres sourcés (CNIL, Meta).
- [ ] Relire la spec à voix haute : un inconnu doit la comprendre
      en 3 minutes. Corriger tout jargon.
- [ ] Publier la spec en lecture seule (page du site, pas encore
      de dépôt public — décision à prendre en semaine 8).
- [ ] Liste de 10 lieux à contacter (école, salle de sport,
      hôpital, coworking) — avec un contact nommé par lieu.

**Livrable :** `SPEC.md` + `README.md` (fait).

## Semaines 3–6 — Cœur Rust + démo

- [x] Crate `perimeter-core` : parse/validation, signature
      HMAC-SHA-256, floutage de référence, reçu.
- [x] 13 tests unitaires, `cargo test` vert.
- [x] CLI `perimeter example / verify / blur / receipt`.
- [x] Démo PWA deux téléphones (`apps/demo/`) : signal, floutage
      **simulé** en direct sur canvas, reçu, JSON affiché.
- [x] Préparer le test de la démo sur un vrai téléphone
      (2026-12-07) : correctifs mobiles dans `apps/demo/index.html`,
      guide `TEST-PHONE.md`. Le vrai test sur téléphone reste à
      faire par Amadou.
- [x] Préparer le test avec 3 personnes extérieures (2026-12-07) :
      checklist dans `TEST-PHONE.md` §3. Les 3 tests restent à
      faire par Amadou.
- [x] Site statique (`apps/site/`) en ligne en local, liens vérifiés.

**Livrable :** crate + démo + site (fait, à tester sur mobile).

## Semaines 6–8 — Vidéo + premier lieu

- [x] **Script vidéo 60 secondes** (2026-12-07) : `VIDEO-60S.md`
  complet (0–10 / 10–30 / 30–50 / 50–60 s, voix off exacte,
  storyboard, checklist). Teaser concept IA :
  `video/perimeter-teaser-10s.mp4` (maquette animée, pas un
  enregistrement — voir `video/README.md`).
  **À tourner par Amadou** avec deux téléphones, lumière du jour,
  aucun visage réel non consentant à l'image.
- [x] Liste des 10 lieux à contacter (2026-12-07) : `OUTREACH.md`
  (types de lieux, pitch d'une page, message de 95 mots, tableau
  de suivi). Aucun lieu réel contacté, aucun nom inventé.
- [ ] Contacter les 10 lieux (semaine 6) : proposer le badge
      « Nos caméras respectent PERIMETER » + une page
      `.well-known/perimeter` pour le lieu. **À faire par Amadou
      (choisir sa ville, envoyer le message).**
- [ ] **Premier lieu qui respecte** : un lieu accepte d'afficher
      le panneau et de publier sa politique. C'est le lancement,
      pas les plateformes.
- [ ] Soumettre la spec à la conversation CNIL / CEPD et à la
      discussion sur les attributs EUDI Wallet — non comme un
      pitch commercial, mais comme une réponse publique et
      implémentable à une question que les régulateurs ont
      déjà posée. Ne rien affirmer sur le plan juridique sans
      avis juridique (voir SPEC.md §8).

**Livrable :** vidéo + 1 lieu. **Reste à faire pour la v0.1.**

## Après la v0.1 — si le premier lieu dit oui

- PERIMETER-2 : signature Ed25519 via EUDI Wallet, révocation
  d'un signal, reçu signé par la caméra.
- Deuxième spec de la même famille (KNOCK, puis ME-FILE) — même
  transport, polarité opposée — seulement après que PERIMETER
  a prouvé qu'une diffusion personnelle peut être respectée.
- Ne pas ajouter : assistant, chat, paiement, score de vérité,
  base centrale de visages.

## Risques et tueurs — avec mitigations

| Risque | Ce qui se passe si… | Mitigation |
|---|---|---|
| **Les géants ignorent PERIMETER** | Meta / Google / Apple ne respectent pas le signal ; le protocole meurt. | Commencer là où la loi mord déjà : écoles, hôpitaux, lieux de travail, espace public européen — et là où *respecter* est un argument de vente, pas un coût. Ne pas attendre les plateformes. |
| **Usurpation / abus** | Quelqu'un diffuse « ne me capte pas » pour échapper à une caméra de sécurité légitime. | Les drapeaux sont des *demandes*, pas des droits sur la sécurité / CCTV — la spec le dit explicitement. `no-identify` ≠ invisible pour la sécurité. |
| **Fatigue des bannières** | PERIMETER devient un pop-up à chaque coin de rue, ignoré comme les cookies. | Réglé une fois, silencieux par défaut, vérifiable par le reçu — jamais un pop-up. |
| **Détournement de l'appariement** | L'appariement facial local sert à identifier justement ceux qui ont refusé. | Appariement local, éphémère, code ouvert et auditable — le visage n'est jamais envoyé. |
| **Un régulateur impose un standard incompatible** | La CNIL / le CEPD exige un autre format. | Garder la spec minuscule et mappable sur ce que le CEPD / la CNIL exigeront éventuellement. |
| **La démo est prise pour du vrai** | Quelqu'un croit que la démo PWA reconnaît vraiment des visages. | Étiqueter partout « démo simulée » : aucun visage réel reconnu, aucun modèle, aucune photo envoyée (fait dans `apps/demo/`). |

## Critères d'arrêt / de pivot

- Si, après les 10 lieux contactés, **aucun** n'accepte même
  d'afficher le panneau : ne pas coder plus. Revenir à la spec,
  demander aux lieux pourquoi, et pivoter vers KNOCK (même
  transport, autre besoin) plutôt que d'ajouter des fonctionnalités.
- Si la démo n'est pas comprise en 10 secondes par 3 personnes
  extérieures : simplifier la démo, pas la spec.

## Sources des chiffres

Voir `README.md` et `SPEC.md` §11. Aucun chiffre nouveau
n'est inventé dans ce plan : les prévisions (ex. TrendForce)
sont étiquetées comme prévisions, pas comme faits.
