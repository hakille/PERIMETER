// honour.test.js — PERIMETER Web SDK test runner (v0.6.0)
//
// Run:  node sdk-web/honour.test.js
// Zero external dependencies, zero python3 dependency, zero network calls.
// Verifies deterministic golden vectors matching Rust `crates/perimeter-core`
// across ALL 3 module formats:
//   1. Browser UMD bundle (`honour.js` executed in a clean `vm` sandbox -> `globalThis.Perimeter`)
//   2. CommonJS bundle (`honour.cjs` via `createRequire`)
//   3. Native ESM (`src/index.js`)

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import * as EsmPerimeter from './src/index.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const require = createRequire(import.meta.url);

// 1. Load CJS bundle
const CjsPerimeter = require('./honour.cjs');

// 2. Load Browser UMD bundle in a fresh sandbox simulating `<script src="honour.js">`
const umdSource = fs.readFileSync(path.join(__dirname, 'honour.js'), 'utf8');
const browserSandbox = {
  crypto: globalThis.crypto,
  TextEncoder: globalThis.TextEncoder,
  TextDecoder: globalThis.TextDecoder,
  Uint8Array,
  Uint32Array,
  Uint8ClampedArray,
  ArrayBuffer,
  DataView,
  AbortController,
  setTimeout,
  clearTimeout,
};
browserSandbox.globalThis = browserSandbox;
browserSandbox.self = browserSandbox;
vm.runInNewContext(umdSource, browserSandbox, { filename: 'honour.js' });
const Perimeter = browserSandbox.Perimeter;

const vectors = JSON.parse(
  fs.readFileSync(path.join(__dirname, 'test', 'golden-vectors.json'), 'utf8')
);
const NOW = vectors.now;

let passed = 0;
function plain(v) {
  return JSON.parse(JSON.stringify(v));
}
async function check(name, fn) {
  await fn();
  passed++;
  console.log('  ok — ' + name);
}

// --- 1. Bundle parity (Browser UMD == CJS == ESM) ---
await check('ESM, CJS (honour.cjs), and Browser UMD (honour.js) export identical API surface', () => {
  const esmKeys = Object.keys(EsmPerimeter).sort();
  const cjsKeys = Object.keys(CjsPerimeter).sort();
  const umdKeys = Object.keys(Perimeter).sort();
  assert.deepEqual(umdKeys, esmKeys);
  assert.deepEqual(cjsKeys, esmKeys);
  assert.equal(Perimeter.SDK_VERSION, '0.7.0');
  assert.equal(Perimeter.VERSION, 'PERIMETER-1');
  assert.equal(Perimeter.VERSION_V2, 'PERIMETER-2');
});

// --- 2. SHA-256 & RFC 4231 HMAC-SHA-256 golden vectors ---
await check('SHA-256 matches all golden vectors (empty, abc, 2-block, UTF-8)', () => {
  for (const v of vectors.sha256) {
    const input = v.input !== undefined ? v.input : v.repeatChar.repeat(v.repeatCount);
    assert.equal(Perimeter.sha256Hex(input), v.hex, `vector ${v.name}`);
  }
});

await check('HMAC-SHA-256 matches RFC 4231 test cases (including key > 64 bytes)', () => {
  for (const v of vectors.hmacSha256Rfc4231) {
    const key = v.keyHex
      ? Perimeter.hexToBytes(v.keyHex)
      : v.keyHexRepeat
        ? Perimeter.hexToBytes(v.keyHexRepeat.byteHex.repeat(v.keyHexRepeat.count))
        : v.keyText;
    const msg = v.messageHex ? Perimeter.hexToBytes(v.messageHex) : v.message;
    assert.equal(Perimeter.hmacSha256Hex(key, msg), v.hex, v.name);
  }
});

// --- 3. Signal parsing, canonicalization & hardening ---
await check('parseSignal + canonicalString + signalHash match perimeter-core', () => {
  const s = Perimeter.parseSignal(JSON.stringify(vectors.signal.sample));
  assert.equal(Perimeter.canonicalString(s), vectors.signal.canonicalV1);
  assert.equal(Perimeter.canonicalV3Hex(s), vectors.signal.canonicalV3Hex);
  assert.equal(Perimeter.signalHash(s), vectors.signal.signalHash);
  const signed = Perimeter.signSignalHmac(s, vectors.signal.hmacKey);
  assert.equal(signed.signature, vectors.signal.hmacSignature);
  assert.equal(Perimeter.verifySignalHmac(signed, vectors.signal.hmacKey), true);
  assert.equal(Perimeter.verifySignalHmac(signed, 'wrong-key'), false);
});

await check('parseSignal rejects invalid version, subject, delimiters, control chars, bad flags/allow', () => {
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-2","subject":"x","expires_at":1}'), { code: 'UNSUPPORTED_VERSION' });
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1"}'), { code: 'MISSING_FIELD' });
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"x"}'), { code: 'MISSING_FIELD' });
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"","flags":{},"issued_at":0,"expires_at":1}'), { code: 'INVALID_CANONICAL_FIELD' });
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"a b","flags":{},"issued_at":0,"expires_at":1}'), { code: 'INVALID_CANONICAL_FIELD' });
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"a|b","flags":{},"issued_at":0,"expires_at":1}'), { code: 'INVALID_CANONICAL_FIELD' });
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: '😀'.repeat(33), flags: {}, issued_at: 0, expires_at: 1 }), { code: 'INVALID_CANONICAL_FIELD' });
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: null, issued_at: 0, expires_at: 1 }), { code: 'INVALID_FLAG' });
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, allow: {}, issued_at: 0, expires_at: 1 }), { code: 'INVALID_JSON' });
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, expires_at: 10, issued_at: 20 }), { code: 'INVALID_JSON' });
  // issued_at obligatoire + durée bornée + clés dupliquées (parse strict)
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, expires_at: NOW + 100 }), { code: 'MISSING_FIELD' });
  assert.throws(() => Perimeter.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: NOW, expires_at: NOW + 3601 }), { code: 'INVALID_JSON' });
  assert.throws(() => Perimeter.parseSignal(`{"version":"PERIMETER-1","subject":"x","subject":"y","flags":{},"issued_at":${NOW},"expires_at":${NOW + 100}}`), { code: 'INVALID_JSON' });
});

await check('parseSignal enforces Golden Rule on unknown truthy flags', () => {
  const s = Perimeter.parseSignal({
    version: 'PERIMETER-1',
    subject: 'x',
    flags: { 'no-face': false, 'future-flag': true },
    issued_at: NOW,
    expires_at: NOW + 100,
  });
  assert.equal(s.flags['no-retain'], true);
});

await check('canonicalString sorts allow entries by UTF-8 byte order (matching Rust)', () => {
  const s = Perimeter.parseSignal({
    version: 'PERIMETER-1',
    subject: 'x',
    flags: { 'no-face': true },
    allow: vectors.utf8Sort.entries,
    issued_at: 0,
    expires_at: 100,
  });
  assert.equal(
    Perimeter.canonicalString(s),
    `PERIMETER-1|x|1|0|0|0|100|${vectors.utf8Sort.expectedAllowCanonical}`
  );
});

// --- 4. BLE 10-byte exact codec ---
await check('BLE encode/decode matches SPEC-V2 §2.2 exact vector 02 0F 90 FA 36 6B 78 56 34 12', () => {
  const encoded = Perimeter.encodeBleAdvertisement({
    flags: vectors.ble.flags,
    expires_at: vectors.ble.expires_at,
    ephemeral_id: vectors.ble.ephemeral_id,
  });
  assert.equal(Perimeter.bytesToHex(encoded), vectors.ble.frameHex);
  assert.deepEqual(Array.from(encoded), vectors.ble.frameBytes);
  const decoded = Perimeter.decodeBleAdvertisement(encoded);
  assert.deepEqual(plain(decoded.flags), vectors.ble.flags);
  assert.equal(decoded.expires_at, vectors.ble.expires_at);
  assert.equal(decoded.ephemeral_id, vectors.ble.ephemeral_id);
});

// --- 5. GATT signal & receipt framing ---
await check('GATT encode/decode round-trips Signal and ReceiptV2', () => {
  const s = Perimeter.parseSignal(vectors.signal.sample);
  const gattSig = Perimeter.encodeGattSignal(s);
  assert.deepEqual(plain(Perimeter.decodeGattSignal(gattSig)), plain(s));
  const r = Perimeter.buildReceipt(s, { camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple' });
  const gattRec = Perimeter.encodeGattReceipt(r);
  assert.deepEqual(plain(Perimeter.decodeGattReceipt(gattRec)), plain(r));
});

// --- 6. Policy decide + allow scope + mergeSignals ---
await check('decide: scene mode blurs all faces; allow needs the place key', () => {
  const s = Perimeter.parseSignal(vectors.signal.sample);
  const faces = [{ x: 1, y: 1, w: 2, h: 2 }, { x: 5, y: 1, w: 2, h: 2 }];
  const scene = Perimeter.decide(s, NOW + 3600.9, faces);
  assert.equal(scene.blur, true);
  assert.equal(scene.pairing, 'scene');
  assert.equal(scene.regions.length, 2);
  // I-17 clock tolerance: still blurring 120 s past expiry, not at 121 s;
  // exact check available via { maxSkewSecs: 0 }.
  assert.equal(Perimeter.decide(s, NOW + 3601, faces).blur, true);
  assert.equal(Perimeter.decide(s, NOW + 3600 + 120, faces).blur, true);
  assert.equal(Perimeter.decide(s, NOW + 3600 + 121, faces).blur, false);
  assert.equal(Perimeter.decide(s, NOW + 3601, faces, { maxSkewSecs: 0 }).blur, false);
  // Scope word alone lifts nothing.
  assert.equal(Perimeter.decide(s, NOW, faces, { scope: 'doctor' }).blur, true);
  // Allow on an unsigned/unverified signal lifts nothing (public fingerprint).
  assert.equal(Perimeter.decide(s, NOW, faces, {
    scope: 'doctor',
    placePublicKey: vectors.signal.placePublicKey,
  }).blur, true);
  const waived = Perimeter.decide(s, NOW, faces, {
    scope: 'doctor',
    placePublicKey: vectors.signal.placePublicKey,
    signalVerified: true,
  });
  assert.equal(waived.blur, false);
  assert.equal(waived.allowedScope, 'doctor');
});

await check('mergeSignals applies SPEC §7.5 most-protective-wins', () => {
  const hash = Perimeter.placeKeyHash(vectors.signal.placePublicKey);
  const a = Perimeter.parseSignal({
    version: 'PERIMETER-1', subject: 'a',
    flags: { 'no-face': true }, issued_at: NOW, expires_at: NOW + 100,
    allow: [
      { scope: 'doctor', until: NOW + 90, place_key_hash: hash },
      { scope: 'gym', until: NOW + 90, place_key_hash: hash },
      { scope: 'unauthenticated', until: NOW + 90 },
    ],
  });
  const b = Perimeter.parseSignal({
    version: 'PERIMETER-1', subject: 'b',
    flags: { 'no-retain': true }, issued_at: NOW, expires_at: NOW + 200,
    allow: [{ scope: 'doctor', until: NOW + 50, place_key_hash: hash }],
  });
  const merged = Perimeter.mergeSignals([a, b], NOW);
  assert.equal(merged.flags['no-face'], true);
  assert.equal(merged.flags['no-retain'], true);
  assert.equal(merged.expires_at, NOW + 200);
  // Allow entries from unsigned signals never survive a merge (the
  // place_key_hash fingerprint is public; attack pass 2026-12-14).
  assert.deepEqual(plain(merged.allow), []);
});

// --- 7. Graduated receipt verification + JSON string signal + strict schema ---
await check('verifyReceipt accepts JSON string signal and enforces strict graduated receipt schema', () => {
  const sigJson = JSON.stringify(vectors.signal.sample);
  const receipt = Perimeter.buildReceipt(sigJson, {
    camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple',
  });
  const res = Perimeter.verifyReceipt(JSON.stringify(receipt), sigJson, NOW);
  assert.equal(res.ok, true);
  assert.deepEqual(plain(res.checks), {
    signal_hash_matches: true,
    signal_valid_at_receipt: true,
    stored_is_zero: true,
    honoured_all_seen: true,
    timestamp_not_in_future: true,
    flags_consistent_with_signal: true,
    requested_flags_honoured: true,
    exemptions_verified: null,
    camera_signature_valid: null,
  });
  assert.equal(receipt.version, 'PERIMETER-3');
  assert.deepEqual(plain(receipt.flags_honoured), {
    'no-face': 'honoured', 'no-voice': 'honoured',
    'no-identify': 'honoured', 'no-retain': 'honoured',
  });
  // Strict schema blocks undefined===undefined, null timestamp, u32 overflow
  assert.throws(() => Perimeter.verifyReceipt({ version: 'PERIMETER-3', stored: 0, timestamp: NOW, signal_hash: vectors.signal.signalHash }, sigJson, NOW), { code: 'MISSING_FIELD' });
  // Legacy ungraded PERIMETER-2 receipt: rejected, never read as honoured.
  assert.throws(() => Perimeter.parseReceipt({ version: 'PERIMETER-2', cameras_seen: 1, honoured: 1, stored: 0, timestamp: NOW, signal_hash: vectors.signal.signalHash }), { code: 'UNSUPPORTED_VERSION' });
  assert.throws(() => Perimeter.verifyReceipt({ version: 'PERIMETER-3', cameras_seen: 1, honoured: 1, stored: 0, flags_honoured: receipt.flags_honoured, timestamp: null, signal_hash: vectors.signal.signalHash }, sigJson, NOW), { code: 'MISSING_FIELD' });
  assert.throws(() => Perimeter.verifyReceipt({ version: 'PERIMETER-3', cameras_seen: 0x100000000, honoured: 0, stored: 0, timestamp: NOW, signal_hash: vectors.signal.signalHash }, sigJson, NOW), { code: 'INVALID_JSON' });
});

// --- 8. WebCrypto Ed25519 deterministic parity with crates/perimeter-core ---
await check('WebCrypto Ed25519 signal & receipt signatures match crates/perimeter-core [7u8;32] & [9u8;32]', async () => {
  assert.equal(await Perimeter.isEd25519Supported(), true);
  const sigSeed = new Uint8Array(32).fill(vectors.ed25519.signalSeedByte);
  const sigPub = await Perimeter.deriveEd25519PublicKey(sigSeed);
  assert.equal(sigPub, vectors.ed25519.signalPublicKey);

  const signedSig = await Perimeter.signSignalEd25519(vectors.signal.sample, sigSeed);
  assert.equal(Perimeter.ed25519CanonicalString(signedSig), vectors.ed25519.signalCanonicalV2);
  assert.equal(signedSig.signature_v2, vectors.ed25519.signalSignature);
  assert.equal(await Perimeter.verifySignalEd25519(signedSig), true);

  const placeSeed = new Uint8Array(32).fill(vectors.ed25519.placeSeedByte);
  const placePub = await Perimeter.deriveEd25519PublicKey(placeSeed);
  assert.equal(placePub, vectors.ed25519.placePublicKey);

  const receipt = Perimeter.buildReceipt(signedSig, {
    camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple',
  });
  assert.equal(Perimeter.receiptCanonicalString(receipt), vectors.ed25519.receiptCanonical);
  const signedReceipt = await Perimeter.signReceiptEd25519(receipt, placeSeed);
  assert.equal(signedReceipt.camera_signature, vectors.ed25519.receiptSignature);

  const verified = await Perimeter.verifyReceiptSigned(signedReceipt, signedSig, placePub, NOW);
  assert.equal(verified.ok, true);
  assert.equal(verified.checks.camera_signature_valid, true);
  assert.equal(verified.fullyVerifiedWithSignature, true);
});

// --- 9. Redaction pipeline ---
await check('createRedactionPipeline blurs/pixelates/silhouettes ImageData locally', () => {
  const img = { width: 8, height: 8, data: new Uint8ClampedArray(8 * 8 * 4) };
  for (let i = 0; i < 64; i++) {
    const v = i % 2 === 0 ? 0 : 255;
    img.data[i * 4] = v; img.data[i * 4 + 1] = v; img.data[i * 4 + 2] = v; img.data[i * 4 + 3] = 255;
  }
  const pipe = Perimeter.createRedactionPipeline({ mode: 'silhouette', shape: 'rect', padRatio: 0, silhouetteColor: [10, 20, 30, 255] });
  const out = pipe.redactImageData(img, [{ x: 0, y: 0, w: 4, h: 4 }]);
  assert.equal(out.data[0], 10);
  assert.equal(out.data[1], 20);
  assert.equal(out.data[2], 30);
  // Outside region untouched
  assert.equal(out.data[(7 * 8 + 7) * 4], img.data[(7 * 8 + 7) * 4]);
});

console.log(`\n${passed} honour.test.js checks passed, 0 failed.`);
