export interface WasmInfo {
  version: string;
  ed25519_enabled: boolean;
  abi: number;
}

export interface WasmAuditCheck {
  name: string;
  passed: boolean;
  detail: string;
}

export interface WasmAuditReport {
  all_passed: boolean;
  passed: number;
  total: number;
  checks: WasmAuditCheck[];
}

export interface PerimeterWasmInstance {
  readonly exports: WebAssembly.Exports;
  info(): WasmInfo;
  audit(): WasmAuditReport;
  vectors(): Record<string, unknown>;
  verifySignal(signalJson: string | Record<string, unknown>, nowUnix: number, maxSkew?: number): Record<string, unknown>;
  verifyReceipt(
    receiptJson: string | Record<string, unknown>,
    signalJson: string | Record<string, unknown>,
    placePublicKeyHex?: string,
    nowUnix?: number
  ): Record<string, unknown>;
  encodeBle(flagsMask: number, expiresAt: number, ephemeralId: number): Record<string, unknown>;
  decodeBle(bytes: Uint8Array | ArrayBuffer): Record<string, unknown>;
  openxrEval(requestObj: string | Record<string, unknown>): Record<string, unknown>;
  createCommitment(saltHex: string, signalHash: string, placeId: string, timestamp: number): Record<string, unknown>;
}

export function loadPerimeterWasm(
  source: string | URL | Response | ArrayBuffer | ArrayBufferView
): Promise<PerimeterWasmInstance>;
