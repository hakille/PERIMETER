# Build & test in 10 minutes

> Verification note (2026-12-14): the commands below are taken verbatim
> from CI (`.github/workflows/ci.yml`) and `CONTRIBUTING.md`.
> Re-executed locally on 2026-12-14 (rustc 1.100.1, Node 24):
> `cargo test --workspace` and `cargo test --workspace --features
> ed25519` both **104 tests green**; `cd sdk-web && npm test` **14
> checks + 24 tests green**; `check_web.mjs` OK. Two doc/parity
> scripts currently **fail or are stale** and must not be read as
> green: `check_parity.mjs` fails on a stale golden `signal_hash`
> (pre-hardening value; the SDK golden vectors carry the current
> one), and `check_spec.py` still asserts the old 512-byte GATT
> string although the spec/core limit is 770 bytes (JSON ≤ 768).
> `check_links.py` fails on local-only archive/staging directories
> that are not part of the pushed tree. Android was replayed from
> the tree on 2026-12-14 (see §3): wrapper build green, 117 JVM
> checks green, debug + release APKs built and inspected — still
> never run on a physical phone. The Android GATT codec still caps payloads at
> 512 bytes, diverging from the 770-byte spec/core limit. If a
> command fails on a clean clone, that is a bug: please open an
> issue with your versions.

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
- Optional, only for §3 (Android): JDK 17 + Android SDK (platform 35,
  build-tools 34.0.0). Not required for §1–§2; Xcode/iOS still has no
  compiled binary.

## 1. The 10-minute path

```sh
git clone https://github.com/hakille/PERIMETER.git
cd PERIMETER

cargo test --workspace                    # expect: 104 tests, all green
cargo run -p perimeter-core -- exchange   # simulated person → BLE → GATT → receipt

cd sdk-web && npm test && cd ..           # expect: 14 checks + 32 tests, green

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
no Android/iOS CI job yet: the Android build below is verified locally,
not in CI, and a green badge must not imply otherwise.

## 3. Android (reproducible from a fresh clone)

Pinned versions — do not "upgrade" one in isolation: **Gradle 8.9**
(wrapper in the tree, `distributionSha256Sum` pinned), **AGP 8.7.2**,
**Kotlin 2.0.21**, **Compose BOM 2024.10.00**
(`apps-native/android/gradle/libs.versions.toml` +
`app/build.gradle.kts`), **JDK 17**, Android SDK **platform 35** +
**build-tools 34.0.0** (AGP 8.7.2 default), minSdk 26,
compileSdk/targetSdk 35.

Prerequisites: JDK 17 on `PATH`/`JAVA_HOME`, and an Android SDK with
the two packages above, pointed to by `ANDROID_HOME` (or `sdk.dir=…`
in a local, gitignored `apps-native/android/local.properties`).
Without Android Studio: `sdkmanager "platforms;android-35"
"build-tools;34.0.0"`. Network is required on the first build (the
wrapper downloads Gradle 8.9 and verifies its SHA-256; Gradle then
downloads AGP/Kotlin/Compose from `google()` / `mavenCentral()` /
`gradlePluginPortal()`); afterwards `--offline` works from cache.

```sh
cd apps-native/android
./gradlew :app:testDebugUnitTest   # expect: BUILD SUCCESSFUL, 117 codec checks
./gradlew :app:assembleDebug       # app/build/outputs/apk/debug/app-debug.apk
./gradlew :app:assembleRelease     # app-release-unsigned.apk (unsigned, R8)
adb install app/build/outputs/apk/debug/app-debug.apk   # real phone, API 26+
```

Verified 2026-12-14 on the maintainer's machine (Temurin JDK
17.0.21.1, SDK platform 35, build-tools 34.0.0): all three commands
green; `app-debug.apk` 9,512,767 bytes (standard debug certificate),
`app-release-unsigned.apk` 1,259,066 bytes (unsigned);
`aapt2 dump badging` reports `com.hakille.perimeter`, versionCode 1,
versionName 0.6.0, minSdk 26, targetSdk/compileSdk 35. A fresh copy
of the source files alone, rebuilt `--offline` with a warm
dependency cache, produced a bit-identical debug APK (SHA-256
`850bead5…dd42e`). The APKs are build artefacts (gitignored), not
committed, and **none has ever been installed on a phone** — see §4.
Module detail: [`apps-native/android/README.md`](../apps-native/android/README.md).

## 4. What you cannot test yet (honestly)

- BLE/GATT between two real phones: never done. Android BLE code is wired,
  JVM-tested (117 checks, replayed 2026-12-14 via §3) and packaged
  into debug/release APKs built locally — but never installed or
  run on physical hardware: no radio test, no measured range, zero
  adopters/pilots. If you build one and test
  against a second phone, please file a hardware-test report — that is
  roadmap criterion 1–2.
- Swift/Kotlin UniFFI bindings: generated in `apps-native/bindings/`,
  never compiled. Compiling them (Xcode / Android SDK) is a wanted
  contribution.
- Anything involving a real venue, glasses or runtime: zero adopters.
