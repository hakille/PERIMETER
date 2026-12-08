/**
 * @perimeter-protocol/sdk-web (v0.7.0)
 * Zero-dependency Browser + Edge + Node SDK with 100% Rust `perimeter-core` parity.
 */

export {
  SDK_VERSION,
  VERSION,
  VERSION_V2,
  COMMITMENT_VERSION,
  PERIMETER_BLE_SERVICE_UUID,
  PERIMETER_GATT_SIGNAL_CHAR_UUID,
  PERIMETER_GATT_RECEIPT_CHAR_UUID,
  BLE_ADVERTISEMENT_VERSION,
  BLE_ADVERTISEMENT_LEN,
  EPHEMERAL_ID_ROTATION_SECS,
  ED25519_KEY_LIFETIME_SECS,
  ED25519_GRACE_SECS,
  GATT_MAX_PAYLOAD_BYTES,
  GATT_SESSION_TIMEOUT_SECS,
  KNOWN_FLAGS,
} from './constants.js';

export { ERROR_CODES, PerimeterError } from './errors.js';

export {
  utf8Bytes,
  utf8BytesFallback,
  utf8DecodeStrict,
  toUint8Array,
  bytesToHex,
  hexToBytes,
  constantTimeEqual,
  sha256Bytes,
  sha256Hex,
  hmacSha256Bytes,
  hmacSha256Hex,
  isEd25519Supported,
  deriveEd25519PublicKey,
  signEd25519,
  verifyEd25519,
} from './crypto.js';

export {
  FORBIDDEN_CANONICAL_RE,
  normalizeNow,
  compareUtf8,
  parseSignal,
  serializeSignal,
  isExpired,
  allows,
  flagsAny,
  flagsNone,
  canonicalString,
  ed25519CanonicalString,
  signalHash,
  signSignalHmac,
  verifySignalHmac,
  signSignalEd25519,
  verifySignalEd25519,
  needsKeyRotation,
  oldKeyStillVerifiable,
  parseWellKnown,
} from './signal.js';

export {
  randomEphemeralId,
  encodeBleAdvertisement,
  decodeBleAdvertisement,
  bleFromSignal,
  isBleExpired,
} from './ble.js';

export {
  GENESIS_PREV_HASH_HEX,
  merkleLeafHash,
  merkleNodeHash,
  computeChainedEntryHash,
  buildMerkleTree,
  getMerkleProof,
  verifyMerkleProof,
} from './merkle.js';

export {
  randomSaltHex,
  createPresenceCommitment,
  verifyPresenceCommitment,
} from './commitment.js';

export { decide, mergeSignals } from './policy.js';

export {
  distance3D,
  boundingBoxContains,
  evaluateOpenXrFrame,
} from './spatial.js';

export {
  parseReceipt,
  serializeReceipt,
  buildReceipt,
  receiptCanonicalString,
  verifyReceipt,
  signReceiptEd25519,
  verifyReceiptSignature,
  verifyReceiptSigned,
  computeReceiptMerkleRoot,
  verifyReceiptChain,
} from './receipt.js';

export {
  encodeGattPayload,
  decodeGattPayload,
  encodeGattSignal,
  decodeGattSignal,
  encodeGattReceipt,
  decodeGattReceipt,
  chunkAttPayload,
  reassembleAttChunks,
} from './gatt.js';

export { createRedactionPipeline } from './redaction.js';

export { getWebBluetoothCapabilities, createBleScanner } from './bluetooth.js';

export { loadPerimeterWasm } from './wasm-bridge.js';
