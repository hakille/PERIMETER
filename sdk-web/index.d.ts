/**
 * TypeScript definitions for @perimeter-protocol/sdk-web (v0.7.0)
 * 100% parity with Rust `perimeter-core`.
 */

export const SDK_VERSION: '0.7.0';
export const VERSION: 'PERIMETER-1';
export const VERSION_V2: 'PERIMETER-2';
/** Graduated receipt wire version (SPEC-V2.md §5). */
export const RECEIPT_VERSION: 'PERIMETER-3';
export const FLAG_HONOUR_STATUSES: readonly [
  'not-requested',
  'honoured',
  'not-honoured',
  'exempted',
];
export const COMMITMENT_VERSION: 'PERIMETER-COMMIT-V1';
export const PERIMETER_BLE_SERVICE_UUID: '50455249-4D45-5445-5200-000000000001';
export const PERIMETER_GATT_SIGNAL_CHAR_UUID: '50455249-4D45-5445-5200-000000000002';
export const PERIMETER_GATT_RECEIPT_CHAR_UUID: '50455249-4D45-5445-5200-000000000003';
export const BLE_ADVERTISEMENT_VERSION: 0x02;
export const BLE_ADVERTISEMENT_LEN: 10;
export const EPHEMERAL_ID_ROTATION_SECS: 900;
export const ED25519_KEY_LIFETIME_SECS: 2592000;
export const ED25519_GRACE_SECS: 604800;
export const GATT_MAX_PAYLOAD_BYTES: 770;
export const MAX_SIGNAL_JSON_BYTES: 768;
export const MAX_SIGNAL_LIFETIME_SECS: 3600;
export const MAX_ALLOW_ENTRIES: 8;
export const IDENTIFIER_ROTATION_SECS: 900;
export const WINDOW_KEY_LIFETIME_SECS: 900;
export const PAIRING_MODE_SCENE: 'scene';
export const CANONICAL_TOKEN_RE: RegExp;
export const MAX_JSON_DEPTH: 32;
export const MAX_JSON_BYTES: 65536;
/** Normative clock tolerance ±120 s inclusive (I-17). */
export const CLOCK_TOLERANCE_SECS: 120;
export const GATT_SESSION_TIMEOUT_SECS: 5;
export const MAX_RECEIPT_JSON_BYTES: 768;
export const GATT_RATE_LIMIT_WINDOW_SECS: 60;
export const GATT_RATE_LIMIT_PER_PEER: 1;
export const GATT_RATE_LIMIT_GLOBAL: 30;
export const GATT_RATE_LIMIT_MAX_PEERS: 256;
export const KNOWN_FLAGS: readonly ['no-face', 'no-voice', 'no-identify', 'no-retain'];
export const FORBIDDEN_CANONICAL_RE: RegExp;
export const GENESIS_PREV_HASH_HEX: string;

export type KnownFlag = 'no-face' | 'no-voice' | 'no-identify' | 'no-retain';

export type PerimeterErrorCode =
  | 'INVALID_JSON'
  | 'MISSING_FIELD'
  | 'UNSUPPORTED_VERSION'
  | 'EXPIRED'
  | 'NOT_YET_VALID'
  | 'TIMESTAMP_OUT_OF_RANGE'
  | 'BAD_SIGNATURE'
  | 'INVALID_SUBJECT'
  | 'INVALID_FLAG'
  | 'INVALID_CANONICAL_FIELD'
  | 'INVALID_BLE_FRAME'
  | 'INVALID_GATT_PAYLOAD'
  | 'PAYLOAD_TOO_LARGE'
  | 'ED25519_NOT_AVAILABLE'
  | 'INVALID_KEY'
  | 'CHAIN_INTEGRITY_ERROR'
  | 'WASM_ERROR';

export const ERROR_CODES: Readonly<Record<PerimeterErrorCode, PerimeterErrorCode>>;

export class PerimeterError extends Error {
  readonly code: PerimeterErrorCode;
  readonly details?: Record<string, unknown>;
  constructor(code: PerimeterErrorCode, message: string, details?: Record<string, unknown>);
}

export type ByteInput = Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[] | string;
export type RawBytes = Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[];
export type Hash32Input = Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[] | string;

export interface Ed25519Provider {
  derivePublicKey(secretKey: Uint8Array): Promise<Uint8Array | string> | Uint8Array | string;
  sign(message: Uint8Array, secretKey: Uint8Array): Promise<Uint8Array | string> | Uint8Array | string;
  verify(
    message: Uint8Array,
    publicKey: Uint8Array,
    signature: Uint8Array
  ): Promise<boolean> | boolean;
}

export interface Ed25519Options {
  provider?: Ed25519Provider | null;
  subtle?: SubtleCrypto | null;
}

export interface Flags {
  'no-face': boolean;
  'no-voice': boolean;
  'no-identify': boolean;
  'no-retain': boolean;
}

export interface AllowEntry {
  scope: string;
  until: number;
  /** SHA-256 hex of the place public key; entries without it are never honoured. */
  place_key_hash?: string | null;
}

export type SignatureAlgorithm = 'ed25519' | 'hmac-sha256';

export interface Signal {
  version: 'PERIMETER-1';
  subject: string;
  flags: Flags;
  allow: AllowEntry[];
  expires_at: number;
  issued_at: number;
  signature: string | null;
  sig_alg: SignatureAlgorithm | null;
  public_key: string | null;
  signature_v2: string | null;
}

export interface MergedSignal extends Signal {
  active_count: number;
}

export type SignalInput = string | Signal | (Partial<Signal> & Record<string, unknown>);

export interface SerializeOptions {
  compact?: boolean;
}

export interface PlaceManifest {
  version: 'PERIMETER-1' | 'PERIMETER-2';
  place_id: string;
  honours: KnownFlag[];
  policy_url: string;
  contact: string;
  place_public_key: string | null;
}

/** `.well-known/perimeter` is reserved to places; person signals are rejected. */
export type WellKnownResult = { kind: 'place'; place: PlaceManifest };

export interface BleAdvertisement {
  version: 0x02;
  flags: Flags;
  expires_at: number;
  ephemeral_id: number;
}

export interface FaceRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface DecideOptions {
  scope?: string;
  /** Place public key (hex/bytes); required for an `allow` exemption. */
  placePublicKey?: string | Uint8Array;
  /** Clock tolerance 0..=120 s; default normative 120 s (I-17). Never widens `allow`. */
  maxSkewSecs?: number;
  /** Set true ONLY after verifying the signal Ed25519 signature
   * (allowsAuthenticatedVerified); required for any allow exemption. */
  signalVerified?: boolean;
  cryptoOpts?: Ed25519Options;
}

export interface ClockToleranceOptions {
  /** Clock tolerance 0..=120 s; default normative 120 s (I-17) unless documented exact. */
  maxSkewSecs?: number;
}

export interface Decision {
  pairing: 'scene';
  blur: boolean;
  regions: FaceRect[];
  allowedScope: string | null;
  reason: string;
}

export type FlagHonourStatus =
  | 'not-requested'
  | 'honoured'
  | 'not-honoured'
  | 'exempted';

/** Per-flag declared statuses (graduation, SPEC-V2.md §5). */
export interface FlagsHonoured {
  'no-face': FlagHonourStatus;
  'no-voice': FlagHonourStatus;
  'no-identify': FlagHonourStatus;
  'no-retain': FlagHonourStatus;
}

export type ReceiptWarning =
  | 'clock-untrusted'
  | 'place-key-unverified'
  | 'no-face-not-honoured'
  | 'no-voice-not-honoured'
  | 'no-identify-not-honoured'
  | 'no-retain-not-honoured'
  | 'exemption-unverified'
  | 'flags-inconsistent-with-signal';

/** Graduated receipt; type name historical, wire version PERIMETER-3. */
export interface ReceiptV2 {
  version: 'PERIMETER-3';
  pairing: 'scene';
  cameras_seen: number;
  honoured: number;
  stored: number;
  flags_honoured: FlagsHonoured;
  timestamp: number;
  place_id: string | null;
  signal_hash: string;
  camera_signature: string | null;
  /** I-17 clock declaration; absent in legacy JSON reads as 'untrusted'. */
  clock: 'trusted' | 'untrusted';
  /** I-17 place-key declaration; absent in legacy JSON reads as 'unverified'. */
  place_key: 'verified' | 'unverified';
}

export type ClockDeclaration = ReceiptV2['clock'];
export type PlaceKeyDeclaration = ReceiptV2['place_key'];

export type ReceiptInput = string | ReceiptV2 | (Partial<ReceiptV2> & Record<string, unknown>);

export interface BuildReceiptOptions {
  camerasSeen?: number;
  cameras_seen?: number;
  honoured?: number;
  stored?: number;
  timestamp?: number;
  placeId?: string | null;
  place_id?: string | null;
  signalHash?: string;
  signal_hash?: string;
  cameraSignature?: string | null;
  camera_signature?: string | null;
  /** Partial per-flag statuses merged over the all-honoured default. */
  flagsHonoured?: Partial<FlagsHonoured>;
  flags_honoured?: Partial<FlagsHonoured>;
  clock?: ClockDeclaration;
  placeKey?: PlaceKeyDeclaration;
  place_key?: PlaceKeyDeclaration;
}

export interface ReceiptCheck {
  signal_hash_matches: boolean;
  signal_valid_at_receipt: boolean;
  stored_is_zero: boolean;
  honoured_all_seen: boolean;
  timestamp_not_in_future: boolean;
  flags_consistent_with_signal: boolean;
  requested_flags_honoured: boolean;
  /** null = none declared or unverifiable without place key. */
  exemptions_verified: boolean | null;
  camera_signature_valid: boolean | null;
}

export interface ReceiptVerificationResult {
  checks: ReceiptCheck;
  ok: boolean;
  fullyVerifiedWithSignature: boolean;
  /** I-17 declarations surfaced even when `ok` is true. */
  declarations: { clock: ClockDeclaration; place_key: PlaceKeyDeclaration };
  flags_honoured: FlagsHonoured;
  warnings: ReceiptWarning[];
}

export type PlaceKeyDescriptor =
  | string
  | {
      publicKey: string;
      rotatedAt?: number | null;
    };

export interface ReceiptChainOptions extends Ed25519Options {
  now?: number;
  placeKeys?: PlaceKeyDescriptor[];
  requireSignatures?: boolean;
  maxSkewSecs?: number;
}

export interface ReceiptChainEntryResult extends ReceiptVerificationResult {
  index: number;
  matchedKey: string | null;
}

export interface ReceiptChainReplay {
  index: number;
  duplicateOf: number;
}

export interface ReceiptChainResult {
  ok: boolean;
  allSignedVerified: boolean;
  noReplays: boolean;
  monotonicTimestamps: boolean;
  merkleRoot: string;
  totals: {
    camerasSeen: number;
    honoured: number;
    stored: number;
  };
  replays: ReceiptChainReplay[];
  results: ReceiptChainEntryResult[];
}

// --- Merkle Tree (v0.7.0) ---
export interface MerkleTree {
  root: string | null;
  levels: string[][];
  leafCount: number;
}

export interface MerkleSibling {
  hash: string;
  isRight: boolean;
}

export interface MerkleProof {
  leafIndex: number;
  leafHash: string;
  siblings: MerkleSibling[];
  root: string;
}

export type MerkleProofInput = {
  leafIndex?: number;
  leafHash?: Hash32Input;
  leaf_hash?: Hash32Input;
  siblings: ReadonlyArray<
    | { hash: Hash32Input; isRight?: boolean; is_right?: boolean }
    | readonly [Hash32Input, boolean]
  >;
};

// --- Unlinkable Presence Commitments (v0.7.0) ---
export interface PresenceCommitmentParams {
  saltHex?: string | Uint8Array;
  salt_hex?: string | Uint8Array;
  signalHash?: string;
  signal_hash?: string;
  placeId?: string;
  place_id?: string;
  timestamp: number;
}

export interface PresenceCommitment {
  version: 'PERIMETER-COMMIT-V1';
  commitment: string;
  nullifier: string;
  epoch: number;
  epoch_15m: number;
  timestamp: number;
}

export type PresenceCommitmentInput =
  | string
  | {
      commitment: string;
      nullifier: string;
      epoch?: number;
      epoch_15m?: number;
      timestamp?: number;
    };

// --- Spatial / OpenXR Runtime Policy (v0.7.0) ---
export interface Pose3D {
  x: number;
  y: number;
  z: number;
}

export interface BoundingBox3D {
  center: Pose3D;
  halfExtents?: Pose3D;
  half_extents?: Pose3D;
}

export interface OpenXrBystander {
  id?: string | number;
  ephemeralId?: number;
  ephemeral_id?: number;
  signal?: SignalInput | null;
  signals?: readonly SignalInput[];
  advertisement?: BleAdvertisement | RawBytes | null;
  ble?: BleAdvertisement | RawBytes | null;
  faceRegion2d?: FaceRect | null;
  face_region_2d?: FaceRect | null;
  volume3d?: BoundingBox3D | null;
  volume_3d?: BoundingBox3D | null;
  distanceMeters?: number;
  distance_meters?: number;
}

export interface OpenXrFrameRequest {
  nowUnix?: number;
  now?: number;
  scope?: string | null;
  placeScope?: string | null;
  placePublicKey?: string | Uint8Array | null;
  style?: RedactionMode;
  maxSkewSecs?: number;
  bystanders: readonly OpenXrBystander[];
}

export interface OpenXrPassthroughMask {
  id: string | number;
  region2d: FaceRect | null;
  volume3d: BoundingBox3D | null;
  style: RedactionMode;
  blurFace: boolean;
  blockIdentification: boolean;
  muteAudioSector: boolean;
  forbidMeshRetention: boolean;
}

export interface OpenXrFrameResult {
  pairing: 'scene';
  sceneProtected: boolean;
  passthroughBlurIds: Array<string | number>;
  muteAudioCapture: boolean;
  suppressIdentityOverlay: boolean;
  forbidRetention: boolean;
  protectedCount: number;
  wearerHudIndicator: string;
  blockSceneRecording: boolean;
  blockSpatialMeshPersistence: boolean;
  passthroughMasks: OpenXrPassthroughMask[];
  requestedFlags: Flags;
  effectiveFlags: Flags;
  exemptedIds: Array<string | number>;
}

// --- Rust WASM Bridge (v0.7.0) ---
export type PerimeterWasmSource =
  | Uint8Array
  | ArrayBuffer
  | ArrayBufferView
  | string
  | URL
  | Response
  | WebAssembly.Module
  | WebAssembly.Instance;

export interface LoadPerimeterWasmOptions {
  imports?: WebAssembly.Imports;
  fetch?: typeof fetch;
}

export interface PerimeterWasmBridge {
  readonly memory: WebAssembly.Memory;
  readonly rawExports: WebAssembly.Exports;
  info(): unknown;
  audit(): unknown;
  vectors(): unknown;
  verifySignal(signalJson: SignalInput, nowUnix?: number, maxSkew?: number): unknown;
  verifyReceipt(
    receiptJson: ReceiptInput,
    signalJson: SignalInput,
    placePubKeyHex?: string | null,
    nowUnix?: number
  ): unknown;
  encodeBle(flagsMask: number | Partial<Flags>, expiresAt: number, ephemeralId: number): unknown;
  decodeBle(bytes: RawBytes | string): unknown;
  openxrEval(reqObj: string | Record<string, unknown>): unknown;
  createCommitment(
    saltHex: string | PresenceCommitmentParams,
    signalHash?: string,
    placeId?: string,
    timestamp?: number
  ): unknown;
}

export type RedactionMode = 'blur' | 'pixelate' | 'silhouette';
export type RedactionShape = 'rect' | 'ellipse';

export interface RedactionOptions {
  mode?: RedactionMode;
  radius?: number;
  blockSize?: number;
  padRatio?: number;
  shape?: RedactionShape;
  silhouetteColor?: readonly [number, number, number, number];
  failClosedOnNoRegions?: boolean;
}

export interface RedactionConfig {
  readonly mode: RedactionMode;
  readonly radius: number;
  readonly blockSize: number;
  readonly padRatio: number;
  readonly shape: RedactionShape;
  readonly silhouetteColor: readonly [number, number, number, number];
  readonly failClosedOnNoRegions: boolean;
}

export interface ImageDataLike {
  width: number;
  height: number;
  data: Uint8ClampedArray | Uint8Array;
}

export interface ImageDataOutput {
  width: number;
  height: number;
  data: Uint8ClampedArray;
}

export interface RedactionPipeline {
  readonly config: RedactionConfig;
  expandRegions(regions: readonly FaceRect[], width: number, height: number): FaceRect[];
  redactImageData(imageData: ImageDataLike, regionsOrDecision: readonly FaceRect[] | Decision): ImageDataOutput;
  redactCanvas(
    canvas: HTMLCanvasElement | OffscreenCanvas,
    regionsOrDecision: readonly FaceRect[] | Decision
  ): boolean;
}

export interface WebBluetoothCapabilities {
  supported: boolean;
  canRequestDevice: boolean;
  canScan: boolean;
  canGetAvailability: boolean;
  secureContext: boolean;
}

export interface GattCharacteristicLike {
  readValue(): Promise<Uint8Array | ArrayBuffer | DataView | readonly number[]>;
}

export interface GattServiceLike {
  getCharacteristic(uuid: string): Promise<GattCharacteristicLike>;
}

export interface GattSessionLike {
  getPrimaryService(uuid: string): Promise<GattServiceLike>;
  disconnect(): void | Promise<void>;
}

export interface BleTransport {
  requestDevice?(abortSignal: AbortSignal): Promise<unknown>;
  connect(device: unknown, abortSignal: AbortSignal): Promise<GattSessionLike>;
}

export interface BleScannerOptions {
  timeoutMs?: number;
  dedupeWindowMs?: number;
  readReceipt?: boolean;
  verifySignature?: boolean;
  cryptoOpts?: Ed25519Options;
  transport?: BleTransport;
  navigator?: Navigator | Record<string, unknown>;
  now?: () => number;
  onSignal?: (result: BleScanResult) => void;
}

export interface BleScanResult {
  ignored: boolean;
  expired?: boolean;
  deduplicated?: boolean;
  reason?: string;
  source?: 'gatt' | 'announcement';
  announcement?: BleAdvertisement | null;
  signal: Signal | null;
  signalVerified?: boolean | null;
  receipt: ReceiptV2 | null;
  fallbackReason?: string | null;
  disconnected?: boolean;
  timedOut?: boolean;
}

export interface BleScannerStats {
  seenCount: number;
  activeSessions: number;
  stopped: boolean;
}

export interface BleScanner {
  handleAdvertisement(advertisementBytes: RawBytes, device?: unknown): Promise<BleScanResult>;
  requestAndRead(): Promise<BleScanResult>;
  pruneSeen(): void;
  stop(): void;
  reset(): void;
  getStats(): BleScannerStats;
}

// --- Crypto ---
export function utf8Bytes(text: string): Uint8Array;
export function utf8BytesFallback(text: string): Uint8Array;
export function utf8DecodeStrict(input: RawBytes): string;
export function toUint8Array(input: ByteInput, errorCode?: PerimeterErrorCode): Uint8Array;
export function bytesToHex(bytes: RawBytes): string;
export function hexToBytes(hex: string, expectedByteLength?: number, errorCode?: PerimeterErrorCode): Uint8Array;
export function constantTimeEqual(a: ByteInput, b: ByteInput): boolean;
export function sha256Bytes(input: ByteInput): Uint8Array;
export function sha256Hex(input: ByteInput): string;
export function hmacSha256Bytes(key: ByteInput, message: ByteInput): Uint8Array;
export function hmacSha256Hex(key: ByteInput, message: ByteInput): string;
export function hkdfSha256(salt: ByteInput, ikm: ByteInput, info: ByteInput, length: number): Uint8Array;
export function parseJsonStrict(text: string): unknown;
export function parseJsonStrictDetailed(text: string): { value: unknown; floatPaths: string[] };
export function isCanonicalToken(value: unknown): boolean;
export function isEd25519Supported(opts?: Ed25519Options): Promise<boolean>;
export function deriveEd25519PublicKey(secretKey: Uint8Array | string, opts?: Ed25519Options): Promise<string>;
export function signEd25519(message: ByteInput, secretKey: Uint8Array | string, opts?: Ed25519Options): Promise<string>;
export function verifyEd25519(
  message: ByteInput,
  publicKey: Uint8Array | string,
  signature: Uint8Array | string,
  opts?: Ed25519Options
): Promise<boolean>;

// --- Signal ---
export function normalizeNow(now?: number | null): number;
export function normalizeMaxSkewSecs(opts?: ClockToleranceOptions | number | null): number;
export function compareUtf8(a: string, b: string): number;
export function parseSignal(input: SignalInput): Signal;
export function serializeSignal(signal: SignalInput, opts?: SerializeOptions): string;
export function isExpired(signal: SignalInput, now?: number, opts?: ClockToleranceOptions): boolean;
export function validateSignalAt(signal: SignalInput, now?: number, opts?: ClockToleranceOptions): Signal;
export function isSignalValidAt(signal: SignalInput, now?: number, opts?: ClockToleranceOptions): boolean;
/** Legacy: a scope word alone never lifts protection; always returns false. */
export function allows(signal: SignalInput, scope: string, now?: number): boolean;
export function placeKeyHash(placePublicKey: string | Uint8Array): string;
export function allowsAuthenticated(
  signal: SignalInput,
  scope: string,
  placePublicKey: string | Uint8Array,
  now?: number
): boolean;
/** Full exemption check: binding + verified Ed25519 signal signature. */
export function allowsAuthenticatedVerified(
  signal: SignalInput,
  scope: string,
  placePublicKey: string | Uint8Array,
  now?: number,
  opts?: Ed25519Options
): Promise<boolean>;
/** Scope-less binding check for a graduated receipt exemption. */
export function allowsAuthenticatedAnyScope(
  signal: SignalInput,
  placePublicKey: string | Uint8Array,
  now?: number
): boolean;
/** Full scope-less exemption check: key binding + verified signal signature. */
export function allowsAuthenticatedAnyScopeVerified(
  signal: SignalInput,
  placePublicKey: string | Uint8Array,
  now?: number,
  opts?: Ed25519Options
): Promise<boolean>;
export function flagsAny(flagsOrSignal: Flags | Signal | Record<string, unknown>): boolean;
export function flagsNone(flagsOrSignal: Flags | Signal | Record<string, unknown>): boolean;
export function canonicalString(signal: SignalInput): string;
export function ed25519CanonicalString(signal: SignalInput, publicKey?: string | Uint8Array): string;
export function canonicalV3(
  signal: SignalInput,
  opts?: { sigAlg?: SignatureAlgorithm; publicKey?: string | Uint8Array | null }
): Uint8Array;
export function canonicalV3Hex(
  signal: SignalInput,
  opts?: { sigAlg?: SignatureAlgorithm; publicKey?: string | Uint8Array | null }
): string;
export function signalHash(signal: SignalInput): string;
export function signSignalHmac(signal: SignalInput, key: ByteInput): Signal;
export function verifySignalHmac(signal: SignalInput, key: ByteInput): boolean;
export function signSignalEd25519(
  signal: SignalInput,
  secretKey: Uint8Array | string,
  opts?: Ed25519Options
): Promise<Signal>;
export function verifySignalEd25519(signal: SignalInput, opts?: Ed25519Options): Promise<boolean>;
export function needsKeyRotation(createdAt: number, now?: number): boolean;
export function oldKeyStillVerifiable(rotatedAt: number, now?: number): boolean;
export function parseWellKnown(input: string | Record<string, unknown>): WellKnownResult;

// --- BLE ---
export function randomEphemeralId(): number;
export function encodeBleAdvertisement(adv: Omit<BleAdvertisement, 'version'> | BleAdvertisement): Uint8Array;
export function decodeBleAdvertisement(input: RawBytes): BleAdvertisement;
export function bleFromSignal(signal: SignalInput, ephemeralId?: number): BleAdvertisement;
export function isBleExpired(
  adv: Pick<BleAdvertisement, 'expires_at'>,
  now?: number,
  opts?: ClockToleranceOptions
): boolean;
export function decodeBleAdvertisementAt(
  input: RawBytes,
  now?: number,
  opts?: ClockToleranceOptions
): BleAdvertisement;
export function validateBleAdvertisementAt(
  adv: Pick<BleAdvertisement, 'expires_at'>,
  now?: number,
  opts?: ClockToleranceOptions
): BleAdvertisement;
export function rotationWindow(now?: number): { epoch: number; windowStart: number; windowEnd: number };
export function deriveEphemeralSubject(seed: Uint8Array | string, now?: number, nonce?: number): string;
export function deriveEphemeralId(seed: Uint8Array | string, now?: number, nonce?: number): number;
export function deriveWindowKeySeed(seed: Uint8Array | string, now?: number, nonce?: number): Uint8Array;

// --- Merkle Tree ---
export function merkleLeafHash(entryHashBytes32: Hash32Input): Uint8Array;
export function merkleNodeHash(left32: Hash32Input, right32: Hash32Input): Uint8Array;
export function computeChainedEntryHash(
  seq: number | bigint,
  prevHashBytes32: Hash32Input,
  receipt: ReceiptInput
): Uint8Array;
export function buildMerkleTree(entryHashesHex: readonly Hash32Input[]): MerkleTree;
export function getMerkleProof(entryHashesHex: readonly Hash32Input[], index: number): MerkleProof;
export function verifyMerkleProof(proof: MerkleProofInput, expectedRootHex: Hash32Input): boolean;

// --- Unlinkable Presence Commitments ---
export function randomSaltHex(): string;
export function createPresenceCommitment(params: PresenceCommitmentParams): PresenceCommitment;
export function verifyPresenceCommitment(
  commitmentObj: PresenceCommitmentInput,
  opening: PresenceCommitmentParams
): boolean;

// --- Policy ---
export function decide(
  signal: SignalInput,
  now?: number,
  faceRects?: readonly FaceRect[],
  opts?: DecideOptions
): Decision;
export function decideVerified(
  signal: SignalInput,
  now?: number,
  faceRects?: readonly FaceRect[],
  opts?: DecideOptions
): Promise<Decision>;
export function mergeSignals(
  signals: readonly (SignalInput | BleAdvertisement)[],
  now?: number,
  opts?: ClockToleranceOptions
): MergedSignal;

// --- Spatial / OpenXR ---
export function distance3D(a: Pose3D, b: Pose3D): number;
export function boundingBoxContains(box: BoundingBox3D, point: Pose3D): boolean;
export function evaluateOpenXrFrame(params: OpenXrFrameRequest): OpenXrFrameResult;

// --- Graduated per-flag declarations ---
export function parseFlagsHonoured(value: unknown): FlagsHonoured;
export function defaultFlagsHonoured(requestedFlags: Flags): FlagsHonoured;
export function flagsHonouredFromRequested(
  requestedFlags: Flags,
  honouredFlags: Flags
): FlagsHonoured;
export function flagsHonouredFromPolicy(
  requestedFlags: Flags,
  effectiveFlags: Flags,
  scopeExempted: boolean
): FlagsHonoured;
export function flagsHonouredConsistent(
  flagsHonoured: FlagsHonoured,
  requestedFlags: Flags
): boolean;
export function requestedFlagsAllHonoured(
  flagsHonoured: FlagsHonoured,
  requestedFlags: Flags,
  exemptionsVerified: boolean
): boolean;
export function flagHonourStatusCode(status: FlagHonourStatus): number;

// --- Receipt ---
export function parseReceipt(input: ReceiptInput): ReceiptV2;
export function serializeReceipt(receipt: ReceiptInput, opts?: SerializeOptions): string;
export function buildReceipt(signal: SignalInput, opts?: BuildReceiptOptions): ReceiptV2;
export function receiptCanonicalString(receipt: ReceiptInput): string;
/** Legacy pre-graduation canonical bytes: never signed or verified. */
export function receiptCanonicalV3(receipt: ReceiptInput): Uint8Array;
/** Canonical v4 bytes: the only signed form (statuses bound). */
export function receiptCanonicalV4(receipt: ReceiptInput): Uint8Array;
export function verifyReceipt(
  receipt: ReceiptInput,
  signal: SignalInput,
  now?: number,
  opts?: ClockToleranceOptions
): ReceiptVerificationResult;
export function receiptWarnings(
  receipt: ReceiptInput,
  signal?: SignalInput
): ReceiptWarning[];
export function signReceiptEd25519(
  receipt: ReceiptInput,
  secretKey: Uint8Array | string,
  opts?: Ed25519Options
): Promise<ReceiptV2>;
export function verifyReceiptSignature(
  receipt: ReceiptInput,
  placePublicKey: Uint8Array | string,
  opts?: Ed25519Options
): Promise<boolean | null>;
export function verifyReceiptSigned(
  receipt: ReceiptInput,
  signal: SignalInput,
  placePublicKey: Uint8Array | string,
  now?: number,
  opts?: Ed25519Options & ClockToleranceOptions
): Promise<ReceiptVerificationResult>;
export function computeReceiptMerkleRoot(receipts: readonly ReceiptInput[]): string;
export function verifyReceiptChain(
  receipts: readonly ReceiptInput[],
  signal: SignalInput,
  opts?: ReceiptChainOptions
): Promise<ReceiptChainResult>;

// --- GATT ---
export function encodeGattPayload(json: string): Uint8Array;
export function decodeGattPayload(input: RawBytes): string;
export function encodeGattSignal(signal: SignalInput, opts?: SerializeOptions): Uint8Array;
export function decodeGattSignal(
  bytes: RawBytes,
  opts?: { now?: number; maxSkewSecs?: number }
): Signal;
export function encodeGattReceipt(receipt: ReceiptInput, opts?: SerializeOptions): Uint8Array;
export function decodeGattReceipt(bytes: RawBytes): ReceiptV2;
export function chunkAttPayload(payload: RawBytes, mtu?: number): Uint8Array[];
export function reassembleAttChunks(chunks: readonly RawBytes[], maxBytes?: number): Uint8Array;
export interface GattRateLimiter {
  tryAcquire(peerKey: number | string, now: number): { ok: boolean; retryAfterSecs: number };
  trackedPeers(now: number): number;
}
export function createGattRateLimiter(): GattRateLimiter;

// --- Redaction ---
export function createRedactionPipeline(options?: RedactionOptions): RedactionPipeline;

// --- Web Bluetooth ---
export function getWebBluetoothCapabilities(nav?: Navigator | Record<string, unknown>): WebBluetoothCapabilities;
export function createBleScanner(opts?: BleScannerOptions): BleScanner;

// --- Rust WASM Bridge ---
export function loadPerimeterWasm(
  source: PerimeterWasmSource,
  opts?: LoadPerimeterWasmOptions
): Promise<PerimeterWasmBridge>;

export as namespace Perimeter;
