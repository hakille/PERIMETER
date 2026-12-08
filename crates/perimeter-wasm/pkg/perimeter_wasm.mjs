/**
 * PERIMETER-2 — Zero-dependency WebAssembly loader for `perimeter_wasm.wasm` (v0.7.0, ABI v1).
 * Works natively in modern browsers (fetch / instantiateStreaming) and Node.js >= 20 (Uint8Array / Buffer).
 */

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder('utf-8', { fatal: true });

function unpackPtrLen(packedBigInt) {
  const packed = typeof packedBigInt === 'bigint' ? packedBigInt : BigInt(packedBigInt);
  const ptr = Number((packed >> 32n) & 0xffffffffn);
  const len = Number(packed & 0xffffffffn);
  return { ptr, len };
}

/**
 * Instantiate `perimeter_wasm.wasm` from a URL, Response, ArrayBuffer, or Uint8Array.
 * @param {string | URL | Response | ArrayBuffer | ArrayBufferView} source
 */
export async function loadPerimeterWasm(source) {
  let instantiated;
  if (typeof source === 'string' || source instanceof URL) {
    if (typeof fetch !== 'function') {
      throw new Error('fetch() is not available; pass a Uint8Array or ArrayBuffer in this runtime');
    }
    const resp = await fetch(source);
    if (!resp.ok) {
      throw new Error(`Failed to fetch perimeter_wasm.wasm: HTTP ${resp.status}`);
    }
    const bytes = await resp.arrayBuffer();
    instantiated = await WebAssembly.instantiate(bytes, {});
  } else if (typeof Response !== 'undefined' && source instanceof Response) {
    const bytes = await source.arrayBuffer();
    instantiated = await WebAssembly.instantiate(bytes, {});
  } else if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    const bytes = source instanceof ArrayBuffer ? source : new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
    instantiated = await WebAssembly.instantiate(bytes, {});
  } else {
    throw new Error('loadPerimeterWasm expects a URL, Response, ArrayBuffer, or Uint8Array');
  }

  const exports = instantiated.instance.exports;
  const memory = exports.memory;

  function writeBytes(bytes) {
    const len = bytes.length;
    if (len === 0) return { ptr: 0, len: 0 };
    const ptr = exports.perimeter_alloc(len) >>> 0;
    if (!ptr) throw new Error('perimeter_alloc failed');
    new Uint8Array(memory.buffer, ptr, len).set(bytes);
    return { ptr, len };
  }

  function writeUtf8(str) {
    return writeBytes(textEncoder.encode(String(str)));
  }

  function freeBuf(buf) {
    if (buf.len > 0 && buf.ptr !== 0) {
      exports.perimeter_dealloc(buf.ptr, buf.len);
    }
  }

  function readPackedJson(packed) {
    const { ptr, len } = unpackPtrLen(packed);
    if (ptr === 0 || len === 0) {
      throw new Error('perimeter-wasm returned empty buffer');
    }
    try {
      const slice = new Uint8Array(memory.buffer, ptr, len);
      const copy = slice.slice();
      return JSON.parse(textDecoder.decode(copy));
    } finally {
      exports.perimeter_dealloc(ptr, len);
    }
  }

  return {
    exports,
    info() {
      return readPackedJson(exports.perimeter_wasm_info());
    },
    audit() {
      return readPackedJson(exports.perimeter_wasm_audit());
    },
    vectors() {
      return readPackedJson(exports.perimeter_wasm_vectors());
    },
    verifySignal(signalJson, nowUnix, maxSkew = 0) {
      const buf = writeUtf8(typeof signalJson === 'string' ? signalJson : JSON.stringify(signalJson));
      try {
        return readPackedJson(
          exports.perimeter_wasm_verify_signal(buf.ptr, buf.len, BigInt(Math.floor(nowUnix)), BigInt(Math.floor(maxSkew)))
        );
      } finally {
        freeBuf(buf);
      }
    },
    verifyReceipt(receiptJson, signalJson, placePublicKeyHex = '', nowUnix = Math.floor(Date.now() / 1000)) {
      const rBuf = writeUtf8(typeof receiptJson === 'string' ? receiptJson : JSON.stringify(receiptJson));
      const sBuf = writeUtf8(typeof signalJson === 'string' ? signalJson : JSON.stringify(signalJson));
      const kBuf = writeUtf8(placePublicKeyHex || '');
      try {
        return readPackedJson(
          exports.perimeter_wasm_verify_receipt(
            rBuf.ptr,
            rBuf.len,
            sBuf.ptr,
            sBuf.len,
            kBuf.ptr,
            kBuf.len,
            BigInt(Math.floor(nowUnix))
          )
        );
      } finally {
        freeBuf(rBuf);
        freeBuf(sBuf);
        freeBuf(kBuf);
      }
    },
    encodeBle(flagsMask, expiresAt, ephemeralId) {
      return readPackedJson(
        exports.perimeter_wasm_encode_ble(flagsMask >>> 0, BigInt(Math.floor(expiresAt)), ephemeralId >>> 0)
      );
    },
    decodeBle(bytes) {
      const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
      const buf = writeBytes(u8);
      try {
        return readPackedJson(exports.perimeter_wasm_decode_ble(buf.ptr, buf.len));
      } finally {
        freeBuf(buf);
      }
    },
    openxrEval(requestObj) {
      const buf = writeUtf8(typeof requestObj === 'string' ? requestObj : JSON.stringify(requestObj));
      try {
        return readPackedJson(exports.perimeter_wasm_openxr_eval(buf.ptr, buf.len));
      } finally {
        freeBuf(buf);
      }
    },
    createCommitment(saltHex, signalHash, placeId, timestamp) {
      const saltBuf = writeUtf8(saltHex);
      const hashBuf = writeUtf8(signalHash);
      const placeBuf = writeUtf8(placeId);
      try {
        return readPackedJson(
          exports.perimeter_wasm_commitment_create(
            saltBuf.ptr,
            saltBuf.len,
            hashBuf.ptr,
            hashBuf.len,
            placeBuf.ptr,
            placeBuf.len,
            BigInt(Math.floor(timestamp))
          )
        );
      } finally {
        freeBuf(saltBuf);
        freeBuf(hashBuf);
        freeBuf(placeBuf);
      }
    },
  };
}
