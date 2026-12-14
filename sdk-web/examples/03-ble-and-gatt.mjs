// PERIMETER sdk-web example 3 — 10-byte BLE advertisement codec and
// GATT framing (length-prefixed JSON, ATT chunking).
//   node sdk-web/examples/03-ble-and-gatt.mjs
// No radio is touched: this is the byte codec only. A real two-device
// BLE test has not been run yet — see the honest project state in
// contributeurs/issues/INDEX.md. All data is fictional.
import {
  bleFromSignal,
  bytesToHex,
  chunkAttPayload,
  decodeBleAdvertisement,
  decodeBleAdvertisementAt,
  decodeGattSignal,
  encodeBleAdvertisement,
  encodeGattSignal,
  parseSignal,
  reassembleAttChunks,
} from '../src/index.js';

const NOW = 1798761600;
const signal = parseSignal({
  version: 'PERIMETER-1',
  subject: 'ephemeral-exemple-01',
  flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
  allow: [],
  issued_at: NOW,
  expires_at: NOW + 900,
});

// BLE advertisement: version + flags + expires_at + ephemeral_id (10 bytes).
const adv = bleFromSignal(signal, 0x12345678); // fixed id for reproducibility
const frame = encodeBleAdvertisement(adv);
console.log(`BLE advertisement (${frame.length} bytes): ${bytesToHex(frame)}`);
const decoded = decodeBleAdvertisement(frame);
console.log(
  `decoded: flags=${JSON.stringify(decoded.flags)} expires_at=${decoded.expires_at} ephemeral_id=0x${decoded.ephemeral_id.toString(16)}`
);
// With clock tolerance (I-17): accepted at expires_at+120, rejected at +121.
decodeBleAdvertisementAt(frame, NOW + 900 + 120);
console.log('decodeBleAdvertisementAt(expires_at+120): accepted');
try {
  decodeBleAdvertisementAt(frame, NOW + 900 + 121);
  console.log('decodeBleAdvertisementAt(expires_at+121): accepted (unexpected!)');
  process.exit(1);
} catch (e) {
  console.log(`decodeBleAdvertisementAt(expires_at+121): rejected (${e.code})`);
}

// GATT: full signal as length-prefixed JSON, chunked for a 23-byte ATT MTU.
const gatt = encodeGattSignal(signal, { compact: true });
console.log(`GATT payload: ${gatt.length} bytes (2-byte length header + JSON)`);
const chunks = chunkAttPayload(gatt, 23);
console.log(`ATT chunks at MTU 23: ${chunks.length} chunks of <=20 bytes`);
const reassembled = reassembleAttChunks(chunks);
const back = decodeGattSignal(reassembled, { now: NOW });
console.log(`round-trip signal: subject=${back.subject} no-face=${back.flags['no-face']}`);
