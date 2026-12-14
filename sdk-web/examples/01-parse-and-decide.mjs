// PERIMETER sdk-web example 1 — parse a signal, decide in SCENE mode.
// Run from a clean clone, no install, no network:
//   node sdk-web/examples/01-parse-and-decide.mjs
//
// v1 semantics are scene mode: while a valid signal is heard nearby, a
// honouring device blurs ALL detected faces and retains no identity.
// Per-person protection is a v2+ research roadmap, never a v1 promise.
// All data below is fictional; the clock is fixed for reproducibility.
import { decide, decideVerified, parseSignal, placeKeyHash, signSignalEd25519 } from '../src/index.js';

const NOW = 1798761600; // fixed example clock (2027-01-01T00:00:00Z)
const placePublicKey = 'aa'.repeat(32); // fictional place key (hex)

const signalJson = JSON.stringify({
  version: 'PERIMETER-1',
  subject: 'ephemeral-exemple-01',
  flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
  allow: [{ scope: 'doctor', until: NOW + 900, place_key_hash: placeKeyHash(placePublicKey) }],
  issued_at: NOW,
  expires_at: NOW + 900,
});

const signal = parseSignal(signalJson);
console.log(`parsed signal: subject=${signal.subject} expires_at=${signal.expires_at}`);

// Two faces detected locally (bounding boxes only — never uploaded).
const faceRects = [
  { x: 10, y: 20, w: 40, h: 40 },
  { x: 90, y: 24, w: 38, h: 38 },
];

const scene = decide(signal, NOW, faceRects);
console.log(`scene decision: pairing=${scene.pairing} blur=${scene.blur} regions=${scene.regions.length}`);
console.log(`reason: ${scene.reason}`);

// Pronouncing a scope word alone lifts nothing…
const wordOnly = decide(signal, NOW, faceRects, { scope: 'doctor' });
console.log(`scope word only: blur=${wordOnly.blur} (still blurred — a word proves nothing)`);

// …and an unsigned allow naming the place key lifts nothing either:
// the fingerprint is public, anyone can inject it. Exemption requires
// the signal's own Ed25519 window signature to verify.
const unsigned = decide(signal, NOW, faceRects, { scope: 'doctor', placePublicKey });
console.log(`unsigned allow: blur=${unsigned.blur} (still blurred — fingerprint is public)`);

// Signed with the (fictional) window key, the authenticated allow
// waives no-face for that place only — never no-identify/no-retain.
const signed = await signSignalEd25519(signal, new Uint8Array(32).fill(7));
const waived = await decideVerified(signed, NOW, faceRects, { scope: 'doctor', placePublicKey });
console.log(`authenticated allow: blur=${waived.blur} allowedScope=${waived.allowedScope}`);

// Clock tolerance (I-17): still blurring 120 s past expiry, not at 121 s.
console.log(`at expires_at+120: blur=${decide(signal, NOW + 900 + 120, faceRects).blur}`);
console.log(`at expires_at+121: blur=${decide(signal, NOW + 900 + 121, faceRects).blur}`);
