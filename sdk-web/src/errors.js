/**
 * Structured error class & error codes matching `perimeter-core`.
 */

export const ERROR_CODES = Object.freeze({
  INVALID_JSON: 'INVALID_JSON',
  MISSING_FIELD: 'MISSING_FIELD',
  UNSUPPORTED_VERSION: 'UNSUPPORTED_VERSION',
  EXPIRED: 'EXPIRED',
  NOT_YET_VALID: 'NOT_YET_VALID',
  TIMESTAMP_OUT_OF_RANGE: 'TIMESTAMP_OUT_OF_RANGE',
  BAD_SIGNATURE: 'BAD_SIGNATURE',
  INVALID_SUBJECT: 'INVALID_SUBJECT',
  INVALID_FLAG: 'INVALID_FLAG',
  INVALID_CANONICAL_FIELD: 'INVALID_CANONICAL_FIELD',
  INVALID_BLE_FRAME: 'INVALID_BLE_FRAME',
  INVALID_GATT_PAYLOAD: 'INVALID_GATT_PAYLOAD',
  PAYLOAD_TOO_LARGE: 'PAYLOAD_TOO_LARGE',
  ED25519_NOT_AVAILABLE: 'ED25519_NOT_AVAILABLE',
  INVALID_KEY: 'INVALID_KEY',
  CHAIN_INTEGRITY_ERROR: 'CHAIN_INTEGRITY_ERROR',
  WASM_ERROR: 'WASM_ERROR',
});

export class PerimeterError extends Error {
  /**
   * @param {string} code
   * @param {string} message
   * @param {Record<string, unknown>} [details]
   */
  constructor(code, message, details) {
    super(message);
    this.name = 'PerimeterError';
    this.code = code;
    if (details !== undefined) {
      this.details = details;
    }
    if (Object.setPrototypeOf) {
      Object.setPrototypeOf(this, new.target.prototype);
    }
  }
}
