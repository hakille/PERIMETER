## What and why

<!-- One paragraph. Link the issue. Spec changes need an issue first. -->

## Real / simulated / untested

<!-- Be explicit: what did you run, on what hardware (if any)?
     "Tests pass" is not a hardware claim. -->

## Checklist

- [ ] `cargo test --workspace` and `cargo test --workspace --features ed25519` pass
- [ ] `cargo fmt --all -- --check` and clippy `-D warnings` (both feature sets) pass
- [ ] SDK touched? `node sdk-web/honour.test.js` + `node --test sdk-web/test/sdk.test.mjs` pass
- [ ] Wire format touched? Spec + code + tests + golden vector + CHANGELOG updated together
- [ ] UniFFI UDL touched? Swift/Kotlin bindings regenerated, noted above
- [ ] No personal data, real keys, or local paths in tests/fixtures
- [ ] No new claim of adoption, legal effect, or per-person protection in v1
