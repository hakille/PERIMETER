# Manifest de push PERIMETER — vague du 2026-12-14 (à valider par Amadou)

Base GitHub : `c6fd164` (docs EN) sur hakille/PERIMETER main. **Rien n'a été poussé dans cette vague.**
À pousser par snapshot (texte uniquement) : **119 fichiers, 2307156 octets**.
⚠️ Manifest dérivé du statut git local : il peut contenir des fichiers déjà présents sur GitHub (pushs dd42e433/c6fd164 faits par snapshot, arbre local sans commit correspondant). Avant de pousser, différencier contre le contenu GitHub actuel et ne pousser que le delta réel de cette vague.

Message de commit proposé : `PERIMETER: attack pass fixes, reproducible Android build, SDK examples/vectors/clock tolerance, demo repair + a11y, docs resync`

## Fichiers texte à pousser

- `.github/PULL_REQUEST_TEMPLATE.md` (??, 824 o)
- `.github/scripts/check_parity.mjs` (M, 9644 o)
- `.github/scripts/check_spec.py` (M, 5097 o)
- `.gitignore` (M, 454 o)
- `CHANGELOG.md` (M, 18225 o)
- `CODE_OF_CONDUCT.md` (??, 1746 o)
- `CONTRIBUTING.md` (M, 4227 o)
- `Cargo.lock` (M, 21659 o)
- `Cargo.toml` (M, 283 o)
- `ETAT-PROJET.md` (??, 7069 o)
- `HANDOFF.md` (??, 2387 o)
- `MERGE.md` (??, 13857 o)
- `PORT-V07-REPORT.md` (??, 17245 o)
- `PRIVACY.md` (M, 7949 o)
- `README.fr.md` (??, 19996 o)
- `README.md` (M, 6402 o)
- `ROADMAP.md` (??, 3314 o)
- `SECURITY.md` (M, 18603 o)
- `apps-native/BRIDGE.md` (M, 9012 o)
- `apps-native/DESIGN.md` (M, 8948 o)
- `apps-native/android/README.md` (M, 7582 o)
- `apps-native/android/app/build.gradle.kts` (M, 1638 o)
- `apps-native/android/app/src/main/AndroidManifest.xml` (M, 2577 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/CameraSim.kt` (M, 9108 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/MainActivity.kt` (M, 795 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/PerimeterBle.kt` (M, 16172 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/PerimeterBleCodec.kt` (??, 8914 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/PerimeterBleService.kt` (??, 4827 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/PerimeterUi.kt` (M, 14254 o)
- `apps-native/android/app/src/main/java/com/hakille/perimeter/PerimeterViewModel.kt` (M, 12449 o)
- `apps-native/android/gradle.properties` (??, 470 o)
- `apps-native/android/gradlew` (??, 8762 o)
- `apps-native/android/gradlew.bat` (??, 2966 o)
- `apps-native/ios/ContentView.swift` (M, 5962 o)
- `apps-native/macos/PerimeterMacApp.swift` (M, 1759 o)
- `apps-native/windows/src-tauri/src/main.rs` (M, 10085 o)
- `apps-native/windows/src/main.js` (M, 19164 o)
- `apps/demo/README.md` (M, 3257 o)
- `apps/demo/index.html` (M, 87977 o)
- `apps/demo/sw.js` (M, 1717 o)
- `apps/site/index.html` (M, 96078 o)
- `apps/site/pilot.html` (M, 36210 o)
- `apps/site/place.html` (M, 44711 o)
- `apps/site/spatial.html` (M, 124336 o)
- `crates/perimeter-core/README.md` (M, 4413 o)
- `crates/perimeter-core/src/ble.rs` (M, 17320 o)
- `crates/perimeter-core/src/crypto.rs` (M, 28861 o)
- `crates/perimeter-core/src/gatt.rs` (M, 35103 o)
- `crates/perimeter-core/src/json.rs` (M, 20738 o)
- `crates/perimeter-core/src/lib.rs` (M, 5624 o)
- `crates/perimeter-core/src/main.rs` (M, 44141 o)
- `crates/perimeter-core/src/mesh.rs` (M, 26590 o)
- `crates/perimeter-core/src/policy.rs` (M, 30788 o)
- `crates/perimeter-core/src/receipt.rs` (M, 38883 o)
- `crates/perimeter-core/src/signal.rs` (M, 52178 o)
- `crates/perimeter-core/src/vectors.rs` (M, 26374 o)
- `crates/perimeter-core/tests/attack_pass.rs` (??, 12914 o)
- `crates/perimeter-core/tests/e2e_exchange.rs` (M, 6719 o)
- `crates/perimeter-core/tests/fuzz_replay.rs` (??, 8931 o)
- `crates/perimeter-core/tests/parser_vectors_and_clock.rs` (??, 9422 o)
- `crates/perimeter-core/tests/security_and_advanced.rs` (M, 23980 o)
- `crates/perimeter-core/tests/spec_hardening.rs` (??, 11841 o)
- `crates/perimeter-wasm/src/lib.rs` (M, 26092 o)
- `crates/perimeter-wasm/tests/wasm_smoke.mjs` (M, 6140 o)
- `docs/ARCHITECTURE.md` (??, 4600 o)
- `docs/BUILD-AND-TEST.md` (??, 6974 o)
- `docs/README.md` (M, 9608 o)
- `docs/guides/PILOT.md` (M, 7223 o)
- `docs/guides/PLACE.md` (M, 9876 o)
- `docs/guides/STORE.md` (M, 7248 o)
- `docs/guides/TEST-PHONE.md` (M, 8306 o)
- `docs/guides/VERIFY.md` (M, 7027 o)
- `docs/guides/VIDEO-60S.md` (M, 8889 o)
- `docs/outreach/CONTACTS-MONDE.md` (M, 21958 o)
- `docs/outreach/OUTREACH.md` (M, 9760 o)
- `docs/outreach/PARIS.md` (M, 12008 o)
- `docs/outreach/PRESS.md` (M, 7778 o)
- `docs/specs/EUDI.md` (M, 5923 o)
- `docs/specs/GLASSES.md` (M, 8306 o)
- `docs/specs/SPEC-GATT.md` (M, 12941 o)
- `docs/specs/SPEC-OPENXR.md` (M, 5436 o)
- `docs/specs/SPEC-TRANSPARENCY.md` (M, 13728 o)
- `docs/specs/SPEC-V2.md` (M, 23363 o)
- `docs/specs/SPEC-WASM.md` (M, 12406 o)
- `docs/specs/SPEC.md` (M, 24496 o)
- `docs/vision/ANALYSIS.md` (M, 23875 o)
- `docs/vision/DECISION-SEMANTIQUE.md` (??, 23318 o)
- `docs/vision/PLAN-LONG-TERME.md` (M, 16688 o)
- `docs/vision/PLAN.md` (M, 17430 o)
- `docs/vision/PROJECT.md` (M, 20207 o)
- `docs/vision/RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md` (??, 30528 o)
- `docs/vision/ROADMAP.md` (M, 10159 o)
- `docs/vision/VERSIONS.md` (M, 13291 o)
- `docs/vision/VISION.md` (M, 14088 o)
- `sdk-web/README.md` (M, 9521 o)
- `sdk-web/honour.cjs` (M, 223870 o)
- `sdk-web/honour.js` (M, 223870 o)
- `sdk-web/honour.test.html` (M, 13260 o)
- `sdk-web/honour.test.js` (M, 14728 o)
- `sdk-web/index.d.ts` (M, 24922 o)
- `sdk-web/package.json` (M, 2900 o)
- `sdk-web/scripts/build-umd.mjs` (M, 4066 o)
- `sdk-web/src/ble.js` (M, 10723 o)
- `sdk-web/src/bluetooth.js` (M, 18622 o)
- `sdk-web/src/commitment.js` (M, 8567 o)
- `sdk-web/src/constants.js` (M, 4861 o)
- `sdk-web/src/crypto.js` (M, 25225 o)
- `sdk-web/src/errors.js` (M, 1238 o)
- `sdk-web/src/gatt.js` (M, 8655 o)
- `sdk-web/src/index.js` (M, 3343 o)
- `sdk-web/src/json.js` (??, 8578 o)
- `sdk-web/src/merkle.js` (M, 15350 o)
- `sdk-web/src/policy.js` (M, 9196 o)
- `sdk-web/src/receipt.js` (M, 22359 o)
- `sdk-web/src/signal.js` (M, 36521 o)
- `sdk-web/src/spatial.js` (M, 13603 o)
- `sdk-web/src/wasm-bridge.js` (M, 15808 o)
- `sdk-web/test/golden-vectors.json` (M, 6878 o)
- `sdk-web/test/sdk.test.mjs` (M, 47291 o)

## Binaires — git classique uniquement (snapshot les refuse)

- `crates/perimeter-wasm/pkg/perimeter_wasm.wasm` (M, 239503 o)

## Exclus de ce push

- `.github/workflows/ci.yml` (M) — workflow: snapshot 403, git classique
- `crates/perimeter-core/src/perimeter.udl` (D) — absent/supprimé: snapshot ne supprime pas
- `.github/ISSUE_TEMPLATE/` (??) — absent/supprimé: snapshot ne supprime pas
- `apps-native/android/app/src/test/` (??) — absent/supprimé: snapshot ne supprime pas
- `apps-native/android/gradle/wrapper/` (??) — absent/supprimé: snapshot ne supprime pas
- `apps-native/bindings/` (??) — absent/supprimé: snapshot ne supprime pas
- `contributeurs/` (??) — coulisses locales
- `crates/perimeter-core/examples/` (??) — absent/supprimé: snapshot ne supprime pas
- `crates/perimeter-uniffi/` (??) — absent/supprimé: snapshot ne supprime pas
- `demo/` (??) — absent/supprimé: snapshot ne supprime pas
- `fuzz/` (??) — absent/supprimé: snapshot ne supprime pas
- `legal/` (??) — absent/supprimé: snapshot ne supprime pas
- `msf-brief/` (??) — absent/supprimé: snapshot ne supprime pas
- `openxr/` (??) — absent/supprimé: snapshot ne supprime pas
- `outreach-prep/` (??) — coulisses locales
- `pilot-paris/` (??) — absent/supprimé: snapshot ne supprime pas
- `port-staging/` (??) — coulisses locales
- `ready-to-send/` (??) — coulisses locales
- `sdk-web/examples/` (??) — absent/supprimé: snapshot ne supprime pas
- `sdk-web/test-vectors/` (??) — absent/supprimé: snapshot ne supprime pas
- `sdk-web/test/types/` (??) — absent/supprimé: snapshot ne supprime pas
- `security/` (??) — absent/supprimé: snapshot ne supprime pas
- `social/` (??) — coulisses locales
- `spec-hardening/` (??) — absent/supprimé: snapshot ne supprime pas
- `verify/` (??) — absent/supprimé: snapshot ne supprime pas
- `wave-v05-docs/` (??) — coulisses locales

## Après le push (à faire par Amadou / avec son oui)
- Fermer/commenter les issues #5 #6 #7 #9 #10 #12 #15 #16 (faites localement, preuves dans ETAT-PROJET.md) ; #1 à reformuler (APK construit hors appareil, test téléphone restant).
- Supprimer le doublon `crates/perimeter-core/src/perimeter.udl` sur GitHub (issue #3) — snapshot ne supprime pas.
- `gradle-wrapper.jar` et `.github/workflows/ci.yml` (étape typecheck) : git classique uniquement.
- Clics settings toujours en attente : Private Vulnerability Reporting, description/topics, Discussions, épingler #1.
