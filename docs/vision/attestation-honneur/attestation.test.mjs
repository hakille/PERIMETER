// Tests du prototype d'attestation d'honneur anonyme.
// Lancer : node --test docs/vision/attestation-honneur/attestation.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  venueKeyPair, venueKeyPairFromSeed, issueAttestation, verifyAttestation,
  newChallenge, logLeaf, newLogSalt, merkleRoot, inclusionProof,
  verifyInclusion, signEpochHead, verifyEpochHead, publishableAggregate,
  keyFingerprint, publicKeyRaw, epochOf,
} from "./attestation.mjs";

const POLICY = { place: "lieu-exemple", honour: "scene", zones: ["salle"], warn_only: false };
const ALL_HONOURED = {
  "no-face": "honoured", "no-voice": "honoured",
  "no-identify": "honoured", "no-retain": "honoured",
};
function fixture(flags = ALL_HONOURED, extra = {}) {
  const venue = venueKeyPair();
  const challenge = newChallenge();
  const epoch = 1_900_000;
  const bundle = issueAttestation({
    venuePrivateKey: venue.privateKey, venuePublicKey: venue.publicKey,
    policy: POLICY, epoch, flags, challenge, ...extra,
  });
  return { venue, challenge, epoch, bundle };
}

test("aller-retour : émission puis vérification hors-ligne complète", () => {
  const { venue, challenge, epoch, bundle } = fixture();
  const r = verifyAttestation(bundle, {
    venuePublicKey: venue.publicKey, challenge, expectedPolicy: POLICY, currentEpoch: epoch,
  });
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.deepEqual(Object.values(r.checks).every(Boolean), true);
});

test("aucun champ d'émetteur : liste blanche stricte", () => {
  const { venue, bundle } = fixture();
  for (const bad of ["ephemeral_id", "name", "mac", "subject"]) {
    const forged = structuredClone(bundle);
    forged.attestation[bad] = "x";
    const r = verifyAttestation(forged, { venuePublicKey: venue.publicKey });
    assert.equal(r.ok, false, bad);
    assert.match(r.error, /champ interdit/);
  }
});

test("altération d'un drapeau ou de stored invalide la signature", () => {
  const { venue, bundle } = fixture();
  const tampered = structuredClone(bundle);
  tampered.attestation.flags["no-retain"] = "not_requested";
  assert.equal(verifyAttestation(tampered, { venuePublicKey: venue.publicKey }).ok, false);
});

test("mauvaise clé de lieu, mauvais défi, mauvaise politique : rejetés", () => {
  const { venue, challenge, epoch, bundle } = fixture();
  const other = venueKeyPair();
  assert.equal(verifyAttestation(bundle, { venuePublicKey: other.publicKey }).ok, false);
  assert.equal(verifyAttestation(bundle, { venuePublicKey: venue.publicKey, challenge: newChallenge() }).ok, false);
  assert.equal(verifyAttestation(bundle, {
    venuePublicKey: venue.publicKey, challenge, currentEpoch: epoch,
    expectedPolicy: { ...POLICY, warn_only: true },
  }).ok, false);
});

test("rejeu hors époque rejeté (tolérance ±1 époque de 15 min)", () => {
  const { venue, challenge, epoch, bundle } = fixture();
  const base = { venuePublicKey: venue.publicKey, challenge };
  assert.equal(verifyAttestation(bundle, { ...base, currentEpoch: epoch + 1 }).ok, true);
  assert.equal(verifyAttestation(bundle, { ...base, currentEpoch: epoch + 5 }).ok, false);
});

test("graduation : no-retain honoré + stored>0 incohérent, dès l'émission", () => {
  assert.throws(() => fixture(ALL_HONOURED, { stored: 1 }), /no-retain/);
});

test("non-honneur déclaré : raison fermée obligatoire, warn-only ≠ honorer", () => {
  const flags = { ...ALL_HONOURED, "no-retain": "declared_not_honoured" };
  assert.throws(() => fixture(flags, { stored: 3 }), /raison fermée/);
  const ok = fixture(flags, { stored: 3, nonHonourReason: "legal_retention" });
  assert.equal(verifyAttestation(ok.bundle, { venuePublicKey: ok.venue.publicKey }).ok, true);
  assert.throws(
    () => fixture(ALL_HONOURED, { nonHonourReason: "warn_only" }),
    /warn_only|non_honour_reason/,
  );
});

test("pairing autre que scene rejeté (v1)", () => {
  const { venue, bundle } = fixture();
  const forged = structuredClone(bundle);
  forged.attestation.pairing = "person";
  assert.equal(verifyAttestation(forged, { venuePublicKey: venue.publicKey }).ok, false);
});

test("deux attestations du même émetteur : aucun champ commun corrélable", () => {
  const venue = venueKeyPair();
  const mk = () => issueAttestation({
    venuePrivateKey: venue.privateKey, venuePublicKey: venue.publicKey,
    policy: POLICY, epoch: 1_900_000, flags: ALL_HONOURED, challenge: newChallenge(),
  }).attestation;
  const a = mk(), b = mk();
  assert.notEqual(a.challenge_hash, b.challenge_hash);
  // Les champs communs sont ceux du lieu/de l'époque, pas de la personne.
  assert.equal(a.place_key_fingerprint, b.place_key_fingerprint);
  assert.equal(a.epoch, b.epoch);
});

test("journal d'époque : inclusion prouvée, omission détectable", () => {
  const { venue, epoch, bundle } = fixture();
  const salt = newLogSalt();
  const leaves = [logLeaf(bundle, salt)];
  for (let i = 0; i < 7; i++) leaves.push(logLeaf(fixture().bundle, newLogSalt()));
  const head = signEpochHead({ venuePrivateKey: venue.privateKey, epoch, leaves, policy: POLICY });
  assert.equal(verifyEpochHead(head, venue.publicKey), true);
  assert.equal(verifyInclusion(leaves[0], inclusionProof(leaves, 0), head.head.root), true);
  // Omission : un journal sans notre feuille ne peut pas prouver notre inclusion.
  const omitted = leaves.slice(1);
  const head2 = signEpochHead({ venuePrivateKey: venue.privateKey, epoch, leaves: omitted, policy: POLICY });
  assert.equal(verifyInclusion(leaves[0], inclusionProof(omitted, 0), head2.head.root), false);
  // Sans le sel, la feuille publiée ne se relie pas à l'attestation.
  assert.notDeepEqual(logLeaf(bundle, newLogSalt()), leaves[0]);
});

test("Merkle : tailles 1..9, chaque feuille prouvable", () => {
  for (let n = 1; n <= 9; n++) {
    const leaves = Array.from({ length: n }, () => logLeaf(fixture().bundle, newLogSalt()));
    const root = merkleRoot(leaves).toString("hex");
    for (let i = 0; i < n; i++) {
      assert.equal(verifyInclusion(leaves[i], inclusionProof(leaves, i), root), true, `n=${n} i=${i}`);
    }
  }
});

test("agrégat supprimé sous K=20, publié au-delà", () => {
  const bundles = Array.from({ length: 19 }, () => fixture().bundle);
  assert.equal(publishableAggregate(bundles).publishable, false);
  bundles.push(fixture().bundle);
  const agg = publishableAggregate(bundles);
  assert.equal(agg.publishable, true);
  assert.equal(agg.counts["no-face"].honoured, 20);
});

test("limite honnête : un lieu menteur signe une fausse déclaration valide", () => {
  // Le prototype attribue la déclaration ; il ne peut pas prouver le flou.
  // Ce test documente la limite au lieu de la cacher.
  const { venue, challenge, epoch, bundle } = fixture(ALL_HONOURED, { stored: 0 });
  const r = verifyAttestation(bundle, {
    venuePublicKey: venue.publicKey, challenge, expectedPolicy: POLICY, currentEpoch: epoch,
  });
  assert.equal(r.ok, true); // signature valide même si, dans le monde réel, stored valait 5
});

test("vecteur déterministe (graine publique de test, jamais une vraie clé)", () => {
  const venue = venueKeyPairFromSeed(Buffer.alloc(32, 7));
  assert.equal(publicKeyRaw(venue.publicKey).toString("hex"),
    "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c");
  assert.equal(keyFingerprint(venue.publicKey).length, 64);
  const challenge = Buffer.alloc(16, 3);
  const bundle = issueAttestation({
    venuePrivateKey: venue.privateKey, venuePublicKey: venue.publicKey,
    policy: POLICY, epoch: 1_900_000, flags: ALL_HONOURED, challenge,
  });
  assert.equal(verifyAttestation(bundle, { venuePublicKey: venue.publicKey, challenge }).ok, true);
  // Épinglé : toute dérive du canonique casse ce test, exprès.
  assert.equal(bundle.signature,
    "39dd4cba2ed7d04e1fb53a0960d6f2c7ac73551564a3637d2d3c7cd7425ab5007091877f9c56ae3e5f999a2def6a130e8d0d28acb9a6c00caf90ba8530dea201"); // épinglé, voir vecteurs.json
});

test("epochOf : fenêtres de 900 s", () => {
  assert.equal(epochOf(0), 0);
  assert.equal(epochOf(899), 0);
  assert.equal(epochOf(900), 1);
});
