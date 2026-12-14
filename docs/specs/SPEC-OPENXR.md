# PERIMETER × OpenXR — mapping draft (v0.1)

**Status:** discussion draft, not a standard, not an OpenXR
extension, and **no agreement with Khronos or any runtime
vendor**. Written after Khronos suggested (8 December 2026)
that OpenXR is the natural integration point for PERIMETER,
especially where runtimes handle camera and passthrough access.
Discussed in KhronosGroup/OpenXR-Docs issue #216.

This document asks one question: *where would a "do not
sense me" signal fit in OpenXR?* It proposes an answer and
lists what is still unknown. Nothing here claims OpenXR
supports PERIMETER today.

## 1. Why the runtime, not the app

In OpenXR, apps never see raw camera frames. The runtime
owns passthrough, scene capture and (where it exists)
recording. So a "do not sense me" signal cannot be honoured
by an app alone: it has to be honoured where the frames
flow — in the runtime.

PERIMETER (see `SPEC.md`) is a small, local signal: a person
sets once that they do not want to be recorded, identified, or
retained (`no-face`, `no-voice`, `no-identify`, `no-retain`,
plus an authenticated `allow` list bound to a place key, with
expiry). A person's signal travels over BLE broadcast (10-byte
ad, `SPEC-V2.md` §2) and GATT (`SPEC-GATT.md`), rotating every
15 minutes; `/.well-known/perimeter` is reserved to places.
Protection semantics in v1 are **scene mode** (`SPEC.md` §7.1):
a valid signal protects the whole scene; per-person pairing is
a v2+ roadmap item, never a v1 promise.
The runtime is the component that can listen for it, decide,
and act — before any frame is stored or shown.

## 2. Proposed mapping

| PERIMETER step | Where it lands in OpenXR |
|---|---|
| Listen for the signal | Runtime, while a session is running and cameras are live. BLE scan at low rate, a few metres — nearby people only. The runtime already runs the sensor stack; the scan is part of it. |
| Decide | Runtime, scene mode in v1: presence of a signal protects the whole scene, without identifying the emitter. Per-person matching is a v2+ roadmap item, to be demonstrated. |
| Protect scene in passthrough | Runtime, in the passthrough composition itself (v1 scene mode: whole frame/all faces masked or capture paused). Per-person blur is v2+. |
| Do not identify | Runtime: no face recognition, no identity lookup, no name shown for a protected person, even if the runtime would normally identify other people. |
| Do not retain | Runtime: no frame, audio sample, or mesh of a protected person is written — not on the device, not in a vendor cloud. `no-retain` also covers spatial captures and recordings. |
| Receipt | Declarative receipt with `"pairing":"scene"` ("signal present — scene protected, declared stored: 0"); signature attributes the declaration, not honesty. Verifiable locally (`VERIFY.md`). |
| Indicator | To claim PERIMETER support, an effective recording indicator should be shown; the EDPB recommends effective, hard-to-circumvent indicators — not an obligation to honour PERIMETER, which neither CNIL nor EDPB approved or requested. Wording must say "scene protected", never "N people protected" (no per-person claim in v1). |

## 3. What this is NOT

- Not an app-level API: apps should not receive unprotected
  scene frames and "promise" to protect them afterwards.
- Not a legal right: PERIMETER is a voluntary technical
  signal, like `robots.txt` (`SPEC.md` §8). It does not
  create a right and does not replace consent or data
  protection law.
- Not a face database: no central registry of opted-out
  faces, no upload, no tracking (`VISION.md`, red lines).
- Not a new sensor permission: the runtime already has the
  cameras; this is about what it does with what they see.

## 4. Open questions for the working group

1. **Extension or runtime behaviour?** Does this need a
   named OpenXR extension, or is it runtime behaviour that
   runtimes adopt and document (like recording indicators)?
2. **Passthrough access.** Passthrough composition is
   runtime-internal today. Is there an extension point where
   a "protected person" region can be marked for blurring,
   or does this stay entirely inside the runtime?
3. **Receipt channel.** The GATT receipt read (`SPEC-GATT.md`)
   works phone-to-phone today. Is there a place for a runtime
   to hand a receipt to a nearby device, or does that stay
   outside OpenXR?
4. **Scope of "sense".** Cameras are the start. Voice
   (`no-voice`) and scene meshes raise the same question for
   microphones and spatial capture — same signal, same
   decision, or separate handling?
5. **Verification.** How would a runtime demonstrate it
   honours the signal, in a way a bystander can check?
   (PERIMETER's answer today: a locally verifiable receipt,
   `VERIFY.md` — but a runtime-level test is still open.)

## 5. Smallest next step

A short mapping note from a runtime implementer: which of
the rows in §2 is already possible in their runtime, which
is not, and what is missing. No code, no commitment — just
the map. That note is what issue #216 is asking for.

## References

- `SPEC.md` — PERIMETER-1 signal format and rules
- `SPEC-V2.md` §2 — BLE broadcast (10-byte ad)
- `SPEC-GATT.md` — GATT full-signal read and receipt
- `VERIFY.md` — what a verified receipt does and does not prove
- `GLASSES.md` §3.2 — headsets: blur in passthrough
- KhronosGroup/OpenXR-Docs issue #216
- Repo: https://github.com/hakille/PERIMETER
