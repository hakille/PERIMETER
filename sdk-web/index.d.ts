/**
 * TypeScript definitions for @perimeter-protocol/sdk-web (v0.6.0)
 * 100% parity with Rust `perimeter-core`.
 */

export const SDK_VERSION: '0.6.0';
export const VERSION: 'PERIMETER-1';
export const VERSION_V2: 'PERIMETER-2';
export const PERIMETER_BLE_SERVICE_UUID: '50455249-4D45-5445-5200-000000000001';
export const PERIMETER_GATT_SIGNAL_CHAR_UUID: '50455249-4D45-5445-5200-000000000002';
export const PERIMETER_GATT_RECEIPT_CHAR_UUID: '50455249-4D45-5445-5200-000000000003';
export const BLE_ADVERTISEMENT_VERSION: 0x02;
export const BLE_ADVERTISEMENT_LEN: 10;
export const EPHEMERAL_ID_ROTATION_SECS: 900;
export const ED25519_KEY_LIFETIME_SECS: 2592000;
export const ED25519_GRACE_SECS: 604800;
export const GATT_MAX_PAYLOAD_BYTES: 512;
export const GATT_SESSION_TIMEOUT_SECS: 5;
export const KNOWN_FLAGS: readonly ['no-face', 'no-voice', 'no-identify', 'no-retain'];
export const FORBIDDEN_CANONICAL_RE: RegExp;

export type KnownFlag = 'no-face' | 'no-voice' | 'no-identify' | 'no-retain';

export type PerimeterErrorCode =
  | 'INVALID_JSON'
  | 'MISSING_FIELD'
  | 'UNSUPPORTED_VERSION'
  | 'EXPIRED'
  | 'BAD_SIGNATURE'
  | 'INVALID_SUBJECT'
  | 'INVALID_FLAG'
  | 'INVALID_CANONICAL_FIELD'
  | 'INVALID_BLE_FRAME'
  | 'INVALID_GATT_PAYLOAD'
  | 'PAYLOAD_TOO_LARGE'
  | 'ED25519_NOT_AVAILABLE'
  | 'INVALID_KEY';

export const ERROR_CODES: Readonly<Record<PerimeterErrorCode, PerimeterErrorCode>>;

export class PerimeterError extends Error {
  readonly code: PerimeterErrorCode;
  readonly details?: Record<string, unknown>;
  constructor(code: PerimeterErrorCode, message: string, details?: Record<string, unknown>);
}

export type ByteInput = Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[] | string;
export type RawBytes = Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[];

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
}

export type SignatureAlgorithm = 'ed25519' | 'hmac-sha256';

export interface Signal {
  version: 'PERIMETER-1';
  subject: string;
  flags: Flags;
  allow: AllowEntry[];
  expires_at: number;
  issued_at: number | null;
  signature: string | null;
  sig_alg: SignatureAlgorithm | null;
  public_key: string | null;
  signature_v2: string | null;
}

export interface MergedSignal extends Signal {
  active_count: number;
}

export type SignalInput = string | Partial<Signal> & Record<string, unknown>;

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

export type WellKnownResult =
  | { kind: 'signal'; signal: Signal }
  | { kind: 'place'; place: PlaceManifest };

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
}

export interface Decision {
  blur: boolean;
  regions: FaceRect[];
  allowedScope: string | null;
  reason: string;
}

export interface ReceiptV2 {
  version: 'PERIMETER-2';
  cameras_seen: number;
  honoured: number;
  stored: number;
  timestamp: number;
  place_id: string | null;
  signal_hash: string;
  camera_signature: string | null;
}

export type ReceiptInput = string | Partial<ReceiptV2> & Record<string, unknown>;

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
}

export interface ReceiptCheck {
  signal_hash_matches: boolean;
  signal_valid_at_receipt: boolean;
  stored_is_zero: boolean;
  honoured_all_seen: boolean;
  timestamp_not_in_future: boolean;
  camera_signature_valid: boolean | null;
}

export interface ReceiptVerificationResult {
  checks: ReceiptCheck;
  ok: boolean;
  fullyVerifiedWithSignature: boolean;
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
export function compareUtf8(a: string, b: string): number;
export function parseSignal(input: SignalInput): Signal;
export function serializeSignal(signal: SignalInput, opts?: SerializeOptions): string;
export function isExpired(signal: SignalInput, now?: number): boolean;
export function allows(signal: SignalInput, scope: string, now?: number): boolean;
export function flagsAny(flagsOrSignal: Flags | Signal | Record<string, unknown>): boolean;
export function flagsNone(flagsOrSignal: Flags | Signal | Record<string, unknown>): boolean;
export function canonicalString(signal: SignalInput): string;
export function ed25519CanonicalString(signal: SignalInput, publicKey?: string | Uint8Array): string;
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
export function isBleExpired(adv: Pick<BleAdvertisement, 'expires_at'>, now?: number): boolean;

// --- Policy ---
export function decide(
  signal: SignalInput,
  now?: number,
  faceRects?: readonly FaceRect[],
  opts?: DecideOptions
): Decision;
export function mergeSignals(
  signals: readonly (SignalInput | BleAdvertisement)[],
  now?: number
): MergedSignal;

// --- Receipt ---
export function parseReceipt(input: ReceiptInput): ReceiptV2;
export function serializeReceipt(receipt: ReceiptInput, opts?: SerializeOptions): string;
export function buildReceipt(signal: SignalInput, opts?: BuildReceiptOptions): ReceiptV2;
export function receiptCanonicalString(receipt: ReceiptInput): string;
export function verifyReceipt(receipt: ReceiptInput, signal: SignalInput, now?: number): ReceiptVerificationResult;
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
  opts?: Ed25519Options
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
export function decodeGattSignal(bytes: RawBytes): Signal;
export function encodeGattReceipt(receipt: ReceiptInput, opts?: SerializeOptions): Uint8Array;
export function decodeGattReceipt(bytes: RawBytes): ReceiptV2;
export function chunkAttPayload(payload: RawBytes, mtu?: number): Uint8Array[];
export function reassembleAttChunks(chunks: readonly RawBytes[], maxBytes?: number): Uint8Array;

// --- Redaction ---
export function createRedactionPipeline(options?: RedactionOptions): RedactionPipeline;

// --- Web Bluetooth ---
export function getWebBluetoothCapabilities(nav?: Navigator | Record<string, unknown>): WebBluetoothCapabilities;
export function createBleScanner(opts?: BleScannerOptions): BleScanner;

export as namespace Perimeter;
