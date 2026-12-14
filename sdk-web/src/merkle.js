/**
 * Domain-Separated SHA-256 Binary Merkle Tree & Hash-Chained Audit Entries.
 *
 * 100% bit-for-bit parity with Rust `crates/perimeter-core/src/receipt.rs`:
 * - `computeChainedEntryHash(seq, prevHashBytes32, receipt)`:
 *     SHA-256("PERIMETER-CHAIN-ENTRY\0" || u64_be(seq) || prev_hash_32
 *             || u32_be(canon.len) || utf8(canon) || (1 || sig_64 | 0))
 * - `merkleLeafHash(entryHashBytes32)`:
 *     SHA-256("PERIMETER-MERKLE-LEAF\0" || entry_hash_32)
 * - `merkleNodeHash(left32, right32)`:
 *     SHA-256("PERIMETER-MERKLE-NODE\0" || left_32 || right_32)
 *   (odd levels duplicate the trailing node, matching `ReceiptChain::merkle_root`).
 */

import { KNOWN_FLAGS, PAIRING_MODE_SCENE, RECEIPT_VERSION } from './constants.js';
import { flagHonourStatusCode, parseFlagsHonoured } from './flags.js';
import { parseJsonStrictDetailed } from './json.js';
import { ERROR_CODES, PerimeterError } from './errors.js';
import {
  bytesToHex,
  constantTimeEqual,
  hexToBytes,
  sha256Bytes,
  toUint8Array,
  utf8Bytes,
} from './crypto.js';
import {
  isCanonicalToken,
  isHexString,
  isPlainObject,
  isUint32,
  isUnsignedSafeInt,
  rejectFloatLiteral,
} from './signal.js';

const MERKLE_LEAF_DOMAIN = utf8Bytes('PERIMETER-MERKLE-LEAF\0');
const MERKLE_NODE_DOMAIN = utf8Bytes('PERIMETER-MERKLE-NODE\0');
const CHAIN_ENTRY_DOMAIN = utf8Bytes('PERIMETER-CHAIN-ENTRY\0');

/** 32 zero bytes (64-char hex) used as `prev_hash` for seq 0 in a receipt chain. */
export const GENESIS_PREV_HASH_HEX = '00'.repeat(32);

function merkleNormalizeHash32(input, label) {
  if (typeof input === 'string') {
    return hexToBytes(input, 32, ERROR_CODES.CHAIN_INTEGRITY_ERROR);
  }
  const bytes = toUint8Array(input, ERROR_CODES.CHAIN_INTEGRITY_ERROR);
  if (bytes.length !== 32) {
    throw new PerimeterError(
      ERROR_CODES.CHAIN_INTEGRITY_ERROR,
      `${label} must be exactly 32 bytes (or 64 hex chars), got ${bytes.length} bytes`
    );
  }
  return bytes;
}

function merkleWriteU32Be(buf, offset, value) {
  buf[offset] = (value >>> 24) & 0xff;
  buf[offset + 1] = (value >>> 16) & 0xff;
  buf[offset + 2] = (value >>> 8) & 0xff;
  buf[offset + 3] = value & 0xff;
}

function merkleWriteU64Be(buf, offset, value) {
  let v;
  if (typeof value === 'bigint') {
    if (value < 0n || value > 0xffffffffffffffffn) {
      throw new PerimeterError(
        ERROR_CODES.CHAIN_INTEGRITY_ERROR,
        'u64 value out of range (0..=2^64-1)'
      );
    }
    v = value;
  } else if (isUnsignedSafeInt(value)) {
    v = BigInt(value);
  } else {
    throw new PerimeterError(
      ERROR_CODES.CHAIN_INTEGRITY_ERROR,
      'Expected non-negative integer or bigint for u64 field'
    );
  }
  buf[offset] = Number((v >> 56n) & 0xffn);
  buf[offset + 1] = Number((v >> 48n) & 0xffn);
  buf[offset + 2] = Number((v >> 40n) & 0xffn);
  buf[offset + 3] = Number((v >> 32n) & 0xffn);
  buf[offset + 4] = Number((v >> 24n) & 0xffn);
  buf[offset + 5] = Number((v >> 16n) & 0xffn);
  buf[offset + 6] = Number((v >> 8n) & 0xffn);
  buf[offset + 7] = Number(v & 0xffn);
}

/**
 * Normalize a graduated PERIMETER-3 receipt input (object or JSON
 * string) into its canonical v4 bytes and optional 64-byte Ed25519
 * signature bytes, matching `crates/perimeter-core/src/receipt.rs`.
 */
function merkleExtractReceiptFields(receipt) {
  let obj;
  let floatPaths = [];
  if (typeof receipt === 'string') {
    const detailed = parseJsonStrictDetailed(receipt);
    obj = detailed.value;
    floatPaths = detailed.floatPaths;
  } else {
    obj = receipt;
  }
  for (const field of ['cameras_seen', 'honoured', 'stored', 'timestamp']) {
    rejectFloatLiteral(floatPaths, field, field);
  }
  if (!isPlainObject(obj)) {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid receipt: expected JSON object');
  }
  if (obj.version !== RECEIPT_VERSION) {
    throw new PerimeterError(
      obj.version === undefined || obj.version === null
        ? ERROR_CODES.MISSING_FIELD
        : ERROR_CODES.UNSUPPORTED_VERSION,
      `Invalid or unsupported receipt version: ${String(obj.version)}`
    );
  }
  for (const field of ['cameras_seen', 'honoured', 'stored']) {
    if (obj[field] === undefined || obj[field] === null) {
      throw new PerimeterError(ERROR_CODES.MISSING_FIELD, `Missing required field: ${field}`);
    }
    if (!isUint32(obj[field])) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `Invalid ${field}: expected unsigned 32-bit integer`
      );
    }
  }
  if (obj.timestamp === undefined || obj.timestamp === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: timestamp');
  }
  if (!isUnsignedSafeInt(obj.timestamp)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid timestamp: expected non-negative safe integer'
    );
  }
  if (obj.signal_hash === undefined || obj.signal_hash === null) {
    throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'Missing required field: signal_hash');
  }
  if (!isHexString(obj.signal_hash, 64)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid signal_hash: expected 64 hex characters'
    );
  }
  if (
    obj.pairing !== undefined &&
    obj.pairing !== null &&
    obj.pairing !== PAIRING_MODE_SCENE
  ) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid pairing: must be "scene" in v1 (no per-person mode)'
    );
  }
  let placeId = null;
  if (obj.place_id !== undefined && obj.place_id !== null) {
    if (!isCanonicalToken(obj.place_id)) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_CANONICAL_FIELD,
        'Invalid place_id: must match ^[a-z0-9][a-z0-9-]{0,63}$'
      );
    }
    placeId = obj.place_id;
  }
  let sigBytes = null;
  if (obj.camera_signature !== undefined && obj.camera_signature !== null) {
    if (!isHexString(obj.camera_signature, 128)) {
      throw new PerimeterError(
        ERROR_CODES.BAD_SIGNATURE,
        'Invalid camera_signature: expected 128 hex characters'
      );
    }
    sigBytes = hexToBytes(obj.camera_signature, 64, ERROR_CODES.BAD_SIGNATURE);
  }
  // Graduated per-flag declaration, strict (parity parseReceipt).
  const flagsHonoured = parseFlagsHonoured(obj.flags_honoured);
  // Canonical v4 bytes (the signed form), parity with Rust
  // ReceiptV2::receipt_canonical_v4 — no separator collisions.
  const parts = [
    utf8Bytes('PERIMETER-4-RECEIPT\0'),
    utf8Bytes(PAIRING_MODE_SCENE),
    new Uint8Array([0]),
  ];
  const pushU32 = (value) => {
    const out = new Uint8Array(4);
    merkleWriteU32Be(out, 0, value);
    parts.push(out);
  };
  const pushU64 = (value) => {
    const out = new Uint8Array(8);
    merkleWriteU64Be(out, 0, value);
    parts.push(out);
  };
  const pushLp = (value) => {
    const bytes = utf8Bytes(value);
    pushU32(bytes.length);
    parts.push(bytes);
  };
  pushU32(obj.cameras_seen);
  pushU32(obj.honoured);
  pushU32(obj.stored);
  pushU64(obj.timestamp);
  if (placeId === null) {
    parts.push(new Uint8Array([0]));
  } else {
    parts.push(new Uint8Array([1]));
    pushLp(placeId);
  }
  pushLp(obj.signal_hash.toLowerCase());
  // I-17 declarations bound into the signed canonical form (parity Rust
  // `ReceiptV2::receipt_canonical_v4` / sdk-web `receiptCanonicalV4`):
  // absent reads as the honest defaults, anything else is rejected.
  const clock = obj.clock === undefined || obj.clock === null ? 'untrusted' : obj.clock;
  if (clock !== 'trusted' && clock !== 'untrusted') {
    throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Invalid clock: must be "trusted" or "untrusted"');
  }
  const placeKey =
    obj.place_key === undefined || obj.place_key === null ? 'unverified' : obj.place_key;
  if (placeKey !== 'verified' && placeKey !== 'unverified') {
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      'Invalid place_key: must be "verified" or "unverified"'
    );
  }
  pushLp(clock);
  pushLp(placeKey);
  // Per-flag statuses bound into the chain entry, fixed order:
  // flipping no-retain not-honoured -> honoured breaks the chain.
  parts.push(
    new Uint8Array(KNOWN_FLAGS.map((name) => flagHonourStatusCode(flagsHonoured[name])))
  );
  const canonicalBytes = new Uint8Array(parts.reduce((acc, part) => acc + part.length, 0));
  let offset = 0;
  for (const part of parts) {
    canonicalBytes.set(part, offset);
    offset += part.length;
  }
  return { canonicalBytes, sigBytes };
}

/**
 * Domain-separated SHA-256 hash of a Merkle leaf (`"PERIMETER-MERKLE-LEAF\0" || entryHash32`).
 * Parity with Rust `merkle_leaf_hash` (`crates/perimeter-core/src/receipt.rs`).
 *
 * @param {Uint8Array | string} entryHashBytes32
 * @returns {Uint8Array} 32-byte SHA-256 digest
 */
export function merkleLeafHash(entryHashBytes32) {
  const entry = merkleNormalizeHash32(entryHashBytes32, 'entryHash');
  const buf = new Uint8Array(MERKLE_LEAF_DOMAIN.length + 32);
  buf.set(MERKLE_LEAF_DOMAIN, 0);
  buf.set(entry, MERKLE_LEAF_DOMAIN.length);
  return sha256Bytes(buf);
}

/**
 * Domain-separated SHA-256 hash of an internal Merkle node
 * (`"PERIMETER-MERKLE-NODE\0" || left32 || right32`).
 * Parity with Rust `merkle_node_hash` (`crates/perimeter-core/src/receipt.rs`).
 *
 * @param {Uint8Array | string} left32
 * @param {Uint8Array | string} right32
 * @returns {Uint8Array} 32-byte SHA-256 digest
 */
export function merkleNodeHash(left32, right32) {
  const left = merkleNormalizeHash32(left32, 'left');
  const right = merkleNormalizeHash32(right32, 'right');
  const buf = new Uint8Array(MERKLE_NODE_DOMAIN.length + 64);
  buf.set(MERKLE_NODE_DOMAIN, 0);
  buf.set(left, MERKLE_NODE_DOMAIN.length);
  buf.set(right, MERKLE_NODE_DOMAIN.length + 32);
  return sha256Bytes(buf);
}

/**
 * Compute the domain-separated hash-chained entry digest for a graduated receipt at `seq`.
 * Bit-for-bit identical to Rust `compute_chain_entry_hash` (`crates/perimeter-core/src/receipt.rs`):
 *
 *   SHA-256(
 *     "PERIMETER-CHAIN-ENTRY\0"
 *     || u64_be(seq)
 *     || prev_hash_32
 *     || u32_be(canon_v4.length)
 *     || canon_v4
 *     || (sig ? [1, ...sig_64] : [0])
 *   )
 *
 * @param {number | bigint} seq
 * @param {Uint8Array | string} prevHashBytes32
 * @param {string | Record<string, unknown>} receipt
 * @returns {Uint8Array} 32-byte SHA-256 digest
 */
export function computeChainedEntryHash(seq, prevHashBytes32, receipt) {
  const prevHash = merkleNormalizeHash32(prevHashBytes32, 'prevHash');
  const { canonicalBytes: canonBytes, sigBytes } = merkleExtractReceiptFields(receipt);
  const tailLen = sigBytes ? 1 + 64 : 1;
  const totalLen = CHAIN_ENTRY_DOMAIN.length + 8 + 32 + 4 + canonBytes.length + tailLen;
  const buf = new Uint8Array(totalLen);

  let off = 0;
  buf.set(CHAIN_ENTRY_DOMAIN, off);
  off += CHAIN_ENTRY_DOMAIN.length;

  merkleWriteU64Be(buf, off, seq);
  off += 8;

  buf.set(prevHash, off);
  off += 32;

  merkleWriteU32Be(buf, off, canonBytes.length);
  off += 4;

  buf.set(canonBytes, off);
  off += canonBytes.length;

  if (sigBytes) {
    buf[off] = 1;
    buf.set(sigBytes, off + 1);
  } else {
    buf[off] = 0;
  }

  return sha256Bytes(buf);
}

/**
 * Build a complete domain-separated binary SHA-256 Merkle tree over an array of
 * 32-byte entry hashes (64-char hex strings or `Uint8Array(32)`).
 * Odd levels duplicate the trailing node (100% parity with Rust `ReceiptChain::merkle_root`).
 *
 * @param {Array<string | Uint8Array>} entryHashesHex
 * @returns {{ root: string | null, levels: string[][], leafCount: number }}
 */
export function buildMerkleTree(entryHashesHex) {
  if (!Array.isArray(entryHashesHex)) {
    throw new PerimeterError(
      ERROR_CODES.CHAIN_INTEGRITY_ERROR,
      'buildMerkleTree expects an array of entry hashes'
    );
  }
  if (entryHashesHex.length === 0) {
    return {
      root: null,
      levels: [],
      leafCount: 0,
    };
  }

  let level = entryHashesHex.map((h) => merkleLeafHash(h));
  const rawLevels = [level];

  while (level.length > 1) {
    const next = [];
    for (let i = 0; i < level.length; i += 2) {
      const left = level[i];
      const right = i + 1 < level.length ? level[i + 1] : left;
      next.push(merkleNodeHash(left, right));
    }
    rawLevels.push(next);
    level = next;
  }

  return {
    root: bytesToHex(level[0]),
    levels: rawLevels.map((lvl) => lvl.map((node) => bytesToHex(node))),
    leafCount: entryHashesHex.length,
  };
}

/**
 * Generate a compact binary SHA-256 Merkle inclusion proof for entry `index`.
 * Parity with Rust `ReceiptChain::merkle_proof`.
 *
 * @param {Array<string | Uint8Array>} entryHashesHex
 * @param {number} index
 * @returns {{
 *   leafIndex: number,
 *   leafHash: string,
 *   siblings: Array<{ hash: string, isRight: boolean }>,
 *   root: string
 * }}
 */
export function getMerkleProof(entryHashesHex, index) {
  if (!Array.isArray(entryHashesHex)) {
    throw new PerimeterError(
      ERROR_CODES.CHAIN_INTEGRITY_ERROR,
      'getMerkleProof expects an array of entry hashes'
    );
  }
  if (!Number.isInteger(index) || index < 0 || index >= entryHashesHex.length) {
    throw new PerimeterError(
      ERROR_CODES.CHAIN_INTEGRITY_ERROR,
      `Merkle proof index ${String(index)} out of bounds for ${entryHashesHex.length} entries`
    );
  }

  let level = entryHashesHex.map((h) => merkleLeafHash(h));
  const leafHash = bytesToHex(level[index]);
  let idx = index;
  const siblings = [];

  while (level.length > 1) {
    if (idx % 2 === 0) {
      const right = idx + 1 < level.length ? level[idx + 1] : level[idx];
      siblings.push({ hash: bytesToHex(right), isRight: true });
    } else {
      siblings.push({ hash: bytesToHex(level[idx - 1]), isRight: false });
    }

    const next = [];
    for (let i = 0; i < level.length; i += 2) {
      const left = level[i];
      const right = i + 1 < level.length ? level[i + 1] : left;
      next.push(merkleNodeHash(left, right));
    }
    level = next;
    idx = Math.floor(idx / 2);
  }

  return {
    leafIndex: index,
    leafHash,
    siblings,
    root: bytesToHex(level[0]),
  };
}

/**
 * Verify a Merkle inclusion proof against `expectedRootHex` using constant-time comparison.
 * Parity with Rust `MerkleProof::verify`.
 *
 * @param {{
 *   leafIndex?: number,
 *   leafHash?: string | Uint8Array,
 *   leaf_hash?: string | Uint8Array,
 *   siblings: Array<{ hash: string | Uint8Array, isRight?: boolean, is_right?: boolean } | [string | Uint8Array, boolean]>
 * }} proof
 * @param {string | Uint8Array} expectedRootHex
 * @returns {boolean}
 */
export function verifyMerkleProof(proof, expectedRootHex) {
  if (!isPlainObject(proof) || !Array.isArray(proof.siblings)) {
    return false;
  }
  const rawLeaf = proof.leafHash !== undefined ? proof.leafHash : proof.leaf_hash;
  if (rawLeaf === undefined || rawLeaf === null) {
    return false;
  }
  let current;
  let expectedRoot;
  try {
    current = merkleNormalizeHash32(rawLeaf, 'leafHash');
    expectedRoot = merkleNormalizeHash32(expectedRootHex, 'expectedRoot');
  } catch {
    return false;
  }

  for (let i = 0; i < proof.siblings.length; i++) {
    const step = proof.siblings[i];
    let sibRaw;
    let isRight;
    if (Array.isArray(step) && step.length === 2) {
      sibRaw = step[0];
      isRight = step[1];
    } else if (isPlainObject(step)) {
      sibRaw = step.hash;
      isRight = step.isRight !== undefined ? step.isRight : step.is_right;
    } else {
      return false;
    }
    if (typeof isRight !== 'boolean') {
      return false;
    }
    let sibBytes;
    try {
      sibBytes = merkleNormalizeHash32(sibRaw, `siblings[${i}]`);
    } catch {
      return false;
    }
    current = isRight ? merkleNodeHash(current, sibBytes) : merkleNodeHash(sibBytes, current);
  }

  return constantTimeEqual(current, expectedRoot);
}
