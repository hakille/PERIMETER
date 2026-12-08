// qr.js — Zero-dependency ISO/IEC 18004 Byte-Mode QR Code Generator (Versions 1–10, ECC Level M)
// Offline, deterministic, privacy-preserving SVG QR output for PERIMETER.
(function (root, factory) {
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = factory();
  } else {
    root.PerimeterQR = factory();
  }
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // Version 1–10 tables for ECC Level M (15% recovery)
  // Format: [totalCodewords, ecCodewordsPerBlock, numBlocksGroup1, dataCodewordsGroup1, numBlocksGroup2, dataCodewordsGroup2]
  var VERSION_M = [
    null,
    [26,  10, 1, 16, 0, 0],   // V1  (21x21)  cap 14 bytes
    [44,  16, 1, 28, 0, 0],   // V2  (25x25)  cap 26 bytes
    [70,  26, 1, 44, 0, 0],   // V3  (29x29)  cap 42 bytes
    [100, 18, 2, 32, 0, 0],   // V4  (33x33)  cap 62 bytes
    [134, 24, 2, 43, 0, 0],   // V5  (37x37)  cap 84 bytes
    [172, 16, 4, 27, 0, 0],   // V6  (41x41)  cap 106 bytes
    [196, 18, 4, 31, 0, 0],   // V7  (45x45)  cap 122 bytes
    [242, 22, 2, 38, 2, 39],  // V8  (49x49)  cap 152 bytes
    [292, 22, 3, 36, 2, 37],  // V9  (53x53)  cap 180 bytes
    [346, 26, 4, 43, 1, 44]   // V10 (57x57)  cap 213 bytes
  ];

  // Alignment pattern center coordinates per version (ISO/IEC 18004 Annex E)
  var ALIGN_POS = [
    null,
    [],
    [6, 18],
    [6, 22],
    [6, 26],
    [6, 30],
    [6, 34],
    [6, 22, 38],
    [6, 24, 42],
    [6, 26, 46],
    [6, 28, 50]
  ];

  // Precomputed 18-bit version info bits for V7–V10 (ISO/IEC 18004 Annex D)
  var VERSION_INFO = {
    7:  0x07c94,
    8:  0x085bc,
    9:  0x09a99,
    10: 0x0a4d3
  };

  // Precomputed 15-bit format info for ECC Level M (00) and masks 0..7, XORed with 0x5412
  var FORMAT_INFO_M = [
    0x5412, 0x5125, 0x5e7c, 0x5b4b,
    0x45f9, 0x40ce, 0x4f97, 0x4aa0
  ];

  // GF(256) arithmetic with primitive polynomial x^8 + x^4 + x^3 + x^2 + 1 (0x11d)
  var GF_EXP = new Array(512);
  var GF_LOG = new Array(256);
  (function initGF() {
    var x = 1;
    for (var i = 0; i < 255; i++) {
      GF_EXP[i] = x;
      GF_LOG[x] = i;
      x <<= 1;
      if (x & 0x100) x ^= 0x11d;
    }
    for (var j = 255; j < 512; j++) {
      GF_EXP[j] = GF_EXP[j - 255];
    }
  })();

  function gfMul(a, b) {
    if (a === 0 || b === 0) return 0;
    return GF_EXP[GF_LOG[a] + GF_LOG[b]];
  }

  function rsGeneratorPoly(degree) {
    var poly = [1];
    for (var i = 0; i < degree; i++) {
      var next = new Array(poly.length + 1);
      for (var k = 0; k < next.length; k++) next[k] = 0;
      var root = GF_EXP[i];
      for (var j = 0; j < poly.length; j++) {
        next[j] ^= poly[j];
        next[j + 1] ^= gfMul(poly[j], root);
      }
      poly = next;
    }
    return poly;
  }

  function rsComputeRemainder(data, ecLen) {
    var gen = rsGeneratorPoly(ecLen);
    var rem = new Array(ecLen);
    for (var i = 0; i < ecLen; i++) rem[i] = 0;
    for (var d = 0; d < data.length; d++) {
      var factor = data[d] ^ rem[0];
      for (var j = 0; j < ecLen - 1; j++) rem[j] = rem[j + 1];
      rem[ecLen - 1] = 0;
      if (factor !== 0) {
        for (var k = 0; k < ecLen; k++) {
          rem[k] ^= gfMul(gen[k + 1], factor);
        }
      }
    }
    return rem;
  }

  function utf8Bytes(str) {
    if (typeof TextEncoder !== 'undefined') {
      return Array.from(new TextEncoder().encode(str));
    }
    var out = [];
    for (var i = 0; i < str.length; i++) {
      var c = str.charCodeAt(i);
      if (c < 0x80) out.push(c);
      else if (c < 0x800) out.push(0xc0 | (c >> 6), 0x80 | (c & 0x3f));
      else if (c >= 0xd800 && c < 0xdc00 && i + 1 < str.length) {
        var n = str.charCodeAt(++i);
        var cp = 0x10000 + ((c - 0xd800) << 10) + (n - 0xdc00);
        out.push(0xf0 | (cp >> 18), 0x80 | ((cp >> 12) & 0x3f), 0x80 | ((cp >> 6) & 0x3f), 0x80 | (cp & 0x3f));
      } else {
        out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 0x3f), 0x80 | (c & 0x3f));
      }
    }
    return out;
  }

  function selectVersion(byteLen) {
    for (var v = 1; v <= 10; v++) {
      var info = VERSION_M[v];
      var dataCodewords = info[2] * info[3] + info[4] * info[5];
      var countBits = v <= 9 ? 8 : 16;
      var neededBits = 4 + countBits + byteLen * 8;
      if (neededBits <= dataCodewords * 8) return v;
    }
    throw new Error('QR payload too long for Versions 1-10 ECC M (' + byteLen + ' bytes, max 213)');
  }

  function encodeData(bytes, version) {
    var info = VERSION_M[version];
    var totalDataCw = info[2] * info[3] + info[4] * info[5];
    var bits = [];

    function pushBits(val, len) {
      for (var i = len - 1; i >= 0; i--) bits.push((val >>> i) & 1);
    }

    // Mode indicator: Byte mode = 0100
    pushBits(0x4, 4);
    // Character count indicator
    pushBits(bytes.length, version <= 9 ? 8 : 16);
    // Payload bytes
    for (var i = 0; i < bytes.length; i++) pushBits(bytes[i], 8);
    // Terminator (up to 4 zero bits)
    var maxBits = totalDataCw * 8;
    var term = Math.min(4, maxBits - bits.length);
    for (var t = 0; t < term; t++) bits.push(0);
    // Pad to byte boundary
    while (bits.length % 8 !== 0) bits.push(0);

    var codewords = [];
    for (var b = 0; b < bits.length; b += 8) {
      var cw = 0;
      for (var k = 0; k < 8; k++) cw = (cw << 1) | bits[b + k];
      codewords.push(cw);
    }

    // Pad codewords 0xEC, 0x11 alternating
    var padBytes = [0xec, 0x11];
    var p = 0;
    while (codewords.length < totalDataCw) {
      codewords.push(padBytes[p % 2]);
      p++;
    }

    // Split into blocks and compute RS ECC
    var ecLen = info[1];
    var g1Count = info[2], g1Size = info[3];
    var g2Count = info[4], g2Size = info[5];
    var dataBlocks = [];
    var ecBlocks = [];
    var offset = 0;

    for (var b1 = 0; b1 < g1Count; b1++) {
      var blk1 = codewords.slice(offset, offset + g1Size);
      offset += g1Size;
      dataBlocks.push(blk1);
      ecBlocks.push(rsComputeRemainder(blk1, ecLen));
    }
    for (var b2 = 0; b2 < g2Count; b2++) {
      var blk2 = codewords.slice(offset, offset + g2Size);
      offset += g2Size;
      dataBlocks.push(blk2);
      ecBlocks.push(rsComputeRemainder(blk2, ecLen));
    }

    // Interleave data codewords, then EC codewords
    var finalCodewords = [];
    var maxDataBlockLen = Math.max(g1Size, g2Size);
    for (var di = 0; di < maxDataBlockLen; di++) {
      for (var bi = 0; bi < dataBlocks.length; bi++) {
        if (di < dataBlocks[bi].length) finalCodewords.push(dataBlocks[bi][di]);
      }
    }
    for (var ei = 0; ei < ecLen; ei++) {
      for (var bj = 0; bj < ecBlocks.length; bj++) {
        finalCodewords.push(ecBlocks[bj][ei]);
      }
    }
    return finalCodewords;
  }

  function createMatrix(size) {
    var m = new Array(size);
    for (var r = 0; r < size; r++) {
      m[r] = new Array(size);
      for (var c = 0; c < size; c++) m[r][c] = 0;
    }
    return m;
  }

  function placeFunctionPatterns(version) {
    var size = version * 4 + 17;
    var modules = createMatrix(size);
    var isFunc = createMatrix(size);

    function setFunc(r, c, dark) {
      if (r < 0 || r >= size || c < 0 || c >= size) return;
      modules[r][c] = dark ? 1 : 0;
      isFunc[r][c] = 1;
    }

    function drawFinder(top, left) {
      for (var dr = -1; dr <= 7; dr++) {
        for (var dc = -1; dc <= 7; dc++) {
          var r = top + dr, c = left + dc;
          if (r < 0 || r >= size || c < 0 || c >= size) continue;
          var dist = Math.max(Math.abs(dr - 3), Math.abs(dc - 3));
          var dark = dist !== 2 && dist !== 4;
          setFunc(r, c, dark);
        }
      }
    }

    drawFinder(0, 0);
    drawFinder(0, size - 7);
    drawFinder(size - 7, 0);

    // Timing patterns
    for (var i = 8; i < size - 8; i++) {
      setFunc(6, i, i % 2 === 0);
      setFunc(i, 6, i % 2 === 0);
    }

    // Alignment patterns
    var pos = ALIGN_POS[version];
    for (var a = 0; a < pos.length; a++) {
      for (var b = 0; b < pos.length; b++) {
        var ar = pos[a], ac = pos[b];
        if ((ar === 6 && ac === 6) ||
            (ar === 6 && ac === size - 7) ||
            (ar === size - 7 && ac === 6)) continue;
        for (var dr = -2; dr <= 2; dr++) {
          for (var dc = -2; dc <= 2; dc++) {
            var d = Math.max(Math.abs(dr), Math.abs(dc));
            setFunc(ar + dr, ac + dc, d !== 1);
          }
        }
      }
    }

    // Dark module
    setFunc(4 * version + 9, 8, true);

    // Reserve format info areas
    for (var f = 0; f <= 8; f++) {
      if (f !== 6) {
        setFunc(8, f, false);
        setFunc(f, 8, false);
      }
    }
    for (var f2 = 0; f2 < 8; f2++) {
      setFunc(8, size - 1 - f2, false);
    }
    for (var f3 = 0; f3 < 7; f3++) {
      setFunc(size - 1 - f3, 8, false);
    }

    // Version info for V7+
    if (version >= 7) {
      var vbits = VERSION_INFO[version];
      for (var vi = 0; vi < 18; vi++) {
        var bit = ((vbits >>> vi) & 1) === 1;
        var vr = Math.floor(vi / 3);
        var vc = size - 11 + (vi % 3);
        setFunc(vr, vc, bit);
        setFunc(vc, vr, bit);
      }
    }

    return { size: size, modules: modules, isFunc: isFunc };
  }

  function placeDataBits(base, codewords) {
    var size = base.size;
    var modules = base.modules;
    var isFunc = base.isFunc;
    var bitIdx = 0;
    var totalBits = codewords.length * 8;
    var upward = true;

    for (var right = size - 1; right >= 1; right -= 2) {
      if (right === 6) right = 5;
      for (var vert = 0; vert < size; vert++) {
        var r = upward ? (size - 1 - vert) : vert;
        for (var j = 0; j < 2; j++) {
          var c = right - j;
          if (!isFunc[r][c]) {
            var dark = false;
            if (bitIdx < totalBits) {
              dark = ((codewords[bitIdx >>> 3] >>> (7 - (bitIdx & 7))) & 1) === 1;
            }
            modules[r][c] = dark ? 1 : 0;
            bitIdx++;
          }
        }
      }
      upward = !upward;
    }
  }

  function maskBit(mask, r, c) {
    switch (mask) {
      case 0: return ((r + c) % 2) === 0;
      case 1: return (r % 2) === 0;
      case 2: return (c % 3) === 0;
      case 3: return ((r + c) % 3) === 0;
      case 4: return ((Math.floor(r / 2) + Math.floor(c / 3)) % 2) === 0;
      case 5: return ((r * c) % 2 + (r * c) % 3) === 0;
      case 6: return (((r * c) % 2 + (r * c) % 3) % 2) === 0;
      case 7: return (((r + c) % 2 + (r * c) % 3) % 2) === 0;
      default: return false;
    }
  }

  function writeFormatInfo(modules, size, mask) {
    var bits = FORMAT_INFO_M[mask];
    // Around top-left finder
    for (var i = 0; i <= 5; i++) modules[8][i] = (bits >>> (14 - i)) & 1;
    modules[8][7] = (bits >>> 8) & 1;
    modules[8][8] = (bits >>> 7) & 1;
    modules[7][8] = (bits >>> 6) & 1;
    for (var j = 9; j < 15; j++) modules[14 - j][8] = (bits >>> (14 - j)) & 1;

    // Split across bottom-left and top-right
    for (var k = 0; k < 7; k++) modules[size - 1 - k][8] = (bits >>> (14 - k)) & 1;
    for (var m = 7; m < 15; m++) modules[8][size - 15 + m] = (bits >>> (14 - m)) & 1;
  }

  function cloneMatrix(m) {
    var out = new Array(m.length);
    for (var i = 0; i < m.length; i++) out[i] = m[i].slice();
    return out;
  }

  function applyMask(base, mask) {
    var size = base.size;
    var m = cloneMatrix(base.modules);
    var isFunc = base.isFunc;
    for (var r = 0; r < size; r++) {
      for (var c = 0; c < size; c++) {
        if (!isFunc[r][c] && maskBit(mask, r, c)) {
          m[r][c] ^= 1;
        }
      }
    }
    writeFormatInfo(m, size, mask);
    return m;
  }

  function penaltyScore(m) {
    var size = m.length;
    var score = 0;

    // Rule 1: runs of >= 5 same-colored modules in rows and columns
    for (var r = 0; r < size; r++) {
      var runColor = m[r][0], runLen = 1;
      for (var c = 1; c < size; c++) {
        if (m[r][c] === runColor) {
          runLen++;
          if (runLen === 5) score += 3;
          else if (runLen > 5) score += 1;
        } else {
          runColor = m[r][c];
          runLen = 1;
        }
      }
    }
    for (var c2 = 0; c2 < size; c2++) {
      var runColor2 = m[0][c2], runLen2 = 1;
      for (var r2 = 1; r2 < size; r2++) {
        if (m[r2][c2] === runColor2) {
          runLen2++;
          if (runLen2 === 5) score += 3;
          else if (runLen2 > 5) score += 1;
        } else {
          runColor2 = m[r2][c2];
          runLen2 = 1;
        }
      }
    }

    // Rule 2: 2x2 blocks of same color
    for (var r3 = 0; r3 < size - 1; r3++) {
      for (var c3 = 0; c3 < size - 1; c3++) {
        var v = m[r3][c3];
        if (v === m[r3][c3 + 1] && v === m[r3 + 1][c3] && v === m[r3 + 1][c3 + 1]) {
          score += 3;
        }
      }
    }

    // Rule 3: finder-like 1:1:3:1:1 with 4 light modules on either side
    function matchFinder(arr) {
      var hits = 0;
      for (var i = 0; i <= arr.length - 11; i++) {
        var p1 = arr[i] === 1 && arr[i+1] === 0 && arr[i+2] === 1 && arr[i+3] === 1 &&
                 arr[i+4] === 1 && arr[i+5] === 0 && arr[i+6] === 1 &&
                 arr[i+7] === 0 && arr[i+8] === 0 && arr[i+9] === 0 && arr[i+10] === 0;
        var p2 = arr[i] === 0 && arr[i+1] === 0 && arr[i+2] === 0 && arr[i+3] === 0 &&
                 arr[i+4] === 1 && arr[i+5] === 0 && arr[i+6] === 1 && arr[i+7] === 1 &&
                 arr[i+8] === 1 && arr[i+9] === 0 && arr[i+10] === 1;
        if (p1 || p2) hits++;
      }
      return hits;
    }
    for (var r4 = 0; r4 < size; r4++) score += matchFinder(m[r4]) * 40;
    for (var c4 = 0; c4 < size; c4++) {
      var col = new Array(size);
      for (var r5 = 0; r5 < size; r5++) col[r5] = m[r5][c4];
      score += matchFinder(col) * 40;
    }

    // Rule 4: dark module balance
    var darkCount = 0;
    for (var r6 = 0; r6 < size; r6++) {
      for (var c6 = 0; c6 < size; c6++) darkCount += m[r6][c6];
    }
    var pct = (darkCount * 100) / (size * size);
    var dev = Math.floor(Math.abs(pct - 50) / 5);
    score += dev * 10;

    return score;
  }

  function generateMatrix(text) {
    var bytes = utf8Bytes(String(text));
    var version = selectVersion(bytes.length);
    var codewords = encodeData(bytes, version);
    var base = placeFunctionPatterns(version);
    placeDataBits(base, codewords);

    var bestMask = 0;
    var bestScore = Infinity;
    var bestMatrix = null;
    for (var mask = 0; mask < 8; mask++) {
      var candidate = applyMask(base, mask);
      var sc = penaltyScore(candidate);
      if (sc < bestScore) {
        bestScore = sc;
        bestMask = mask;
        bestMatrix = candidate;
      }
    }
    return {
      version: version,
      size: base.size,
      mask: bestMask,
      modules: bestMatrix
    };
  }

  function escapeXml(str) {
    return String(str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function toSvg(text, opts) {
    opts = opts || {};
    var margin = typeof opts.margin === 'number' ? opts.margin : 4;
    var fg = opts.fg || '#070a10';
    var bg = opts.bg || '#ffffff';
    var label = opts.label || ('QR code: ' + text);
    var qr = generateMatrix(text);
    var dim = qr.size + margin * 2;
    var parts = [];

    for (var r = 0; r < qr.size; r++) {
      var row = qr.modules[r];
      var c = 0;
      while (c < qr.size) {
        if (row[c] === 1) {
          var start = c;
          while (c < qr.size && row[c] === 1) c++;
          var run = c - start;
          parts.push('M' + (start + margin) + ',' + (r + margin) + 'h' + run + 'v1h-' + run + 'z');
        } else {
          c++;
        }
      }
    }

    var sizeAttr = opts.size ? (' width="' + opts.size + '" height="' + opts.size + '"') : '';
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + dim + ' ' + dim + '"' + sizeAttr +
      ' shape-rendering="crispEdges" role="img" aria-label="' + escapeXml(label) + '">' +
      '<rect width="' + dim + '" height="' + dim + '" fill="' + escapeXml(bg) + '"/>' +
      '<path d="' + parts.join('') + '" fill="' + escapeXml(fg) + '"/>' +
      '</svg>';
  }

  return {
    generateMatrix: generateMatrix,
    toSvg: toSvg
  };
});
