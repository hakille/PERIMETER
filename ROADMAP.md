# Roadmap

**v1.0 means proof, not features:** PERIMETER usable by a real person, in
a real venue, with real devices — with v1 scene-mode semantics (valid
signal heard ⇒ all detected faces blurred, no identity retained;
per-person protection is v2+, never a v1 promise).

Status 2026-12-14: **0 of 6 criteria met.** Adoption is zero. Everything
below that is "done" is code tested locally/in CI and documentation.

## The six v1.0 criteria

| # | Criterion | Status | What is missing |
|---|---|---|---|
| 1 | Real BLE test, 2 phones: advertisement received at 2–3 m, 15-min rotation, scene blurring triggered | 🔴 Not done | Two phones + native apps. Android BLE code is wired (117 JVM checks, Gradle wrapper, APKs built/verified off-device 2026-12-14, never installed), no radio test. |
| 2 | Real GATT read, 2 phones: full signed signal in ≤ 5 s, Ed25519 verified camera-side, immediate disconnect | 🔴 Not done | Same hardware. Format, session state machine and ATT MTU chunking are Rust-tested only. |
| 3 | First honouring venue: sign posted, `.well-known/perimeter` published, receipts issued for one day | 🔴 Not done | Paris chosen; outreach sent, no venue has agreed, no pilot day run. |
| 4 | UniFFI bridge integrated: Swift + Kotlin bindings compiled into iOS/Android apps, parity tests in CI | 🟡 Bindings generated (23 functions), not compiled natively | Xcode/Android builds, XCFramework / `.so`, on-device parity. |
| 5 | Store submissions (TestFlight / closed beta first) with honest privacy policy | 🔴 Not done | Developer accounts, real-device tests (criteria 1–2 first). |
| 6 | Standards discussion engaged (CNIL / EDPB / W3C / IETF / OpenXR) | 🟡 OpenXR discussion open ([KhronosGroup/OpenXR-Docs #216](https://github.com/KhronosGroup/OpenXR-Docs/issues/216)); regulator/standards outreach sent, replies pending | A substantive technical reply or review, not just acknowledgements. |

v1.0 is declared only when all six are checked. No shortcuts.

## Already real (and not v1.0 proof)

- Specs PERIMETER-1 / -2, GATT, OpenXR draft mapping, WASM ABI,
  transparency layer; hardened 2026-12-14 (scene mode, 15-min rotation,
  signed canonical v3, strict JSON parser, authenticated `allow`,
  lifetime ≤ 1 h; pre-hardening signatures are invalid).
- Rust core + WASM build + Web SDK with golden-vector parity
  (88 Rust tests green, 2026-12-14).
- Simulated PWA demo and static site; native app code for
  Android/iOS/macOS/Windows, untested on physical hardware.

## Order of work

1. Real-device BLE/GATT tests (criteria 1–2) — help wanted, see issues
   labelled `hardware-test`.
2. Compile and integrate the UniFFI bindings (criterion 4).
3. First venue pilot day in Paris (criterion 3).
4. Independent security/privacy review of parser, crypto and transports.
5. English translation of the specs; standards feedback into the spec
   (criterion 6). Stores last (criterion 5).

## Explicitly not before v1.0

Per-person blurring (research note only, no promise, no date:
[`docs/vision/RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md`](docs/vision/RECHERCHE-V2-PROTECTION-PAR-PERSONNE.md)),
EUDI Wallet integration (design note only),
centralised revocation, assistant/chat/payments/truth scores, a central
face database — the last five are not "later", they are never.
