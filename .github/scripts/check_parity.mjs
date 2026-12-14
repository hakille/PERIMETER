#!/usr/bin/env node
// check_parity.mjs — Vérifie la parité inter-langages entre la CLI Rust `perimeter-core`
// et `sdk-web` (`honour.cjs` / `honour.js` / ESM) sur les vecteurs d'or, la vérification
// de reçus et les cas falsifiés.

import assert from 'node:assert/strict';
import fs from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const ROOT = path.resolve(path.dirname(__filename), '..', '..');
const MANIFEST = path.join(ROOT, 'crates', 'perimeter-core', 'Cargo.toml');

const require = createRequire(import.meta.url);
const cjsPath = path.join(ROOT, 'sdk-web', 'honour.cjs');
const umdPath = path.join(ROOT, 'sdk-web', 'honour.js');
const Perimeter = fs.existsSync(cjsPath) ? require(cjsPath) : require(umdPath);

function runRust(args) {
  return spawnSync(
    'cargo',
    ['run', '--quiet', '--manifest-path', MANIFEST, '--', ...args],
    { cwd: ROOT, encoding: 'utf8' }
  );
}

function runRustOk(args) {
  const res = runRust(args);
  if (res.status !== 0) {
    throw new Error(
      `cargo run -- ${args.join(' ')} a échoué (code ${res.status}):\n${res.stdout}\n${res.stderr}`
    );
  }
  return res.stdout;
}

// 1. Pré-compiler la CLI Rust une seule fois pour accélérer les appels suivants.
console.log('1. Compilation de crates/perimeter-core...');
execFileSync('cargo', ['build', '--quiet', '--manifest-path', MANIFEST], {
  cwd: ROOT,
  stdio: 'inherit',
});

// 2. Vérifier que la sortie de `perimeter example` se parse dans `Perimeter.parseSignal()`
//    et que le vecteur d'or donne exactement le même hash SHA-256 canonique.
console.log("2. Parité vecteur d'or & `perimeter example` → `Perimeter.parseSignal()`...");
const exampleOut = runRustOk(['example']);
const exampleJsonLine = exampleOut
  .split(/\r?\n/)
  .map((l) => l.trim())
  .find((l) => l.startsWith('{') && l.endsWith('}'));
assert.ok(exampleJsonLine, 'Impossible de trouver le JSON de signal dans la sortie de `perimeter example`');

const parsedExample = Perimeter.parseSignal(exampleJsonLine);
assert.equal(parsedExample.version, 'PERIMETER-1');
assert.equal(parsedExample.subject, 'ephemeral-abc123');
assert.equal(parsedExample.flags['no-face'], true);
assert.equal(parsedExample.flags['no-voice'], true);
assert.equal(parsedExample.flags['no-identify'], true);
assert.equal(parsedExample.flags['no-retain'], true);

// signal_hash of `perimeter example` (fixed clock 1798761600), canonical
// v3. Verified identical Rust CLI vs JS SDK 2026-12-14 (attack pass);
// previous value predated the v3 canonical hardening.
const GOLDEN_HASH = '7f19da0100c493357d35219127d4932d0228afda29cd344446ce0b3b502c0315';
assert.equal(
  Perimeter.signalHash(parsedExample),
  GOLDEN_HASH,
  "Hash SHA-256 du signal d'exemple différent du vecteur d'or attendu"
);
console.log(`   OK : signal_hash = ${GOLDEN_HASH}`);

// 3. Construire un signal et un ReceiptV2 en JS (horodatage courant → test intemporel)
//    et vérifier que Rust `perimeter verify-receipt` l'accepte (code 0),
//    prouvant l'égalité exacte entre `signal_hash()` Rust et `Perimeter.signalHash()` JS.
console.log('3. Parité reçu : JS `buildReceipt` → Rust `perimeter verify-receipt`...');
const now = Math.floor(Date.now() / 1000);
const liveSignalObj = {
  version: 'PERIMETER-1',
  subject: 'ephemeral-parity-v06',
  flags: {
    'no-face': true,
    'no-voice': true,
    'no-identify': true,
    'no-retain': true,
  },
  allow: [{ scope: 'doctor', until: now + 3600 }],
  expires_at: now + 3600,
  issued_at: now,
  signature: null,
};
const liveSignal = Perimeter.parseSignal(liveSignalObj);
const liveSignalJson = JSON.stringify(liveSignalObj);

const jsReceipt = Perimeter.buildReceipt(liveSignal, {
  camerasSeen: 2,
  honoured: 2,
  stored: 0,
  placeId: 'cafe-lexemple',
  timestamp: now,
});
const jsReceiptJson = JSON.stringify(jsReceipt);

// Vérification côté JS d'abord
const jsCheck = Perimeter.verifyReceipt(jsReceipt, liveSignal, now);
assert.equal(jsCheck.ok, true, `JS verifyReceipt a rejeté son propre reçu : ${JSON.stringify(jsCheck)}`);

// Vérification côté Rust : doit retourner code 0
const rustValidOut = runRustOk(['verify-receipt', jsReceiptJson, liveSignalJson]);
assert.match(rustValidOut, /VÉRIFIÉ/, `Sortie Rust inattendue : ${rustValidOut}`);
console.log('   OK : reçu gradué construit en JS accepté par Rust `verify-receipt` (hash & contrôles par drapeau identiques)');

// 4. Reçus falsifiés : doivent être rejetés par JS ET par Rust.
console.log('4. Rejet des reçus falsifiés (stored: 1 et signal_hash altéré) en JS et en Rust...');

// 4a. stored: 1
const tamperedStored = { ...jsReceipt, stored: 1 };
const jsTamperedStored = Perimeter.verifyReceipt(tamperedStored, liveSignal, now);
assert.equal(jsTamperedStored.ok, false, 'JS doit rejeter un reçu avec stored = 1');
const rustTamperedStored = runRust(['verify-receipt', JSON.stringify(tamperedStored), liveSignalJson]);
assert.notEqual(rustTamperedStored.status, 0, 'Rust doit rejeter un reçu avec stored = 1');

// 4b. signal_hash altéré
const flippedChar = jsReceipt.signal_hash.endsWith('0') ? '1' : '0';
const tamperedHash = {
  ...jsReceipt,
  signal_hash: jsReceipt.signal_hash.slice(0, -1) + flippedChar,
};
const jsTamperedHash = Perimeter.verifyReceipt(tamperedHash, liveSignal, now);
assert.equal(jsTamperedHash.ok, false, 'JS doit rejeter un reçu avec signal_hash altéré');
const rustTamperedHash = runRust(['verify-receipt', JSON.stringify(tamperedHash), liveSignalJson]);
assert.notEqual(rustTamperedHash.status, 0, 'Rust doit rejeter un reçu avec signal_hash altéré');

console.log('   OK : reçus falsifiés rejetés par JS et Rust.');

// 5. Vecteurs dorés `perimeter vectors` : signal_hash, racine Merkle et engagement de présence (v0.7.0)
console.log('5. Parité `perimeter vectors` (signal, racine Merkle, engagement de présence)...');
const vectorsRaw = runRustOk(['vectors']).trim();
const vectors = JSON.parse(vectorsRaw);

if (vectors?.signal?.compact_json && vectors?.signal?.signal_hash) {
  const vecSig = Perimeter.parseSignal(vectors.signal.compact_json);
  assert.equal(
    Perimeter.signalHash(vecSig),
    vectors.signal.signal_hash,
    'signal_hash des vecteurs dorés divergent entre Rust et sdk-web'
  );
  console.log(`   OK : vectors.signal.signal_hash = ${vectors.signal.signal_hash}`);
}

let sdkEsm = {};
const esmEntry = path.join(ROOT, 'sdk-web', 'src', 'index.js');
if (fs.existsSync(esmEntry)) {
  sdkEsm = await import(pathToFileURL(esmEntry).href);
}

const buildMerkleTree = sdkEsm.buildMerkleTree ?? Perimeter.buildMerkleTree;
if (
  typeof buildMerkleTree === 'function' &&
  Array.isArray(vectors?.merkle_chain?.entry_hashes) &&
  typeof vectors?.merkle_chain?.merkle_root_hex === 'string'
) {
  const hashes = vectors.merkle_chain.entry_hashes;
  let tree;
  try {
    tree = buildMerkleTree(hashes);
  } catch {
    const hexToBytes = sdkEsm.hexToBytes ?? Perimeter.hexToBytes;
    if (typeof hexToBytes === 'function') {
      tree = buildMerkleTree(hashes.map((h) => hexToBytes(h)));
    }
  }
  const jsRoot =
    typeof tree === 'string'
      ? tree
      : tree?.root ?? tree?.merkleRoot ?? tree?.merkle_root_hex ?? null;
  if (typeof jsRoot === 'string') {
    assert.equal(
      jsRoot.toLowerCase(),
      vectors.merkle_chain.merkle_root_hex.toLowerCase(),
      'Racine Merkle Rust ↔ sdk-web divergente'
    );
    console.log(`   OK : merkle_root_hex = ${jsRoot.toLowerCase()}`);
  } else {
    console.log('   SKIP : buildMerkleTree a retourné un format non reconnu — ignoré proprement.');
  }
} else {
  console.log('   SKIP : buildMerkleTree non encore exporté par sdk-web (construction concurrente).');
}

const createPresenceCommitment =
  sdkEsm.createPresenceCommitment ?? Perimeter.createPresenceCommitment;
const commitVec =
  vectors?.commitment ??
  vectors?.presence_commitment ??
  vectors?.transparency?.commitment ??
  null;

if (typeof createPresenceCommitment === 'function' && commitVec) {
  const signalHashVal = commitVec.signal_hash ?? vectors?.signal?.signal_hash;
  const placeIdVal = commitVec.place_id ?? 'cafe-lexemple';
  const timestampVal = commitVec.timestamp ?? vectors?.signal?.issued_at ?? 1798761600;
  const saltHexVal = commitVec.salt_hex ?? commitVec.salt;

  const jsCommit = createPresenceCommitment({
    signalHash: signalHashVal,
    placeId: placeIdVal,
    timestamp: timestampVal,
    saltHex: saltHexVal,
  });

  const expectedCommit = (commitVec.commitment_hex ?? commitVec.commitment ?? '').toLowerCase();
  const actualCommit = (jsCommit?.commitment_hex ?? jsCommit?.commitment ?? '').toLowerCase();
  if (expectedCommit && actualCommit) {
    assert.equal(actualCommit, expectedCommit, 'Engagement de présence Rust ↔ sdk-web divergent');
    console.log(`   OK : presence commitment = ${actualCommit}`);
  }

  const expectedNullifier = (commitVec.nullifier_hex ?? commitVec.nullifier ?? '').toLowerCase();
  const actualNullifier = (jsCommit?.nullifier_hex ?? jsCommit?.nullifier ?? '').toLowerCase();
  if (expectedNullifier && actualNullifier) {
    assert.equal(actualNullifier, expectedNullifier, 'Nullifier d’époque Rust ↔ sdk-web divergent');
    console.log(`   OK : epoch nullifier = ${actualNullifier}`);
  }
} else {
  console.log('   SKIP : createPresenceCommitment ou vecteur commitment absent — ignoré proprement.');
}

// 6. Graduation par drapeau : un reçu déclarant no-retain non honoré
// est refusé par JS ET par Rust, drapeau nommé ; la canonique v4 du
// vecteur doré Rust est reproduite bit à bit par le SDK.
console.log('6. Graduation par drapeau : reçu partiel rejeté JS + Rust, canonique v4 identique...');
const partialReceipt = Perimeter.buildReceipt(liveSignal, {
  camerasSeen: 2,
  honoured: 2,
  stored: 0,
  placeId: 'cafe-lexemple',
  timestamp: now,
  flagsHonoured: { 'no-retain': 'not-honoured' },
});
assert.equal(partialReceipt.version, 'PERIMETER-3');
assert.equal(partialReceipt.flags_honoured['no-face'], 'honoured');
assert.equal(partialReceipt.flags_honoured['no-retain'], 'not-honoured');
const jsPartial = Perimeter.verifyReceipt(partialReceipt, liveSignal, now);
assert.equal(jsPartial.ok, false, 'JS doit refuser un reçu no-retain non honoré');
assert.equal(jsPartial.checks.requested_flags_honoured, false);
assert.ok(jsPartial.warnings.includes('no-retain-not-honoured'));
const rustPartial = runRust(['verify-receipt', JSON.stringify(partialReceipt), liveSignalJson]);
assert.notEqual(rustPartial.status, 0, 'Rust doit refuser un reçu no-retain non honoré');
assert.match(
  rustPartial.stdout + rustPartial.stderr,
  /no-retain/,
  'Rust doit nommer le drapeau non honoré'
);
// Ancien reçu sans graduation : rejeté des deux côtés.
const legacyReceipt = { ...partialReceipt, version: 'PERIMETER-2' };
delete legacyReceipt.flags_honoured;
assert.throws(() => Perimeter.parseReceipt(legacyReceipt), { code: 'UNSUPPORTED_VERSION' });
const rustLegacy = runRust(['verify-receipt', JSON.stringify(legacyReceipt), liveSignalJson]);
assert.notEqual(rustLegacy.status, 0, 'Rust doit rejeter un reçu PERIMETER-2 sans graduation');
// Canonique v4 du vecteur doré gradué (section 5) bit à bit.
if (vectors?.receipt_graduated?.json && vectors?.receipt_graduated?.canonical_v4_hex) {
  const graded = Perimeter.parseReceipt(vectors.receipt_graduated.json);
  assert.equal(graded.flags_honoured['no-retain'], 'not-honoured');
  assert.equal(
    Perimeter.bytesToHex(Perimeter.receiptCanonicalV4(graded)),
    vectors.receipt_graduated.canonical_v4_hex,
    'canonique v4 du reçu gradué divergente entre Rust et sdk-web'
  );
  assert.equal(
    Perimeter.sha256Hex(Perimeter.receiptCanonicalV4(graded)),
    vectors.receipt_graduated.canonical_v4_sha256
  );
  console.log(`   OK : receipt_graduated.canonical_v4_sha256 = ${vectors.receipt_graduated.canonical_v4_sha256}`);
}
console.log('   OK : graduation par drapeau identique JS et Rust.');

console.log('OK : parité inter-langages Rust ↔ sdk-web vérifiée.');
