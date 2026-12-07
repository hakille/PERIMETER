// honour.test.js — tests du SDK Web PERIMETER (v0.5)
//
// Lance :  node sdk-web/honour.test.js
// Aucun framework, aucun réseau : `node:assert` seulement.
// Les vecteurs SHA-256 ("", "abc") sont des vecteurs connus,
// et le hash du signal d'exemple est vérifié contre la crate
// Rust `perimeter-core` (signal_hash du même signal, calculé
// indépendamment en Python dans ce test — voir ci-dessous).

const assert = require('node:assert/strict');
const { execSync } = require('node:child_process');
const Perimeter = require('./honour.js');

const NOW = 1_798_761_600; // 2027-01-01 environ (même NOW que les tests Rust).

function sampleSignalJson() {
  return JSON.stringify({
    version: 'PERIMETER-1',
    subject: 'ephemeral-abc123',
    flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
    allow: [{ scope: 'doctor', until: NOW + 3600 }],
    expires_at: NOW + 3600,
    issued_at: NOW,
    signature: null
  });
}

let passed = 0;
function check(name, fn) {
  fn();
  passed++;
  console.log('  ok — ' + name);
}

// --- SHA-256 : vecteurs connus ---
check('sha256("") = vecteur connu', () => {
  assert.equal(
    Perimeter.sha256Hex(''),
    'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
  );
});
check('sha256("abc") = vecteur connu', () => {
  assert.equal(
    Perimeter.sha256Hex('abc'),
    'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'
  );
});
check('sha256 d\'un message > 55 octets (2 blocs) = Python hashlib', () => {
  // Message de 100 caractères : le bourrage SHA-256 passe à 2 blocs.
  const msg = 'a'.repeat(100);
  const expected = execSync(`python3 -c "import hashlib; print(hashlib.sha256(b'a'*100).hexdigest())"`, { encoding: 'utf8' }).trim();
  assert.equal(Perimeter.sha256Hex(msg), expected);
});

// --- Parse / validation (mêmes règles que perimeter-core) ---
check('parse d\'un signal valide + drapeaux normalisés', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  assert.equal(s.version, 'PERIMETER-1');
  assert.equal(s.subject, 'ephemeral-abc123');
  assert.deepEqual(s.flags, { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true });
  assert.equal(s.expires_at, NOW + 3600);
  assert.deepEqual(s.allow, [{ scope: 'doctor', until: NOW + 3600 }]);
});
check('parse rejette une mauvaise version', () => {
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-2","subject":"x","expires_at":1}'), /version/);
});
check('parse rejette un signal sans subject / sans expires_at', () => {
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1"}'), /subject/);
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"x"}'), /expires_at/);
});
check('parse rejette un subject vide ou avec un espace', () => {
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"","expires_at":1}'), /subject/);
  assert.throws(() => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"a b","expires_at":1}'), /subject/);
});
check('parse rejette un sig_alg inconnu', () => {
  assert.throws(
    () => Perimeter.parseSignal('{"version":"PERIMETER-1","subject":"x","expires_at":1,"sig_alg":"rsa"}'),
    /sig_alg/
  );
});

// --- Chaîne canonique + hash : identiques à perimeter-core ---
check('chaîne canonique = celle de la spec (SPEC.md §3.2)', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  assert.equal(
    Perimeter.canonicalString(s),
    'PERIMETER-1|ephemeral-abc123|1|1|1|1|1798765200|doctor:1798765200'
  );
});
check('allow trié dans la chaîne canonique', () => {
  const s = Perimeter.parseSignal(JSON.stringify({
    version: 'PERIMETER-1', subject: 'x',
    flags: { 'no-face': true }, expires_at: 100,
    allow: [{ scope: 'gym', until: 90 }, { scope: 'doctor', until: 80 }]
  }));
  assert.equal(Perimeter.canonicalString(s), 'PERIMETER-1|x|1|0|0|0|100|doctor:80,gym:90');
});
check('signal_hash = celui de perimeter-core (vérifié en Python)', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const expected = execSync(
    `python3 -c "import hashlib; print(hashlib.sha256('PERIMETER-1|ephemeral-abc123|1|1|1|1|1798765200|doctor:1798765200'.encode()).hexdigest())"`,
    { encoding: 'utf8' }
  ).trim();
  assert.equal(expected, '5ba013e13b85f6091d93dedf103a92ec50521aa0ce2bfd97a1ebfd06e3256fdf');
  assert.equal(Perimeter.signalHash(s), expected);
});

// --- Expiration ---
check('isExpired : frais puis expiré', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  assert.equal(Perimeter.isExpired(s, NOW), false);
  assert.equal(Perimeter.isExpired(s, NOW + 3600), false);
  assert.equal(Perimeter.isExpired(s, NOW + 3601), true);
});

// --- Décision de floutage ---
check('decide : no-face frais → flouter les régions données', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const faces = [{ x: 1, y: 1, w: 2, h: 2 }];
  const d = Perimeter.decide(s, NOW, faces);
  assert.equal(d.blur, true);
  assert.deepEqual(d.regions, faces);
});
check('decide : signal expiré → rien à flouter', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const d = Perimeter.decide(s, NOW + 7200, [{ x: 1, y: 1, w: 2, h: 2 }]);
  assert.equal(d.blur, false);
  assert.deepEqual(d.regions, []);
});
check('decide : no-face non demandé → rien à flouter', () => {
  const s = Perimeter.parseSignal(JSON.stringify({
    version: 'PERIMETER-1', subject: 'x',
    flags: { 'no-face': false, 'no-voice': true }, expires_at: NOW + 100
  }));
  const d = Perimeter.decide(s, NOW, [{ x: 1, y: 1, w: 2, h: 2 }]);
  assert.equal(d.blur, false);
  assert.deepEqual(d.regions, []);
});

// --- Reçu : construction + vérification (5 contrôles) ---
check('buildReceipt + verifyReceipt : reçu valide → ok', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const receipt = Perimeter.buildReceipt(s, { camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW, placeId: 'cafe-lexemple' });
  assert.equal(receipt.version, 'PERIMETER-2');
  assert.equal(receipt.signal_hash, Perimeter.signalHash(s));
  const checkResult = Perimeter.verifyReceipt(receipt, s, NOW);
  assert.equal(checkResult.ok, true);
  assert.deepEqual(checkResult.checks, {
    signal_hash_matches: true,
    signal_valid_at_receipt: true,
    stored_is_zero: true,
    honoured_all_seen: true,
    timestamp_not_in_future: true
  });
});
check('verifyReceipt : reçu qui a stocké → échec', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const receipt = Perimeter.buildReceipt(s, { camerasSeen: 2, honoured: 2, stored: 1, timestamp: NOW });
  assert.equal(Perimeter.verifyReceipt(receipt, s, NOW).ok, false);
  assert.equal(Perimeter.verifyReceipt(receipt, s, NOW).checks.stored_is_zero, false);
});
check('verifyReceipt : autre signal → hash différent → échec', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const other = Perimeter.parseSignal(JSON.stringify({
    version: 'PERIMETER-1', subject: 'ephemeral-autre',
    flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
    expires_at: NOW + 3600
  }));
  const receipt = Perimeter.buildReceipt(s, { camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW });
  assert.equal(Perimeter.verifyReceipt(receipt, other, NOW).ok, false);
  assert.equal(Perimeter.verifyReceipt(receipt, other, NOW).checks.signal_hash_matches, false);
});
check('verifyReceipt : reçu daté dans le futur → échec', () => {
  const s = Perimeter.parseSignal(sampleSignalJson());
  const receipt = Perimeter.buildReceipt(s, { camerasSeen: 2, honoured: 2, stored: 0, timestamp: NOW + 3600 });
  assert.equal(Perimeter.verifyReceipt(receipt, s, NOW).ok, false);
  assert.equal(Perimeter.verifyReceipt(receipt, s, NOW).checks.timestamp_not_in_future, false);
});

console.log(`\n${passed} tests SDK passés, 0 échec.`);
