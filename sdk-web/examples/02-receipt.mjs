// PERIMETER sdk-web example 2 — build, sign and verify a receipt,
// and watch a tampered receipt fail.
//   node sdk-web/examples/02-receipt.mjs
// Exit code is 0 when the example itself ran correctly; the tamper case
// prints an explicit "FAILED (expected)" line — that failure is the point.
// All data is fictional; the place seed is a fixed test seed, never a
// real key. No network.
import {
  buildReceipt,
  deriveEd25519PublicKey,
  parseSignal,
  serializeReceipt,
  signReceiptEd25519,
  verifyReceipt,
  verifyReceiptSigned,
} from '../src/index.js';

const NOW = 1798761600;
const signal = parseSignal({
  version: 'PERIMETER-1',
  subject: 'ephemeral-exemple-01',
  flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
  allow: [],
  issued_at: NOW,
  expires_at: NOW + 900,
});

// Honest defaults: clock "untrusted", place_key "unverified" — declare
// trusted/verified only with a synchronised clock / verified place key.
// Graduated receipt (PERIMETER-3): flags_honoured defaults to every
// requested flag "honoured"; pass flagsHonoured: { 'no-retain':
// 'not-honoured' } to declare partial honour — verification then
// refuses ok and names the flag. No global "protected" boolean.
const receipt = buildReceipt(signal, {
  camerasSeen: 2,
  honoured: 2,
  stored: 0,
  timestamp: NOW,
  placeId: 'cafe-lexemple',
});
console.log(`receipt: ${serializeReceipt(receipt)}`);

const check = verifyReceipt(receipt, signal, NOW);
console.log(`verifyReceipt: ok=${check.ok} declarations=${JSON.stringify(check.declarations)}`);
console.log(`flags_honoured: ${JSON.stringify(check.flags_honoured)}`);
console.log(`warnings (surfaced, never silent): ${check.warnings.join(', ') || 'none'}`);

// Sign with the place key (fixed test seed [9;32]) and verify the signature.
const placeSeed = new Uint8Array(32).fill(9);
const placePublicKey = await deriveEd25519PublicKey(placeSeed);
const signed = await signReceiptEd25519(receipt, placeSeed);
const signedCheck = await verifyReceiptSigned(signed, signal, placePublicKey, NOW);
console.log(
  `signed receipt: ok=${signedCheck.ok} fullyVerifiedWithSignature=${signedCheck.fullyVerifiedWithSignature}`
);

// Tamper: claim 1 camera stored something, keep the old signature.
const tampered = { ...signed, stored: 1 };
const tamperedCheck = await verifyReceiptSigned(tampered, signal, placePublicKey, NOW);
console.log(
  `tampered receipt: ok=${tamperedCheck.ok} signature_valid=${tamperedCheck.checks.camera_signature_valid} — FAILED (expected: tampering is detected)`
);
if (tamperedCheck.ok) {
  console.error('ERROR: tampered receipt verified — this must never happen');
  process.exit(1);
}
