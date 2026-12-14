# Push delta 2 — vague doctrine anti-abus (2026-12-14 après-midi)

## Articulation avec le push programmé ~17h45

Le push programmé ~17h45 le 2026-12-14 concerne le **delta précédent**
(vague « continue » : Android reproductible, faille allow, issues, démo
réparée), différencié contre GitHub `c6fd164`. Cette vague-ci (doctrine
anti-abus implémentée) est **postérieure** et n'est pas dans ce push-là.

Ordre impératif pour ne rien perdre :
1. Laisser le push de 17h45 se faire (séquentiel, après le 429).
2. Relever le nouveau HEAD GitHub résultant.
3. Différencier l'arbre local contre **ce** HEAD (séquentiel, pauses,
   aucun parallélisme), ne pousser que le delta réel restant — qui inclura
   les fichiers de cette vague listés ci-dessous s'ils ne sont pas déjà en
   ligne.
4. Ne jamais pousser contre `c6fd164` directement : cela réécrirait ou
   dupliquerait le delta précédent.

Exclusions habituelles : coulisses locales (`ready-to-send/`,
`outreach-prep/`, `social/`, `contributeurs/`), binaires (APK, `.wasm`,
`gradle-wrapper.jar`), workflows `.github/workflows/` (git classique
uniquement), `pilot-paris/` à exclure du delta si des contacts y figurent
(vérifier ; les nouveaux fichiers de mesure ne contiennent aucun contact).

## Fichiers de cette vague (candidats delta 2)

Graduation par drapeau : `docs/specs/SPEC-V2.md`, `docs/specs/SPEC.md`,
`docs/guides/VERIFY.md`, `docs/specs/SPEC-TRANSPARENCY.md`,
`docs/specs/SPEC-GATT.md`, `docs/specs/SPEC-WASM.md`,
`crates/perimeter-core/src/receipt.rs`, `signal.rs`, `policy.rs`,
`mesh.rs`, `main.rs`, `vectors.rs`, `lib.rs`, tests d'intégration,
`crates/perimeter-wasm/src/lib.rs`,
`crates/perimeter-uniffi/src/uniffi_api.rs`, `sdk-web/src/flags.js` (nouveau),
`sdk-web/src/{constants,signal,receipt,merkle,spatial,gatt,index}.js`,
`sdk-web/index.d.ts`, bundles `honour.js`/`honour.cjs`, tests et vecteurs SDK,
`.github/scripts/check_parity.mjs`.

Politique de lieu : `crates/perimeter-core/src/place_policy.rs` (nouveau),
`crates/perimeter-core/tests/place_policy.rs` (nouveau),
`docs/specs/SPEC-PLACE-POLICY.md` (nouveau), `docs/README.md`.

Android : `apps-native/android/` (textes doctrine, indicateur d'honneur,
checks 127). APK hors push (binaire, livré à Amadou directement).

Démo : `apps/demo/index.html`, `apps/demo/README.md`.

Pilote + futur : `pilot-paris/PROTOCOLE-MESURE.md`, `FICHES-MESURE.md`,
`mesure.mjs` (+ tests), `PILOT-PLAN.md`, `BLE-TEST-PROTOCOL.md` ;
`docs/vision/attestation-honneur/` (README, attestation.mjs, tests, vecteurs).

Intégration coordinateur : `ETAT-PROJET.md`, `HANDOFF.md`, ce manifest,
pointeur SPEC.md → SPEC-PLACE-POLICY.md, note démo PERIMETER-3.

## Message de commit proposé

PERIMETER: graduated per-flag receipts (PERIMETER-3), signed place policy,
declared non-honour, honour indicator, measurable pilot

## Vérifications avant push

- `cargo test --workspace` : 119 verts (re-vérifié coordinateur 2026-12-14).
- SDK `npm test` : 36 verts. Démo : 55/55 contrôles Chromium.
- Scan secrets sur le delta réel avant envoi.
- Après push : mettre à jour ETAT-PROJET.md/HANDOFF.md avec le nouveau HEAD.
