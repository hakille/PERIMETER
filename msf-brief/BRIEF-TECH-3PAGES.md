> **NON ENVOYÉ / NOT SENT — étiquette interne, à retirer avant envoi.**
> Version technique du brief pour Miguel Seabra Melo (Metaverse
> Standards Forum), prête à envoyer telle quelle (texte ci-dessous,
> à partir du titre), en attente de sa réponse. Rien n'a été
> envoyé. Alignée le 2026-12-14 sur la sémantique v1 « mode
> scène » (`../docs/vision/DECISION-SEMANTIQUE.md`).

---

# PERIMETER — technical brief

**For the Metaverse Standards Forum (Ecosystem Working Group) · Amadou Diallo, independent developer · December 2026**
Status: open draft, Apache-2.0. Not a standard. No agreement with Khronos, the Forum, or any runtime vendor is claimed. This brief describes what the current specifications and reference code do, what they do not do, and where Forum input would change the design.

---

## 1. Problem and design constraints

Sensing devices — XR glasses, phones, robots, place cameras — capture bystanders who have no channel to express a preference before capture. Existing mitigations are one-directional: recording LEDs/audio cues announce capture, are often missed (especially by distracted bystanders), and leave no record. Regulators ask for more: the EDPB's preliminary Statement 1/2026 (13 October 2026) recommends combined transparency signals, blurring bystanders, on-device processing and retention limits, noting privacy notices do not reach bystanders; the CNIL (January 2026, n = 2,128) found 67% saw connected glasses as a privacy risk, 81% judging capture risk higher than with a smartphone.

PERIMETER adds the missing direction: a bystander-originated opt-out signal, honoured on-device, with a verifiable receipt — modelled on `robots.txt` (voluntary, tiny, free to honour, no central authority), because an account, a fee, or a central face registry would reproduce the problem.

Non-negotiable constraints (from `VISION.md`, stated as red lines): no central face database, ever; no tracking of protected people; no advertising or data sale; no claimed legal right; no mandatory identity; set once, silent by default, never a pop-up per encounter.

## 2. Signal architecture

### 2.1 Semantics

Four boolean flags, set once by the person:

| Flag | Request | Expected honouring behaviour |
|---|---|---|
| `no-face` | Do not record my face | Blur **all detected faces in the scene** in viewfinder/passthrough, before any storage or transmission |
| `no-voice` | Do not use my voice | Do not transcribe or retain raw audio of the scene (no diarisation to isolate one voice) |
| `no-identify` | Do not identify me | No face recognition / identity lookup / naming on anyone present |
| `no-retain` | Retain nothing about me | Do not write frames/audio/scene data concerning the people present; `stored` must be 0 |

Plus `allow` exceptions: named scopes with expiry (e.g. `{ "scope": "doctor", "until": … }`). **Scene-mode semantics (decided 2026-12-14):** the first honouring semantics is protection by presence — while a valid signal is heard nearby, the whole scene is protected and no identity is retained. The device never binds a signal to a detected face, so an `allow` exception **never selectively un-blurs a person in v1** (it cannot know which face it applies to); exceptions stay in the signal format for a possible per-person semantics in v2+, which is research, not a promise. **Golden rule:** in doubt, the most protective interpretation wins; an ununderstood flag is treated as `no-retain: true` for the scene. On conflict between signals, the union of flags applies — the most protective wins.

### 2.2 Transports

The same signal, three carriers; an honouring device supports at least one:

- **BLE advertisement (primary, proximity).** Exact 10-byte payload (`SPEC-V2.md` §2): version `0x02`, flags bitmask, `expires_at` (u32 LE), `ephemeral_id` (u32 LE, random). Suggested TX power −12 dBm, 200–500 ms interval — a few metres of range, by design: only nearby sensors are signalled. The service UUID (`50455249-…-0001`, ASCII “PERIMETER”) is **provisional and not assigned by the Bluetooth SIG**; standardisation would need a SIG-assigned UUID or validation via W3C/IETF. No persistent connection, no pairing (pairing creates a traceable link).
- **Full signed signal.** A 64-byte Ed25519 signature cannot fit a 31-byte BLE advertisement, so the advertisement is an *unsigned hint* and the full JSON signal is fetched by GATT read (same service UUID, ≤512-byte payload, 5 s session timeout, `SPEC-GATT.md`) or from `https://<place>/.well-known/perimeter`. Hint vs. proof is deliberate: blurring on an unverified hint is safe (worst case, an unnecessary blur); *not* blurring for lack of proof is not. A receipt based on the hint alone is marked unverifiable.
- **QR/NFC fallback** for BLE-off situations and people without a phone (printed badge, ~€2 BLE badge envisaged).

Places publish their policy at `/.well-known/perimeter` (camera list, place public key); duty-of-care places (schools, hospitals, gyms) are the intended first adopters, not platforms.

### 2.3 Identity and expiry

The signal subject is an ephemeral pseudonym (1–128 chars, no spaces), never a name or photo. `ephemeral_id` rotates every 15 minutes, on activation/deactivation, and on flag change; the OS-rotated BLE MAC is used, never a static address. Signals carry `issued_at`/`expires_at`; expired signals are ignored, not errors. Unknown JSON fields are ignored (forward compatibility); unknown version or malformed subject is rejected.

## 3. Cryptography and receipts

- **v0.1 — HMAC-SHA-256** with a device secret over a canonical string (`PERIMETER-1|<subject>|<flags>|<expires_at>|<allow…>`). Proves origin to the device itself only; not third-party verifiable.
- **v0.2 — optional Ed25519** over a versioned canonical string (`PERIMETER-2|…|<public_key hex>`), so v1 and v2 signatures can never be cross-validated. Keys rotate at most every 30 days; at most two active (current + previous, previous kept 7 days for verification only, then deleted); private key lives in the OS keystore, never in a file, cloud, or receipt. No central revocation list exists — rotation plus short expiry are the only mitigations, stated as such.
- **Receipt v2:** `cameras_seen / honoured / stored`, timestamp, optional opaque `place_id` (supplied by the place; never GPS/address), SHA-256 `signal_hash` of the canonical signal (proves *which* signal was honoured without revealing it), and optional Ed25519 `camera_signature`. Since v0.4 a place signs receipts with its own key over `PERIMETER-2-RECEIPT|…` and publishes the public key in its `.well-known` file; verification is six local checks (five receipt/signal checks plus place signature). Receipts never contain face, voice, name, position, MAC, or `ephemeral_id`, and stay on the person's device unless they choose to share.

**What a receipt proves and does not prove** (`VERIFY.md`): it proves the receipt refers to a specific signal, is internally consistent, and — when place-signed — came from the holder of the published place key unmodified. It does **not** prove the camera actually blurred anything. Signing makes a false receipt *attributable* to a named place with a public key; it does not make lying impossible. Any Forum discussion of conformance testing should start from that honesty.

**Implementation reality:** Ed25519 is real (`ed25519-dalek`, feature flag, off by default; without it, functions refuse explicitly — simulated signatures are a red line). Place-signed receipts are exercised via CLI. The Rust core covers parse/validate, HMAC, BLE/GATT codecs, blur decision (`honour()`), receipt verification; a zero-dependency JS SDK mirrors it (pure-JS SHA-256, hash cross-checked against Rust). UniFFI Swift/Kotlin bindings are generated but never compiled/run on a device. **No real-device BLE/GATT exchange has been tested** — end-to-end tests are simulated, without radio. Version labels in repo documents lag each other (v0.5/v0.6 coexist); code and tests are ground truth.

## 4. Runtime integration (OpenXR mapping)

Historically, apps never saw raw camera frames in OpenXR — the runtime owned passthrough, scene capture, and recording. That is no longer true of the whole system: raw camera access now exists outside OpenXR (e.g. Meta's Passthrough Camera API via Android Camera2) and through vendor extensions inside it, so blurring passthrough alone can be bypassed by construction. A bystander signal therefore cannot be honoured at app level — an app receiving unblurred frames and promising to blur them is exactly the anti-pattern to avoid. Enforcement belongs in the OS camera service, with OpenXR as one governed surface among others. The mapping draft (`SPEC-OPENXR.md`, discussed in KhronosGroup/OpenXR-Docs issue #216 after Khronos suggested OpenXR as the natural integration point) places each step in the runtime/OS:

- **Listen:** runtime scans BLE at low rate while a session runs and cameras are live.
- **Decide:** runtime, by presence only — a valid signal heard nearby switches the whole scene to protected; no signal-to-face matching, no upload of faces, no identity retained.
- **Act:** blur all detected faces inside passthrough composition (the scene is blurred in the wearer's view, not only in photos); no identification on anyone present; no retention of frames, audio, or scene mesh concerning the people present, on device or vendor cloud.
- **Receipt & indicator:** receipt handed to the signalling person's phone (GATT) or summarised to the wearer as a state, not a count (“protection active — scene blurred, nothing stored”), alongside the visible recording indicator regulators require.

Open questions for implementers: (1) named OpenXR extension, or documented runtime behaviour like recording indicators? (2) Is scene-wide blurring in passthrough composition acceptable product behaviour, and in which contexts (duty-of-care places first)? (3) Is there a runtime channel to hand a receipt to a nearby device, or does that stay outside OpenXR? (4) Same signal/decision for microphones and spatial meshes, or separate handling? (5) How does a runtime *demonstrate* honouring, checkably by a bystander? The smallest useful next step remains a mapping note from one runtime implementer — which rows are already possible, which are not, what is missing. No code, no commitment.

## 5. Privacy of the signal itself

A “do not sense me” broadcast must not become a tracking beacon. Current mitigations: no name/photo/template in the signal; 15-minute `ephemeral_id` rotation with no derivation from a stable identifier; OS-rotated MAC; low TX power and short range; no geolocation, place name, or SSID in the signal; honouring devices keep a seen `ephemeral_id` only for the session, with no log and no correlation across rotations; there is no signal-to-face matching at all in scene mode, and face data never leaves the sensing device to “verify” the signal; keys are rotating pseudonyms, and a future EUDI Wallet attribute (Regulation (EU) 2024/1183; wallets due by 24 December 2026) is a design note only — no identity attribute enters the signal, and no integration exists.

Residual risks: within 15 minutes a passive listener can follow an `ephemeral_id`; broadcast presence reveals *someone* nearby opted out (identifying by elimination in small groups); flag/`allow` combinations can fingerprint; a malicious implementation could still try to correlate signals with faces to identify refusers — scene mode removes any need to, but cannot stop a dishonest device; mitigated by open auditable code, not eliminated. **No external security audit has been performed.**

## 6. Honest limits

1. **Association is decided around, not solved.** A BLE signal establishes that an opted-out person is nearby, not which face in frame is theirs; binding signal to person without identifying them remains an open research problem, and anyone claiming otherwise today is overselling. The v1 answer is scene mode (§2.1): blur all detected faces while a signal is present — blur more, never less — at a real usability cost (over-blurring consenting people too) that the Forum's implementers should quantify. Per-person protection is v2+ research requiring a non-identifying association mechanism (explicit consented pairing is the main candidate), adversarial evaluation and real-device measurements before any promise.
2. **Voluntary, like `robots.txt`.** No authority can force a camera to honour. Flags are requests, not rights: they do not bind safety/CCTV systems or override legal retention, and GDPR/ePrivacy status of the broadcast is not established. Legal advice is required before any rights claim.
3. **Abuse.** A person can broadcast opt-out to evade a legitimate camera. That is why flags are requests, why sensitive places are first adopters, and why `no-identify` must never be read as “invisible to security.”
4. **Spoofing.** The BLE hint is unsigned by necessity; a forged hint causes at most an unnecessary blur. Forged *allow* exceptions are the dangerous direction and require the signed full signal; unsigned signals are displayed as unverifiable in receipts.
5. **Performance is unmeasured.** BLE scan duty cycle, face-detection cost, and passthrough blur latency are runtime concerns with no benchmarks from this project. The signal side is tiny (10-byte ads, ≤512-byte GATT read); the sensing side is where cost lives, and only implementers can measure it.
6. **Adoption is zero.** No adopting place, no vendor integration, no store release, no pilot data. The pilot kit (signage, counting sheet, feedback form) exists; the first pilot has not run. Forecasts about glasses shipments are direction, not evidence, and are not used as proof here.
7. **Governance is one person.** A solo developer, Apache-2.0, no foundation, no IPR policy, provisional UUID. If the Forum sees value, the right outcome is requirements and routing into bodies with real governance (Khronos for runtime behaviour, W3C for web/place signalling, Bluetooth SIG/IETF for broadcast) — not adoption of this draft as-is.

## 7. What would help most

In Forum terms: (a) a use-case entry framing bystander opt-out as an interoperability requirement, so it can be compared with adjacent work; (b) routing advice — Ecosystem WG (which now carries the former Privacy, Cybersecurity & Identity scope) versus a dedicated exploratory thread; (c) one runtime implementer's mapping note (§4); (d) adversarial critique of scene-mode costs (§6.1) and signal-privacy (§5). The Forum does not write standards itself; it gathers requirements, builds consensus, and accelerates the right SDOs. That is precisely the gap between this draft and anything deployable.

*Sources: repository `SPEC.md`, `SPEC-V2.md`, `SPEC-GATT.md`, `SPEC-OPENXR.md`, `VISION.md`, `VERIFY.md` (https://github.com/hakille/PERIMETER); CNIL, “Smart glasses: the CNIL calls for vigilance” (Jan 2026); EDPB Statement 1/2026 on smart glasses (13 Oct 2026, preliminary, non-binding).*
