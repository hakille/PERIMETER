// honour.js — PERIMETER Web SDK pour caméras (v0.5)
//
// Une minuscule bibliothèque pour une caméra (ou une app de caméra)
// qui veut respecter PERIMETER : parse un signal JSON, vérifie
// expiration et drapeaux, décide quoi flouter, construit un reçu
// et vérifie un reçu — tout en local, sans rien envoyer.
//
// Zéro dépendance, zéro build : ce fichier se charge tel quel
// dans un navigateur (<script src="honour.js">) ou dans Node
// (require('./honour.js')). Aucune reconnaissance faciale :
// la détection des visages reste le travail de la caméra — le
// SDK ne fait que décider *quoi* flouter à partir des rectangles
// que la caméra lui donne. Aucun visage, aucune image ne traverse
// ce code.
//
// Les règles sont les mêmes que dans `perimeter-core` (Rust) :
// même chaîne canonique (SPEC.md §3.2), même SHA-256 du signal
// (SPEC-V2.md §5), mêmes 5 contrôles de reçu (VERIFY.md).
// La chaîne canonique et le hash sont testés contre la crate
// Rust (voir honour.test.js) : un signal parsé ici donne le
// même hash que `signal_hash()` en Rust.
//
// Usage (voir sdk-web/README.md pour l'exemple complet) :
//   const signal = Perimeter.parseSignal(signalJson);
//   const decision = Perimeter.decide(signal, Date.now() / 1000, faceRects);
//   const receipt = Perimeter.buildReceipt(signal, { camerasSeen: 1, honoured: 1, stored: 0 });
//   const check = Perimeter.verifyReceipt(receipt, signal);

(function (root, factory) {
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = factory();
  } else {
    root.Perimeter = factory();
  }
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var VERSION = 'PERIMETER-1';

  // ------------------------------------------------------------------
  // SHA-256 pur JavaScript (synchrone, zéro dépendance).
  // Fonctionne partout : navigateur (même sans contexte sécurisé,
  // donc sans crypto.subtle) et Node. Vecteurs connus testés
  // dans honour.test.js ("" et "abc").
  // ------------------------------------------------------------------
  var K = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2
  ];

  function rotr(x, n) { return (x >>> n) | (x << (32 - n)); }

  function sha256Bytes(bytes) {
    var h = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    var bitLen = bytes.length * 8;
    var padded = bytes.slice();
    padded.push(0x80);
    while (padded.length % 64 !== 56) padded.push(0);
    // Longueur sur 64 bits, gros-boutiste : 4 octets hauts (0 pour
    // les messages PERIMETER, quelques centaines d'octets) + 4
    // octets bas. Total : 8 octets de longueur.
    padded.push(0, 0, 0, 0, (bitLen >>> 24) & 0xff, (bitLen >>> 16) & 0xff, (bitLen >>> 8) & 0xff, bitLen & 0xff);
    for (var off = 0; off < padded.length; off += 64) {
      var w = new Array(64);
      for (var i = 0; i < 16; i++) {
        w[i] = (padded[off + i * 4] << 24) | (padded[off + i * 4 + 1] << 16) | (padded[off + i * 4 + 2] << 8) | padded[off + i * 4 + 3];
      }
      for (var j = 16; j < 64; j++) {
        var s0 = rotr(w[j - 15], 7) ^ rotr(w[j - 15], 18) ^ (w[j - 15] >>> 3);
        var s1 = rotr(w[j - 2], 17) ^ rotr(w[j - 2], 19) ^ (w[j - 2] >>> 10);
        w[j] = (w[j - 16] + s0 + w[j - 7] + s1) | 0;
      }
      var a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
      for (var k = 0; k < 64; k++) {
        var S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
        var ch = (e & f) ^ (~e & g);
        var t1 = (hh + S1 + ch + K[k] + w[k]) | 0;
        var S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
        var maj = (a & b) ^ (a & c) ^ (b & c);
        var t2 = (S0 + maj) | 0;
        hh = g; g = f; f = e; e = (d + t1) | 0; d = c; c = b; b = a; a = (t1 + t2) | 0;
      }
      h[0] = (h[0] + a) | 0; h[1] = (h[1] + b) | 0; h[2] = (h[2] + c) | 0; h[3] = (h[3] + d) | 0;
      h[4] = (h[4] + e) | 0; h[5] = (h[5] + f) | 0; h[6] = (h[6] + g) | 0; h[7] = (h[7] + hh) | 0;
    }
    var out = [];
    for (var n = 0; n < 8; n++) {
      out.push((h[n] >>> 24) & 0xff, (h[n] >>> 16) & 0xff, (h[n] >>> 8) & 0xff, h[n] & 0xff);
    }
    return out;
  }

  function utf8Bytes(text) {
    // TextEncoder existe dans tous les navigateurs modernes et Node.
    // Repli manuel pour les environnements très anciens.
    if (typeof TextEncoder !== 'undefined') return Array.from(new TextEncoder().encode(text));
    var bytes = [];
    for (var i = 0; i < text.length; i++) {
      var code = text.charCodeAt(i);
      if (code < 0x80) bytes.push(code);
      else if (code < 0x800) { bytes.push(0xc0 | (code >> 6), 0x80 | (code & 0x3f)); }
      else if (code >= 0xd800 && code < 0xdc00 && i + 1 < text.length) {
        var next = text.charCodeAt(i + 1);
        if (next >= 0xdc00 && next < 0xe000) {
          var cp = 0x10000 + ((code - 0xd800) << 10) + (next - 0xdc00);
          bytes.push(0xf0 | (cp >> 18), 0x80 | ((cp >> 12) & 0x3f), 0x80 | ((cp >> 6) & 0x3f), 0x80 | (cp & 0x3f));
          i++;
        } else { bytes.push(0xe0 | (code >> 12), 0x80 | ((code >> 6) & 0x3f), 0x80 | (code & 0x3f)); }
      } else { bytes.push(0xe0 | (code >> 12), 0x80 | ((code >> 6) & 0x3f), 0x80 | (code & 0x3f)); }
    }
    return bytes;
  }

  function hexEncode(bytes) {
    var s = '';
    for (var i = 0; i < bytes.length; i++) s += ('0' + (bytes[i] & 0xff).toString(16)).slice(-2);
    return s;
  }

  /** SHA-256 hex d'une chaîne UTF-8 (synchrone, pur JS). */
  function sha256Hex(text) {
    return hexEncode(sha256Bytes(utf8Bytes(text)));
  }

  // ------------------------------------------------------------------
  // Signal
  // ------------------------------------------------------------------

  function isHex(str, len) {
    return typeof str === 'string' && str.length === len && /^[0-9a-fA-F]+$/.test(str);
  }

  function nowUnix() { return Math.floor(Date.now() / 1000); }

  /**
   * Parse et valide un signal PERIMETER-1 (JSON ou objet).
   * Mêmes règles que `Signal::from_json` + `validate` en Rust :
   * version exacte, subject 1–128 caractères sans espace,
   * expires_at obligatoire, drapeaux absents = false, allow
   * trié à l'usage. Lance une Error en cas de signal invalide.
   */
  function parseSignal(input) {
    var obj;
    if (typeof input === 'string') {
      try { obj = JSON.parse(input); }
      catch (e) { throw new Error('JSON invalide : ' + e.message); }
    } else if (input && typeof input === 'object') {
      obj = input;
    } else {
      throw new Error('signal invalide : JSON ou objet attendu');
    }
    if (obj.version !== VERSION) {
      throw new Error('version non supportée : ' + obj.version);
    }
    if (typeof obj.subject !== 'string' || obj.subject.length === 0 || obj.subject.length > 128 || /\s/.test(obj.subject)) {
      throw new Error('subject invalide (vide, > 128 caractères, ou avec un espace)');
    }
    if (typeof obj.expires_at !== 'number' || !Number.isFinite(obj.expires_at)) {
      throw new Error('champ manquant : expires_at');
    }
    var flags = obj.flags || {};
    var signal = {
      version: VERSION,
      subject: obj.subject,
      flags: {
        'no-face': flags['no-face'] === true,
        'no-voice': flags['no-voice'] === true,
        'no-identify': flags['no-identify'] === true,
        'no-retain': flags['no-retain'] === true
      },
      allow: [],
      expires_at: obj.expires_at,
      issued_at: typeof obj.issued_at === 'number' ? obj.issued_at : null,
      signature: typeof obj.signature === 'string' ? obj.signature : null,
      sig_alg: typeof obj.sig_alg === 'string' ? obj.sig_alg : null,
      public_key: typeof obj.public_key === 'string' ? obj.public_key : null,
      signature_v2: typeof obj.signature_v2 === 'string' ? obj.signature_v2 : null
    };
    if (Array.isArray(obj.allow)) {
      signal.allow = obj.allow.map(function (entry) {
        if (!entry || typeof entry.scope !== 'string' || entry.scope.length === 0) {
          throw new Error('allow.scope vide ou manquant');
        }
        if (typeof entry.until !== 'number' || !Number.isFinite(entry.until)) {
          throw new Error('allow.until manquant');
        }
        return { scope: entry.scope, until: entry.until };
      });
    }
    if (signal.sig_alg !== null && signal.sig_alg !== 'ed25519' && signal.sig_alg !== 'hmac-sha256') {
      throw new Error('sig_alg inconnu : ' + signal.sig_alg);
    }
    if (signal.sig_alg === 'ed25519') {
      if (!isHex(signal.public_key, 64)) throw new Error('public_key Ed25519 : 64 caractères hex attendus');
      if (!isHex(signal.signature_v2, 128)) throw new Error('signature_v2 Ed25519 : 128 caractères hex attendus');
    }
    return signal;
  }

  /** `true` si le signal est expiré à `now` (secondes Unix). */
  function isExpired(signal, now) {
    if (now === undefined) now = nowUnix();
    return now > signal.expires_at;
  }

  /**
   * Chaîne canonique signée (SPEC.md §3.2) — c'est elle, et
   * seulement elle, qui est signée / hashée. Identique octet
   * pour octet à `Signal::canonical_string()` en Rust.
   */
  function canonicalString(signal) {
    var allow = signal.allow
      .map(function (a) { return a.scope + ':' + a.until; })
      .sort()
      .join(',');
    return 'PERIMETER-1|' + signal.subject + '|' +
      (signal.flags['no-face'] ? 1 : 0) + '|' +
      (signal.flags['no-voice'] ? 1 : 0) + '|' +
      (signal.flags['no-identify'] ? 1 : 0) + '|' +
      (signal.flags['no-retain'] ? 1 : 0) + '|' +
      signal.expires_at + '|' + allow;
  }

  /** Hash SHA-256 hex de la chaîne canonique — le `signal_hash` du reçu v2. */
  function signalHash(signal) {
    return sha256Hex(canonicalString(signal));
  }

  /**
   * Décide quoi flouter (SPEC.md §7, règle d'or).
   * `faceRects` : rectangles de visages détectés localement par
   * la caméra — [{x, y, w, h}, …] — jamais des images, jamais
   * des identités. Rend { blur, regions, reason } :
   * - signal expiré ou sans `no-face` : rien à flouter ;
   * - sinon : toutes les régions (la caméra floute la personne
   *   émettrice ; l'appariement signal ↔ visage est local et
   *   éphémère, voir SPEC.md §8.4).
   */
  function decide(signal, now, faceRects) {
    if (now === undefined) now = nowUnix();
    if (!Array.isArray(faceRects)) faceRects = [];
    if (isExpired(signal, now)) {
      return { blur: false, regions: [], reason: 'signal expiré — rien à flouter' };
    }
    if (!signal.flags['no-face']) {
      return { blur: false, regions: [], reason: 'no-face non demandé — rien à flouter' };
    }
    return {
      blur: true,
      regions: faceRects.map(function (r) { return { x: r.x, y: r.y, w: r.w, h: r.h }; }),
      reason: 'no-face actif — flouter les visages détectés, avant tout stockage'
    };
  }

  /**
   * Construit un reçu v2 (SPEC-V2.md §5) pour ce signal.
   * `opts` : { camerasSeen, honoured, stored, timestamp,
   * placeId, signalHash }. Le hash est calculé si absent.
   * Le reçu ne contient jamais : visage, nom, position,
   * adresse MAC, ephemeral_id.
   */
  function buildReceipt(signal, opts) {
    opts = opts || {};
    var now = typeof opts.timestamp === 'number' ? opts.timestamp : nowUnix();
    return {
      version: 'PERIMETER-2',
      cameras_seen: opts.camerasSeen || 0,
      honoured: opts.honoured || 0,
      stored: opts.stored || 0,
      timestamp: now,
      place_id: typeof opts.placeId === 'string' ? opts.placeId : null,
      signal_hash: opts.signalHash || signalHash(signal),
      camera_signature: null
    };
  }

  /**
   * Vérifie un reçu v2 contre son signal — les 5 contrôles de
   * VERIFY.md, en local (voir ce que ça prouve et ne prouve pas
   * dans VERIFY.md : un reçu vérifié n'est pas une preuve qu'une
   * caméra n'a pas menti). Rend { checks, ok }.
   */
  function verifyReceipt(receipt, signal, now) {
    if (now === undefined) now = nowUnix();
    if (typeof receipt === 'string') {
      try { receipt = JSON.parse(receipt); }
      catch (e) { throw new Error('reçu JSON invalide : ' + e.message); }
    }
    var checks = {
      signal_hash_matches: receipt.signal_hash === signalHash(signal),
      signal_valid_at_receipt: (function () {
        try {
          var s = parseSignal(signal);
          return receipt.timestamp <= s.expires_at;
        } catch (e) { return false; }
      })(),
      stored_is_zero: receipt.stored === 0,
      honoured_all_seen: receipt.honoured === receipt.cameras_seen,
      timestamp_not_in_future: receipt.timestamp <= now
    };
    var ok = checks.signal_hash_matches && checks.signal_valid_at_receipt &&
      checks.stored_is_zero && checks.honoured_all_seen && checks.timestamp_not_in_future;
    return { checks: checks, ok: ok };
  }

  return {
    VERSION: VERSION,
    sha256Hex: sha256Hex,
    parseSignal: parseSignal,
    isExpired: isExpired,
    canonicalString: canonicalString,
    signalHash: signalHash,
    decide: decide,
    buildReceipt: buildReceipt,
    verifyReceipt: verifyReceipt
  };
});
