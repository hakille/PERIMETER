#!/usr/bin/env node
/**
 * Live WebAssembly smoke & cross-language parity test for `perimeter_wasm.wasm` (v0.7.0).
 * Runs the real compiled Rust + Ed25519 WASM binary inside Node's V8 engine.
 */

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { loadPerimeterWasm } from '../pkg/perimeter_wasm.mjs';
import * as sdk from '../../../sdk-web/src/index.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const wasmPath = path.resolve(__dirname, '../pkg/perimeter_wasm.wasm');

const wasmBytes = await readFile(wasmPath);
const wasm = await loadPerimeterWasm(wasmBytes);

// 1. Info
const info = wasm.info();
assert.equal(info.version, '0.7.0');
assert.equal(info.abi, 1);
assert.equal(info.ed25519_enabled, true);
console.log(`  ok — info: v${info.version}, abi=${info.abi}, ed25519=${info.ed25519_enabled} (${(wasmBytes.length / 1024).toFixed(1)} KB)`);

// 2. Full 12-invariant Rust security audit inside WebAssembly
const audit = wasm.audit();
assert.equal(audit.all_passed, true, `WASM audit failed: ${JSON.stringify(audit)}`);
assert.equal(audit.total, 12);
assert.equal(audit.passed, 12);
console.log(`  ok — audit: ${audit.passed}/${audit.total} Rust invariants passed inside WASM`);

// 3. Golden vectors inside WASM match sdk-web bit-for-bit
const vecs = wasm.vectors();
assert.equal(vecs.schema, 'perimeter-golden-vectors-v0.7');
assert.equal(vecs.ed25519.available, true);
assert.equal(sdk.sha256Hex('abc'), vecs.sha256.abc);
console.log('  ok — vectors: perimeter-golden-vectors-v0.7 verified in WASM');

// 4. BLE 10-byte encode + decode round-trip in WASM
const bleEnc = wasm.encodeBle(0x0f, 1798765200, 0x12345678);
assert.equal(bleEnc.ok, true);
assert.equal(bleEnc.hex, '020f90fa366b78563412');
const bleDec = wasm.decodeBle(sdk.hexToBytes(bleEnc.hex));
assert.equal(bleDec.ok, true);
assert.equal(bleDec.ephemeral_id, 0x12345678);
assert.equal(wasm.encodeBle(0xf0, 1798765200, 1).ok, false);
console.log('  ok — ble: encode/decode 020f90fa366b78563412 round-trip + reserved-bit rejection');

// 5. Signal & Receipt verification in WASM (including Ed25519 place signature!)
const sigJson = vecs.signal.compact_json;
const vs = wasm.verifySignal(sigJson, 1798761600, 0);
assert.equal(vs.ok, true);
assert.equal(vs.signal_hash, vecs.signal.signal_hash);

const jsReceipt = sdk.buildReceipt(sigJson, {
  camerasSeen: 2,
  honoured: 2,
  stored: 0,
  timestamp: 1798761600,
  placeId: 'cafe-lexemple',
});
const signedReceipt = await sdk.signReceiptEd25519(jsReceipt, vecs.ed25519.place_seed_hex);
const placePubKey = await sdk.deriveEd25519PublicKey(vecs.ed25519.place_seed_hex);
const vr = wasm.verifyReceipt(signedReceipt, sigJson, placePubKey, 1798761600);
assert.equal(vr.ok, true, `WASM verifyReceipt failed: ${JSON.stringify(vr)}`);
assert.equal(vr.fully_verified_with_signature, true);
console.log('  ok — verifyReceipt: WebCrypto-signed receipt verified by Rust Ed25519 verify_strict inside WASM');

// Tamper detection in WASM
const tampered = { ...signedReceipt, stored: 1 };
const vrBad = wasm.verifyReceipt(tampered, sigJson, placePubKey, 1798761600);
assert.equal(vrBad.ok, false);
console.log('  ok — verifyReceipt: tampered receipt rejected inside WASM');

// 6. OpenXR scene-mode evaluation in WASM (authenticated allow only)
const xrRegular = wasm.openxrEval({
  now_unix: 1798761600,
  scope: null,
  bystanders: [{ id: 1, distance_m: 2.0, face_region_2d: { x: 0, y: 0, w: 32, h: 32 }, signal_json: sigJson }],
});
assert.equal(xrRegular.ok, true);
assert.equal(xrRegular.pairing, 'scene');
assert.equal(xrRegular.scene_protected, true);
assert.equal(xrRegular.protected_bystander_count, 1);
assert.equal(xrRegular.passthrough_masks.length, 1);
assert.equal(xrRegular.mute_microphone, true);

// Scope word alone lifts nothing.
const xrWordOnly = wasm.openxrEval({
  now_unix: 1798761600,
  scope: 'doctor',
  bystanders: [{ id: 1, distance_m: 2.0, face_region_2d: { x: 0, y: 0, w: 32, h: 32 }, signal_json: sigJson }],
});
assert.equal(xrWordOnly.ok, true);
assert.equal(xrWordOnly.mute_microphone, true);
assert.equal(xrWordOnly.disable_face_recognition, true);

// Place key alone lifts nothing either: the golden signal is only
// HMAC-signed, and since the attack pass an exemption requires a
// verified Ed25519 signal signature (the place-key fingerprint is
// public and injectable by a relay). Unsigned allow = no exemption.
const xrUnsigned = wasm.openxrEval({
  now_unix: 1798761600,
  scope: 'doctor',
  place_public_key: 'aa'.repeat(32),
  bystanders: [{ id: 1, distance_m: 2.0, face_region_2d: { x: 0, y: 0, w: 32, h: 32 }, signal_json: sigJson }],
});
assert.equal(xrUnsigned.ok, true);
assert.equal(xrUnsigned.mute_microphone, true);
assert.equal(xrUnsigned.disable_face_recognition, true);

// Authenticated allow: same golden signal (bound to place key aa*32),
// now Ed25519-signed by its emitter — face/voice lifted,
// identify/retain never.
const signedSignal = await sdk.signSignalEd25519(
  sigJson,
  sdk.hexToBytes(vecs.ed25519.person_seed_hex),
);
const signedSigJson = sdk.serializeSignal(signedSignal, { compact: true });
const xrDoctor = wasm.openxrEval({
  now_unix: 1798761600,
  scope: 'doctor',
  place_public_key: 'aa'.repeat(32),
  bystanders: [{ id: 1, distance_m: 2.0, face_region_2d: { x: 0, y: 0, w: 32, h: 32 }, signal_json: signedSigJson }],
});
assert.equal(xrDoctor.ok, true);
assert.equal(xrDoctor.mute_microphone, false);
assert.equal(xrDoctor.disable_face_recognition, true);
assert.equal(xrDoctor.block_spatial_mesh_persistence, true);
assert.equal(xrDoctor.passthrough_masks[0].block_identification, true);
assert.equal(xrDoctor.passthrough_masks[0].mute_audio_sector, false);
assert.equal(xrDoctor.passthrough_masks[0].forbid_mesh_retention, true);
console.log('  ok — openxrEval: scene mode; scope word alone lifts nothing; authenticated allow lifts face/voice only');

// 7. Unlinkable Presence Commitment bit-for-bit parity (Rust WASM == sdk-web JS!)
const saltHex = '11'.repeat(32);
const wasmCommit = wasm.createCommitment(saltHex, vecs.signal.signal_hash, 'cafe-lexemple', 1798761600);
const jsCommit = sdk.createPresenceCommitment({
  saltHex,
  signalHash: vecs.signal.signal_hash,
  placeId: 'cafe-lexemple',
  timestamp: 1798761600,
});
assert.equal(wasmCommit.ok, true);
assert.equal(wasmCommit.commitment, jsCommit.commitment);
assert.equal(wasmCommit.nullifier, jsCommit.nullifier);
console.log(`  ok — commitment: WASM == sdk-web bit-for-bit (${wasmCommit.commitment.slice(0, 16)}…)`);

// 8. Also test sdk-web's wasm-bridge against the same WASM binary!
const bridge = await sdk.loadPerimeterWasm(wasmBytes);
assert.equal(bridge.info().version, '0.7.0');
assert.equal(bridge.audit().all_passed, true);
console.log('  ok — sdk-web wasm-bridge loads & executes perimeter_wasm.wasm cleanly');

console.log('\nALL 8 WASM SMOKE & CROSS-LANGUAGE PARITY CHECKS PASSED ✓');
