> **NON ENVOYÉ / NOT SENT — étiquette interne, à retirer avant envoi.**
> Brief prêt à envoyer tel quel (texte ci-dessous, à partir du
> titre) à Miguel Seabra Melo, en attente de sa réponse à
> l'introduction du 2026-12-14. Rien n'a été envoyé. Aligné le
> 2026-12-14 sur la sémantique v1 « mode scène »
> (`../docs/vision/DECISION-SEMANTIQUE.md`).

---

# PERIMETER — a machine-readable “do not sense me” signal for the physical world

**One-page brief for the Metaverse Standards Forum — prepared for Miguel Seabra Melo, Vice President**
Amadou Diallo, independent developer (Paris) · December 2026 · Draft for discussion — not a standard, no partnership claimed

## The problem

XR glasses, phones, robots and place cameras increasingly sense people who never chose the device. A bystander today has no machine-readable way to say, once and in advance: *do not record my face, do not identify me, do not retain anything about me, do not use my voice.* Recording indicators (an LED, a sound) inform the bystander; they do not let the bystander express a preference, and they create no record of what the device did.

Regulators are moving this way: France's CNIL (January 2026, n = 2,128) found 67% saw connected glasses as a privacy risk and 81% judged non-consensual capture risk higher than with a smartphone; the EDPB's preliminary Statement 1/2026 (13 October 2026) recommends combined transparency signals, blurring bystanders, on-device processing and retention limits, noting privacy notices do not reach bystanders.

## The proposal

PERIMETER is a small, open, local-first protocol — a `humans.txt` for people, modelled on `robots.txt`: voluntary, free to honour, no central authority, no account, no face database.

1. **Set once.** A person sets four flags — `no-face`, `no-voice`, `no-identify`, `no-retain` — plus optional time-limited exceptions (`allow: doctor, 1 h`).
2. **Broadcast nearby.** The signal travels over Bluetooth Low Energy (a 10-byte advertisement), with the full signed signal available by GATT read, a `/.well-known/perimeter` file for places, or QR/NFC fallback. It contains no name, no photo, no biometric template — only an ephemeral pseudonymous identifier that rotates every 15 minutes.
3. **Honour on-device — scene mode.** While a valid signal is heard nearby, a camera, glasses runtime or robot that honours PERIMETER protects the whole scene: it blurs **all detected faces** in the viewfinder/passthrough before storage, runs no identification on anyone present, neither transcribes nor retains the scene's voice raw, and retains nothing — locally, without sending any face anywhere to “check” the signal, and without ever working out who sent it. One person signals; the whole scene is protected. In doubt, the most protective flag wins.
4. **Receipt.** The person receives a locally verifiable receipt (“2 cameras seen, 2 honoured, 0 stored”), bound to a hash of the signal and optionally signed by the place. A receipt makes a claim attributable; it does not prove a camera did not lie.

PERIMETER is a technical signal, not a legal right. It does not override safety cameras, legal retention duties, or data-protection law, and its status under the GDPR is not established.

## Current state — honestly

Open draft specs (PERIMETER-1/-2), a Rust reference core and a zero-dependency Web SDK, Apache-2.0, with unit and simulated end-to-end tests (signal → BLE → GATT → blur decision → signed receipt → verification). Ed25519 is real behind a feature flag; place-signed receipts are verified in simulation.

**Not done:** no real-device BLE/GATT test, no runtime integration (OpenXR mapping draft discussed in KhronosGroup/OpenXR-Docs issue #216 — no agreement claimed), no adopting place or vendor (adoption is zero), no pilot has run, no legal opinion, no security audit, provisional BLE UUID not SIG-assigned. One design point is decided, not open: a nearby signal says *someone* opts out, not *which* face, and binding it to one face would mean identifying exactly the people who asked not to be. So the first semantics is scene mode (above) — over-blurring is the stated price of non-identification — and per-person protection is v2+ research, never a v1 promise.

## The ask

I am not asking the Forum to standardise PERIMETER — the Forum coordinates requirements and routes work to the right standards bodies, and that is exactly the help I am seeking. Specifically:

- **Fit:** does a bystander opt-out signal belong in the Ecosystem Working Group's scope (which now also carries the former Privacy, Cybersecurity & Identity work), as a use case and requirements input?
- **Routing:** which body should own each piece — runtime behaviour (Khronos/OpenXR), web/place signalling (W3C), broadcast format (Bluetooth SIG / IETF)?
- **Critique:** where does this break — scene-mode over-blurring, abuse, performance, governance? A short call or written comments would both be valuable.

The smallest useful next step is a mapping note from one runtime implementer: which parts are already possible in their runtime, which are not, and what is missing. No code, no commitment.

*Repository: https://github.com/hakille/PERIMETER · Specs: `SPEC.md`, `SPEC-V2.md`, `SPEC-OPENXR.md`*
