# Build & test in 10 minutes

> Verification note (2026-12-14): the commands below are taken verbatim
> from CI (`.github/workflows/ci.yml`) and `CONTRIBUTING.md`, and the
> expected results are the maintainer's recorded state of 2026-12-14
> (88 Rust tests green; SDK 14 checks + 24 tests; Android 117 JVM checks).
> They were **not re-executed while preparing this guide** — run §1 once
> and confirm before relying on the numbers. If a command fails on a
> clean clone, that is a bug: please open an issue with your versions.

## Prerequisites

- `git`, and a POSIX shell (the commands use `cp`, `$(...)`, `cd … && …`)
- Stable Rust (maintainer tested 1.100.1; no MSRV declared yet) with
  `rustfmt` + `clippy` for the full matrix. First `cargo test` on a clean
  clone downloads dependencies — network required, so "10 minutes" assumes
  a warm cache or a fast connection.
- Node.js 22 (the version CI tests; `engines` says ≥ 18 but 18/20 are not
  verified — WebCrypto Ed25519 support varies) + `npm` — no `npm install`
  needed, zero dependencies
- Python ≥ 3.7 (CI uses 3.12) — only for the demo server and doc checks,
  plus a browser for the demo
- Optional: `rustup target add wasm32-unknown-unknown` for the WASM build
- Not required: Android SDK / Xcode (native projects exist, but no APK or
  compiled native binary exists yet)

## 1. The 10-minute path

```sh
git clone https://github.com/hakille/PERIMETER.git
cd PERIMETER

cargo test --workspace                    # expect: 88 tests, all green
cargo run -p perimeter-core -- exchange   # simulated person → BLE → GATT → receipt

cd sdk-web && npm test && cd ..           # expect: 14 checks + 24 tests, green

python3 -m http.server 8000
# serve from the repo ROOT (the demo loads ../../sdk-web/honour.js),
# open http://localhost:8000/apps/demo/ — blurring is SIMULATED
```

## 2. Full matrix (what CI runs)

```sh
# Rust, both feature sets
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --features ed25519 --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --features ed25519

# CLI smoke tests
cargo run -p perimeter-core -- example
cargo run -p perimeter-core -- audit
cargo run -p perimeter-core -- vectors
cargo run -p perimeter-core -- verify "$(cat .well-known/perimeter)" --now 1798761600
# --now pins verification time to the fixture's issued_at (2027-01-01);
# without it the example signal is simply expired. Not a magic number
# to copy into real code.

# WebAssembly
rustup target add wasm32-unknown-unknown
cargo build -p perimeter-wasm --target wasm32-unknown-unknown --release --features ed25519
mkdir -p crates/perimeter-wasm/pkg
cp target/wasm32-unknown-unknown/release/perimeter_wasm.wasm crates/perimeter-wasm/pkg/perimeter_wasm.wasm
node crates/perimeter-wasm/tests/wasm_smoke.mjs

# Web SDK + cross-language parity + doc checks
node sdk-web/honour.test.js
node --test sdk-web/test/sdk.test.mjs
node .github/scripts/check_parity.mjs
python3 .github/scripts/check_spec.py
python3 .github/scripts/check_links.py
node .github/scripts/check_web.mjs
```

CI (`.github/workflows/ci.yml`) runs five jobs on push to `main`, on pull requests and on manual dispatch: `rust`,
`wasm`, `web-sdk`, `parity`, `docs-and-web-checks`. There is deliberately
no Android/iOS CI job yet: no APK or compiled native binary exists to test, and a
green badge must not imply otherwise.

## 3. What you cannot test yet (honestly)

- BLE/GATT between two real phones: never done. Android BLE code is wired
  and was JVM-tested (117 checks, recorded 2026-12-14 — not replayable
  from the tree yet: no Gradle wrapper, JDK version undocumented; fixing
  that is a wanted contribution), there is no APK. If you build one and test
  against a second phone, please file a hardware-test report — that is
  roadmap criterion 1–2.
- Swift/Kotlin UniFFI bindings: generated in `apps-native/bindings/`,
  never compiled. Compiling them (Xcode / Android SDK) is a wanted
  contribution.
- Anything involving a real venue, glasses or runtime: zero adopters.
