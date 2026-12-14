# Contributing to PERIMETER

PERIMETER is a small open protocol with one maintainer (Amadou, Paris).
Contributions are welcome — especially proof on real hardware and
independent review. The spec stays tiny by design: a change that makes
the protocol bigger needs a concrete real-world case, not an abstract
feature. If PERIMETER becomes an app you have to open, it loses.

## Start here (10 minutes)

```sh
cargo test --workspace
cd sdk-web && npm test
```

Then read the scene-mode section of the [README](README.md) and
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). Full build/test matrix:
[`docs/BUILD-AND-TEST.md`](docs/BUILD-AND-TEST.md).

Good entry points: issues labelled `good first issue` and `help wanted`.
Hardware reports (two real phones, BLE/GATT) are the single most valuable
contribution right now — use the "Hardware test report" issue template,
include device models and what you actually observed.

## Welcome

- Bug fixes in `perimeter-core`, `sdk-web`, demo, site, native apps —
  with a test that reproduces the bug.
- Spec clarifications: an ambiguous sentence, an example that does not
  match the code.
- Translations. Specs are French-first today; a full English translation
  of `SPEC.md` / `SPEC-V2.md` is wanted. English is the language of issues,
  PRs and new docs; French contributions are also accepted.
- Real-device tests: BLE/GATT between two phones, FaceDetector on
  Android, native apps on iPhone/macOS/Windows.
- Independent security/privacy review. Say what you checked and what you
  did not.

## Refused by design

- Accounts, cloud, a central face database, an assistant, chat, payments,
  a truth score.
- New dependencies in `perimeter-core` without a strong reason
  (zero-dependency by default; `ed25519-dalek` behind `--features ed25519`).
- "Simulating" a signature or verification. Without real cryptography,
  refuse explicitly — never pretend.
- Claiming a legal right, or regulator/manufacturer approval, without proof.
- Per-person blurring as a v1 promise (scene mode is v1; see README).

## Changing the spec

1. Open an issue first (spec-proposal template): the concrete problem,
   a real case, why the current spec is not enough. Wait for feedback
   before coding.
2. An accepted spec change is small, backwards-compatible where possible,
   and lands as one PR: spec + reference code (`perimeter-core`,
   `perimeter-wasm`, `sdk-web`) + tests + a golden vector if the wire
   format changes + a `CHANGELOG.md` entry. Never spec-only, never code-only.
3. Compatibility: a PERIMETER-1 emitter must stay understood by later
   versions; unknown fields are ignored, the 4 flags are always honoured.
4. UniFFI contract: the single source of truth is
   `crates/perimeter-uniffi/src/perimeter.udl`. Changing it means
   regenerating the Swift/Kotlin bindings and saying so in the PR.

## Before you open a PR

Run what CI runs (`.github/workflows/ci.yml` is the reference):

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --features ed25519 --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --features ed25519
node sdk-web/honour.test.js
node --test sdk-web/test/sdk.test.mjs
node .github/scripts/check_parity.mjs
python3 .github/scripts/check_spec.py
python3 .github/scripts/check_links.py
node .github/scripts/check_web.mjs
```

- No personal data in tests: fictional ephemeral subjects, fictional
  venues, fixed test seeds, never a real secret key or local path.
- UTF-8 text files. Rust formatted, clippy-clean with and without
  `--features ed25519`.
- Be explicit in the PR about what is real, simulated, or untested on
  hardware. Honesty about limits is a merge criterion here.

## Review, licence, conduct

Solo maintainer, best-effort review — no formal SLA; security/privacy
issues go first. No CLA and no DCO: contributions are accepted under the
project licence, [Apache-2.0](LICENSE). By participating you agree to the
[Code of Conduct](CODE_OF_CONDUCT.md). Technical discussion happens in
public (issues/PRs), not private messages.

Reporting a vulnerability: see [SECURITY.md](SECURITY.md) — please do not
post sensitive details in a public issue.
