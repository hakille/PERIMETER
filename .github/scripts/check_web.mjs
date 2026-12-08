#!/usr/bin/env node
// check_web.mjs — Vérifie la syntaxe JS (inline HTML + scripts autonomes) et JSON du dépôt.
// Zéro dépendance externe : uniquement node:fs, node:path, node:vm, node:child_process.

import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const ROOT = path.resolve(path.dirname(__filename), '..', '..');

const errors = [];

function rel(p) {
  return path.relative(ROOT, p);
}

function collectFiles(dir, predicate, acc = []) {
  if (!fs.existsSync(dir)) return acc;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'node_modules' || entry.name === 'target' || entry.name === '.git') continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      collectFiles(full, predicate, acc);
    } else if (entry.isFile() && predicate(full)) {
      acc.push(full);
    }
  }
  return acc;
}

function checkInlineScript(code, label, isModule = false) {
  if (!isModule) {
    try {
      new vm.Script(code, { filename: label });
      return;
    } catch (err) {
      errors.push(`[JS inline syntaxe] ${label}: ${err.message}`);
      return;
    }
  }
  try {
    execFileSync(process.execPath, ['--input-type=module', '--check'], {
      input: code,
      stdio: ['pipe', 'pipe', 'pipe'],
    });
  } catch (err) {
    const stderr = err.stderr ? err.stderr.toString('utf8').trim() : err.message;
    errors.push(`[ESM inline syntaxe] ${label}: ${stderr}`);
  }
}

function checkStandaloneJsFile(filePath) {
  // `node --check <file>` respecte automatiquement package.json ("type": "module"),
  // .mjs, .cjs et les scripts UMD/classiques.
  try {
    execFileSync(process.execPath, ['--check', filePath], {
      cwd: ROOT,
      stdio: ['pipe', 'pipe', 'pipe'],
    });
  } catch (err) {
    const stderr = err.stderr ? err.stderr.toString('utf8').trim() : err.message;
    errors.push(`[JS syntaxe] ${rel(filePath)}: ${stderr}`);
  }
}

// 1. Extraire et vérifier chaque bloc <script> inline des fichiers HTML ciblés
const htmlRoots = [
  path.join(ROOT, 'apps'),
  path.join(ROOT, 'sdk-web'),
  path.join(ROOT, 'apps-native', 'windows', 'src'),
];

let htmlFilesChecked = 0;
let inlineBlocksChecked = 0;
const scriptTagRe = /<script\b([^>]*)>([\s\S]*?)<\/script>/gi;

for (const dir of htmlRoots) {
  const htmlFiles = collectFiles(dir, (f) => f.endsWith('.html'));
  for (const htmlFile of htmlFiles) {
    htmlFilesChecked++;
    const content = fs.readFileSync(htmlFile, 'utf8');
    let idx = 0;
    for (const match of content.matchAll(scriptTagRe)) {
      const attrs = match[1] || '';
      const body = match[2] || '';
      if (/\bsrc\s*=/i.test(attrs)) continue;
      const typeMatch = attrs.match(/\btype\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s>]+))/i);
      const rawType = typeMatch ? (typeMatch[1] || typeMatch[2] || typeMatch[3] || '') : '';
      const scriptType = rawType.trim().toLowerCase();
      if (scriptType && !['text/javascript', 'application/javascript', 'module'].includes(scriptType)) {
        continue;
      }
      if (!body.trim()) continue;
      idx++;
      inlineBlocksChecked++;
      checkInlineScript(body, `${rel(htmlFile)}#<script:${idx}>`, scriptType === 'module');
    }
  }
}
console.log(`Vérifié : ${htmlFilesChecked} fichiers HTML (${inlineBlocksChecked} blocs <script> inline)`);

// 2. Vérifier les fichiers JS / MJS / CJS autonomes
const explicitJsFiles = [
  'apps/demo/sw.js',
  'apps/site/qr.js',
  'sdk-web/honour.js',
  'sdk-web/honour.cjs',
  'apps-native/windows/src/main.js',
  'crates/perimeter-wasm/pkg/perimeter_wasm.mjs',
  'crates/perimeter-wasm/tests/wasm_smoke.mjs',
];

const jsSet = new Set();
for (const f of explicitJsFiles) {
  const full = path.join(ROOT, f);
  if (fs.existsSync(full)) jsSet.add(full);
}
for (const dir of [
  path.join(ROOT, 'apps'),
  path.join(ROOT, 'sdk-web'),
  path.join(ROOT, 'crates', 'perimeter-wasm', 'pkg'),
  path.join(ROOT, 'crates', 'perimeter-wasm', 'tests'),
]) {
  for (const f of collectFiles(dir, (p) => p.endsWith('.js') || p.endsWith('.mjs') || p.endsWith('.cjs'))) {
    jsSet.add(f);
  }
}

for (const jsFile of [...jsSet].sort()) {
  checkStandaloneJsFile(jsFile);
}
console.log(`Vérifié : ${jsSet.size} fichiers JS/MJS/CJS autonomes`);

// 3. Valider la syntaxe JSON des fichiers de configuration / manifestes
const jsonTargets = [
  '.well-known/perimeter',
  'apps/demo/manifest.json',
  'apps-native/windows/package.json',
  'apps-native/windows/src-tauri/tauri.conf.json',
  'sdk-web/package.json',
  'crates/perimeter-wasm/pkg/package.json',
];

let jsonChecked = 0;
for (const relPath of jsonTargets) {
  const full = path.join(ROOT, relPath);
  if (!fs.existsSync(full)) continue;
  jsonChecked++;
  try {
    JSON.parse(fs.readFileSync(full, 'utf8'));
  } catch (err) {
    errors.push(`[JSON invalide] ${relPath}: ${err.message}`);
  }
}
console.log(`Vérifié : ${jsonChecked} fichiers JSON`);

if (errors.length > 0) {
  console.error(`\nÉCHEC : ${errors.length} erreur(s) Web/JSON :`);
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log('OK : syntaxe JS (inline + modules) et JSON valide.');
