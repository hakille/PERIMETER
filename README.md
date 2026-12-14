# PERIMETER — "do not sense me", readable by machines

**A `humans.txt` for people.**

Set it once — *do not record my face, do not identify me, do not retain me,
do not use my voice* — and any camera, glasses or robot that honours the
protocol protects **the whole scene**, live, on-device, and gives you a
verifiable receipt. No account, no cloud, no face database, no central server.

> **In 10 seconds:** you point your phone at a group where a friend has
> PERIMETER on — every detected face is blurred live, before the photo,
> without the device knowing which face is hers. She switches it off — the
> scene is sharp again.

## Honest status (2026-12-14)

**Adoption: zero.** No venue, manufacturer or runtime honours PERIMETER
today. No pilot has run. No BLE/GATT exchange has been tested between two
real phones. This is an open protocol proposal with a tested reference
implementation, looking for its first real-world proof — and for
contributors who want to build that proof.

What is real and tested locally / in CI:

- Rust reference core (`crates/perimeter-core`): strict RFC 8259 JSON
  parser, HMAC-SHA-256, real Ed25519 (`verify_strict`, behind
  `--features ed25519`), signed canonical form v3, 15-minute identifier
  rotation, authenticated `allow`, signal lifetime bounded to 1 s–1 h,
  receipt v2 + venue signature, receipt chains / Merkle proofs, GATT
  session state machine (no I/O), OpenXR policy engine, golden vectors.
  `cargo test --workspace`: **104 tests green** (2026-12-14).
- Web SDK (`sdk-web/`): zero-dependency JS, parity with the Rust core
  pinned bit-for-bit by golden vectors (14 checks + 32 tests).
- WebAssembly build of the core (`crates/perimeter-wasm`), no
  `wasm-bindgen`, deterministic sandbox (no network, no FS, no ambient clock).
- UniFFI bridge (`crates/perimeter-uniffi`): 23 functions, Swift/Kotlin
  bindings **generated but not yet compiled natively**.
- Android BLE code wired (31-byte legacy advertisement, see below),
  117 JVM checks green, reproducible via the Gradle wrapper; debug/release APKs built and verified off-device on 2026-12-14, **never installed on a phone, no real-phone radio test yet**.

What is simulated or not done: the PWA demo's live blurring is simulated
(optional local camera mode), iOS/macOS/Windows apps have never been
compiled here, the 60-second real video is not shot, there is no external
security audit. Details: [`ROADMAP.md`](ROADMAP.md).

## Scene mode (v1 semantics — read this before anything else)

When a valid PERIMETER signal is heard nearby, a honouring device blurs
**all detected faces in the scene**, identifies nobody, and retains
nothing. It never tries to work out who emitted the signal.

Why not blur only the person who signalled? Because matching a signal to
one face means identifying that person — the exact thing they refused.
Per-person protection is a v2+ research direction, **not a v1 promise**.
Full reasoning: [`docs/vision/DECISION-SEMANTIQUE.md`](docs/vision/DECISION-SEMANTIQUE.md).

PERIMETER is a **technical signal, not a legal right**: a request a device
may honour, not an obligation enforceable against security cameras/CCTV.
Its legal status (e.g. under GDPR) is not established.

## How it works

```text
Person sets 4 flags once          no-face · no-voice · no-identify · no-retain
        │                         (+ expiring exceptions: allow: doctor, 1h)
        ▼
BLE advertisement                 10-byte payload inside a 31-byte legacy
        │                         advertisement; identifiers rotate every 15 min;
        │                         no name, no photo, no face template
        ▼
GATT read (no pairing)            full signed signal, ≤ 770 bytes (JSON ≤ 768), ≤ 5 s —
        │                         on any doubt, blur anyway (fail-safe)
        ▼
On-device policy                  scene mode: blur all detected faces,
        │                         no identification, no retention, nothing uploaded
        ▼
Verifiable receipt                "2 cameras seen, 2 honoured, 0 stored"
                                  (as declared by the emitter), optionally
                                  signed by the venue's Ed25519 key, chainable
                                  with Merkle proofs for local audit
```

A receipt proves a claim was made and signed — it does not prove a camera
did not lie. That limit is stated everywhere in this repo, on purpose.

Transports: BLE (above), `https://…/.well-known/perimeter` for venues,
QR/NFC. Specs: [`docs/specs/SPEC.md`](docs/specs/SPEC.md) (PERIMETER-1),
[`docs/specs/SPEC-V2.md`](docs/specs/SPEC-V2.md) (BLE format, Ed25519,
receipt v2), [`docs/specs/SPEC-GATT.md`](docs/specs/SPEC-GATT.md),
[`docs/specs/SPEC-OPENXR.md`](docs/specs/SPEC-OPENXR.md) — discussed in
[KhronosGroup/OpenXR-Docs #216](https://github.com/KhronosGroup/OpenXR-Docs/issues/216)
(discussion only, no manufacturer agreement).

## Try it (10 minutes)

Prerequisites: stable Rust, Node.js ≥ 18 (CI uses 22), Python 3 for the demo.

```sh
cargo test --workspace                 # Rust core + wasm + UniFFI bridge
cargo run -p perimeter-core -- exchange  # simulated end-to-end exchange
cd sdk-web && npm test && cd ..        # Web SDK
python3 -m http.server 8000   # from repo root, open /apps/demo/ — simulated demo PWA
```

Full matrix (Ed25519 feature, WASM build, parity checks, CI parity):
[`docs/BUILD-AND-TEST.md`](docs/BUILD-AND-TEST.md).
Architecture in one page: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## What PERIMETER is not

- Not an app to open — a protocol + library, like `robots.txt`.
- Not an assistant, not a truth checker, not a face database.
- Not a legal right and not a way to disable legitimate security cameras.

## Contribute

The most valuable contributions right now are **proof, not features**:
a first real BLE/GATT test between two phones, compiling the generated
Swift/Kotlin bindings, an independent review of the parser/crypto, an
English translation of the spec. See [`CONTRIBUTING.md`](CONTRIBUTING.md),
[`ROADMAP.md`](ROADMAP.md) and issues labelled `good first issue` /
`help wanted`. Security reports: [`SECURITY.md`](SECURITY.md).

Solo project by Amadou (Paris). Licence: [Apache-2.0](LICENSE).
Français : voir `README.fr.md` (specs are currently French-first;
English translation is an open contribution).
