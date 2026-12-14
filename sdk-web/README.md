# `@perimeter-protocol/sdk-web` (v0.6.0)

Zero-dependency **Browser + Edge + Node** SDK for the PERIMETER protocol, with **100% byte-for-byte parity** with Rust [`crates/perimeter-core`](../crates/perimeter-core/).

- **Zero runtime dependencies** — pure JS + standard WebCrypto (`crypto.subtle`) and optional Web Bluetooth (`navigator.bluetooth`).
- **Dual module support** — native ESM (`src/index.js` + subpath exports `./ble`, `./gatt`, `./crypto`, `./receipt`, `./redaction`, `./bluetooth`), CommonJS (`honour.cjs`), and single-file browser UMD (`honour.js` working on `file://`, HTTP, and HTTPS via `globalThis.Perimeter`).
- **Strict TypeScript definitions** — complete `index.d.ts` covering every function, option, error code, and return type.
- **Privacy by architecture** — zero face detection, zero biometric identification, zero network calls, zero persistent tracking of `ephemeral_id` or MAC addresses.

Specification references:
- [`docs/specs/SPEC.md`](../docs/specs/SPEC.md) — PERIMETER-1 signal, scene-mode protection, canonical v3, Golden Rule, authenticated `allow`, conflict resolution (§7.5)
- [`docs/specs/SPEC-V2.md`](../docs/specs/SPEC-V2.md) — BLE 10-byte format (§2.2), unified 15-min rotation, canonical v3 signing (§4.2), window keys (§4.3), graduated PERIMETER-3 receipt & place signatures (§5)
- [`docs/specs/SPEC-GATT.md`](../docs/specs/SPEC-GATT.md) — GATT u16 LE payload framing (§2.2), 7-step ephemeral read & 5s timeout (§3), ATT MTU chunking (§6)
- [`docs/guides/VERIFY.md`](../docs/guides/VERIFY.md) — local graduated receipt verification checks (and what a receipt does / does not prove)
- [`docs/guides/PLACE.md`](../docs/guides/PLACE.md) — `.well-known/perimeter` place manifest & `place_public_key`

---

## Quick Start

### Browser (`<script>` UMD — works on `file://`, HTTP, HTTPS)

```html
<script src="honour.js"></script>
<script>
  const signal = Perimeter.parseSignal(signalJson);
  const faceRects = detectFacesLocally(frame); // [{ x, y, w, h }, ...] — never uploaded
  const decision = Perimeter.decide(signal, Date.now() / 1000, faceRects);

  const redactor = Perimeter.createRedactionPipeline({ mode: 'blur', radius: 14, shape: 'ellipse' });
  redactor.redactCanvas(canvas, decision); // redact BEFORE any storage or transmission

  const receipt = Perimeter.buildReceipt(signal, {
    camerasSeen: 1,
    honoured: 1,
    stored: 0,
    placeId: 'cafe-lexemple',
  });
  const check = Perimeter.verifyReceipt(receipt, signal);
  console.log(check.ok ? 'RECEIPT VERIFIED' : 'RECEIPT FAILED');
</script>
```

### Node / Edge (ESM)

```js
import {
  parseSignal,
  signSignalEd25519,
  verifySignalEd25519,
  encodeBleAdvertisement,
  encodeGattSignal,
  decodeGattSignal,
  decide,
  mergeSignals,
  buildReceipt,
  signReceiptEd25519,
  verifyReceiptSigned,
  verifyReceiptChain,
} from '@perimeter-protocol/sdk-web';
```

### Subpath Imports (Tree-Shakeable ESM)

- `@perimeter-protocol/sdk-web/ble` — `encodeBleAdvertisement`, `decodeBleAdvertisement`, `bleFromSignal`, `isBleExpired`, `randomEphemeralId`
- `@perimeter-protocol/sdk-web/gatt` — `encodeGattPayload`, `decodeGattPayload`, `encodeGattSignal`, `decodeGattSignal`, `encodeGattReceipt`, `decodeGattReceipt`, `chunkAttPayload`, `reassembleAttChunks`
- `@perimeter-protocol/sdk-web/crypto` — `sha256Bytes`, `sha256Hex`, `hmacSha256Bytes`, `hmacSha256Hex`, `utf8Bytes`, `utf8DecodeStrict`, `bytesToHex`, `hexToBytes`, `constantTimeEqual`, `isEd25519Supported`, `deriveEd25519PublicKey`, `signEd25519`, `verifyEd25519`
- `@perimeter-protocol/sdk-web/receipt` — `parseReceipt`, `serializeReceipt`, `buildReceipt`, `receiptCanonicalString`, `verifyReceipt`, `signReceiptEd25519`, `verifyReceiptSignature`, `verifyReceiptSigned`, `computeReceiptMerkleRoot`, `verifyReceiptChain`
- `@perimeter-protocol/sdk-web/redaction` — `createRedactionPipeline` (Canvas2D + pure `ImageData` blur, pixelate, silhouette, `failClosedOnNoRegions`)
- `@perimeter-protocol/sdk-web/bluetooth` — `getWebBluetoothCapabilities`, `createBleScanner` (SPEC-GATT §3 7-step ephemeral reader)

### CommonJS

```js
const Perimeter = require('@perimeter-protocol/sdk-web'); // or require('./honour.cjs')
```

---

## Examples

Runnable from a clean clone, no install, no network (fictional data,
fixed clocks; `npm test` runs all three):

```sh
node sdk-web/examples/01-parse-and-decide.mjs  # parse + scene-mode decide + authenticated allow
node sdk-web/examples/02-receipt.mjs           # build/sign/verify a receipt; tampered receipt fails
node sdk-web/examples/03-ble-and-gatt.mjs      # 10-byte BLE advertisement codec + GATT framing
```

## Clock tolerance & receipt declarations (I-17)

Honouring decisions (`decide`, `mergeSignals`, OpenXR evaluation) and
receipt verification apply a normative **±120 s inclusive** clock
tolerance (`CLOCK_TOLERANCE_SECS`) to the signal validity window:
valid iff `now + 120 >= issued_at` and `now <= expires_at + 120`.
Pass `{ maxSkewSecs: 0 }` for an exact check; more than 120 s is
rejected. Tolerance never extends the 1 h maximum lifetime and never
widens an `allow` exemption (`until` stays exact).

Receipts declare `clock: "trusted" | "untrusted"` and
`place_key: "verified" | "unverified"` (honest defaults
`untrusted`/`unverified` when absent). Receipts are graduated per
flag (`PERIMETER-3`, mandatory `flags_honoured`: honoured /
not-honoured / not-requested / exempted-authenticated); the old
ungraded PERIMETER-2 receipt is rejected.
The declarations are bound into the signed canonical v4 form, and
`verifyReceipt` surfaces them as `declarations` + `warnings`
(`clock-untrusted`, `place-key-unverified`) even when `ok` is true.

## Parser test vectors

`test-vectors/parser-vectors.json` is the standalone normative parser
vector suite shared with Rust `perimeter-core` (both test suites run
the same file). See `test-vectors/README.md` to run it against another
implementation.

---

## Architecture & Module Map

| File | Role |
|---|---|
| `src/constants.js` | Protocol versions, provisional BLE/GATT UUIDs, lifetimes, timeouts, known flags |
| `src/errors.js` | `PerimeterError` & `ERROR_CODES` matching `perimeter-core` |
| `src/crypto.js` | Pure-JS SHA-256 (64-bit length), HMAC-SHA-256, UTF-8 codecs, constant-time compare, WebCrypto Ed25519 (RFC 8410 PKCS#8 + custom provider + honest `ED25519_NOT_AVAILABLE` refusal) |
| `src/signal.js` | Strict `parseSignal` (strict JSON parser, closed token charset, mandatory `issued_at`, ≤ 1 h lifetime, authenticated `allow`, canonical v3 signing), `serializeSignal`, HMAC/Ed25519 sign/verify, key rotation, `parseWellKnown` (places only) |
| `src/ble.js` | Strict 10-byte PERIMETER-2 BLE advertisement codec, CSPRNG `randomEphemeralId`, unified rotation derivations (subject/id/window key) |
| `src/json.js` | Strict RFC 8259 JSON parser (duplicate keys rejected) used for every untrusted document |
| `src/gatt.js` | 2-byte u16 LE GATT payload framing (<= 770 bytes, fatal UTF-8), signal/receipt codecs, ATT MTU chunking/reassembly |
| `src/policy.js` | `decide(signal, now, faceRects, opts)` (scene mode: all faces blurred; `allow` exemption only with `opts.scope` + `opts.placePublicKey`) and `mergeSignals(signals, now)` (SPEC §7.5 most-protective-wins) |
| `src/flags.js` | Graduated per-flag declarations (`parseFlagsHonoured`, policy derivation, consistency) |
| `src/receipt.js` | Strict graduated `PERIMETER-3` receipt parser/serializer, canonical v4, `verifyReceipt`, async `verifyReceiptSigned`, `computeReceiptMerkleRoot` (domain-separated SHA-256), `verifyReceiptChain` (key rotation window + replay detection) |
| `src/redaction.js` | Local `Canvas2D` & pure `ImageData` redaction (`blur`, `pixelate`, `silhouette`, `rect`/`ellipse`, `failClosedOnNoRegions`) |
| `src/bluetooth.js` | Web Bluetooth capability check & `createBleScanner` (5s `AbortController` timeout, guaranteed `disconnect()` in `finally`, 15-min ephemeral deduplication wiped on `stop()`, injectable mock transport) |
| `src/index.js` | ESM barrel re-exporting all modules |
| `honour.js` / `honour.cjs` | Generated single-file zero-dep UMD & CJS bundles (kept in sync via `scripts/build-umd.mjs`) |
| `index.d.ts` | Strict TypeScript definitions |
| `test/golden-vectors.json` | Deterministic golden vectors matching Rust `crates/perimeter-core` |
| `honour.test.js` | Standalone Node runner testing Browser UMD (`vm`), CJS, and ESM parity |
| `test/sdk.test.mjs` | Comprehensive `node --test` suite across all modules |
| `honour.test.html` | Obsidian-styled browser test suite |

---

## Development & Verification

```sh
# Rebuild honour.js and honour.cjs from src/
node sdk-web/scripts/build-umd.mjs

# Syntax check
node --check sdk-web/honour.js
node --check sdk-web/honour.cjs

# Run both test suites (zero dependencies, zero python3)
node sdk-web/honour.test.js
node --test sdk-web/test/sdk.test.mjs

# Type-check index.d.ts against a strict TS consumer fixture.
# TypeScript is a dev/CI tool only (devDependency); the SDK runtime
# stays zero-dependency, and `npm test` does not require it.
npm --prefix sdk-web install   # devDependencies only
npm --prefix sdk-web run typecheck
```

Open `sdk-web/honour.test.html` directly in any browser to execute the browser suite locally.

---

## Explicit Non-Goals (Privacy & Honesty)

- **No face detection or recognition.** The camera runs its own local detector and passes bounding boxes `[{ x, y, w, h }]` to `decide()` / `redactCanvas()`.
- **No fake Ed25519 signatures.** When WebCrypto Ed25519 is unavailable (and no custom `provider` is injected), `signEd25519` / `verifyEd25519` refuse explicitly with `PerimeterError('ED25519_NOT_AVAILABLE')` (see [`docs/specs/SPEC-V2.md`](../docs/specs/SPEC-V2.md) §4.5).
- **No network or telemetry.** Everything executes 100% locally.
