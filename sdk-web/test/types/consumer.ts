// Type-check fixture for sdk-web/index.d.ts (issue #6).
// Exercises the main public exports the way a TS integrator would, under
// `tsc --noEmit --strict`. This file is never executed; it exists so type
// drift between index.d.ts and src/*.js fails loudly instead of reaching
// an integrator. Run: npm run typecheck (TypeScript is a dev tool only;
// the SDK itself stays zero-runtime-dependency).
import {
  CLOCK_TOLERANCE_SECS,
  ERROR_CODES,
  PerimeterError,
  bleFromSignal,
  buildMerkleTree,
  buildReceipt,
  canonicalV3,
  canonicalV3Hex,
  chunkAttPayload,
  computeReceiptMerkleRoot,
  createBleScanner,
  createPresenceCommitment,
  createRedactionPipeline,
  decide,
  decodeBleAdvertisement,
  decodeBleAdvertisementAt,
  decodeGattReceipt,
  decodeGattSignal,
  deriveEd25519PublicKey,
  deriveEphemeralId,
  deriveEphemeralSubject,
  deriveWindowKeySeed,
  encodeBleAdvertisement,
  encodeGattReceipt,
  encodeGattSignal,
  evaluateOpenXrFrame,
  flagsAny,
  getMerkleProof,
  getWebBluetoothCapabilities,
  isBleExpired,
  isExpired,
  isSignalValidAt,
  loadPerimeterWasm,
  mergeSignals,
  normalizeMaxSkewSecs,
  parseJsonStrict,
  parseJsonStrictDetailed,
  parseReceipt,
  parseSignal,
  parseWellKnown,
  placeKeyHash,
  randomEphemeralId,
  reassembleAttChunks,
  receiptCanonicalV4,
  receiptWarnings,
  RECEIPT_VERSION,
  type FlagHonourStatus,
  type FlagsHonoured,
  rotationWindow,
  serializeReceipt,
  serializeSignal,
  sha256Hex,
  signReceiptEd25519,
  signSignalEd25519,
  signSignalHmac,
  validateSignalAt,
  verifyPresenceCommitment,
  verifyReceipt,
  verifyReceiptChain,
  verifyReceiptSigned,
  verifySignalEd25519,
  verifySignalHmac,
  type BleAdvertisement,
  type Decision,
  type ReceiptV2,
  type Signal,
} from '../../index.js';

const NOW = 1798761600;
const tolerance: 120 = CLOCK_TOLERANCE_SECS;
const skew: number = normalizeMaxSkewSecs({ maxSkewSecs: 30 });

const signal: Signal = parseSignal({
  version: 'PERIMETER-1',
  subject: 'ephemeral-ts-01',
  flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
  allow: [{ scope: 'doctor', until: NOW + 900, place_key_hash: placeKeyHash('aa'.repeat(32)) }],
  issued_at: NOW,
  expires_at: NOW + 900,
});
const signalJson: string = serializeSignal(signal, { compact: true });
const parsedAgain: Signal = parseSignal(signalJson);
const valid: boolean = isSignalValidAt(signal, NOW + 900 + tolerance);
const validated: Signal = validateSignalAt(signal, NOW, { maxSkewSecs: skew });
const expired: boolean = isExpired(signal, NOW + 901, { maxSkewSecs: 0 });
const anyFlag: boolean = flagsAny(signal);
const canon: Uint8Array = canonicalV3(signal, { sigAlg: 'hmac-sha256' });
const canonHex: string = canonicalV3Hex(signal);
const hash: string = sha256Hex(canon);
const hmacSigned: Signal = signSignalHmac(signal, 'fictional-key');
const hmacOk: boolean = verifySignalHmac(hmacSigned, 'fictional-key');

const decision: Decision = decide(signal, NOW, [{ x: 0, y: 0, w: 4, h: 4 }], {
  scope: 'doctor',
  placePublicKey: 'aa'.repeat(32),
  maxSkewSecs: 120,
});
const merged = mergeSignals([signal], NOW, { maxSkewSecs: 0 });
const activeCount: number = merged.active_count;

const adv: BleAdvertisement = bleFromSignal(signal, randomEphemeralId());
const frame: Uint8Array = encodeBleAdvertisement(adv);
const decoded: BleAdvertisement = decodeBleAdvertisement(frame);
const decodedAt: BleAdvertisement = decodeBleAdvertisementAt(frame, NOW);
const bleExpired: boolean = isBleExpired(decoded, NOW, { maxSkewSecs: 120 });
const window = rotationWindow(NOW);
const subject: string = deriveEphemeralSubject(new Uint8Array(32), NOW, 0);
const ephemeralId: number = deriveEphemeralId(new Uint8Array(32), NOW, 0);
const windowSeed: Uint8Array = deriveWindowKeySeed(new Uint8Array(32), NOW, 0);

const gattSignal: Uint8Array = encodeGattSignal(signal, { compact: true });
const signalBack: Signal = decodeGattSignal(gattSignal, { now: NOW, maxSkewSecs: 120 });
const chunks: Uint8Array[] = chunkAttPayload(gattSignal, 23);
const reassembled: Uint8Array = reassembleAttChunks(chunks);

const receipt: ReceiptV2 = buildReceipt(signal, {
  camerasSeen: 1,
  honoured: 1,
  stored: 0,
  timestamp: NOW,
  placeId: 'cafe-lexemple',
  clock: 'untrusted',
  placeKey: 'unverified',
});
const receiptVersion: 'PERIMETER-3' = RECEIPT_VERSION;
const flagsHonoured: FlagsHonoured = receipt.flags_honoured;
const noRetainStatus: FlagHonourStatus = receipt.flags_honoured['no-retain'];
const canonicalV4: Uint8Array = receiptCanonicalV4(receipt);
const clockDecl: 'trusted' | 'untrusted' = receipt.clock;
const placeKeyDecl: 'verified' | 'unverified' = receipt.place_key;
const receiptJson: string = serializeReceipt(receipt);
const receiptBack: ReceiptV2 = parseReceipt(receiptJson);
const gattReceipt: Uint8Array = encodeGattReceipt(receipt);
const receiptFromGatt: ReceiptV2 = decodeGattReceipt(gattReceipt);
const check = verifyReceipt(receipt, signal, NOW, { maxSkewSecs: 0 });
const checkOk: boolean = check.ok;
const warnings: string[] = [...check.warnings, ...receiptWarnings(receipt)];
const root: string = computeReceiptMerkleRoot([receipt]);
const tree = buildMerkleTree([hash]);
const proof = getMerkleProof([hash], 0);

const commitment = createPresenceCommitment({
  saltHex: '11'.repeat(32),
  signalHash: hash,
  placeId: 'cafe-lexemple',
  timestamp: NOW,
});
const commitmentOk: boolean = verifyPresenceCommitment(commitment, {
  saltHex: '11'.repeat(32),
  signalHash: hash,
  placeId: 'cafe-lexemple',
  timestamp: NOW,
});

const manifest = parseWellKnown({
  version: 'PERIMETER-2',
  place_id: 'cafe-lexemple',
  honours: ['no-face'],
  policy_url: 'https://example.invalid/policy',
  contact: 'privacy@example.invalid',
});
const placeId: string = manifest.place.place_id;

const detailed = parseJsonStrictDetailed('{"a":1.0}');
const floatPaths: string[] = detailed.floatPaths;
const plain: unknown = parseJsonStrict('{"a":1}');

const frameResult = evaluateOpenXrFrame({
  nowUnix: NOW,
  maxSkewSecs: 120,
  bystanders: [{ id: 1, signal, faceRegion2d: { x: 0, y: 0, w: 4, h: 4 } }],
});
const sceneProtected: boolean = frameResult.sceneProtected;

const pipeline = createRedactionPipeline({ mode: 'blur', radius: 14 });
const caps = getWebBluetoothCapabilities();
const scanner = createBleScanner({ timeoutMs: 5000 });

async function asyncSurface(): Promise<void> {
  const seed = new Uint8Array(32).fill(7);
  const pub: string = await deriveEd25519PublicKey(seed);
  const signedSignal: Signal = await signSignalEd25519(signal, seed);
  const sigOk: boolean = await verifySignalEd25519(signedSignal);
  const signedReceipt: ReceiptV2 = await signReceiptEd25519(receipt, seed);
  const signedCheck = await verifyReceiptSigned(signedReceipt, signal, pub, NOW, {
    maxSkewSecs: 120,
  });
  const chain = await verifyReceiptChain([signedReceipt], signal, {
    now: NOW,
    placeKeys: [pub],
    requireSignatures: true,
    maxSkewSecs: 0,
  });
  const wasm = await loadPerimeterWasm(new Uint8Array([0]));
  const info: unknown = wasm.info();
  void [sigOk, signedCheck.ok, chain.ok, info];
}

try {
  parseSignal('{}');
} catch (e) {
  if (e instanceof PerimeterError) {
    const code: string = e.code;
    void code;
  }
}
const notYetValid = ERROR_CODES.NOT_YET_VALID;

// Negative cases: these must NOT type-check.
// @ts-expect-error subject must be a string field of SignalInput, flags booleans
const badSignal: Signal = parseSignal({ flags: { 'no-face': 'yes' } });
// @ts-expect-error clock declaration is a closed union
const badReceipt: ReceiptV2 = { ...receipt, clock: 'ntp' };
// @ts-expect-error maxSkewSecs is a number
const badSkew: number = normalizeMaxSkewSecs({ maxSkewSecs: '120' });

void [
  parsedAgain, valid, validated, expired, anyFlag, canonHex, hmacOk, decision,
  activeCount, decodedAt, bleExpired, window, subject, ephemeralId, windowSeed,
  signalBack, reassembled, clockDecl, placeKeyDecl, receiptBack, receiptFromGatt,
  checkOk, warnings, root, tree, proof, commitmentOk,
  receiptVersion, flagsHonoured, noRetainStatus, canonicalV4, placeId, floatPaths, plain,
  sceneProtected, pipeline, caps, scanner, asyncSurface, notYetValid,
  badSignal, badReceipt, badSkew,
];
