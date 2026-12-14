# Architecture in one page

PERIMETER is a protocol first, code second. The spec is the product;
everything else is a reference implementation or a demo of it.

```text
                         ┌────────────────────────────────────────────┐
   PERSON (emitter)      │  flags: no-face no-voice no-identify       │
                         │         no-retain (+ expiring allow)       │
                         └───────────────┬────────────────────────────┘
                                         │ BLE advertisement
                                         │ 10-byte payload / 31-byte legacy adv
                                         │ ids rotate every 15 min
                                         ▼
   SENSOR (honourer)     ┌────────────────────────────────────────────┐
   camera / glasses /    │  GATT read: full signed signal ≤770 B, ≤5 s│
   robot / venue         │  verify (HMAC and/or Ed25519) ── doubt? ──►│ blur anyway
                         │  policy: SCENE MODE                        │
                         │    blur ALL detected faces, identify none, │
                         │    retain nothing, upload nothing          │
                         │  receipt v2 (optionally venue-signed,      │
                         │    Merkle-chained)                         │
                         └────────────────────────────────────────────┘
```

## Repository map

| Path | What it is | State (2026-12-14) |
|---|---|---|
| `docs/specs/` | PERIMETER-1, PERIMETER-2 (BLE/Ed25519/receipts), GATT, OpenXR draft, WASM ABI, transparency | French-first; OpenXR spec in English |
| `crates/perimeter-core/` | Rust reference implementation + CLI (`example`, `exchange`, `audit`, `vectors`, `*-sim`, `verify`) | Tested, 88 workspace tests green; zero-dependency by default, `ed25519-dalek` behind `--features ed25519`; `forbid(unsafe_code)` |
| `crates/perimeter-wasm/` | Same core compiled to `wasm32-unknown-unknown`, raw linear-memory ABI, no `wasm-bindgen` | Tested under Node; no BLE access (by design of WASM) |
| `crates/perimeter-uniffi/` | UniFFI bridge, 23 functions; UDL in `src/perimeter.udl` is the single source of truth | Bindings generated in `apps-native/bindings/`, **not compiled natively** |
| `sdk-web/` | Zero-dependency JS SDK for cameras (UMD + ESM + TS types) | Golden-vector parity with Rust; 14 checks + 32 tests |
| `apps/demo/`, `apps/site/` | PWA demo (blurring simulated; optional local camera) and static site | No build step; not validated as a real sensor |
| `apps-native/` | Android / iOS / macOS / Windows app code | Android BLE wired (117 JVM checks, Gradle wrapper; APKs built/verified off-device 2026-12-14, never installed; GATT codec cap resynced to 770 B); others never compiled here; no real-device radio test anywhere |

## Invariants (breaking these breaks the protocol)

1. **Scene mode in v1.** A valid signal protects the whole scene. Never
   match a signal to a face; per-person protection is v2+ research.
2. **No identity in the signal.** No name, photo or face template;
   presented identifiers (MAC, `ephemeral_id`, `subject`, presented key)
   rotate together every 15 minutes.
3. **Fail-safe.** Unreadable signal, bad signature, GATT timeout ⇒ blur.
   The worst case must be an unnecessary blur, never a leak.
4. **Never simulate cryptography.** Without the `ed25519` feature, Ed25519
   operations refuse explicitly.
5. **Local only.** No account, no cloud, no central database; verification
   and receipts work offline.
6. **Forget fast.** Session data is erased, never logged or correlated
   across rotations. A log of advertisements is a log of presence.
7. **Honest claims.** A receipt is a signed claim, not proof of honesty;
   the signal is a request, not a legal right; adoption is currently zero.

## Where to start reading code

`crates/perimeter-core/src/` — `signal.rs` (format + canonical v3),
`ble.rs` / `gatt.rs` (transports), `policy.rs` (scene-mode decisions),
`receipt.rs`, `crypto.rs`, `json.rs` (strict parser), `vectors.rs`
(golden vectors pinning Rust ↔ JS parity). Then `sdk-web/src/` mirrors
the same modules. Build/test: [`BUILD-AND-TEST.md`](BUILD-AND-TEST.md).
