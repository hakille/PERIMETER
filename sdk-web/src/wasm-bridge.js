/**
 * Zero-Dependency Rust WebAssembly Bridge for `crates/perimeter-wasm` (v0.7.0).
 *
 * Works in BOTH:
 * - Browser (`URL` / `string` via `fetch` + `WebAssembly.instantiateStreaming` with
 *   automatic `arrayBuffer()` fallback, or `Response`)
 * - Node / Edge (`Uint8Array` / `ArrayBuffer` / `WebAssembly.Module` / `WebAssembly.Instance`)
 *
 * Wraps the exact `crates/perimeter-wasm` linear-memory ABI:
 * - `perimeter_alloc(len: i32) -> i32`
 * - `perimeter_dealloc(ptr: i32, len: i32)`
 * - Packed `u64` `(BigInt(ptr) << 32n) | BigInt(len)` JSON return decoding.
 */

import { ERROR_CODES, PerimeterError } from './errors.js';
import { hexToBytes, toUint8Array, utf8Bytes, utf8DecodeStrict } from './crypto.js';
import { isPlainObject, isUint32, isUnsignedSafeInt, normalizeNow } from './signal.js';
import { parseJsonStrict } from './json.js';

function wasmFlagsToMask(flagsOrMask) {
  if (typeof flagsOrMask === 'number') {
    if (!Number.isInteger(flagsOrMask) || flagsOrMask < 0 || flagsOrMask > 0x0f) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_FLAG,
        `BLE flagsMask must be an integer 0..=15, got ${String(flagsOrMask)}`
      );
    }
    return flagsOrMask;
  }
  if (isPlainObject(flagsOrMask)) {
    return (
      (flagsOrMask['no-face'] ? 0x01 : 0) |
      (flagsOrMask['no-voice'] ? 0x02 : 0) |
      (flagsOrMask['no-identify'] ? 0x04 : 0) |
      (flagsOrMask['no-retain'] ? 0x08 : 0)
    );
  }
  throw new PerimeterError(
    ERROR_CODES.INVALID_FLAG,
    'flagsMask must be an integer bitmask (0..=15) or flags object'
  );
}

function wasmRequireExport(exportsObj, primaryName, aliases = []) {
  if (typeof exportsObj[primaryName] === 'function') {
    return exportsObj[primaryName];
  }
  for (const alias of aliases) {
    if (typeof exportsObj[alias] === 'function') {
      return exportsObj[alias];
    }
  }
  throw new PerimeterError(
    ERROR_CODES.WASM_ERROR,
    `Missing required WASM export: ${primaryName}`
  );
}

async function wasmInstantiateFromSource(source, imports, opts) {
  if (typeof WebAssembly === 'undefined') {
    throw new PerimeterError(
      ERROR_CODES.WASM_ERROR,
      'WebAssembly is not available in this JavaScript runtime'
    );
  }
  if (source === undefined || source === null) {
    throw new PerimeterError(
      ERROR_CODES.WASM_ERROR,
      'Missing WASM binary source: provide a Uint8Array, ArrayBuffer, URL, Response, WebAssembly.Module, or WebAssembly.Instance'
    );
  }

  try {
    // 1. Pre-instantiated WebAssembly.Instance
    if (typeof WebAssembly.Instance === 'function' && source instanceof WebAssembly.Instance) {
      return source;
    }

    // 2. Compiled WebAssembly.Module
    if (typeof WebAssembly.Module === 'function' && source instanceof WebAssembly.Module) {
      return await WebAssembly.instantiate(source, imports);
    }

    // 3. Raw binary buffer (Node fs.readFileSync, bundled Uint8Array, ArrayBuffer)
    if (
      source instanceof Uint8Array ||
      source instanceof ArrayBuffer ||
      ArrayBuffer.isView(source)
    ) {
      const bytes =
        source instanceof ArrayBuffer
          ? new Uint8Array(source)
          : new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
      if (bytes.byteLength === 0) {
        throw new PerimeterError(ERROR_CODES.WASM_ERROR, 'WASM binary buffer is empty');
      }
      const res = await WebAssembly.instantiate(bytes, imports);
      return res.instance ? res.instance : res;
    }

    // 4. Fetch URL / string / Response (Browser & Node fetch)
    let response = null;
    if (typeof source === 'string' || (typeof URL !== 'undefined' && source instanceof URL)) {
      const fetchFn =
        opts && typeof opts.fetch === 'function'
          ? opts.fetch
          : typeof globalThis !== 'undefined' && typeof globalThis.fetch === 'function'
            ? globalThis.fetch.bind(globalThis)
            : null;
      if (!fetchFn) {
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          'fetch() is unavailable in this environment; pass a Uint8Array or ArrayBuffer instead'
        );
      }
      response = await fetchFn(source);
    } else if (
      typeof Response !== 'undefined' &&
      source instanceof Response
    ) {
      response = source;
    } else if (
      isPlainObject(source) &&
      typeof source.arrayBuffer === 'function'
    ) {
      response = source;
    } else {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        'Unsupported WASM source type: expected Uint8Array, ArrayBuffer, URL string, Response, WebAssembly.Module, or WebAssembly.Instance'
      );
    }

    if (response.ok === false) {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        `Failed to fetch WASM binary: HTTP ${response.status}`
      );
    }

    if (
      typeof WebAssembly.instantiateStreaming === 'function' &&
      typeof Response !== 'undefined' &&
      response instanceof Response
    ) {
      try {
        const cloned = typeof response.clone === 'function' ? response.clone() : null;
        try {
          const streamed = await WebAssembly.instantiateStreaming(response, imports);
          return streamed.instance;
        } catch (streamErr) {
          if (!cloned) throw streamErr;
          const fallbackBuf = await cloned.arrayBuffer();
          const res = await WebAssembly.instantiate(fallbackBuf, imports);
          return res.instance;
        }
      } catch (err) {
        if (err instanceof PerimeterError) throw err;
        throw new PerimeterError(
          ERROR_CODES.WASM_ERROR,
          `Failed to instantiate WASM stream: ${err && err.message ? err.message : String(err)}`
        );
      }
    }

    const buf = await response.arrayBuffer();
    if (!buf || buf.byteLength === 0) {
      throw new PerimeterError(ERROR_CODES.WASM_ERROR, 'Fetched WASM binary is empty');
    }
    const res = await WebAssembly.instantiate(buf, imports);
    return res.instance;
  } catch (err) {
    if (err instanceof PerimeterError) throw err;
    throw new PerimeterError(
      ERROR_CODES.WASM_ERROR,
      `Failed to load PERIMETER WASM module: ${err && err.message ? err.message : String(err)}`
    );
  }
}

/**
 * Load and wrap a `crates/perimeter-wasm` WebAssembly module.
 *
 * Accepts a `Uint8Array`, `ArrayBuffer`, URL `string` / `URL`, `Response`,
 * `WebAssembly.Module`, or `WebAssembly.Instance`.
 *
 * @param {Uint8Array | ArrayBuffer | ArrayBufferView | string | URL | Response | WebAssembly.Module | WebAssembly.Instance} source
 * @param {{ imports?: WebAssembly.Imports, fetch?: typeof fetch }} [opts]
 * @returns {Promise<{
 *   memory: WebAssembly.Memory,
 *   rawExports: WebAssembly.Exports,
 *   info(): unknown,
 *   audit(): unknown,
 *   vectors(): unknown,
 *   verifySignal(signalJson: string | Record<string, unknown>, nowUnix?: number, maxSkew?: number): unknown,
 *   verifyReceipt(receiptJson: string | Record<string, unknown>, signalJson: string | Record<string, unknown>, placePubKeyHex?: string | null, nowUnix?: number): unknown,
 *   encodeBle(flagsMask: number | Record<string, boolean>, expiresAt: number, ephemeralId: number): unknown,
 *   decodeBle(bytes: Uint8Array | ArrayBuffer | ArrayBufferView | readonly number[] | string): unknown,
 *   openxrEval(reqObj: string | Record<string, unknown>): unknown,
 *   createCommitment(saltHex: string | Record<string, unknown>, signalHash?: string, placeId?: string, timestamp?: number): unknown
 * }>}
 */
export async function loadPerimeterWasm(source, opts = {}) {
  const imports = opts && opts.imports ? opts.imports : {};
  const instance = await wasmInstantiateFromSource(source, imports, opts);
  const exportsObj = instance && instance.exports;

  if (!exportsObj || !(exportsObj.memory instanceof WebAssembly.Memory)) {
    throw new PerimeterError(
      ERROR_CODES.WASM_ERROR,
      'Invalid PERIMETER WASM module: missing exported WebAssembly.Memory `memory`'
    );
  }
  const alloc = wasmRequireExport(exportsObj, 'perimeter_alloc');
  const dealloc = wasmRequireExport(exportsObj, 'perimeter_dealloc');

  function writeBytes(input) {
    const bytes = typeof input === 'string' ? utf8Bytes(input) : toUint8Array(input, ERROR_CODES.WASM_ERROR);
    if (bytes.length === 0) {
      return { ptr: 0, len: 0 };
    }
    const ptr = alloc(bytes.length) >>> 0;
    if (ptr === 0) {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        `perimeter_alloc(${bytes.length}) returned null pointer`
      );
    }
    // Always acquire a fresh view of linear memory in case alloc grew memory
    new Uint8Array(exportsObj.memory.buffer, ptr, bytes.length).set(bytes);
    return { ptr, len: bytes.length };
  }

  function freeBytes(buf) {
    if (buf && buf.ptr !== 0 && buf.len > 0) {
      dealloc(buf.ptr, buf.len);
    }
  }

  function readPackedJson(packed) {
    const val = typeof packed === 'bigint' ? packed : BigInt(packed);
    const ptr = Number((val >> 32n) & 0xffffffffn);
    const len = Number(val & 0xffffffffn);
    if (ptr === 0 || len === 0) {
      throw new PerimeterError(
        ERROR_CODES.WASM_ERROR,
        'WASM function returned empty packed (ptr << 32 | len) pointer'
      );
    }
    let jsonText;
    try {
      const memView = new Uint8Array(exportsObj.memory.buffer, ptr, len);
      const copy = new Uint8Array(len);
      copy.set(memView);
      jsonText = utf8DecodeStrict(copy);
    } finally {
      dealloc(ptr, len);
    }
    try {
      return parseJsonStrict(jsonText); // strict parser everywhere (I-04)
    } catch (err) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        `WASM returned invalid JSON: ${err && err.message ? err.message : String(err)}`
      );
    }
  }

  function toJsonString(val, label) {
    if (typeof val === 'string') return val;
    if (isPlainObject(val)) return JSON.stringify(val);
    throw new PerimeterError(
      ERROR_CODES.INVALID_JSON,
      `${label} must be a JSON string or plain object`
    );
  }

  return Object.freeze({
    memory: exportsObj.memory,
    rawExports: exportsObj,

    info() {
      const fn = wasmRequireExport(exportsObj, 'perimeter_info', ['perimeter_wasm_info', 'info']);
      return readPackedJson(fn());
    },

    audit() {
      const fn = wasmRequireExport(exportsObj, 'perimeter_audit', ['perimeter_wasm_audit', 'audit']);
      return readPackedJson(fn());
    },

    vectors() {
      const fn = wasmRequireExport(exportsObj, 'perimeter_vectors', ['perimeter_wasm_vectors', 'vectors']);
      return readPackedJson(fn());
    },

    verifySignal(signalJson, nowUnix, maxSkew = 0) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_verify_signal', [
        'perimeter_wasm_verify_signal',
        'verify_signal',
      ]);
      const now = normalizeNow(nowUnix);
      if (!isUnsignedSafeInt(maxSkew)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          'maxSkew must be a non-negative safe integer'
        );
      }
      const sigBuf = writeBytes(toJsonString(signalJson, 'signalJson'));
      try {
        return readPackedJson(fn(sigBuf.ptr, sigBuf.len, BigInt(now), BigInt(maxSkew)));
      } finally {
        freeBytes(sigBuf);
      }
    },

    verifyReceipt(receiptJson, signalJson, placePubKeyHex = '', nowUnix) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_verify_receipt', [
        'perimeter_wasm_verify_receipt',
        'verify_receipt',
      ]);
      const now = normalizeNow(nowUnix);
      const pkStr =
        placePubKeyHex === undefined || placePubKeyHex === null ? '' : String(placePubKeyHex);
      const rcptBuf = writeBytes(toJsonString(receiptJson, 'receiptJson'));
      let sigBuf = null;
      let pkBuf = null;
      try {
        sigBuf = writeBytes(toJsonString(signalJson, 'signalJson'));
        pkBuf = writeBytes(pkStr);
        return readPackedJson(
          fn(
            rcptBuf.ptr,
            rcptBuf.len,
            sigBuf.ptr,
            sigBuf.len,
            pkBuf.ptr,
            pkBuf.len,
            BigInt(now)
          )
        );
      } finally {
        freeBytes(pkBuf);
        freeBytes(sigBuf);
        freeBytes(rcptBuf);
      }
    },

    encodeBle(flagsMask, expiresAt, ephemeralId) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_encode_ble', [
        'perimeter_wasm_encode_ble',
        'encode_ble',
      ]);
      const mask = wasmFlagsToMask(flagsMask);
      if (!isUint32(expiresAt)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_BLE_FRAME,
          'expiresAt must be an unsigned 32-bit integer'
        );
      }
      if (!isUint32(ephemeralId)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_BLE_FRAME,
          'ephemeralId must be an unsigned 32-bit integer'
        );
      }
      return readPackedJson(fn(mask, expiresAt >>> 0, ephemeralId >>> 0));
    },

    decodeBle(bytes) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_decode_ble', [
        'perimeter_wasm_decode_ble',
        'decode_ble',
      ]);
      const raw =
        typeof bytes === 'string' && /^[0-9a-fA-F]+$/.test(bytes) && bytes.length % 2 === 0
          ? hexToBytes(bytes, undefined, ERROR_CODES.INVALID_BLE_FRAME)
          : toUint8Array(bytes, ERROR_CODES.INVALID_BLE_FRAME);
      const buf = writeBytes(raw);
      try {
        return readPackedJson(fn(buf.ptr, buf.len));
      } finally {
        freeBytes(buf);
      }
    },

    openxrEval(reqObj) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_openxr_eval', [
        'perimeter_wasm_openxr_eval',
        'openxr_eval',
        'perimeter_evaluate_openxr',
      ]);
      const buf = writeBytes(toJsonString(reqObj, 'reqObj'));
      try {
        return readPackedJson(fn(buf.ptr, buf.len));
      } finally {
        freeBytes(buf);
      }
    },

    createCommitment(saltHex, signalHash, placeId, timestamp) {
      const fn = wasmRequireExport(exportsObj, 'perimeter_create_commitment', [
        'perimeter_wasm_create_commitment',
        'create_commitment',
      ]);
      let salt = saltHex;
      let sigHash = signalHash;
      let place = placeId;
      let ts = timestamp;
      if (isPlainObject(saltHex) && signalHash === undefined) {
        salt = saltHex.saltHex !== undefined ? saltHex.saltHex : saltHex.salt_hex;
        sigHash = saltHex.signalHash !== undefined ? saltHex.signalHash : saltHex.signal_hash;
        place = saltHex.placeId !== undefined ? saltHex.placeId : saltHex.place_id;
        ts = saltHex.timestamp;
      }
      if (typeof salt !== 'string' || salt.length === 0) {
        throw new PerimeterError(ERROR_CODES.INVALID_KEY, 'saltHex must be a non-empty hex string');
      }
      if (typeof sigHash !== 'string' || sigHash.length === 0) {
        throw new PerimeterError(ERROR_CODES.MISSING_FIELD, 'signalHash must be a non-empty string');
      }
      const placeStr = place === undefined || place === null ? '' : String(place);
      if (!isUnsignedSafeInt(ts)) {
        throw new PerimeterError(
          ERROR_CODES.INVALID_JSON,
          'timestamp must be a non-negative safe integer'
        );
      }
      const saltBuf = writeBytes(salt);
      let sigHashBuf = null;
      let placeBuf = null;
      try {
        sigHashBuf = writeBytes(sigHash);
        placeBuf = writeBytes(placeStr);
        return readPackedJson(
          fn(
            saltBuf.ptr,
            saltBuf.len,
            sigHashBuf.ptr,
            sigHashBuf.len,
            placeBuf.ptr,
            placeBuf.len,
            BigInt(ts)
          )
        );
      } finally {
        freeBytes(placeBuf);
        freeBytes(sigHashBuf);
        freeBytes(saltBuf);
      }
    },
  });
}
