# The PERIMETER badge — a non-tech way to say "do not sense me"

Status: **design proposal, not built or tested yet.** No badge has been
printed, no camera reads one today, and there is no printable template in
this repository yet. This page records the design and the rules it must
follow, so the first printed version can be judged against them.

## Why a badge

PERIMETER's signal is small — four refusal flags (`no-face`, `no-voice`,
`no-identify`, `no-retain`) — so it does not need a phone. Mark McGill
(University of Glasgow) pointed us to Marion Koelle's work on badges and
wearables, and her research says two things, not one:

1. **The signal can be non-technological.** In "Your Smart Glasses' Camera
   bothers me!" (NordiCHI 2018), Koelle distinguishes mechanisms that need
   a device or token (BLE, Wi-Fi, visual markers) from "come-as-you-are"
   mechanisms — a gesture or voice, nothing to carry. The gestures she
   tested were feasible, understandable and socially acceptable.
   <https://marionkoelle.de/data/paper/2018_Koelle_PrivacyGestures_Preprint.pdf>
2. **But the bystander should not have to act.** In the Privacy Mediation
   Cards study (CHI 2019), 7 of 9 groups said mediation must be initiated
   by the camera user, that bystanders should not have to protect their
   own privacy, and preferred protection by default over "opt-out
   gadgets".
   <https://marionkoelle.de/data/paper/2019_Koelle_PrivacyMediationCards_cameraready.pdf>
3. **A light is not enough.** "Beyond LED Status Lights" (2018): a
   recording LED can be missed, misunderstood or hidden. A refusal signal
   must be understandable, visible and trustworthy — not merely present.
   <https://katrinwolf.info/wp-content/uploads/2018/05/2018_Koelle_BeyondLEDs_Preprint.pdf>

Conclusion for PERIMETER: a badge is a good additional carrier, provided
it stays **a floor, not a ceiling**. Not wearing a badge must never be
read as consent.

## Three forms, one signal

The spec already defines a QR/NFC fallback for a person without a phone
(printed badge, wristband) and a low-cost BLE badge. What was missing is
the concrete design:

- **Printed badge** (simplest): a card or sticker worn visibly. Front:
  the PERIMETER emerald ring with a "no face" pictogram readable at
  2 metres, no text required. Back or edge: a generic QR code encoding
  only the four flags — **no name, no unique identifier, nothing that can
  track the wearer**. Every badge is identical, so two wearers cannot be
  told apart, and therefore cannot be traced.
- **Place wristband / lanyard**: the pilot place (coworking space, gym,
  residence) hands them out at the entrance, like a visitor badge. The
  place makes the effort, not the bystander — this answers Koelle's
  point 2. Handed back on the way out.
- **BLE badge** (already in the spec): for people who want the active
  signal without a phone, with a rotating ephemeral identifier like the
  phone's.

## Non-negotiable rules

- **Generic or nothing.** A printed QR code is copyable by nature, so it
  proves no identity and must contain none. It only says "someone here
  refuses". In scene mode (v1) that is enough: an honouring camera blurs
  every detected face without working out who emitted the signal.
- **Visible to humans too.** The badge speaks to people before it speaks
  to machines. Someone filming with glasses must understand it without
  scanning anything.
- **Never mandatory.** No badge means the place's / device's default
  protection applies — not consent. The badge adds an explicit refusal;
  it does not create the right to be protected.
- **No named receipt.** A printed badge cannot receive a receipt. The
  receipt stays with the place (anonymous pilot counters) or with the
  phone / BLE badge when there is one.

## What it changes for the Paris pilot

- The place no longer needs visitors to have the app: a basket of badges
  at the front desk is enough for the demo.
- The 60-second demo video becomes filmable without a second phone:
  badge visible → face blurred live.
- PERIMETER then covers phone, printed badge, place wristband and
  gesture — Koelle's "come-as-you-are" alongside the machine signal.

## Next step

Produce a printable template (front pictogram + generic QR) and test
readability at 2 metres with people who have never seen PERIMETER,
before any pilot place hands one out.
