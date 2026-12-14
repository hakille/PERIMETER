#!/usr/bin/env node
/**
 * Zero-dependency UMD + CJS bundle generator for `@perimeter-protocol/sdk-web`.
 *
 * Concatenates `src/*.js` in strict topological order into:
 *   - `sdk-web/honour.js`  (classic browser `<script>` UMD exposing `globalThis.Perimeter`,
 *                           and standalone CJS `module.exports`)
 *   - `sdk-web/honour.cjs` (explicit `.cjs` copy for Node `require()` inside `"type": "module"`)
 *
 * Run: `node sdk-web/scripts/build-umd.mjs`
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');
const SRC_DIR = path.join(ROOT, 'src');

const MODULES_IN_ORDER = [
  'constants.js',
  'errors.js',
  'flags.js',
  'json.js',
  'crypto.js',
  'signal.js',
  'ble.js',
  'merkle.js',
  'commitment.js',
  'policy.js',
  'spatial.js',
  'receipt.js',
  'gatt.js',
  'redaction.js',
  'bluetooth.js',
  'wasm-bridge.js',
];

function stripEsmModuleSyntax(source) {
  // Remove single-line and multi-line `import ... from '...';` statements
  let code = source.replace(/^import[\s\S]*?from\s+['"][^'"]+['"];\s*$/gm, '');
  // Convert `export const|let|var|function|async function|class` to local declarations
  code = code.replace(/^export\s+(async\s+function|function|const|let|var|class)\s+/gm, '$1 ');
  return code.trim();
}

function extractExportNames(indexSource) {
  const names = [];
  const blockRe = /export\s*\{([\s\S]*?)\}\s*from\s*['"][^'"]+['"];/g;
  let m;
  while ((m = blockRe.exec(indexSource)) !== null) {
    const body = m[1];
    for (const raw of body.split(',')) {
      const cleaned = raw.trim();
      if (!cleaned) continue;
      const aliasMatch = cleaned.match(/^(\w+)\s+as\s+(\w+)$/);
      if (aliasMatch) {
        names.push(`${aliasMatch[2]}: ${aliasMatch[1]}`);
      } else {
        names.push(cleaned);
      }
    }
  }
  return names;
}

const indexSource = fs.readFileSync(path.join(SRC_DIR, 'index.js'), 'utf8');
const exportEntries = extractExportNames(indexSource);

const sections = MODULES_IN_ORDER.map((filename) => {
  const raw = fs.readFileSync(path.join(SRC_DIR, filename), 'utf8');
  const body = stripEsmModuleSyntax(raw);
  return `  // ==========================================================================\n  // src/${filename}\n  // ==========================================================================\n${body
    .split('\n')
    .map((line) => (line.length > 0 ? '  ' + line : ''))
    .join('\n')}`;
});

const bundle = `// honour.js — PERIMETER Web SDK (v0.7.0)
//
// GENERATED FROM sdk-web/src/*.js via \`node sdk-web/scripts/build-umd.mjs\`.
// Do NOT hand-edit — edit files in sdk-web/src/ and re-run build-umd.mjs.
//
// Zero-dependency UMD bundle:
//   - Browser (<script src="honour.js"> on file://, HTTP, HTTPS): exposes \`globalThis.Perimeter\`
//   - CommonJS (require('./honour.cjs') or require('@perimeter-protocol/sdk-web')): exports full API
//   - ESM: import from '@perimeter-protocol/sdk-web' (sdk-web/src/index.js)
//
// 100% parity with Rust \`crates/perimeter-core\`, \`docs/specs/SPEC.md\`,
// \`docs/specs/SPEC-V2.md\`, \`docs/specs/SPEC-GATT.md\`, \`docs/specs/SPEC-OPENXR.md\`,
// and \`docs/guides/VERIFY.md\`.
// Zero face detection, zero biometrics, zero network calls.
// License: Apache-2.0.

(function (root, factory) {
  var api = factory();
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
  if (root) {
    root.Perimeter = api;
  }
})(typeof globalThis !== 'undefined' ? globalThis : (typeof self !== 'undefined' ? self : this), function () {
  'use strict';

${sections.join('\n\n')}

  return Object.freeze({
    ${exportEntries.join(',\n    ')}
  });
});
`;

fs.writeFileSync(path.join(ROOT, 'honour.js'), bundle, 'utf8');
fs.writeFileSync(path.join(ROOT, 'honour.cjs'), bundle, 'utf8');
console.log(
  `Built sdk-web/honour.js and sdk-web/honour.cjs (${bundle.length} bytes, ${exportEntries.length} exports)`
);
