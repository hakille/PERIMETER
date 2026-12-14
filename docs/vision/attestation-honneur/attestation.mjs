// attestation.mjs — Prototype « attestation d'honneur anonyme » (recherche, pas spec).
//
// Une caméra / un lieu signe, par drapeau, ce qu'il déclare avoir honoré
// pendant une époque de 15 min, lié à un défi frais de l'émetteur, sans
// aucun champ qui désigne l'émetteur. Vérifiable hors-ligne avec la clé
// publique du lieu. Un journal d'époque (Merkle, racine signée) rend
// l'omission détectable par le détenteur d'une attestation signée.
//
// Ce que ça prouve : l'attribution et l'intégrité d'une DÉCLARATION.
// Ce que ça ne prouve pas : que le flou a physiquement eu lieu, ni
// qu'aucune autre caméra n'a enregistré. Voir README.md §Limites.
//
// Zéro dépendance : node:crypto (Ed25519, SHA-256). Node >= 18.

import {
  createHash, createPrivateKey, createPublicKey, generateKeyPairSync,
  randomBytes, sign as edSign, verify as edVerify, timingSafeEqual,
} from "node:crypto";
import { pathToFileURL } from "node:url";

export const VERSION = "PERIMETER-HONOUR-ATTESTATION-0"; // prototype, jamais sur le fil v1
export const EPOCH_SECS = 900; // aligné sur la rotation 15 min
export const FLAGS = ["no-face", "no-voice", "no-identify", "no-retain"];
export const OUTCOMES = ["honoured", "declared_not_honoured", "not_requested", "not_applicable"];
export const NON_HONOUR_REASONS = [
  "safety", "legal_retention", "news", "medical", "warn_only", "zone_excluded", "unspecified",
];
const ATTESTATION_KEYS = new Set([
  "version", "pairing", "epoch", "place_key_fingerprint", "policy_hash",
  "flags", "stored", "cameras_seen", "cameras_honoured",
  "non_honour_reason", "challenge_hash",
]);

const sha256 = (...parts) => {
  const h = createHash("sha256");
  for (const p of parts) h.update(p);
  return h.digest();
};
const domain = (name) => Buffer.from(`PERIMETER-${name}\0`, "utf8");
const u32be = (n) => { const b = Buffer.alloc(4); b.writeUInt32BE(n); return b; };
const u64be = (n) => { const b = Buffer.alloc(8); b.writeBigUInt64BE(BigInt(n)); return b; };
const lp = (buf) => Buffer.concat([u32be(buf.length), buf]); // length-prefixed, pas d'ambiguïté de frontière
const hex = (buf) => buf.toString("hex");
const unhex = (s, bytes, what) => {
  if (typeof s !== "string" || !/^[0-9a-f]*$/.test(s) || s.length !== bytes * 2) {
    throw new Error(`${what}: hex ${bytes} octets attendu`);
  }
  return Buffer.from(s, "hex");
};

export const epochOf = (unixSecs) => Math.floor(unixSecs / EPOCH_SECS);

// --- Clés du lieu (le lieu signe, jamais l'émetteur) -----------------------

export function venueKeyPair() {
  return generateKeyPairSync("ed25519");
}
// Clé déterministe pour vecteurs de test uniquement (graine publique).
export function venueKeyPairFromSeed(seed32) {
  if (seed32.length !== 32) throw new Error("graine 32 octets");
  const der = Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), seed32]);
  const privateKey = createPrivateKey({ key: der, format: "der", type: "pkcs8" });
  return { privateKey, publicKey: createPublicKey(privateKey) };
}
export const publicKeyRaw = (publicKey) =>
  publicKey.export({ format: "der", type: "spki" }).subarray(-32);
export const keyFingerprint = (publicKey) =>
  hex(sha256(domain("PLACE-KEY-FP"), publicKeyRaw(publicKey)));

// --- Politique de lieu signée : on atteste un hash, pas un texte libre ----

export function policyHash(policy) {
  // Canonique : JSON à clés triées récursivement. La politique elle-même
  // est publique (.well-known) ; l'attestation ne porte que son empreinte.
  const canon = (v) => Array.isArray(v) ? v.map(canon)
    : v && typeof v === "object"
      ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, canon(v[k])]))
      : v;
  return hex(sha256(domain("VENUE-POLICY"), Buffer.from(JSON.stringify(canon(policy)), "utf8")));
}

// --- Défi de l'émetteur : fraîcheur sans identité -------------------------
// L'émetteur tire 16 octets, les envoie (GATT, hypothèse) à la caméra.
// L'attestation ne contient que leur empreinte : seul le détenteur du
// défi peut relier l'attestation à sa demande ; un défi frais par
// demande rend deux attestations du même émetteur non corrélables
// par leurs champs.

export const newChallenge = () => randomBytes(16);
export const challengeHash = (challenge) =>
  hex(sha256(domain("HONOUR-CHALLENGE"), challenge));

// --- Attestation -----------------------------------------------------------

function validateAttestation(a) {
  if (!a || typeof a !== "object" || Array.isArray(a)) throw new Error("attestation: objet attendu");
  for (const k of Object.keys(a)) {
    if (!ATTESTATION_KEYS.has(k)) {
      // Liste blanche stricte : un champ ephemeral_id/name/mac ajouté par
      // une implémentation fait échouer la vérification, pas l'inverse.
      throw new Error(`attestation: champ interdit « ${k} » (liste blanche, aucun identifiant d'émetteur)`);
    }
  }
  if (a.version !== VERSION) throw new Error(`version inconnue: ${a.version}`);
  if (a.pairing !== "scene") throw new Error('pairing doit valoir "scene" (v1, mode scène)');
  if (!Number.isInteger(a.epoch) || a.epoch < 0) throw new Error("epoch invalide");
  unhex(a.place_key_fingerprint, 32, "place_key_fingerprint");
  unhex(a.policy_hash, 32, "policy_hash");
  unhex(a.challenge_hash, 32, "challenge_hash");
  if (!a.flags || typeof a.flags !== "object") throw new Error("flags manquants");
  for (const f of FLAGS) {
    if (!OUTCOMES.includes(a.flags[f])) throw new Error(`flags.${f}: résultat inconnu « ${a.flags[f]} »`);
  }
  for (const k of Object.keys(a.flags)) if (!FLAGS.includes(k)) throw new Error(`drapeau inconnu « ${k} »`);
  for (const k of ["stored", "cameras_seen", "cameras_honoured"]) {
    if (!Number.isInteger(a[k]) || a[k] < 0 || a[k] > 1_000_000) throw new Error(`${k} invalide`);
  }
  if (a.cameras_honoured > a.cameras_seen) throw new Error("cameras_honoured > cameras_seen");
  const anyNotHonoured = FLAGS.some((f) => a.flags[f] === "declared_not_honoured");
  if (anyNotHonoured && !NON_HONOUR_REASONS.includes(a.non_honour_reason)) {
    throw new Error("non-honneur déclaré sans raison fermée (le non-honneur se déclare, doctrine §3.4)");
  }
  if (!anyNotHonoured && a.non_honour_reason !== null) {
    throw new Error("non_honour_reason présent sans non-honneur");
  }
  // Graduation par drapeau : no-retain honoré est incompatible avec stored > 0.
  if (a.flags["no-retain"] === "honoured" && a.stored !== 0) {
    throw new Error("no-retain honoré mais stored > 0 : déclaration incohérente");
  }
  // warn-only n'est pas honorer (plancher sémantique, doctrine §3.7).
  if (a.non_honour_reason === "warn_only" && a.flags["no-face"] === "honoured") {
    throw new Error("warn_only ne peut pas déclarer no-face honoré");
  }
  return a;
}

// Canonique binaire signée : domaine + champs length-préfixés / entiers BE.
// Jamais de JSON signé tel quel (ambiguïtés d'espaces, d'ordre, d'unicode).
export function canonicalBytes(a) {
  validateAttestation(a);
  const outcomeCode = { honoured: 0, declared_not_honoured: 1, not_requested: 2, not_applicable: 3 };
  return Buffer.concat([
    domain("HONOUR-ATTESTATION"),
    lp(Buffer.from(a.version, "utf8")),
    lp(Buffer.from(a.pairing, "utf8")),
    u64be(a.epoch),
    unhex(a.place_key_fingerprint, 32, "place_key_fingerprint"),
    unhex(a.policy_hash, 32, "policy_hash"),
    Buffer.from(FLAGS.map((f) => outcomeCode[a.flags[f]])),
    u32be(a.stored), u32be(a.cameras_seen), u32be(a.cameras_honoured),
    lp(Buffer.from(a.non_honour_reason ?? "", "utf8")),
    unhex(a.challenge_hash, 32, "challenge_hash"),
  ]);
}

export function issueAttestation({ venuePrivateKey, venuePublicKey, policy, epoch, flags,
  stored = 0, camerasSeen = 1, camerasHonoured = 1, nonHonourReason = null, challenge }) {
  const a = {
    version: VERSION,
    pairing: "scene",
    epoch,
    place_key_fingerprint: keyFingerprint(venuePublicKey),
    policy_hash: policyHash(policy),
    flags,
    stored,
    cameras_seen: camerasSeen,
    cameras_honoured: camerasHonoured,
    non_honour_reason: nonHonourReason,
    challenge_hash: challengeHash(challenge),
  };
  const signature = hex(edSign(null, canonicalBytes(a), venuePrivateKey));
  return { attestation: a, signature };
}

// Vérification HORS-LIGNE : clé publique du lieu obtenue hors bande
// (.well-known / panneau), défi détenu par l'émetteur, politique attendue.
export function verifyAttestation(bundle, { venuePublicKey, challenge = null,
  expectedPolicy = null, currentEpoch = null, epochTolerance = 1 } = {}) {
  const checks = {};
  try {
    const a = validateAttestation(bundle.attestation);
    checks.schema_allowlist = true;
    checks.fingerprint_matches_key =
      timingSafeEqual(unhex(a.place_key_fingerprint, 32, "fp"),
        unhex(keyFingerprint(venuePublicKey), 32, "fp"));
    checks.signature = edVerify(null, canonicalBytes(a),
      venuePublicKey, unhex(bundle.signature, 64, "signature"));
    checks.challenge = challenge === null ? null
      : timingSafeEqual(unhex(a.challenge_hash, 32, "ch"),
          unhex(challengeHash(challenge), 32, "ch"));
    checks.policy = expectedPolicy === null ? null
      : timingSafeEqual(unhex(a.policy_hash, 32, "pol"),
          unhex(policyHash(expectedPolicy), 32, "pol"));
    // Fraîcheur grossière : époque de 15 min, jamais d'horodatage fin.
    checks.epoch_fresh = currentEpoch === null ? null
      : Math.abs(a.epoch - currentEpoch) <= epochTolerance;
    const required = [checks.fingerprint_matches_key, checks.signature,
      checks.challenge, checks.policy, checks.epoch_fresh].filter((v) => v !== null);
    return { ok: required.every(Boolean), checks };
  } catch (e) {
    return { ok: false, checks, error: e.message };
  }
}

// --- Journal d'époque : omission détectable, présence non publiée ---------
// Feuille = engagement salé sur l'attestation. Le sel (32 o) n'est remis
// qu'à l'émetteur, dans son reçu privé ; le journal public ne contient
// que des feuilles opaques + une racine signée par époque. Sans le sel,
// personne ne peut tester si une attestation donnée est dans le journal.
// Agrégats publiés seulement si l'époque compte >= K attestations
// (suppression des petits nombres, parades §6.2) — pas de bruit DP ici.

export const AGGREGATE_MIN_K = 20;
export const attestationHash = (bundle) =>
  sha256(domain("HONOUR-ATTESTATION-HASH"), canonicalBytes(bundle.attestation),
    unhex(bundle.signature, 64, "signature"));
export const logLeaf = (bundle, logSalt) =>
  sha256(domain("HONOUR-LOG-LEAF"), attestationHash(bundle), logSalt);
export const newLogSalt = () => randomBytes(32);

const nodeHash = (l, r) => sha256(domain("HONOUR-MERKLE-NODE"), l, r);
// Arbre binaire, impair promu tel quel (style RFC 6962). NOTE : la couche
// transparence existante (SPEC-TRANSPARENCY.md §3.2) duplique la dernière
// feuille ; ce prototype diverge exprès pour être comparé, pas adopté tel quel.
export function merkleRoot(leaves) {
  if (leaves.length === 0) return null;
  let level = leaves.map((l) => sha256(domain("HONOUR-MERKLE-LEAF"), l));
  while (level.length > 1) {
    const next = [];
    for (let i = 0; i < level.length; i += 2) {
      next.push(i + 1 < level.length ? nodeHash(level[i], level[i + 1]) : level[i]);
    }
    level = next;
  }
  return level[0];
}
export function inclusionProof(leaves, index) {
  if (index < 0 || index >= leaves.length) throw new Error("index hors journal");
  let level = leaves.map((l) => sha256(domain("HONOUR-MERKLE-LEAF"), l));
  const siblings = [];
  let idx = index;
  while (level.length > 1) {
    const sib = idx % 2 === 0 ? idx + 1 : idx - 1;
    if (sib < level.length) siblings.push({ hash: hex(level[sib]), isRight: idx % 2 === 0 });
    const next = [];
    for (let i = 0; i < level.length; i += 2) {
      next.push(i + 1 < level.length ? nodeHash(level[i], level[i + 1]) : level[i]);
    }
    idx = Math.floor(idx / 2);
    level = next;
  }
  return siblings;
}
export function verifyInclusion(leaf, siblings, expectedRootHex) {
  let cur = sha256(domain("HONOUR-MERKLE-LEAF"), leaf);
  for (const s of siblings) {
    const sib = unhex(s.hash, 32, "sibling");
    cur = s.isRight ? nodeHash(cur, sib) : nodeHash(sib, cur);
  }
  return timingSafeEqual(cur, unhex(expectedRootHex, 32, "root"));
}

// Tête d'époque signée par le lieu : (époque, taille, racine, politique).
export function signEpochHead({ venuePrivateKey, epoch, leaves, policy }) {
  const root = merkleRoot(leaves);
  const head = {
    epoch, tree_size: leaves.length,
    root: root ? hex(root) : null, policy_hash: policyHash(policy),
  };
  const bytes = Buffer.concat([domain("HONOUR-EPOCH-HEAD"), u64be(epoch),
    u32be(leaves.length), root ?? Buffer.alloc(32), unhex(head.policy_hash, 32, "pol")]);
  return { head, signature: hex(edSign(null, bytes, venuePrivateKey)) };
}
export function verifyEpochHead({ head, signature }, venuePublicKey) {
  const bytes = Buffer.concat([domain("HONOUR-EPOCH-HEAD"), u64be(head.epoch),
    u32be(head.tree_size), head.root ? unhex(head.root, 32, "root") : Buffer.alloc(32),
    unhex(head.policy_hash, 32, "pol")]);
  return edVerify(null, bytes, venuePublicKey, unhex(signature, 64, "signature"));
}

// Agrégat publiable : compteurs par résultat de drapeau, supprimés si
// l'époque est trop petite pour ne pas désigner quelqu'un par les chiffres.
export function publishableAggregate(bundles) {
  if (bundles.length < AGGREGATE_MIN_K) {
    return { publishable: false, reason: `époque < ${AGGREGATE_MIN_K} attestations : agrégat supprimé (petits nombres)` };
  }
  const counts = {};
  for (const f of FLAGS) {
    counts[f] = Object.fromEntries(OUTCOMES.map((o) => [o, 0]));
    for (const b of bundles) counts[f][b.attestation.flags[f]]++;
  }
  return { publishable: true, epoch_attestations: bundles.length, counts };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  // Démo bout en bout, données fictives.
  const venue = venueKeyPair();
  const policy = { place: "lieu-exemple", honour: "scene", zones: ["salle"], warn_only: false };
  const epoch = epochOf(Math.floor(Date.now() / 1000));
  const challenge = newChallenge();
  const bundle = issueAttestation({
    venuePrivateKey: venue.privateKey, venuePublicKey: venue.publicKey, policy, epoch,
    flags: { "no-face": "honoured", "no-voice": "honoured", "no-identify": "honoured", "no-retain": "honoured" },
    challenge,
  });
  console.log("attestation :", JSON.stringify(bundle, null, 2));
  console.log("vérification hors-ligne :",
    verifyAttestation(bundle, { venuePublicKey: venue.publicKey, challenge, expectedPolicy: policy, currentEpoch: epoch }));
  const salt = newLogSalt();
  const leaves = [logLeaf(bundle, salt)];
  const head = signEpochHead({ venuePrivateKey: venue.privateKey, epoch, leaves, policy });
  console.log("tête d'époque signée :", head, "valide :", verifyEpochHead(head, venue.publicKey));
  console.log("inclusion :", verifyInclusion(leaves[0], inclusionProof(leaves, 0), head.head.root));
  console.log("agrégat (1 attestation) :", publishableAggregate([bundle]));
}
