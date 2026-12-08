#!/usr/bin/env node
// check_parity.mjs — Vérifie la parité inter-langages entre la CLI Rust `perimeter-core`
// et `sdk-web` (`honour.cjs` / `honour.js` / ESM) sur les vecteurs d'or, la vérification
// de reçus et les cas falsifiés.

import assert from 'node:assert/strict';
import fs from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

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

const GOLDEN_HASH = '5ba013e13b85f6091d93dedf103a92ec50521aa0ce2bfd97a1ebfd06e3256fdf';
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
console.log('   OK : reçu construit en JS accepté par Rust `verify-receipt` (hash & 5 contrôles identiques)');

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
console.log('OK : parité inter-langages Rust ↔ sdk-web vérifiée.');
