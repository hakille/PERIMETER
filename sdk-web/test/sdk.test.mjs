/**
 * Comprehensive test suite for `@perimeter-protocol/sdk-web` (v0.6.0).
 * Run: `node --test sdk-web/test/sdk.test.mjs`
 */

import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

import * as SDK from '../src/index.js';
import * as BLE from '../src/ble.js';
import * as GATT from '../src/gatt.js';
import * as CRYPTO from '../src/crypto.js';
import * as RECEIPT from '../src/receipt.js';
import * as REDACTION from '../src/redaction.js';
import * as BLUETOOTH from '../src/bluetooth.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const require = createRequire(import.meta.url);

const vectors = JSON.parse(fs.readFileSync(path.join(__dirname, 'golden-vectors.json'), 'utf8'));
const NOW = vectors.now;

// ============================================================================
// 1. Exports & Subpath / UMD / CJS Parity
// ============================================================================

test('ESM barrel, CJS honour.cjs, and Browser UMD honour.js have 100% identical exports', () => {
  const cjs = require('../honour.cjs');
  const umdCode = fs.readFileSync(path.join(__dirname, '..', 'honour.js'), 'utf8');
  const sandbox = {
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
  sandbox.globalThis = sandbox;
  vm.runInNewContext(umdCode, sandbox);
  const umd = sandbox.Perimeter;

  const esmNames = Object.keys(SDK).sort();
  assert.deepEqual(Object.keys(cjs).sort(), esmNames);
  assert.deepEqual(Object.keys(umd).sort(), esmNames);
  assert.ok(esmNames.length >= 60);

  // Verify subpath modules match barrel references
  assert.equal(BLE.encodeBleAdvertisement, SDK.encodeBleAdvertisement);
  assert.equal(GATT.encodeGattSignal, SDK.encodeGattSignal);
  assert.equal(CRYPTO.sha256Hex, SDK.sha256Hex);
  assert.equal(RECEIPT.verifyReceiptChain, SDK.verifyReceiptChain);
  assert.equal(REDACTION.createRedactionPipeline, SDK.createRedactionPipeline);
  assert.equal(BLUETOOTH.createBleScanner, SDK.createBleScanner);
});

test('Protocol constants match Rust perimeter-core exactly', () => {
  assert.equal(SDK.VERSION, 'PERIMETER-1');
  assert.equal(SDK.VERSION_V2, 'PERIMETER-2');
  assert.equal(SDK.PERIMETER_BLE_SERVICE_UUID, '50455249-4D45-5445-5200-000000000001');
  assert.equal(SDK.PERIMETER_GATT_SIGNAL_CHAR_UUID, '50455249-4D45-5445-5200-000000000002');
  assert.equal(SDK.PERIMETER_GATT_RECEIPT_CHAR_UUID, '50455249-4D45-5445-5200-000000000003');
  assert.equal(SDK.BLE_ADVERTISEMENT_VERSION, 0x02);
  assert.equal(SDK.BLE_ADVERTISEMENT_LEN, 10);
  assert.equal(SDK.EPHEMERAL_ID_ROTATION_SECS, 900);
  assert.equal(SDK.ED25519_KEY_LIFETIME_SECS, 2592000);
  assert.equal(SDK.ED25519_GRACE_SECS, 604800);
  assert.equal(SDK.GATT_MAX_PAYLOAD_BYTES, 770);
  assert.equal(SDK.MAX_SIGNAL_JSON_BYTES, 768);
  assert.equal(SDK.MAX_SIGNAL_LIFETIME_SECS, 3600);
  assert.equal(SDK.MAX_ALLOW_ENTRIES, 8);
  assert.equal(SDK.IDENTIFIER_ROTATION_SECS, 900);
  assert.equal(SDK.WINDOW_KEY_LIFETIME_SECS, 900);
  assert.equal(SDK.PAIRING_MODE_SCENE, 'scene');
  assert.equal(SDK.GATT_SESSION_TIMEOUT_SECS, 5);
});

// ============================================================================
// 2. Crypto Primitives (SHA-256, HMAC, UTF-8, Constant-time, Ed25519)
// ============================================================================

test('SHA-256 & HMAC-SHA-256 match all golden & RFC 4231 vectors', () => {
  for (const v of vectors.sha256) {
    const input = v.input !== undefined ? v.input : v.repeatChar.repeat(v.repeatCount);
    assert.equal(SDK.sha256Hex(input), v.hex, v.name);
    assert.equal(SDK.bytesToHex(SDK.sha256Bytes(input)), v.hex, v.name);
  }
  for (const v of vectors.hmacSha256Rfc4231) {
    const key = v.keyHex
      ? SDK.hexToBytes(v.keyHex)
      : v.keyHexRepeat
        ? SDK.hexToBytes(v.keyHexRepeat.byteHex.repeat(v.keyHexRepeat.count))
        : v.keyText;
    const msg = v.messageHex ? SDK.hexToBytes(v.messageHex) : v.message;
    assert.equal(SDK.hmacSha256Hex(key, msg), v.hex, v.name);
  }
});

test('UTF-8 fallback handles ASCII, multi-byte, emoji surrogate pairs, and unpaired surrogates -> U+FFFD', () => {
  const samples = ['', 'PERIMETER', 'café — été', '🛡️😀✨', '\ud800', '\udfff', '\ud83dabc', 'x\udc00y'];
  for (const s of samples) {
    const nativeBytes = new TextEncoder().encode(s);
    const fallbackBytes = SDK.utf8BytesFallback(s);
    assert.deepEqual(Array.from(fallbackBytes), Array.from(nativeBytes), `mismatch on ${JSON.stringify(s)}`);
  }
  // Verify unpaired high & low surrogates produce U+FFFD (EF BF BD)
  assert.deepEqual(Array.from(SDK.utf8BytesFallback('\ud800')), [0xef, 0xbf, 0xbd]);
  assert.deepEqual(Array.from(SDK.utf8BytesFallback('\udc00')), [0xef, 0xbf, 0xbd]);
});

test('utf8DecodeStrict rejects invalid UTF-8 sequences', () => {
  assert.equal(SDK.utf8DecodeStrict(SDK.utf8Bytes('café 🛡️')), 'café 🛡️');
  assert.throws(() => SDK.utf8DecodeStrict(new Uint8Array([0xff, 0xfe])), { code: 'INVALID_GATT_PAYLOAD' });
  assert.throws(() => SDK.utf8DecodeStrict(new Uint8Array([0xc0, 0xaf])), { code: 'INVALID_GATT_PAYLOAD' });
  assert.throws(() => SDK.utf8DecodeStrict(new Uint8Array([0xed, 0xa0, 0x80])), { code: 'INVALID_GATT_PAYLOAD' });
});

test('constantTimeEqual compares strings and byte arrays accurately', () => {
  assert.equal(SDK.constantTimeEqual('abc', 'abc'), true);
  assert.equal(SDK.constantTimeEqual('abc', 'abd'), false);
  assert.equal(SDK.constantTimeEqual('abc', 'abcd'), false);
  assert.equal(SDK.constantTimeEqual(new Uint8Array([1, 2, 3]), new Uint8Array([1, 2, 3])), true);
  assert.equal(SDK.constantTimeEqual(new Uint8Array([1, 2, 3]), new Uint8Array([1, 2, 4])), false);
});

test('Ed25519 WebCrypto matches Rust [7u8;32] & [9u8;32], detects tampering, and refuses honestly when unavailable', async () => {
  assert.equal(await SDK.isEd25519Supported(), true);

  const seed7 = new Uint8Array(32).fill(7);
  const pub7 = await SDK.deriveEd25519PublicKey(seed7);
  assert.equal(pub7, vectors.ed25519.signalPublicKey);

  const signed = await SDK.signSignalEd25519(vectors.signal.sample, seed7);
  assert.equal(signed.sig_alg, 'ed25519');
  assert.equal(signed.public_key, vectors.ed25519.signalPublicKey);
  assert.equal(signed.signature_v2, vectors.ed25519.signalSignature);
  assert.equal(await SDK.verifySignalEd25519(signed), true);

  // Tampered flag -> invalid
  const tampered = { ...signed, flags: { ...signed.flags, 'no-face': false } };
  assert.equal(await SDK.verifySignalEd25519(tampered), false);

  // Tampered signature byte -> invalid
  const badSigHex = (signed.signature_v2[0] === '4' ? '5' : '4') + signed.signature_v2.slice(1);
  assert.equal(await SDK.verifySignalEd25519({ ...signed, signature_v2: badSigHex }), false);

  // Wrong public key -> invalid
  const otherPub = await SDK.deriveEd25519PublicKey(new Uint8Array(32).fill(8));
  assert.equal(await SDK.verifySignalEd25519({ ...signed, public_key: otherPub }), false);

  // Unsigned signal -> false (not error)
  assert.equal(await SDK.verifySignalEd25519(vectors.signal.sample), false);

  // Honest refusal when subtle/provider unavailable (SPEC-V2 §4.5 red line)
  assert.equal(await SDK.isEd25519Supported({ subtle: null }), false);
  await assert.rejects(
    () => SDK.deriveEd25519PublicKey(seed7, { subtle: null }),
    { code: 'ED25519_NOT_AVAILABLE' }
  );
  await assert.rejects(
    () => SDK.signSignalEd25519(vectors.signal.sample, seed7, { subtle: null }),
    { code: 'ED25519_NOT_AVAILABLE' }
  );
  await assert.rejects(
    () => SDK.verifySignalEd25519(signed, { subtle: null }),
    { code: 'ED25519_NOT_AVAILABLE' }
  );

  // Custom provider injection
  const mockProvider = {
    derivePublicKey: () => '11'.repeat(32),
    sign: () => '22'.repeat(64),
    verify: (_msg, pk, sig) => SDK.bytesToHex(pk) === '11'.repeat(32) && SDK.bytesToHex(sig) === '22'.repeat(64),
  };
  assert.equal(await SDK.isEd25519Supported({ provider: mockProvider }), true);
  const customSigned = await SDK.signSignalEd25519(vectors.signal.sample, seed7, { provider: mockProvider });
  assert.equal(customSigned.public_key, '11'.repeat(32));
  assert.equal(await SDK.verifySignalEd25519(customSigned, { provider: mockProvider }), true);
});

// ============================================================================
// 3. Signal Audit Fixes, Hardening, Serialization & .well-known
// ============================================================================

test('Signal subject enforces the closed token charset ^[a-z0-9][a-z0-9-]{0,63}$', () => {
  const ok = SDK.parseSignal({
    version: 'PERIMETER-1', subject: 'ephemeral-' + 'a'.repeat(32),
    flags: {}, issued_at: NOW, expires_at: NOW + 900,
  });
  assert.equal(ok.subject.length, 42);
  for (const bad of ['Alice', 'a_b', '😀'.repeat(4), 'a'.repeat(65), '-abc', '']) {
    assert.throws(
      () => SDK.parseSignal({
        version: 'PERIMETER-1', subject: bad, flags: {},
        issued_at: NOW, expires_at: NOW + 900,
      }),
      { code: 'INVALID_CANONICAL_FIELD' }
    );
  }
});

test('Signal rejects delimiter injection (|, :, ,) and ASCII control chars in subject and allow[].scope', () => {
  for (const bad of ['a|b', 'a:b', 'a,b', 'a\x00b', 'a\x1fb', 'a\x7fb', 'a\nb']) {
    assert.throws(
      () => SDK.parseSignal({ version: 'PERIMETER-1', subject: bad, flags: {}, issued_at: NOW - 100, expires_at: NOW }),
      { code: 'INVALID_CANONICAL_FIELD' }
    );
    assert.throws(
      () => SDK.parseSignal({
        version: 'PERIMETER-1', subject: 'ok', flags: {}, issued_at: NOW - 100, expires_at: NOW,
        allow: [{ scope: bad, until: NOW }],
      }),
      { code: 'INVALID_CANONICAL_FIELD' }
    );
  }
});

test('Signal enforces strict unsigned integers, issued_at <= expires_at, non-coerced flags/allow, and Golden Rule', () => {
  // Negative / float / unsafe integer expires_at, issued_at, allow[].until
  for (const badInt of [-1, 1.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1, '100']) {
    assert.throws(() => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: 0, expires_at: badInt }), { code: 'INVALID_JSON' });
    assert.throws(() => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, expires_at: 100, issued_at: badInt }), { code: 'INVALID_JSON' });
    assert.throws(() => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: 0, expires_at: 100, allow: [{ scope: 'doc', until: badInt }] }), { code: 'INVALID_JSON' });
  }
  // issued_at > expires_at
  assert.throws(
    () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, expires_at: 100, issued_at: 101 }),
    { code: 'INVALID_JSON' }
  );
  // Non-object flags rejected
  for (const badFlags of [null, [], 'no-face', 123, true]) {
    assert.throws(
      () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', issued_at: 0, expires_at: 100, flags: badFlags }),
      { code: badFlags === null ? 'MISSING_FIELD' : 'INVALID_FLAG' }
    );
  }
  // Non-boolean known flag rejected
  assert.throws(
    () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', issued_at: 0, expires_at: 100, flags: { 'no-face': 'yes' } }),
    { code: 'INVALID_FLAG' }
  );
  // Non-array allow rejected
  for (const badAllow of [{}, 'doctor', 42, true]) {
    assert.throws(
      () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: 0, expires_at: 100, allow: badAllow }),
      { code: 'INVALID_JSON' }
    );
  }
  // Golden Rule: unknown truthy flag sets no-retain = true; unknown falsy flag does not
  const sTruthy = SDK.parseSignal({
    version: 'PERIMETER-1', subject: 'x', issued_at: 0, expires_at: 100,
    flags: { 'no-face': false, 'no-gait': true },
  });
  assert.equal(sTruthy.flags['no-retain'], true);
  assert.equal(SDK.flagsAny(sTruthy), true);
  assert.equal(SDK.flagsNone(sTruthy), false);

  const sFalsy = SDK.parseSignal({
    version: 'PERIMETER-1', subject: 'x', issued_at: 0, expires_at: 100,
    flags: { 'no-face': false, 'no-gait': false },
  });
  assert.equal(sFalsy.flags['no-retain'], false);
  assert.equal(SDK.flagsNone(sFalsy), true);
});

test('Signal normalizes uppercase Ed25519 hex keys & signatures to lowercase', () => {
  const s = SDK.parseSignal({
    version: 'PERIMETER-1',
    subject: 'ephemeral-upper',
    flags: { 'no-face': true },
    issued_at: NOW,
    expires_at: NOW + 100,
    sig_alg: 'ed25519',
    public_key: 'AB'.repeat(32),
    signature_v2: 'CD'.repeat(64),
  });
  assert.equal(s.public_key, 'ab'.repeat(32));
  assert.equal(s.signature_v2, 'cd'.repeat(64));
  assert.ok(SDK.ed25519CanonicalString(s).endsWith('|' + 'ab'.repeat(32)));
});

test('serializeSignal preserves {"scope":...,"until":...} field ordering and supports compact mode', () => {
  const s = SDK.parseSignal({
    version: 'PERIMETER-1',
    subject: 'ephemeral-abc123',
    flags: { 'no-face': true },
    allow: [{ until: NOW + 100, scope: 'doctor' }], // reversed input keys
    issued_at: NOW,
    expires_at: NOW + 100,
  });
  const full = SDK.serializeSignal(s);
  assert.ok(full.includes('"allow":[{"scope":"doctor","until":' + (NOW + 100) + '}]'));
  assert.ok(full.includes('"issued_at":' + NOW));
  assert.ok(full.includes('"signature_v2":null'));

  const compact = SDK.serializeSignal(s, { compact: true });
  assert.ok(compact.includes('"allow":[{"scope":"doctor","until":' + (NOW + 100) + '}]'));
  assert.ok(compact.includes('"issued_at":' + NOW));
  assert.ok(!compact.includes('"signature"'));
  assert.deepEqual(SDK.parseSignal(compact), s);
});

test('Key rotation helpers match Rust 30-day lifetime and 7-day grace window', () => {
  assert.equal(SDK.needsKeyRotation(NOW, NOW + 29 * 86400), false);
  assert.equal(SDK.needsKeyRotation(NOW, NOW + 30 * 86400), true);
  assert.equal(SDK.oldKeyStillVerifiable(NOW, NOW + 7 * 86400), true);
  assert.equal(SDK.oldKeyStillVerifiable(NOW, NOW + 7 * 86400 + 1), false);
});

test('parseWellKnown is reserved to places; a person signal at a stable URL is rejected', () => {
  assert.throws(
    () => SDK.parseWellKnown(JSON.stringify(vectors.signal.sample)),
    { code: 'INVALID_JSON' }
  );

  const placeRes = SDK.parseWellKnown({
    version: 'PERIMETER-1',
    place_id: 'cafe-lexemple',
    honours: ['no-face', 'no-voice', 'no-identify', 'no-retain'],
    policy_url: 'https://cafe-lexemple.fr/perimeter',
    contact: 'bonjour@cafe-lexemple.fr',
    place_public_key: vectors.ed25519.placePublicKey.toUpperCase(),
  });
  assert.equal(placeRes.kind, 'place');
  assert.equal(placeRes.place.place_id, 'cafe-lexemple');
  assert.equal(placeRes.place.place_public_key, vectors.ed25519.placePublicKey);

  // Rejects delimiter in place_id, javascript: policy_url, bad public key
  assert.throws(
    () => SDK.parseWellKnown({
      version: 'PERIMETER-1', place_id: 'bad|place', honours: ['no-face'],
      policy_url: 'https://x.fr', contact: 'a@x.fr',
    }),
    { code: 'INVALID_CANONICAL_FIELD' }
  );
  assert.throws(
    () => SDK.parseWellKnown({
      version: 'PERIMETER-1', place_id: 'ok', honours: ['no-face'],
      policy_url: 'javascript:alert(1)', contact: 'a@x.fr',
    }),
    { code: 'INVALID_JSON' }
  );
  assert.throws(
    () => SDK.parseWellKnown({
      version: 'PERIMETER-1', place_id: 'ok', honours: ['no-face'],
      policy_url: 'https://x.fr', contact: 'a@x.fr', place_public_key: 'short',
    }),
    { code: 'INVALID_KEY' }
  );
});

// ============================================================================
// 4. BLE Advertisement & GATT + ATT Chunking
// ============================================================================

test('BLE codec round-trip, bleFromSignal, isBleExpired, randomEphemeralId, and error rejection', () => {
  const s = SDK.parseSignal(vectors.signal.sample);
  const adv = SDK.bleFromSignal(s, 0x12345678);
  const frame = SDK.encodeBleAdvertisement(adv);
  assert.equal(SDK.bytesToHex(frame), vectors.ble.frameHex);

  const back = SDK.decodeBleAdvertisement(frame);
  assert.deepEqual(back, adv);
  assert.equal(SDK.isBleExpired(back, NOW), false);
  assert.equal(SDK.isBleExpired(back, 1798765200), false);
  assert.equal(SDK.isBleExpired(back, 1798765201), true);

  // Random ephemeral ID is valid u32
  const id1 = SDK.randomEphemeralId();
  assert.ok(Number.isInteger(id1) && id1 >= 0 && id1 <= 0xffffffff);

  // Reject wrong version, reserved bits 4-7, wrong length
  assert.throws(() => SDK.decodeBleAdvertisement(new Uint8Array([0x01, 0x0f, 0, 0, 0, 0, 0, 0, 0, 0])), { code: 'UNSUPPORTED_VERSION' });
  assert.throws(() => SDK.decodeBleAdvertisement(new Uint8Array([0x02, 0x10, 0, 0, 0, 0, 0, 0, 0, 0])), { code: 'INVALID_FLAG' });
  assert.throws(() => SDK.decodeBleAdvertisement(new Uint8Array([0x02, 0x0f, 0, 0])), { code: 'INVALID_BLE_FRAME' });
  assert.throws(() => SDK.decodeBleAdvertisement(new Uint8Array(11).fill(2)), { code: 'INVALID_BLE_FRAME' });
});

test('GATT framing enforces <= 770 bytes, fatal UTF-8, exact length, signal/receipt validation, and ATT chunking', () => {
  const s = SDK.parseSignal(vectors.signal.sample);
  const payload = SDK.encodeGattSignal(s);
  const declared = payload[0] | (payload[1] << 8);
  assert.equal(payload.length, declared + 2);
  assert.deepEqual(SDK.decodeGattSignal(payload), s);

  // ATT MTU 23 -> 20-byte chunks round-trip
  const chunks = SDK.chunkAttPayload(payload, 23);
  assert.ok(chunks.length > 1);
  assert.ok(chunks.every((c) => c.length <= 20));
  const reassembled = SDK.reassembleAttChunks(chunks);
  assert.deepEqual(reassembled, payload);
  assert.deepEqual(SDK.decodeGattSignal(reassembled), s);

  // Reject oversized, empty, truncated, lying header, invalid UTF-8, invalid signal JSON
  assert.throws(() => SDK.encodeGattPayload(''), { code: 'INVALID_GATT_PAYLOAD' });
  assert.throws(() => SDK.encodeGattPayload('x'.repeat(769)), { code: 'PAYLOAD_TOO_LARGE' });
  assert.throws(() => SDK.decodeGattPayload(new Uint8Array([0x01])), { code: 'INVALID_GATT_PAYLOAD' });
  assert.throws(() => SDK.decodeGattSignal(payload.subarray(0, payload.length - 2)), { code: 'INVALID_GATT_PAYLOAD' });
  const lying = new Uint8Array(payload);
  lying[0] = 0xff;
  lying[1] = 0xff;
  assert.throws(() => SDK.decodeGattSignal(lying), { code: 'PAYLOAD_TOO_LARGE' });

  // Invalid UTF-8 inside valid length header -> rejected
  assert.throws(() => SDK.decodeGattPayload(new Uint8Array([2, 0, 0xff, 0xfe])), { code: 'INVALID_GATT_PAYLOAD' });

  // Valid JSON that is not a Signal/Receipt -> rejected
  assert.throws(() => SDK.decodeGattSignal(SDK.encodeGattPayload('{"version":"OTHER"}')), { code: 'UNSUPPORTED_VERSION' });
  assert.throws(() => SDK.decodeGattReceipt(SDK.encodeGattPayload('{"version":"PERIMETER-1"}')), { code: 'UNSUPPORTED_VERSION' });

  // Reassembly ceiling
  assert.throws(() => SDK.reassembleAttChunks([new Uint8Array(400), new Uint8Array(400)], 770), { code: 'PAYLOAD_TOO_LARGE' });
});

// ============================================================================
// 5. ReceiptV2 Strict Validation, Signed Verification, Chain Audit & Merkle Root
// ============================================================================

test('ReceiptV2 rejects delimiter injection in place_id, u32 overflow, negative/float counters, null timestamp, bad hex', () => {
  const base = {
    version: 'PERIMETER-2',
    cameras_seen: 2,
    honoured: 2,
    stored: 0,
    timestamp: NOW,
    place_id: 'cafe-lexemple',
    signal_hash: vectors.signal.signalHash,
    camera_signature: null,
  };
  assert.throws(() => SDK.parseReceipt({ ...base, place_id: 'cafe|evil' }), { code: 'INVALID_CANONICAL_FIELD' });
  assert.throws(() => SDK.parseReceipt({ ...base, cameras_seen: -1 }), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseReceipt({ ...base, honoured: 1.5 }), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseReceipt({ ...base, stored: 0x100000000 }), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseReceipt({ ...base, timestamp: null }), { code: 'MISSING_FIELD' });
  assert.throws(() => SDK.parseReceipt({ ...base, signal_hash: 'not-hex' }), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseReceipt({ ...base, camera_signature: 'aa'.repeat(32) }), { code: 'BAD_SIGNATURE' });
});

test('verifyReceiptSigned & verifyReceiptChain handle rotation window, replays, tampering, and Merkle root', async () => {
  const sig = SDK.parseSignal(vectors.signal.sample);
  const oldSeed = new Uint8Array(32).fill(9);
  const newSeed = new Uint8Array(32).fill(11);
  const oldPub = await SDK.deriveEd25519PublicKey(oldSeed);
  const newPub = await SDK.deriveEd25519PublicKey(newSeed);

  const r1 = await SDK.signReceiptEd25519(
    SDK.buildReceipt(sig, { camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple' }),
    oldSeed
  );
  const r2 = await SDK.signReceiptEd25519(
    SDK.buildReceipt(sig, { camerasSeen: 1, honoured: 1, stored: 0, timestamp: NOW + 60, placeId: 'cafe-lexemple' }),
    newSeed
  );

  // Key rotation: oldPub rotated at NOW, audited at NOW + 3 days (within 7-day grace window)
  const auditTime = NOW + 3 * 86400;
  const chainOk = await SDK.verifyReceiptChain([r1, r2], sig, {
    now: auditTime,
    requireSignatures: true,
    placeKeys: [
      { publicKey: newPub },
      { publicKey: oldPub, rotatedAt: NOW },
    ],
  });
  assert.equal(chainOk.ok, true);
  assert.equal(chainOk.allSignedVerified, true);
  assert.equal(chainOk.noReplays, true);
  assert.equal(chainOk.monotonicTimestamps, true);
  assert.deepEqual(chainOk.totals, { camerasSeen: 3, honoured: 3, stored: 0 });
  assert.equal(chainOk.merkleRoot, SDK.computeReceiptMerkleRoot([r1, r2]));
  assert.equal(chainOk.merkleRoot.length, 64);

  // Replay detection: passing r1 twice fails noReplays and chain.ok
  const chainReplay = await SDK.verifyReceiptChain([r1, r1], sig, {
    now: auditTime,
    placeKeys: [{ publicKey: oldPub, rotatedAt: NOW }],
  });
  assert.equal(chainReplay.noReplays, false);
  assert.equal(chainReplay.ok, false);
  assert.deepEqual(chainReplay.replays, [{ index: 1, duplicateOf: 0 }]);

  // Past 7-day grace window -> oldPub rejected
  const expiredGrace = await SDK.verifyReceiptChain([r1], sig, {
    now: NOW + 8 * 86400,
    requireSignatures: true,
    placeKeys: [{ publicKey: oldPub, rotatedAt: NOW }],
  });
  assert.equal(expiredGrace.allSignedVerified, false);
  assert.equal(expiredGrace.ok, false);

  // Tampered receipt fails signature
  const tampered = { ...r1, stored: 1 };
  const tamperedCheck = await SDK.verifyReceiptSigned(tampered, sig, oldPub, NOW);
  assert.equal(tamperedCheck.ok, false);
  assert.equal(tamperedCheck.checks.camera_signature_valid, false);
  assert.equal(tamperedCheck.fullyVerifiedWithSignature, false);

  // Ed25519 unavailable -> camera_signature_valid is null (not false)
  const noCryptoCheck = await SDK.verifyReceiptSigned(r1, sig, oldPub, NOW, { subtle: null });
  assert.equal(noCryptoCheck.ok, true);
  assert.equal(noCryptoCheck.checks.camera_signature_valid, null);
  assert.equal(noCryptoCheck.fullyVerifiedWithSignature, false);
});

// ============================================================================
// 6. Local Redaction Pipeline (ImageData + Mock Canvas2D + Fail-Closed)
// ============================================================================

test('createRedactionPipeline supports blur, pixelate, silhouette, ellipse/rect, failClosedOnNoRegions, and Canvas2D', () => {
  const makeChecker = (w, h) => {
    const data = new Uint8ClampedArray(w * h * 4);
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const v = (x + y) % 2 === 0 ? 0 : 255;
        const i = (y * w + x) * 4;
        data[i] = v; data[i + 1] = v; data[i + 2] = v; data[i + 3] = 255;
      }
    }
    return { width: w, height: h, data };
  };

  // Blur changes region, leaves outside untouched
  const img = makeChecker(16, 16);
  const blurPipe = SDK.createRedactionPipeline({ mode: 'blur', radius: 3, padRatio: 0, shape: 'rect' });
  const blurred = blurPipe.redactImageData(img, [{ x: 0, y: 0, w: 6, h: 6 }]);
  let insideDiff = 0;
  for (let y = 0; y < 6; y++) {
    for (let x = 0; x < 6; x++) {
      if (blurred.data[(y * 16 + x) * 4] !== img.data[(y * 16 + x) * 4]) insideDiff++;
    }
  }
  assert.ok(insideDiff > 0, 'blur must modify pixels inside region');
  assert.equal(blurred.data[(15 * 16 + 15) * 4], img.data[(15 * 16 + 15) * 4]);

  // Pixelate produces uniform blocks
  const pixPipe = SDK.createRedactionPipeline({ mode: 'pixelate', blockSize: 4, padRatio: 0, shape: 'rect' });
  const pixelated = pixPipe.redactImageData(img, [{ x: 0, y: 0, w: 8, h: 8 }]);
  assert.equal(pixelated.data[0], pixelated.data[4]);
  assert.equal(pixelated.data[0], pixelated.data[(3 * 16 + 3) * 4]);

  // Ellipse leaves corner of bounding box untouched while redacting center
  const silEllipse = SDK.createRedactionPipeline({
    mode: 'silhouette', shape: 'ellipse', padRatio: 0, silhouetteColor: [77, 88, 99, 255],
  });
  const ellipsed = silEllipse.redactImageData(img, [{ x: 0, y: 0, w: 10, h: 10 }]);
  assert.equal(ellipsed.data[(5 * 16 + 5) * 4], 77); // center inside ellipse
  assert.equal(ellipsed.data[0], img.data[0]); // corner (0,0) outside ellipse

  // failClosedOnNoRegions redacts entire frame when decision.blur === true and regions is empty
  const failClosed = SDK.createRedactionPipeline({
    mode: 'silhouette', failClosedOnNoRegions: true, silhouetteColor: [42, 42, 42, 255],
  });
  const s = SDK.parseSignal(vectors.signal.sample);
  const decisionEmptyFaces = SDK.decide(s, NOW, []);
  const fcOut = failClosed.redactImageData(img, decisionEmptyFaces);
  assert.equal(fcOut.data[0], 42);
  assert.equal(fcOut.data[(15 * 16 + 15) * 4], 42);

  // Decision with blur === false leaves frame completely untouched even when failClosedOnNoRegions is true
  const decisionExpired = SDK.decide(s, NOW + 7200, []);
  const untouched = failClosed.redactImageData(img, decisionExpired);
  assert.deepEqual(untouched.data, img.data);

  // Canvas2D adapter works with mock Canvas
  let putCalled = false;
  const mockFrame = makeChecker(8, 8);
  const mockCanvas = {
    width: 8,
    height: 8,
    getContext: () => ({
      getImageData: () => mockFrame,
      putImageData: (d) => {
        putCalled = true;
        assert.equal(d.data[0], 42);
      },
    }),
  };
  assert.equal(failClosed.redactCanvas(mockCanvas, decisionEmptyFaces), true);
  assert.equal(putCalled, true);
});

// ============================================================================
// 7. Web Bluetooth Adapter & SPEC-GATT.md 7-Step Ephemeral Session
// ============================================================================

test('getWebBluetoothCapabilities reports accurate flags without crashing in Node', () => {
  const nodeCaps = SDK.getWebBluetoothCapabilities();
  assert.equal(nodeCaps.supported, false);
  assert.equal(nodeCaps.canRequestDevice, false);

  const mockCaps = SDK.getWebBluetoothCapabilities({
    bluetooth: {
      requestDevice: () => {},
      requestLEScan: () => {},
      getAvailability: () => Promise.resolve(true),
    },
  });
  assert.equal(mockCaps.supported, true);
  assert.equal(mockCaps.canRequestDevice, true);
  assert.equal(mockCaps.canScan, true);
  assert.equal(mockCaps.canGetAvailability, true);
});

test('createBleScanner executes 7-step GATT read, deduplicates 15 min, enforces timeout & guaranteed disconnect, and wipes on stop()', async () => {
  const sigSeed = new Uint8Array(32).fill(7);
  const signedSignal = await SDK.signSignalEd25519(vectors.signal.sample, sigSeed);
  const receipt = SDK.buildReceipt(signedSignal, {
    camerasSeen: 1, honoured: 1, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple',
  });
  const gattSignalBytes = SDK.encodeGattSignal(signedSignal, { compact: true });
  const gattReceiptBytes = SDK.encodeGattReceipt(receipt, { compact: true });
  const advBytes = SDK.encodeBleAdvertisement(SDK.bleFromSignal(signedSignal, 0x12345678));

  let nowMs = NOW * 1000;
  let disconnectCount = 0;

  const mockTransport = {
    async connect(_device, _abortSignal) {
      return {
        async getPrimaryService(uuid) {
          assert.equal(uuid, SDK.PERIMETER_BLE_SERVICE_UUID.toLowerCase());
          return {
            async getCharacteristic(charUuid) {
              if (charUuid === SDK.PERIMETER_GATT_SIGNAL_CHAR_UUID.toLowerCase()) {
                return { readValue: async () => gattSignalBytes };
              }
              if (charUuid === SDK.PERIMETER_GATT_RECEIPT_CHAR_UUID.toLowerCase()) {
                return { readValue: async () => gattReceiptBytes };
              }
              throw new Error('Unknown characteristic');
            },
          };
        },
        disconnect() {
          disconnectCount++;
        },
      };
    },
  };

  const scanner = SDK.createBleScanner({
    transport: mockTransport,
    readReceipt: true,
    now: () => nowMs,
  });

  // 1st advertisement -> full 7-step GATT read + Ed25519 verified + receipt read + disconnected
  const first = await scanner.handleAdvertisement(advBytes, { id: 'mock-dev' });
  assert.equal(first.ignored, false);
  assert.equal(first.source, 'gatt');
  assert.equal(first.signal.subject, 'ephemeral-abc123');
  assert.equal(first.signalVerified, true);
  assert.equal(first.receipt.place_id, 'cafe-lexemple');
  assert.equal(disconnectCount, 1);
  assert.equal(scanner.getStats().seenCount, 1);

  // Immediate duplicate advertisement (same ephemeral_id within 15 min) -> deduplicated, no reconnect
  const dup = await scanner.handleAdvertisement(advBytes, { id: 'mock-dev' });
  assert.equal(dup.ignored, true);
  assert.equal(dup.deduplicated, true);
  assert.equal(disconnectCount, 1);

  // Advance clock past 15 min (901s) -> ephemeral_id pruned, allowed again
  nowMs += 901 * 1000;
  const afterWindow = await scanner.handleAdvertisement(advBytes, { id: 'mock-dev' });
  assert.equal(afterWindow.ignored, false);
  assert.equal(afterWindow.source, 'gatt');
  assert.equal(disconnectCount, 2);

  // stop() wipes ephemeral map completely
  scanner.stop();
  assert.equal(scanner.getStats().seenCount, 0);
  assert.equal(scanner.getStats().stopped, true);
});

test('createBleScanner enforces timeout and guarantees disconnect() in finally on hang', async () => {
  const s = SDK.parseSignal(vectors.signal.sample);
  const advBytes = SDK.encodeBleAdvertisement(SDK.bleFromSignal(s, 0xabcdef01));
  let disconnectedOnTimeout = false;

  const hangingTransport = {
    async connect(_device, _abortSignal) {
      return {
        async getPrimaryService() {
          return {
            async getCharacteristic() {
              return {
                // Hangs forever until aborted
                readValue: () => new Promise(() => {}),
              };
            },
          };
        },
        disconnect() {
          disconnectedOnTimeout = true;
        },
      };
    },
  };

  const scanner = SDK.createBleScanner({
    transport: hangingTransport,
    timeoutMs: 30,
    now: () => NOW * 1000,
  });

  const res = await scanner.handleAdvertisement(advBytes, { id: 'slow-dev' });
  assert.equal(res.ignored, false);
  assert.equal(res.source, 'announcement'); // Golden Rule fallback!
  assert.equal(res.timedOut, true);
  assert.equal(res.announcement.ephemeral_id, 0xabcdef01);
  assert.equal(disconnectedOnTimeout, true);
});

// ============================================================================
// 6. Spec hardening 2026-12-14 (I-01..I-06): scene mode, rotation,
//    canonical v3, strict JSON, authenticated allow, bounded lifetime
// ============================================================================

test('Hardening: strict JSON parser rejects duplicates, trailing garbage, bad numbers', () => {
  assert.throws(() => SDK.parseJsonStrict('{"a":1,"a":2}'), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseJsonStrict('{"a":{"b":1,"b":2}}'), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseJsonStrict('{"a":1} extra'), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseJsonStrict('{"a":01}'), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseJsonStrict('{"a":truex}'), { code: 'INVALID_JSON' });
  assert.throws(() => SDK.parseJsonStrict('"\\ud800"'), { code: 'INVALID_JSON' });
  assert.equal(SDK.parseJsonStrict('"\\u0041"'), 'A');
  assert.deepEqual(SDK.parseJsonStrict('{"a":[1,2.5,null,true]}'), { a: [1, 2.5, null, true] });
});

test('Hardening: scene mode, authenticated allow, bounded lifetime, rotation', () => {
  const placeKey = vectors.signal.placePublicKey;
  const patient = SDK.parseSignal(vectors.signal.sample);
  const faces = [{ x: 0, y: 0, w: 4, h: 4 }, { x: 8, y: 0, w: 4, h: 4 }];
  // Scene: every face blurred; scope word alone lifts nothing.
  assert.equal(SDK.decide(patient, NOW, faces).regions.length, 2);
  assert.equal(SDK.decide(patient, NOW, faces, { scope: 'doctor' }).blur, true);
  assert.equal(
    SDK.decide(patient, NOW, faces, { scope: 'doctor', placePublicKey: placeKey }).blur,
    false
  );
  assert.equal(SDK.allows(patient, 'doctor', NOW), false);
  assert.equal(SDK.allowsAuthenticated(patient, 'doctor', placeKey, NOW), true);
  assert.equal(SDK.allowsAuthenticated(patient, 'doctor', 'bb'.repeat(32), NOW), false);

  // Lifetime: issued_at required, <= 3600 s, allow bounded by the signal.
  assert.throws(
    () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, expires_at: NOW + 100 }),
    { code: 'MISSING_FIELD' }
  );
  assert.throws(
    () => SDK.parseSignal({ version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: NOW, expires_at: NOW + 3601 }),
    { code: 'INVALID_JSON' }
  );
  assert.throws(
    () => SDK.parseSignal({
      version: 'PERIMETER-1', subject: 'x', flags: {}, issued_at: NOW, expires_at: NOW + 900,
      allow: [{ scope: 'doctor', until: NOW + 901, place_key_hash: SDK.placeKeyHash(placeKey) }],
    }),
    { code: 'INVALID_FLAG' }
  );

  // Rotation: subject/id/window key stable in-window, unlinkable across.
  const seed = new Uint8Array(32).fill(0x42);
  const t0 = NOW - (NOW % 900);
  // Pinned Rust/JS cross-vectors (seed 0x42, NOW, nonce 0).
  assert.equal(SDK.deriveEphemeralSubject(seed, NOW, 0), 'ephemeral-b4add7b7adfe70b07b22657c9f61cab1');
  assert.equal(SDK.deriveEphemeralId(seed, NOW, 0), 435099199);
  const subjectA = SDK.deriveEphemeralSubject(seed, t0 + 10, 0);
  assert.equal(subjectA, SDK.deriveEphemeralSubject(seed, t0 + 899, 0));
  assert.equal(subjectA.length, 'ephemeral-'.length + 32);
  assert.notEqual(subjectA, SDK.deriveEphemeralSubject(seed, t0 + 900, 0));
  assert.notEqual(subjectA, SDK.deriveEphemeralSubject(seed, t0 + 10, 1));
  assert.equal(SDK.deriveEphemeralId(seed, t0 + 10, 0), SDK.deriveEphemeralId(seed, t0 + 899, 0));
  assert.notEqual(SDK.deriveEphemeralId(seed, t0 + 10, 0), SDK.deriveEphemeralId(seed, t0 + 900, 0));
  assert.deepEqual(
    Array.from(SDK.deriveWindowKeySeed(seed, t0 + 10, 0)),
    Array.from(SDK.deriveWindowKeySeed(seed, t0 + 899, 0))
  );
  assert.notDeepEqual(
    Array.from(SDK.deriveWindowKeySeed(seed, t0 + 10, 0)),
    Array.from(SDK.deriveWindowKeySeed(seed, t0 + 900, 0))
  );
  assert.deepEqual(SDK.rotationWindow(t0 + 10), {
    epoch: Math.floor(t0 / 900),
    windowStart: t0,
    windowEnd: t0 + 900,
  });

  // Receipt pairing: scene serialized, person rejected.
  const receipt = SDK.buildReceipt(patient, {
    camerasSeen: 1, honoured: 1, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple',
  });
  assert.equal(receipt.pairing, 'scene');
  assert.throws(
    () => SDK.parseReceipt({ ...receipt, pairing: 'person' }),
    { code: 'INVALID_JSON' }
  );
});
