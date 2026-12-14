/**
 * Strict RFC 8259 JSON parser (zero dependency), parity with Rust
 * `crates/perimeter-core/src/json.rs`.
 *
 * Why not `JSON.parse`: it silently keeps the LAST duplicate key, accepts
 * some malformed numbers via coercion downstream, and gives two conforming
 * implementations two different readings of the same signal (parser
 * differential, spec-hardening I-04). This parser rejects:
 * - duplicate keys at any nesting level,
 * - trailing garbage, trailing commas, single quotes, unquoted keys,
 * - control characters (U+0000–U+001F) unescaped in strings,
 * - invalid escapes and unpaired UTF-16 surrogates in `\uXXXX`,
 * - numbers with leading zeros, leading `+`, bare `.`/`e`, NaN/Infinity,
 * - nesting deeper than MAX_JSON_DEPTH (32).
 */

import { ERROR_CODES, PerimeterError } from './errors.js';

/** Maximum JSON nesting depth (parity with Rust `MAX_JSON_DEPTH`). */
export const MAX_JSON_DEPTH = 32;

function fail(message) {
  throw new PerimeterError(ERROR_CODES.INVALID_JSON, `Invalid JSON: ${message}`);
}

/**
 * Parse `input` as strict JSON. Throws `PerimeterError` (INVALID_JSON) on
 * any deviation from RFC 8259 or on duplicate keys.
 * @param {string} input
 * @returns {unknown}
 */
export function parseJsonStrict(input) {
  if (typeof input !== 'string') {
    fail('expected a string');
  }
  let pos = 0;
  const len = input.length;

  function skipWs() {
    while (pos < len) {
      const c = input[pos];
      if (c === ' ' || c === '\t' || c === '\n' || c === '\r') pos++;
      else break;
    }
  }

  function parseValue(depth) {
    if (depth > MAX_JSON_DEPTH) fail(`nesting deeper than ${MAX_JSON_DEPTH}`);
    skipWs();
    if (pos >= len) fail('unexpected end of input');
    const c = input[pos];
    if (c === '{') return parseObject(depth);
    if (c === '[') return parseArray(depth);
    if (c === '"') return parseString();
    if (c === 't') return parseLiteral('true', true);
    if (c === 'f') return parseLiteral('false', false);
    if (c === 'n') return parseLiteral('null', null);
    if (c === '-' || (c >= '0' && c <= '9')) return parseNumber();
    fail(`unexpected character ${JSON.stringify(c)} at offset ${pos}`);
  }

  function parseLiteral(word, value) {
    if (input.startsWith(word, pos)) {
      pos += word.length;
      return value;
    }
    fail(`invalid literal at offset ${pos}`);
  }

  function parseObject(depth) {
    pos++; // {
    const obj = {};
    const seen = new Set();
    skipWs();
    if (input[pos] === '}') {
      pos++;
      return obj;
    }
    for (;;) {
      skipWs();
      if (input[pos] !== '"') fail(`expected string key at offset ${pos}`);
      const key = parseString();
      if (seen.has(key)) fail(`duplicate key ${JSON.stringify(key)}`);
      seen.add(key);
      skipWs();
      if (input[pos] !== ':') fail(`expected ':' at offset ${pos}`);
      pos++;
      const value = parseValue(depth + 1);
      // defineProperty so "__proto__" is a plain data key, never a setter.
      Object.defineProperty(obj, key, {
        value,
        enumerable: true,
        writable: true,
        configurable: true,
      });
      skipWs();
      if (input[pos] === ',') {
        pos++;
        continue;
      }
      if (input[pos] === '}') {
        pos++;
        return obj;
      }
      fail(`expected ',' or '}' at offset ${pos}`);
    }
  }

  function parseArray(depth) {
    pos++; // [
    const arr = [];
    skipWs();
    if (input[pos] === ']') {
      pos++;
      return arr;
    }
    for (;;) {
      arr.push(parseValue(depth + 1));
      skipWs();
      if (input[pos] === ',') {
        pos++;
        continue;
      }
      if (input[pos] === ']') {
        pos++;
        return arr;
      }
      fail(`expected ',' or ']' at offset ${pos}`);
    }
  }

  function parseHex4() {
    const hex = input.slice(pos, pos + 4);
    if (!/^[0-9a-fA-F]{4}$/.test(hex)) fail(`invalid \\u escape at offset ${pos}`);
    pos += 4;
    return parseInt(hex, 16);
  }

  function parseString() {
    pos++; // opening quote
    let out = '';
    for (;;) {
      if (pos >= len) fail('unterminated string');
      const c = input[pos];
      if (c === '"') {
        pos++;
        return out;
      }
      if (c === '\\') {
        pos++;
        const esc = input[pos];
        pos++;
        switch (esc) {
          case '"': out += '"'; break;
          case '\\': out += '\\'; break;
          case '/': out += '/'; break;
          case 'b': out += '\b'; break;
          case 'f': out += '\f'; break;
          case 'n': out += '\n'; break;
          case 'r': out += '\r'; break;
          case 't': out += '\t'; break;
          case 'u': {
            const first = parseHex4();
            if (first >= 0xd800 && first <= 0xdbff) {
              if (input[pos] !== '\\' || input[pos + 1] !== 'u') {
                fail('unpaired high surrogate in \\u escape');
              }
              pos += 2;
              const second = parseHex4();
              if (second < 0xdc00 || second > 0xdfff) {
                fail('unpaired high surrogate in \\u escape');
              }
              out += String.fromCharCode(first, second);
            } else if (first >= 0xdc00 && first <= 0xdfff) {
              fail('unpaired low surrogate in \\u escape');
            } else {
              out += String.fromCharCode(first);
            }
            break;
          }
          default:
            fail(`invalid escape \\${esc ?? ''} at offset ${pos - 1}`);
        }
        continue;
      }
      if (c < ' ') fail('unescaped control character in string');
      out += c;
      pos++;
    }
  }

  function parseNumber() {
    const start = pos;
    if (input[pos] === '-') pos++;
    if (input[pos] === '0') {
      pos++;
    } else if (input[pos] >= '1' && input[pos] <= '9') {
      while (input[pos] >= '0' && input[pos] <= '9') pos++;
    } else {
      fail(`invalid number at offset ${start}`);
    }
    if (input[pos] === '.') {
      pos++;
      if (!(input[pos] >= '0' && input[pos] <= '9')) {
        fail(`invalid number fraction at offset ${start}`);
      }
      while (input[pos] >= '0' && input[pos] <= '9') pos++;
    }
    if (input[pos] === 'e' || input[pos] === 'E') {
      pos++;
      if (input[pos] === '+' || input[pos] === '-') pos++;
      if (!(input[pos] >= '0' && input[pos] <= '9')) {
        fail(`invalid number exponent at offset ${start}`);
      }
      while (input[pos] >= '0' && input[pos] <= '9') pos++;
    }
    const value = Number(input.slice(start, pos));
    if (!Number.isFinite(value)) fail(`number out of range at offset ${start}`);
    return value;
  }

  const value = parseValue(0);
  skipWs();
  if (pos !== len) fail(`trailing characters at offset ${pos}`);
  return value;
}
