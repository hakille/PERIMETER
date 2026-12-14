# Issue #216 — brouillon de relance (NON POSTÉ)

**Statut :** brouillon local, 2026-12-14. **NON POSTÉ — rien n'a
été posté, rien ne sera posté sans décision explicite d'Amadou.**
Aligné sur la sémantique v1 « mode scène » décidée le 2026-12-14
(`../docs/vision/DECISION-SEMANTIQUE.md`).
À relire et à poster uniquement sur décision explicite d'Amadou,
depuis son compte. Le texte proposé est en anglais (langue de
l'issue et du groupe de travail). Il apporte trois éléments
nouveaux plutôt qu'une relance vide : une correction factuelle
(accès caméra brut), une simplification de design (protection
par présence), et une surface API minimale à critiquer.

**Avant de poster — checklist :**

- [ ] Relire le texte de l'issue #216 telle qu'elle est en ligne
      et vérifier qu'aucun commentaire humain n'est arrivé entre
      temps (état « aucun commentaire » donné le 2026-12-14, non
      revérifié dans cette session).
- [ ] Vérifier que les liens du repo pointent sur les bons
      fichiers (`SPEC-OPENXR.md` v0.1 dit encore « per person »
      et « apps never see raw camera frames » : le commentaire
      ci-dessous corrige les deux, donc soit mettre la v0.1 à
      jour avant, soit assumer la correction dans le commentaire
      — le brouillon l'assume explicitement).
- [ ] Ne pas mentionner l'introduction MSF / Miguel Seabra Melo
      dans l'issue publique : canal séparé, pas d'argument
      d'autorité dans un fil technique.
- [ ] Poster une seule fois, puis laisser le fil vivre ; pas de
      relance supplémentaire sans contenu nouveau.

---

## Texte proposé (à copier tel quel après relecture)

> Following up with three updates since the original mapping
> note — including one correction to my own document, which I
> would rather make myself.
>
> **1. Correction: apps can now get raw camera frames, so
> OpenXR alone is not the enforcement point.**
> `SPEC-OPENXR.md` §1 says "in OpenXR, apps never see raw camera
> frames" and builds the mapping on the runtime owning
> passthrough. That is still true for `XR_FB_passthrough` and
> `XR_ANDROID_passthrough_camera_state`, but it is no longer
> true of the system: Meta's Passthrough Camera API gives apps
> the forward RGB cameras through Android Camera2 (outside
> OpenXR, `horizonos.permission.HEADSET_CAMERA`), and
> `XR_BD_camera_image` exposes camera images inside OpenXR as a
> vendor extension. If the runtime blurs passthrough while the
> same app reads unblurred frames through Camera2, the
> protection is bypassed by construction. So the honest mapping
> is: enforcement belongs in the OS camera service, with OpenXR
> as one governed surface among others — and the interesting
> question for this group is what the OpenXR part should be.
>
> **2. Decision: presence-based protection (scene mode), not
> per-person attribution.**
> The original note said the runtime decides "per person in
> view". That was hand-waving: a BLE signal says *a* protected
> person is nearby, not *which* visible person it is, and
> correlating an ephemeral ID to a detected face would mean
> identifying exactly the people who asked not to be. Decided
> semantics for the first version (2026-12-14): while a valid
> `no-face` signal is heard nearby,
> the runtime blurs **all** detected faces in passthrough and
> in any camera feed delivered to apps; likewise `no-voice`
> suspends transcription/raw-audio retention rather than
> diarising voices. Over-blurring is the stated price of
> non-identification, and it makes the runtime logic binary
> (presence + union of flags) instead of identity tracking.
> Per-person protection is future research only (it would need a
> non-identifying association mechanism, adversarial evaluation
> and real-device measurements); it is not a promise of this
> version, and scene mode remains the mandatory fallback
> whenever association would be uncertain.
> Signal details are unchanged: 10-byte BLE advertisement
> (unsigned hint — blur on doubt), full signed signal over GATT
> for a verifiable receipt, ephemeral ID rotating every
> 15 minutes, no face database, no server.
>
> **3. Minimal app-facing surface, for criticism.**
> Protection must not depend on app opt-in: an app that never
> enables anything still receives blurred feeds. The extension
> (working name only, `XR_<AUTHOR>_bystander_privacy`) would
> only let cooperating apps *know*: system properties
> (supported flags, whether protection is app-independent,
> signed-receipt support), a state query + change event
> (inactive / listening / active, union of active flags, count
> capped at "2+" so the count itself does not leak information
> about bystanders), and nothing else — no ephemeral IDs, no
> positions, no way to disable protection. The receipt to the
> protected person stays outside OpenXR (BLE GATT read of a
> runtime-signed receipt; it proves origin and consistency with
> the signal, not that a runtime could not lie — that limit is
> documented in the project and I will not oversell it).
> An alternative worth considering, following the
> `XR_EXT_aosp_hand_tracking_permission` precedent, is to
> standardise no API at all: just the expected runtime behaviour
> and/or a permission string, with policy left to the OS.
>
> **Questions for implementers, in order of importance:**
> 1. Is there any existing work on bystander/third-party
>    protection in the WG that I have missed? My search found
>    wearer-facing tracking extensions and environment-facing
>    scene surfaces, but nothing about the people around the
>    wearer.
> 2. Which level is the right one: an app-facing extension as
>    sketched above, documented runtime behaviour, or purely an
>    OS matter that OpenXR should stay out of?
> 3. For one runtime you know well: which rows of the mapping
>    (listen, blur in composition, suppress scene
>    mesh/persistence, indicator, receipt) are already possible
>    internally, and which are blocked, and by what?
>
> Smallest useful next step remains the same: a short mapping
> note from one runtime implementer. No commitment asked.
> Updated mapping draft: [link — only once it is actually
> published; do not post this sentence with a placeholder].
> Original: https://github.com/hakille/PERIMETER
> (`SPEC-OPENXR.md`, `SPEC.md`, `SPEC-V2.md`, `SPEC-GATT.md`,
> `VERIFY.md`).

---

## Notes de rédaction (ne pas poster)

- `[link]` : à remplacer par le lien du mapping v2 **une fois
  poussé** — aucun push n'a été fait dans cette session, donc
  soit pousser `openxr/OPENXR-MAPPING-V2.md` avant de poster
  (décision séparée), soit retirer la phrase et garder le lien
  repo existant.
- Le ton assume les corrections avant qu'on les oppose : c'est
  délibéré, un implémenteur qui voit l'auteur corriger son
  propre document prend la suite plus au sérieux.
- Aucune affirmation d'accord, de partenariat ou de droit :
  conforme aux lignes rouges du projet (SPEC.md §8).
- Longueur : ~650 mots. C'est long pour un commentaire, mais
  c'est le contenu nouveau qui justifie la relance ; si Amadou
  préfère court, couper le §3 en gardant les 3 questions.
