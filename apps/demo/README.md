# PERIMETER — Demo PWA (v0.6)

Offline-first, zero-cloud two-device & local camera privacy demo for the **PERIMETER-1 / PERIMETER-2** open protocol.

> **Technical honesty:** BLE broadcasts and the spatial café viewfinder are simulated locally in the browser. When optional **Real Local Camera** mode is enabled, this local demo keeps pixels in your browser. v1 semantics is scene mode (whole scene protected); any per-face targeted masking in the demo is an experiment illustrating the v2+ roadmap, not a v1 promise. No manufacturer or venue has adopted PERIMETER yet; receipts are declarative (signature = origin, not honesty). The 10-byte BLE advertisement layout (`SPEC-V2.md §2.2`), ≤ 512 B GATT payload framing (`SPEC-GATT.md §2.2`), offline ISO/IEC 18004 SVG QR codes (`qr.js`), and SHA-256 receipt verification (`../../sdk-web/honour.js`) are real and deterministic.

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
  - Switch between **Simulated Spatial Café** and **Real Local Camera** (`getUserMedia` + optional browser `FaceDetector`).
  - **4 Live Redaction Shaders** (`Gaussian Blur`, `Pixel Mosaic`, `Silhouette Mask`, `HUD Telemetry`) composited locally on a HiDPI canvas — individual face redaction when `FaceDetector` is available, or honest fail-closed full-frame redaction when unavailable.
- **Console 3 — BLE / GATT Inspector, Receipt Ledger & Verifier**:
  - Interactive 10-byte BLE hex breakdown + GATT `u16 LE len + UTF-8 JSON` payload gauge (`N / 512 B`).
  - In-memory session receipt ledger (exportable JSON, zero disk persistence).
  - Local cryptographic verifier backed by `Perimeter.verifyReceipt` with 1-click **Tamper `stored: 1`** and **Tamper `subject`** buttons.

## Files

- `index.html` — Responsive Dual-Pane / Tabbed PWA interface
- `qr.js` — Zero-dependency offline ISO/IEC 18004 Byte-Mode QR SVG generator
- `manifest.json` — PWA manifest (v0.6, dark obsidian theme)
- `sw.js` — Offline Service Worker (`perimeter-demo-v2`, automatic cache cleanup)
- `icon.svg`, `icon-192.png`, `icon-512.png` — Geometric aperture-shield PWA icons
