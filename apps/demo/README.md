# PERIMETER — Demo PWA (v0.7)

Offline-first, zero-cloud two-device & local camera privacy demo for the **PERIMETER-1 / PERIMETER-2** open protocol.

> **Technical honesty:** BLE broadcasts and the spatial café viewfinder are simulated locally in the browser. When optional **Real Local Camera** mode is enabled, this local demo keeps pixels in your browser. v1 semantics is scene mode (whole scene protected): the simulated café masks every face when a signal is present, and the real-camera mode masks every detected face (full-frame fallback when none is detected). Per-person protection is a v2+ roadmap item, never a v1 promise. Abuse, stated plainly: yes, one signal can blur a whole scene and `no-retain` can prevent evidence from existing — the price of an anonymous refusal; PERIMETER bounds the effect, never the emitter (see `../../docs/vision/abus/04-DOCTRINE-ANTI-ABUS.md`). No manufacturer or venue has adopted PERIMETER yet; receipts are declarative (signature = origin, not honesty). The 10-byte BLE advertisement layout (`SPEC-V2.md §2.2`), ≤ 512 B GATT payload framing (`SPEC-GATT.md §2.2`), offline ISO/IEC 18004 SVG QR codes (`qr.js`), and SHA-256 receipt verification (`../../sdk-web/honour.js`) are real and deterministic.

## Launch

Serve from the repository root so `../../sdk-web/honour.js` and sibling `../site/` links resolve cleanly:

```sh
python3 -m http.server 8000
# Open http://localhost:8000/apps/demo/
```

You can also open `apps/demo/index.html` directly via `file://` — pure-JS SHA-256 in `sdk-web/honour.js` works without HTTPS or `crypto.subtle`.

## What's Inside

- **Console 1 — Emitter / Shield (`Moi, j'émets`)**:
  - Master Shield toggle, 4 accessible flag switches (`no-face`, `no-voice`, `no-identify`, `no-retain`), `allow: doctor (1h)` exception, 15-minute `ephemeral_id` rotation timer, and 1-click **Spec Golden Vector (2027)** loader.
  - **Instant 2-Device Local Sync**: live multi-tab synchronization via `BroadcastChannel('perimeter-demo-sync')` plus a live offline SVG QR code encoding `#sig=...` for direct phone-to-phone scanning with zero server.
- **Console 2 — Sensor / Camera**:
  - **Honour indicator** (anti-abuse doctrine, 2026-12-14): a large banner above the viewfinder states what the camera is doing, why, and which flags are honoured/refused. Camera policy is demonstrable locally: **Honour** (per-flag switches), **Warn only** (`warn-only` ≠ honouring, no PERIMETER label), or **Declared non-honour** with a declared reason (safety, news, legal obligation, medicine). The displayed receipt shows the result **per flag** (`no-face` reversible ≠ `no-identify` absolute ≠ `no-retain`, visually distinct as potential-evidence-destroying); per-flag display is a demo extension — the PERIMETER-2 receipt does not carry it yet (spec proposal).
  - Switch between **Simulated Spatial Café** and **Real Local Camera** (`getUserMedia` + optional browser `FaceDetector`).
  - **4 Live Redaction Shaders** (`Gaussian Blur`, `Pixel Mosaic`, `Silhouette Mask`, `HUD Telemetry`) composited locally on a HiDPI canvas — every detected face redacted when `FaceDetector` is available (scene mode; an undetected face is not masked — detection is imperfect), or honest fail-closed full-frame redaction when unavailable.
- **Console 3 — BLE / GATT Inspector, Receipt Ledger & Verifier**:
  - Interactive 10-byte BLE hex breakdown + GATT `u16 LE len + UTF-8 JSON` payload gauge (`N / 512 B`).
  - In-memory session receipt ledger (exportable JSON, zero disk persistence).
  - Local cryptographic verifier backed by `Perimeter.verifyReceipt` with 1-click **Tamper `stored: 1`** and **Tamper `subject`** buttons.

## Files

- `index.html` — Responsive Dual-Pane / Tabbed PWA interface
- `qr.js` — Zero-dependency offline ISO/IEC 18004 Byte-Mode QR SVG generator
- `manifest.json` — PWA manifest (dark obsidian theme)
- `sw.js` — Offline Service Worker (`perimeter-demo-v3`, network-first for code so returning visitors never run a stale demo against a newer SDK, cache as offline fallback, automatic cache cleanup)
- `icon.svg`, `icon-192.png`, `icon-512.png` — Geometric aperture-shield PWA icons
