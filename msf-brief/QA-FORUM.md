# PERIMETER — prepared answers for Forum questions

Internal preparation, December 2026. Each answer is written to be said as-is: short, honest, no claim the code/spec does not support. Where the honest answer is “not solved / not measured / not done”, say that first, then what would solve it.

---

## Adoption

**Q: Why would any vendor or place adopt this? What's in it for them?**
A: The `robots.txt` logic: cheap to honour, useful to both sides. For places — schools, hospitals, gyms, coworkings — a visible “our cameras honour PERIMETER” sign plus a published `/.well-known/perimeter` policy is a trust asset they can show today, without waiting for platforms. For device makers, regulators are already asking for bystander blurring, on-device processing and retention limits (EDPB Statement 1/2026); a shared signal format is cheaper than each vendor inventing a proprietary opt-out. I am not claiming adoption exists: today it is zero places, zero vendors. The pilot kit exists; the first pilot has not run.

**Q: Isn't this a chicken-and-egg problem — no emitters, no honourers?**
A: Yes, and the sequencing answer is places first, not platforms. A place can honour signals from a phone app or a €2 badge with its own cameras and signage, and issue receipts, before any glasses vendor moves. That produces the first real counts — protected scenes and receipts verified, in anonymous aggregates only, never per-person data — which is the evidence a platform would need. If places see no value, that is the honest failure signal, and the project should pivot or stop rather than persist.

**Q: Why should the Forum spend time on a solo developer's draft?**
A: It shouldn't standardise the draft. The ask is smaller: is “bystander opt-out” a legitimate interoperability use case, and which bodies should own which piece? The Forum's model — gather requirements, build consensus, route to SDOs — is exactly what a draft like this needs before it hardens into incompatible vendor versions. If the answer is “wrong venue”, that routing advice alone is valuable.

## The association problem (expect this first from implementers)

**Q: Your BLE signal says someone nearby opted out. Which face do you blur?**
A: All detected faces in the scene — that is the decided v1 semantics (scene mode, protection by presence, 2026-12-14). Binding an ephemeral signal to one person in frame without identifying them is not solved, and I won't pretend otherwise: correlation (RSSI, direction, timing) is fragile and identifies exactly the people who asked not to be; face enrolment is a database of refusers; a pairing gesture per encounter is undesigned and untested. So v1 never tries to work out who sent the signal — one person signals, the whole scene is protected, no identity is retained. Per-person protection is v2+ research, never a v1 promise. What implementers can usefully critique is the cost of over-blurring, context by context.

**Q: Won't blurring everyone make passthrough/photos useless?**
A: It can degrade them, in a crowd with one opt-out — that trade-off is real, it is the stated price of non-identification, and it must be quantified by implementers, not asserted by me. Two honest framings: duty-of-care places (schools, hospitals, gyms) are first precisely because scene-wide blurring is a feature there, not a defect; and where products already blur bystanders by default under regulatory pressure, PERIMETER adds what a default cannot — the person's own request, gradations (`no-retain`, `no-voice`, `no-identify`), and a verifiable receipt. Note an `allow` exception never selectively un-blurs one person in v1: the device cannot know which face it applies to.

## Abuse and spoofing

**Q: Criminals will broadcast “don't record me” to evade cameras.**
A: They can broadcast it; it does not bind anyone. Flags are requests, not rights — they do not override safety/CCTV systems or legal retention duties, and `no-identify` never means “invisible to security”. A honouring consumer device blurring a face is a product choice; a security system ignoring the signal is within the design. Abuse is also why sensitive places are first adopters and platforms are not.

**Q: The BLE advertisement is unsigned. Anyone can forge it.**
A: By design, the 10-byte advertisement is an unsigned hint: a forged hint causes at most an unnecessary blur. The dangerous direction is a forged *allow* exception, and that requires the full Ed25519-signed signal fetched by GATT or `.well-known`. Unsigned signals are accepted for blurring but shown as unverifiable in receipts, and a signed receipt requires the signed signal. Never simulate a signature is a red line in the spec.

**Q: What stops a malicious camera from using matching to identify refusers?**
A: Nothing cryptographic — that risk is real. Mitigations are architectural and social: scene mode needs no signal-to-face matching at all, faces never leave the device to “check” a signal, there is no central registry to query, and the reference implementation is open and auditable. A closed malicious implementation can still misbehave; the receipt makes its claims attributable, not impossible to fake. No external security audit has been done yet, and one is needed before any deployment claim.

## Privacy of the signal itself

**Q: Doesn't broadcasting “don't sense me” make you trackable?**
A: Within a 15-minute window, a passive BLE listener can follow the ephemeral ID across nearby receivers — I won't pretend otherwise. Mitigations: random ID rotating every 15 minutes and on every change, OS-rotated MAC, low TX power (few metres), no name/photo/template/geolocation in the signal, no logs or cross-rotation correlation on the honouring side, radio off when disabled. Residual risk: in a small group, presence of a broadcast can identify by elimination, and flag/`allow` combinations can fingerprint. That residual risk must be weighed against the status quo — being recorded with no signal at all — and reviewed adversarially.

**Q: Why not require identity (EUDI Wallet) so signals are accountable?**
A: Because mandatory identity would turn an opt-out into an identification system — a stated red line. The EUDI Wallet (Regulation (EU) 2024/1183, wallets due 24 Dec 2026) is a design note only: one day a person *may* choose to anchor their rotating key in their wallet; no identity attribute ever enters the signal, and no integration exists today.

## Performance

**Q: What does this cost a runtime — scan, detection, blur latency, battery?**
A: Unmeasured by this project, and I won't invent numbers. The signal side is tiny: 10-byte advertisements at 200–500 ms, a ≤512-byte GATT read, low-rate background scan. The cost lives on the sensing side — face detection and passthrough composition — which runtimes already perform for other features, but only implementers can benchmark the increment. A plugfest-style measurement with one runtime would be a concrete Forum-shaped deliverable.

**Q: BLE in a headset that's already radio-busy? Range, reliability?**
A: Also untested on real devices — no two-device BLE/GATT test has been run; the end-to-end test is simulated without radio. Range is intentionally a few metres. Reliability questions (advertisement loss, scan windows, iOS/Android background limits) are exactly what a first hardware test must answer, and I list it as blocked/undone rather than hand-waving.

## Relation to GDPR and regulation

**Q: Does PERIMETER create a GDPR right / make a device compliant?**
A: No, and it must never be sold that way. It is a voluntary technical signal. The GDPR status of a “do not sense me” broadcast is not established; consent, household exemption, and controller duties for makers are live questions regulators are actively shaping (EDPB Statement 1/2026 is preliminary and non-binding). PERIMETER can be *evidence* of data-minimisation and privacy-by-design measures a controller chose; it is not compliance, and legal advice is required before any rights claim.

**Q: How does this relate to the EDPB/CNIL direction?**
A: They ask for combined transparency signals, bystander blurring, on-device processing, retention limits, and note privacy notices don't reach bystanders. PERIMETER is one candidate mechanism for the bystander side of that: preference expression plus receipt, complementing — not replacing — maker-side duties. No regulator has endorsed PERIMETER; outreach confirmations exist, endorsements do not.

## Difference from recording indicators

**Q: We already have recording LEDs. Why isn't that enough?**
A: An LED informs; it does not let the bystander answer, and it leaves no record. Indicators are also frequently missed — small, coverable, visual-only — which is why regulators now ask for combined signals and why research on situationally impaired bystanders finds visual-only indicators rated poorly. PERIMETER is the reply channel: preference in advance, honouring on-device, receipt afterwards. It complements the LED; the wearer still sees a “protection active” indicator — a state, never an exact count of protected people.

**Q: How is this different from vendor bystander-blur features?**
A: Vendor features are unilateral defaults inside one product. PERIMETER is a cross-vendor, person-originated signal with gradations (`no-face`, `no-voice`, `no-identify`, `no-retain`), a place policy format, and a verifiable receipt. If every vendor blurs by default tomorrow, the signal still carries the person's request and the accountability record. Interoperability is the point — hence the Forum.

## Governance and standardisation path

**Q: Who governs this? IPR? The UUID isn't even assigned.**
A: Correct on all counts: one developer, Apache-2.0, no foundation, no IPR policy, provisional BLE UUID not assigned by the Bluetooth SIG. That is why the ask is routing, not adoption: runtime behaviour belongs with Khronos/OpenXR (mapping draft exists; issue #216; no agreement claimed), web/place signalling with W3C, broadcast format with Bluetooth SIG/IETF. If a body takes a piece, its governance replaces mine for that piece — that is success, not loss.

**Q: Extension or runtime behaviour in OpenXR?**
A: Open question, deliberately. Apps must never receive unblurred frames while a signal is present, so honouring sits in the runtime/OS either way. Whether that needs a named extension (protection state/event for cooperating apps, receipt channel) or documented runtime behaviour like recording indicators is for the OpenXR working group. The smallest next step is one implementer's mapping note: what is already possible, what is missing.

**Q: What happens if the Forum says no?**
A: Then I take the routing/critique, fix what's fixable, and continue place-first pilots. The vision document names three futures — universal layer, useful niche in trust-sensitive places, or honest failure recognised fast. A clear “no, because X” from the Forum is more useful than polite silence.

---

### Numbers I may cite (and their limits)

- CNIL Jan 2026, n = 2,128: 67% privacy risk from connected glasses; 81% higher non-consensual capture risk vs. smartphone. *(Survey, France.)*
- EDPB Statement 1/2026, 13 Oct 2026: preliminary, non-binding; combined signals, blur bystanders, on-device, limit retention.
- US survey Aug 2026, n > 1,000 (project sources): 72% worry about secret recording by wearables; 85% support visible indicator; 4% of owners always warn. *(Cite as survey, not fact.)*
- Shipment forecasts are projections — direction only, never proof. Do not cite as evidence of adoption.
