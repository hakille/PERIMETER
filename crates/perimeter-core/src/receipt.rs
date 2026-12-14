//! Reçus PERIMETER v1/v2, vérification locale (signée ou non) et chaîne
//! d'audit inviolable liée par hachage + arbre de Merkle SHA-256.
//!
//! Spécifications : `../../docs/specs/SPEC-V2.md` §5 et `../../docs/guides/VERIFY.md`.

use crate::crypto::{
    ct_eq, hex_decode, hex_encode, sign_ed25519_bytes, verify_ed25519_bytes,
    Ed25519PublicKey, Ed25519SecretKey, Ed25519Signature, Sha256,
};
use crate::error::{Error, Result};
use crate::json::{escape_json_str, parse_json, JsonValue};
use crate::policy::PairingMode;
use crate::signal::{check_canonical_token, Signal};
use std::fmt;

/// Reçu local v1, affiché à la personne captée :
/// « N caméra(s) vue(s), N ont respecté, 0 stockée(s) ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub cameras_seen: u32,
    pub honoured: u32,
    pub stored: u32,
}

impl Receipt {
    pub fn new(cameras_seen: u32, honoured: u32, stored: u32) -> Self {
        Receipt {
            cameras_seen,
            honoured,
            stored,
        }
    }

    /// `true` si aucune caméra n'a stocké quoi que ce soit et toutes ont respecté.
    pub fn fully_honoured(&self) -> bool {
        self.stored == 0 && self.honoured == self.cameras_seen
    }
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} caméra(s) vue(s), {} ont respecté, {} stockée(s)",
            self.cameras_seen, self.honoured, self.stored
        )
    }
}

/// Hash SHA-256 (hex) de la canonique v3 du signal, à séparation de
/// domaine : il lie le reçu au signal **effectivement présenté**
/// (`issued_at`, algorithme, clé présentée et entrées `allow` incluses),
/// pas à la canonique héritée v1. Le `subject` aléatoire ≥ 128 bits rend
/// l'oracle de confirmation par force brute impraticable ; le hash reste
/// néanmoins un enregistrement de présence à ne pas journaliser au-delà de
/// la session (limite assumée, SPEC-V2.md §5).
pub fn signal_hash(signal: &Signal) -> String {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-3-SIGNAL-HASH\0");
    h.update(&signal.canonical_v3());
    hex_encode(&h.finalize())
}

fn validate_place_id(place_id: &str) -> Result<()> {
    check_canonical_token(place_id, "place_id")
}

/// Reçu v2 (`../../docs/specs/SPEC-V2.md` §5) : compteurs, horodatage, `place_id`
/// opaque, `signal_hash` et signature optionnelle du lieu. Jamais de visage, de nom,
/// de position, d'adresse MAC ni d'`ephemeral_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptV2 {
    /// Mode de protection appliqué : toujours `"scene"` en v1 (SPEC.md §7.1).
    /// Un reçu revendiquant un mode par personne est rejeté au parse.
    pub pairing: PairingMode,
    pub cameras_seen: u32,
    pub honoured: u32,
    pub stored: u32,
    pub timestamp: u64,
    pub place_id: Option<String>,
    pub signal_hash: String,
    pub camera_signature: Option<Ed25519Signature>,
}

impl ReceiptV2 {
    pub fn new(
        cameras_seen: u32,
        honoured: u32,
        stored: u32,
        timestamp: u64,
        signal_hash: String,
    ) -> Self {
        ReceiptV2 {
            pairing: PairingMode::Scene,
            cameras_seen,
            honoured,
            stored,
            timestamp,
            place_id: None,
            signal_hash,
            camera_signature: None,
        }
    }

    pub fn fully_honoured(&self) -> bool {
        self.stored == 0 && self.cameras_seen > 0 && self.honoured == self.cameras_seen
    }

    pub fn to_json(&self) -> String {
        let place = match &self.place_id {
            Some(p) => format!("\"{}\"", escape_json_str(p)),
            None => "null".to_string(),
        };
        let sig = match &self.camera_signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"PERIMETER-2\",\"pairing\":\"{}\",\"cameras_seen\":{},\"honoured\":{},\"stored\":{},\"timestamp\":{},\"place_id\":{},\"signal_hash\":\"{}\",\"camera_signature\":{}}}",
            self.pairing.as_str(),
            self.cameras_seen,
            self.honoured,
            self.stored,
            self.timestamp,
            place,
            escape_json_str(&self.signal_hash),
            sig
        )
    }

    /// Parse strictement un reçu v2 JSON via le parser RFC 8259.
    /// Utilise `u32::try_from` pour empêcher tout débordement silencieux (`4294967296 -> 0`)
    /// sur `cameras_seen`, `honoured` et `stored`.
    pub fn from_json(input: &str) -> Result<Self> {
        let root = parse_json(input)?;
        let obj = root
            .as_object()
            .ok_or_else(|| Error::InvalidJson("le reçu doit être un objet JSON".to_string()))?;

        let version = match obj.get("version") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("version doit être une chaîne".to_string()))?
                .to_string(),
            None => return Err(Error::MissingField("version")),
        };
        if version != "PERIMETER-2" {
            return Err(Error::UnsupportedVersion(version));
        }

        // `pairing` absent = reçu ancien, lu comme "scene" (le seul mode v1).
        // Toute autre valeur — dont "person" — est rejetée : la protection
        // par personne n'existe pas en v1 et ne peut pas être revendiquée.
        let pairing = match obj.get("pairing") {
            None | Some(JsonValue::Null) => PairingMode::Scene,
            Some(v) => v
                .as_str()
                .and_then(PairingMode::from_str_v1)
                .ok_or_else(|| {
                    Error::InvalidJson(
                        "pairing doit valoir \"scene\" en v1 (pas de mode par personne)"
                            .to_string(),
                    )
                })?,
        };
        let cameras_seen = parse_required_u32(obj.get("cameras_seen"), "cameras_seen")?;
        let honoured = parse_required_u32(obj.get("honoured"), "honoured")?;
        let stored = parse_required_u32(obj.get("stored"), "stored")?;
        let timestamp = match obj.get("timestamp") {
            Some(v) => v.as_u64().ok_or_else(|| {
                Error::InvalidJson("timestamp doit être un entier positif u64".to_string())
            })?,
            None => return Err(Error::MissingField("timestamp")),
        };
        let signal_hash = match obj.get("signal_hash") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("signal_hash doit être une chaîne".to_string()))?
                .to_string(),
            None => return Err(Error::MissingField("signal_hash")),
        };
        let place_id = match obj.get("place_id") {
            None | Some(JsonValue::Null) => None,
            Some(v) => {
                let s = v.as_str().ok_or_else(|| {
                    Error::InvalidJson("place_id doit être une chaîne ou null".to_string())
                })?;
                validate_place_id(s)?;
                Some(s.to_string())
            }
        };
        let camera_signature = match obj.get("camera_signature") {
            None | Some(JsonValue::Null) => None,
            Some(v) => {
                let hex = v.as_str().ok_or_else(|| {
                    Error::InvalidJson("camera_signature doit être une chaîne ou null".to_string())
                })?;
                Some(Ed25519Signature::from_hex(hex)?)
            }
        };

        Ok(ReceiptV2 {
            pairing,
            cameras_seen,
            honoured,
            stored,
            timestamp,
            place_id,
            signal_hash,
            camera_signature,
        })
    }

    /// Canonique v3 du reçu — **la seule forme signée** depuis le
    /// durcissement 2026-12-14 : domaine `PERIMETER-3-RECEIPT\0`, champs
    /// préfixés par longueur / entiers BE, `pairing` inclus. Aucune
    /// collision par injection de séparateur dans `place_id`/`signal_hash`.
    pub fn receipt_canonical_v3(&self) -> Result<Vec<u8>> {
        if let Some(place) = &self.place_id {
            validate_place_id(place)?;
        }
        let mut out = Vec::with_capacity(128);
        out.extend_from_slice(b"PERIMETER-3-RECEIPT\0");
        out.extend_from_slice(self.pairing.as_str().as_bytes());
        out.push(0);
        out.extend_from_slice(&self.cameras_seen.to_be_bytes());
        out.extend_from_slice(&self.honoured.to_be_bytes());
        out.extend_from_slice(&self.stored.to_be_bytes());
        out.extend_from_slice(&self.timestamp.to_be_bytes());
        match &self.place_id {
            Some(place) => {
                out.push(1);
                out.extend_from_slice(&(place.len() as u32).to_be_bytes());
                out.extend_from_slice(place.as_bytes());
            }
            None => out.push(0),
        }
        out.extend_from_slice(&(self.signal_hash.len() as u32).to_be_bytes());
        out.extend_from_slice(self.signal_hash.as_bytes());
        Ok(out)
    }

    /// Chaîne canonique **héritée** du reçu : conservée pour lire les
    /// anciens vecteurs, plus jamais signée ni vérifiée.
    pub fn receipt_canonical_string(&self) -> Result<String> {
        let place = self.place_id.as_deref().unwrap_or("");
        validate_place_id(place)?;
        Ok(format!(
            "PERIMETER-2-RECEIPT|{}|{}|{}|{}|{}|{}",
            self.cameras_seen, self.honoured, self.stored, self.timestamp, place, self.signal_hash
        ))
    }

    /// Signe ce reçu avec la clé secrète Ed25519 du lieu et remplit `camera_signature`.
    pub fn sign_with_place_key(&mut self, secret: &Ed25519SecretKey) -> Result<Ed25519PublicKey> {
        let signature = sign_receipt_v2(self, secret)?;
        self.camera_signature = Some(signature);
        secret.public_key()
    }
}

fn parse_required_u32(val: Option<&JsonValue>, field: &'static str) -> Result<u32> {
    let Some(v) = val else {
        return Err(Error::MissingField(field));
    };
    v.as_u32().ok_or_else(|| {
        Error::InvalidJson(format!(
            "{field} doit être un entier positif dans 0..=u32::MAX"
        ))
    })
}

impl fmt::Display for ReceiptV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} caméra(s) vue(s), {} ont respecté, {} stockée(s)",
            self.cameras_seen, self.honoured, self.stored
        )
    }
}

/// Résultat d'une vérification de reçu (`../../docs/guides/VERIFY.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiptCheck {
    pub signal_hash_matches: bool,
    pub signal_valid_at_receipt: bool,
    pub stored_is_zero: bool,
    pub honoured_all_seen: bool,
    pub timestamp_not_in_future: bool,
    pub camera_signature_valid: Option<bool>,
}

impl ReceiptCheck {
    /// `true` si les contrôles locaux passent **et** qu'aucune signature
    /// présente n'est invalide : un reçu signé mais faux n'est jamais
    /// affiché « ok » (durcissement 2026-12-14).
    pub fn ok(&self) -> bool {
        self.signal_hash_matches
            && self.signal_valid_at_receipt
            && self.stored_is_zero
            && self.honoured_all_seen
            && self.timestamp_not_in_future
            && self.camera_signature_valid != Some(false)
    }

    /// `true` si les 5 contrôles passent **et** la signature Ed25519 du lieu est valide.
    pub fn fully_verified_with_signature(&self) -> bool {
        self.ok() && self.camera_signature_valid == Some(true)
    }
}

/// Vérifie un reçu v2 contre son signal sans tolérance d'horloge.
pub fn verify_receipt_v2(receipt: &ReceiptV2, signal: &Signal, now_unix: u64) -> ReceiptCheck {
    verify_receipt_v2_with_skew(receipt, signal, now_unix, 0)
}

/// Vérifie un reçu v2 contre son signal avec tolérance d'horloge `max_skew_secs`.
///
/// - Comparaison insensible à la casse et en temps constant de `signal_hash`.
/// - Rejette `cameras_seen == 0` (reçu vide non probant).
/// - Vérifie `issued_at <= receipt.timestamp <= expires_at` (avec `max_skew_secs`).
pub fn verify_receipt_v2_with_skew(
    receipt: &ReceiptV2,
    signal: &Signal,
    now_unix: u64,
    max_skew_secs: u64,
) -> ReceiptCheck {
    let expected_hash = hex_decode(&signal_hash(signal)).unwrap_or_default();
    let signal_hash_matches = hex_decode(&receipt.signal_hash)
        .is_some_and(|decoded| decoded.len() == 32 && ct_eq(&decoded, &expected_hash));

    ReceiptCheck {
        signal_hash_matches,
        signal_valid_at_receipt: signal.validate_at(receipt.timestamp, max_skew_secs).is_ok(),
        stored_is_zero: receipt.stored == 0,
        honoured_all_seen: receipt.cameras_seen > 0 && receipt.honoured == receipt.cameras_seen,
        timestamp_not_in_future: receipt.timestamp <= now_unix.saturating_add(max_skew_secs),
        camera_signature_valid: None,
    }
}

/// Signe un reçu v2 avec la clé Ed25519 du lieu.
pub fn sign_receipt_v2(receipt: &ReceiptV2, secret: &Ed25519SecretKey) -> Result<Ed25519Signature> {
    let message = receipt.receipt_canonical_v3()?;
    sign_ed25519_bytes(&message, secret)
}

/// Vérifie la signature Ed25519 stricte du lieu sur un reçu v2.
pub fn verify_receipt_v2_signature(
    receipt: &ReceiptV2,
    place_public_key: &Ed25519PublicKey,
) -> Result<Option<bool>> {
    let Some(signature) = &receipt.camera_signature else {
        return Ok(None);
    };
    let message = receipt.receipt_canonical_v3()?;
    let valid = verify_ed25519_bytes(&message, place_public_key, signature)?;
    Ok(Some(valid))
}

/// Vérifie un reçu v2 contre son signal **et** la signature Ed25519 du lieu.
///
/// Durcissement v0.6 : seule l'absence de la feature `ed25519` (`Ed25519NotAvailable`)
/// produit `None` pour un reçu signé. Une clé publique invalide ou un champ canonique
/// corrompu produit explicitement `Some(false)`.
pub fn verify_receipt_v2_signed(
    receipt: &ReceiptV2,
    signal: &Signal,
    place_public_key: &Ed25519PublicKey,
    now_unix: u64,
) -> ReceiptCheck {
    verify_receipt_v2_signed_with_skew(receipt, signal, place_public_key, now_unix, 0)
}

/// Variante de [`verify_receipt_v2_signed`] avec tolérance d'horloge `max_skew_secs`.
pub fn verify_receipt_v2_signed_with_skew(
    receipt: &ReceiptV2,
    signal: &Signal,
    place_public_key: &Ed25519PublicKey,
    now_unix: u64,
    max_skew_secs: u64,
) -> ReceiptCheck {
    let mut check = verify_receipt_v2_with_skew(receipt, signal, now_unix, max_skew_secs);
    check.camera_signature_valid = match verify_receipt_v2_signature(receipt, place_public_key) {
        Ok(valid) => valid,
        Err(Error::Ed25519NotAvailable) => None,
        Err(_) => Some(false),
    };
    check
}

// ---------------------------------------------------------------------------
// Chaîne d'audit liée par hachage & arbre de Merkle SHA-256 (v0.6)
// ---------------------------------------------------------------------------

/// Empreinte précédente du tout premier maillon d'une [`ReceiptChain`].
pub const GENESIS_PREV_HASH: [u8; 32] = [0u8; 32];

/// Un reçu v2 scellé dans une chaîne d'audit séquentielle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainedReceipt {
    pub seq: u64,
    pub prev_hash: [u8; 32],
    pub receipt: ReceiptV2,
    pub entry_hash: [u8; 32],
}

impl ChainedReceipt {
    /// Recalcule l'empreinte SHA-256 à séparation de domaine de ce maillon.
    pub fn compute_hash(&self) -> Result<[u8; 32]> {
        compute_chain_entry_hash(self.seq, &self.prev_hash, &self.receipt)
    }

    pub fn entry_hash_hex(&self) -> String {
        hex_encode(&self.entry_hash)
    }

    pub fn prev_hash_hex(&self) -> String {
        hex_encode(&self.prev_hash)
    }
}

fn compute_chain_entry_hash(
    seq: u64,
    prev_hash: &[u8; 32],
    receipt: &ReceiptV2,
) -> Result<[u8; 32]> {
    let canon = receipt.receipt_canonical_v3()?;
    let mut h = Sha256::new();
    h.update(b"PERIMETER-CHAIN-ENTRY\0");
    h.update(&seq.to_be_bytes());
    h.update(prev_hash);
    h.update(&(canon.len() as u32).to_be_bytes());
    h.update(&canon);
    match &receipt.camera_signature {
        Some(sig) => {
            h.update(&[1u8]);
            h.update(&sig.0);
        }
        None => h.update(&[0u8]),
    }
    Ok(h.finalize())
}

fn merkle_leaf_hash(entry_hash: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-MERKLE-LEAF\0");
    h.update(entry_hash);
    h.finalize()
}

fn merkle_node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-MERKLE-NODE\0");
    h.update(left);
    h.update(right);
    h.finalize()
}

/// Preuve d'inclusion binaire SHA-256 dans une [`ReceiptChain`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerkleProof {
    pub leaf_index: usize,
    pub leaf_hash: [u8; 32],
    /// Liste des nœuds frères `(hash, is_right)` de bas en haut.
    pub siblings: Vec<([u8; 32], bool)>,
}

impl MerkleProof {
    /// Vérifie que cette preuve mène exactement à `expected_root`.
    pub fn verify(&self, expected_root: &[u8; 32]) -> bool {
        let mut current = self.leaf_hash;
        for &(sibling, is_right) in &self.siblings {
            current = if is_right {
                merkle_node_hash(&current, &sibling)
            } else {
                merkle_node_hash(&sibling, &current)
            };
        }
        ct_eq(&current, expected_root)
    }
}

/// Chaîne de reçus d'audit d'une session / d'un lieu, liée par hachage
/// (détection de suppression, réordonnancement ou modification) et dotée
/// d'un arbre de Merkle SHA-256 permettant des preuves d'inclusion compactes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiptChain {
    entries: Vec<ChainedReceipt>,
}

impl ReceiptChain {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Construit une chaîne à partir de maillons existants (utile pour la
    /// vérification ou les tests d'altération).
    pub fn from_entries(entries: Vec<ChainedReceipt>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[ChainedReceipt] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Ajoute un reçu v2 à la chaîne en exigeant la monotonie des horodatages.
    pub fn push(&mut self, receipt: ReceiptV2) -> Result<&ChainedReceipt> {
        if let Some(last) = self.entries.last() {
            if receipt.timestamp < last.receipt.timestamp {
                return Err(Error::ChainIntegrityError(format!(
                    "horodatage non monotone : {} < {}",
                    receipt.timestamp, last.receipt.timestamp
                )));
            }
        }
        let seq = self.entries.len() as u64;
        let prev_hash = self
            .entries
            .last()
            .map(|e| e.entry_hash)
            .unwrap_or(GENESIS_PREV_HASH);
        let entry_hash = compute_chain_entry_hash(seq, &prev_hash, &receipt)?;
        self.entries.push(ChainedReceipt {
            seq,
            prev_hash,
            receipt,
            entry_hash,
        });
        Ok(self.entries.last().expect("maillon juste inséré"))
    }

    /// Vérifie intégralement tous les maillons : séquences, liaisons `prev_hash`,
    /// monotonie des horodatages et empreintes SHA-256.
    pub fn verify_chain(&self) -> Result<()> {
        let mut expected_prev = GENESIS_PREV_HASH;
        let mut prev_ts: Option<u64> = None;
        for (idx, entry) in self.entries.iter().enumerate() {
            if entry.seq != idx as u64 {
                return Err(Error::ChainIntegrityError(format!(
                    "séquence incohérente à l'index {idx} : reçu {}",
                    entry.seq
                )));
            }
            if !ct_eq(&entry.prev_hash, &expected_prev) {
                return Err(Error::ChainIntegrityError(format!(
                    "prev_hash rompu au maillon {idx}"
                )));
            }
            if let Some(ts) = prev_ts {
                if entry.receipt.timestamp < ts {
                    return Err(Error::ChainIntegrityError(format!(
                        "horodatage décroissant au maillon {idx}"
                    )));
                }
            }
            let recomputed = entry.compute_hash()?;
            if !ct_eq(&entry.entry_hash, &recomputed) {
                return Err(Error::ChainIntegrityError(format!(
                    "entry_hash falsifié au maillon {idx}"
                )));
            }
            expected_prev = entry.entry_hash;
            prev_ts = Some(entry.receipt.timestamp);
        }
        Ok(())
    }

    /// Calcule la racine Merkle SHA-256 de la chaîne (`None` si vide).
    pub fn merkle_root(&self) -> Option<[u8; 32]> {
        if self.entries.is_empty() {
            return None;
        }
        let mut level: Vec<[u8; 32]> = self
            .entries
            .iter()
            .map(|e| merkle_leaf_hash(&e.entry_hash))
            .collect();
        while level.len() > 1 {
            let mut next = Vec::with_capacity(level.len().div_ceil(2));
            let mut i = 0;
            while i < level.len() {
                let left = level[i];
                let right = if i + 1 < level.len() {
                    level[i + 1]
                } else {
                    left
                };
                next.push(merkle_node_hash(&left, &right));
                i += 2;
            }
            level = next;
        }
        Some(level[0])
    }

    /// Génère une preuve d'inclusion Merkle pour l'entrée `index`.
    pub fn merkle_proof(&self, index: usize) -> Option<MerkleProof> {
        if index >= self.entries.len() {
            return None;
        }
        let mut level: Vec<[u8; 32]> = self
            .entries
            .iter()
            .map(|e| merkle_leaf_hash(&e.entry_hash))
            .collect();
        let leaf_hash = level[index];
        let mut idx = index;
        let mut siblings = Vec::new();

        while level.len() > 1 {
            if idx.is_multiple_of(2) {
                let right = if idx + 1 < level.len() {
                    level[idx + 1]
                } else {
                    level[idx]
                };
                siblings.push((right, true));
            } else {
                siblings.push((level[idx - 1], false));
            }
            let mut next = Vec::with_capacity(level.len().div_ceil(2));
            let mut i = 0;
            while i < level.len() {
                let left = level[i];
                let right = if i + 1 < level.len() {
                    level[i + 1]
                } else {
                    left
                };
                next.push(merkle_node_hash(&left, &right));
                i += 2;
            }
            level = next;
            idx /= 2;
        }

        Some(MerkleProof {
            leaf_index: index,
            leaf_hash,
            siblings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::{AllowEntry, Flags};

    const NOW: u64 = 1_798_761_600;

    fn sample_signal() -> Signal {
        let mut s = Signal::new(
            "ephemeral-abc123",
            Flags {
                no_face: true,
                no_voice: true,
                no_identify: true,
                no_retain: true,
            },
            NOW + 3600,
        );
        s.allow.push(AllowEntry {
            scope: "doctor".to_string(),
            until: NOW + 3600,
            place_key_hash: None,
        });
        s
    }

    #[test]
    fn receipt_v1_fully_honoured() {
        let r = Receipt::new(2, 2, 0);
        assert!(r.fully_honoured());
        assert_eq!(
            r.to_string(),
            "2 caméra(s) vue(s), 2 ont respecté, 0 stockée(s)"
        );
        assert!(!Receipt::new(2, 1, 1).fully_honoured());
    }

    #[test]
    fn receipt_v2_rejects_u32_wraparound_and_pipe_in_place_id() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        // 4294967296 == 2^32 : ne doit JAMAIS devenir 0 !
        let wrapped = format!(
            r#"{{"version":"PERIMETER-2","cameras_seen":1,"honoured":1,"stored":4294967296,"timestamp":{NOW},"place_id":null,"signal_hash":"{hash}","camera_signature":null}}"#
        );
        assert!(ReceiptV2::from_json(&wrapped).is_err());

        let mut bad_place = ReceiptV2::new(1, 1, 0, NOW, hash);
        bad_place.place_id = Some("cafe|fake".to_string());
        assert!(matches!(
            bad_place.receipt_canonical_string(),
            Err(Error::InvalidCanonicalField(_))
        ));
    }

    #[test]
    fn receipt_v2_verify_checks_case_insensitive_hash_cameras_seen_and_issued_at() {
        let mut s = sample_signal();
        s.issued_at = Some(NOW);
        let hash_upper = signal_hash(&s).to_uppercase();
        let receipt = ReceiptV2::new(2, 2, 0, NOW, hash_upper);
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(check.ok());
        assert!(check.signal_hash_matches);

        // cameras_seen == 0 -> rejeté
        let zero = ReceiptV2::new(0, 0, 0, NOW, signal_hash(&s));
        assert!(!verify_receipt_v2(&zero, &s, NOW).honoured_all_seen);

        // timestamp < issued_at -> rejeté
        let early = ReceiptV2::new(1, 1, 0, NOW - 10, signal_hash(&s));
        assert!(!verify_receipt_v2(&early, &s, NOW).signal_valid_at_receipt);
        // Avec skew >= 10 -> accepté
        assert!(verify_receipt_v2_with_skew(&early, &s, NOW, 10).ok());
    }

    #[test]
    fn receipt_v2_verify_matches_hash_and_rejects_tamper() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        let receipt = ReceiptV2::new(2, 2, 0, NOW, hash.clone());
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(check.ok());
        assert!(check.signal_hash_matches);
        assert!(check.signal_valid_at_receipt);

        let mut other = sample_signal();
        other.subject = "ephemeral-autre".to_string();
        let check2 = verify_receipt_v2(&receipt, &other, NOW);
        assert!(!check2.ok());
        assert!(!check2.signal_hash_matches);

        let stored = ReceiptV2::new(2, 2, 1, NOW, hash.clone());
        assert!(!verify_receipt_v2(&stored, &s, NOW).ok());
        assert!(!verify_receipt_v2(&stored, &s, NOW).stored_is_zero);

        let future = ReceiptV2::new(2, 2, 0, NOW + 3600, hash.clone());
        assert!(!verify_receipt_v2(&future, &s, NOW).timestamp_not_in_future);

        let late = ReceiptV2::new(2, 2, 0, NOW + 7200, hash);
        assert!(!verify_receipt_v2(&late, &s, NOW + 7200).signal_valid_at_receipt);
    }

    #[test]
    fn receipt_v2_json_round_trip_and_canonical_no_face_data() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        assert_eq!(hash.len(), 64);
        let mut r = ReceiptV2::new(2, 2, 0, NOW, hash.clone());
        r.place_id = Some("cafe-lexemple".to_string());
        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu");
        assert_eq!(back, r);
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-1"}"#).is_err());
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-2"}"#).is_err());

        let canon = r.receipt_canonical_string().unwrap();
        assert!(canon.starts_with("PERIMETER-2-RECEIPT|2|2|0|"));
        assert!(canon.contains("cafe-lexemple"));
        assert!(canon.contains(&hash));
        assert!(!canon.contains("ephemeral"));
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn place_signed_receipt_round_trip_tamper_and_bad_pubkey() {
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let public_key = secret.public_key().expect("clé publique du lieu");
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let returned_key = r.sign_with_place_key(&secret).expect("signature du lieu");
        assert_eq!(returned_key, public_key);

        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu signé");
        assert_eq!(back, r);

        let check = verify_receipt_v2_signed(&back, &s, &public_key, NOW);
        assert!(check.ok());
        assert_eq!(check.camera_signature_valid, Some(true));
        assert!(check.fully_verified_with_signature());

        let mut tampered = back.clone();
        tampered.stored = 1;
        let check2 = verify_receipt_v2_signed(&tampered, &s, &public_key, NOW);
        assert_eq!(check2.camera_signature_valid, Some(false));
        assert!(!check2.fully_verified_with_signature());

        let other_key = Ed25519SecretKey::from_bytes([10u8; 32])
            .public_key()
            .unwrap();
        let check3 = verify_receipt_v2_signed(&back, &s, &other_key, NOW);
        assert_eq!(check3.camera_signature_valid, Some(false));

        // Clé publique invalide (non-point sur Ed25519) -> Some(false), jamais None !
        let invalid_point = Ed25519PublicKey([
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0x7f,
        ]);
        let check_bad_pk = verify_receipt_v2_signed(&back, &s, &invalid_point, NOW);
        assert_eq!(check_bad_pk.camera_signature_valid, Some(false));

        let unsigned = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        let check4 = verify_receipt_v2_signed(&unsigned, &s, &public_key, NOW);
        assert_eq!(check4.camera_signature_valid, None);
        assert!(check4.ok());
        assert!(!check4.fully_verified_with_signature());
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn place_sign_refuses_honestly_without_ed25519() {
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        assert!(matches!(
            r.sign_with_place_key(&secret),
            Err(Error::Ed25519NotAvailable)
        ));
        r.camera_signature = Some(Ed25519Signature::from_hex(&"cc".repeat(64)).unwrap());
        let public_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let check = verify_receipt_v2_signed(&r, &s, &public_key, NOW);
        assert_eq!(check.camera_signature_valid, None);
    }

    #[test]
    fn receipt_chain_merkle_proofs_and_tamper_detection() {
        let s = sample_signal();
        let h = signal_hash(&s);
        let mut chain = ReceiptChain::new();
        assert!(chain.merkle_root().is_none());

        for i in 0..5u64 {
            let mut r = ReceiptV2::new(2, 2, 0, NOW + i * 60, h.clone());
            r.place_id = Some(format!("salle-{i}"));
            chain.push(r).unwrap();
        }
        assert!(chain.verify_chain().is_ok());

        let root = chain.merkle_root().unwrap();
        for idx in 0..chain.len() {
            let proof = chain.merkle_proof(idx).unwrap();
            assert!(proof.verify(&root));
            let mut bad_root = root;
            bad_root[0] ^= 0x80;
            assert!(!proof.verify(&bad_root));
        }

        // Altération d'un reçu intermédiaire -> verify_chain échoue !
        let mut entries = chain.entries().to_vec();
        entries[2].receipt.stored = 1;
        let tampered = ReceiptChain::from_entries(entries);
        assert!(matches!(
            tampered.verify_chain(),
            Err(Error::ChainIntegrityError(_))
        ));
    }
}
