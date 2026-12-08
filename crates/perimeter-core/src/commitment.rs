//! Engagements de présence salés non reliables et divulgation sélective (v0.7.0).
//!
//! Permet à une personne de prouver ultérieurement qu'un signal précis a été
//! respecté dans un lieu donné sans jamais révéler son identité ni permettre
//! la corrélation entre deux lieux ou deux époques de 15 minutes.
//!
//! ## Formule inter-langages (identique bit-à-bit à `sdk-web/src/commitment.js`)
//!
//! ```text
//! commitment = SHA-256(
//!     b"PERIMETER-COMMIT-V1\0"
//!     || salt_32_bytes
//!     || u32_be(signal_hash_hex.len()) || signal_hash_hex_bytes
//!     || u32_be(place_id.len())        || place_id_bytes
//!     || u64_be(timestamp)
//! )
//!
//! nullifier = SHA-256(
//!     b"PERIMETER-NULLIFIER-V1\0"
//!     || salt_32_bytes
//!     || u64_be(timestamp / 900)
//! )
//! ```

use crate::crypto::{ct_eq, hex_decode, hex_encode, zeroize_bytes, Sha256};
use crate::error::{Error, Result};
use crate::json::parse_json;
use std::fmt;

/// Préfixe de séparation de domaine pour le calcul de l'engagement de présence.
pub const COMMITMENT_DOMAIN: &[u8] = b"PERIMETER-COMMIT-V1\0";
/// Préfixe de séparation de domaine pour le calcul du nullifier d'époque.
pub const NULLIFIER_DOMAIN: &[u8] = b"PERIMETER-NULLIFIER-V1\0";
/// Durée d'une époque de nullifier (15 minutes = 900 secondes).
pub const COMMITMENT_EPOCH_SECS: u64 = 900;

/// Engagement public de présence (non reliant, sans secret ni biométrie).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceCommitment {
    /// Empreinte SHA-256 de l'engagement de présence (32 octets).
    pub commitment: [u8; 32],
    /// Nullifier d'époque 15 minutes permettant la détection de double-soumission
    /// dans une même fenêtre sans relier deux époques distinctes (32 octets).
    pub nullifier: [u8; 32],
    /// Numéro d'époque de 15 minutes (`timestamp / 900`).
    pub epoch_15m: u64,
}

impl PresenceCommitment {
    /// Calcule un engagement public depuis son ouverture secrète.
    pub fn from_opening(opening: &CommitmentOpening) -> Self {
        let epoch_15m = opening.timestamp / COMMITMENT_EPOCH_SECS;
        let commitment = compute_commitment(
            &opening.salt,
            &opening.signal_hash,
            &opening.place_id,
            opening.timestamp,
        );
        let nullifier = compute_nullifier(&opening.salt, epoch_15m);
        Self {
            commitment,
            nullifier,
            epoch_15m,
        }
    }

    /// Représentation hexadécimale (64 caractères minuscules) de `commitment`.
    pub fn commitment_hex(&self) -> String {
        hex_encode(&self.commitment)
    }

    /// Représentation hexadécimale (64 caractères minuscules) de `nullifier`.
    pub fn nullifier_hex(&self) -> String {
        hex_encode(&self.nullifier)
    }

    /// Sérialise l'engagement public en JSON RFC 8259 strict.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"version\":\"PERIMETER-COMMIT-V1\",\"commitment\":\"{}\",\"nullifier\":\"{}\",\"epoch_15m\":{}}}",
            self.commitment_hex(),
            self.nullifier_hex(),
            self.epoch_15m
        )
    }

    /// Parse strictement un engagement public sérialisé en JSON RFC 8259.
    pub fn from_json(input: &str) -> Result<Self> {
        let root = parse_json(input)?;
        let obj = root.as_object().ok_or_else(|| {
            Error::InvalidJson("l'engagement doit être un objet JSON".to_string())
        })?;

        let version = match obj.get("version") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("version doit être une chaîne".to_string()))?,
            None => return Err(Error::MissingField("version")),
        };
        if version != "PERIMETER-COMMIT-V1" {
            return Err(Error::UnsupportedVersion(version.to_string()));
        }

        let commitment_hex = match obj.get("commitment") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("commitment doit être une chaîne".to_string()))?,
            None => return Err(Error::MissingField("commitment")),
        };
        let nullifier_hex = match obj.get("nullifier") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("nullifier doit être une chaîne".to_string()))?,
            None => return Err(Error::MissingField("nullifier")),
        };
        let epoch_15m = match obj.get("epoch_15m") {
            Some(v) => v
                .as_u64()
                .ok_or_else(|| Error::InvalidJson("epoch_15m doit être un u64".to_string()))?,
            None => return Err(Error::MissingField("epoch_15m")),
        };

        let commitment = decode_32_hex(commitment_hex, "commitment")?;
        let nullifier = decode_32_hex(nullifier_hex, "nullifier")?;

        Ok(Self {
            commitment,
            nullifier,
            epoch_15m,
        })
    }
}

/// Ouverture secrète d'un [`PresenceCommitment`] pour la divulgation sélective.
///
/// - `salt` est zéroïsé en mémoire lors du `Drop`.
/// - `Debug` masque `salt` sous `[REDACTED]` pour prévenir toute fuite dans les journaux.
#[derive(Clone, PartialEq, Eq)]
pub struct CommitmentOpening {
    pub salt: [u8; 32],
    pub signal_hash: String,
    pub place_id: String,
    pub timestamp: u64,
}

impl CommitmentOpening {
    pub fn new(
        salt: [u8; 32],
        signal_hash: impl Into<String>,
        place_id: impl Into<String>,
        timestamp: u64,
    ) -> Self {
        Self {
            salt,
            signal_hash: signal_hash.into(),
            place_id: place_id.into(),
            timestamp,
        }
    }
}

impl fmt::Debug for CommitmentOpening {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommitmentOpening")
            .field("salt", &"[REDACTED]")
            .field("signal_hash", &self.signal_hash)
            .field("place_id", &self.place_id)
            .field("timestamp", &self.timestamp)
            .finish()
    }
}

impl Drop for CommitmentOpening {
    fn drop(&mut self) {
        zeroize_bytes(&mut self.salt);
    }
}

fn decode_32_hex(hex_str: &str, field: &str) -> Result<[u8; 32]> {
    let bytes = hex_decode(hex_str)
        .ok_or_else(|| Error::InvalidJson(format!("{field} : hexadécimal invalide")))?;
    let arr: [u8; 32] = bytes.try_into().map_err(|_| {
        Error::InvalidJson(format!(
            "{field} : exactement 32 octets (64 caractères hex) attendus"
        ))
    })?;
    Ok(arr)
}

fn compute_commitment(
    salt: &[u8; 32],
    signal_hash_hex: &str,
    place_id: &str,
    timestamp: u64,
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(COMMITMENT_DOMAIN);
    h.update(salt);
    h.update(&(signal_hash_hex.len() as u32).to_be_bytes());
    h.update(signal_hash_hex.as_bytes());
    h.update(&(place_id.len() as u32).to_be_bytes());
    h.update(place_id.as_bytes());
    h.update(&timestamp.to_be_bytes());
    h.finalize()
}

fn compute_nullifier(salt: &[u8; 32], epoch_15m: u64) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(NULLIFIER_DOMAIN);
    h.update(salt);
    h.update(&epoch_15m.to_be_bytes());
    h.finalize()
}

/// Crée un engagement de présence salé non reliant et retourne le couple
/// `(PresenceCommitment, CommitmentOpening)`.
pub fn create_presence_commitment(
    salt: [u8; 32],
    signal_hash: impl Into<String>,
    place_id: impl Into<String>,
    timestamp: u64,
) -> (PresenceCommitment, CommitmentOpening) {
    let opening = CommitmentOpening::new(salt, signal_hash, place_id, timestamp);
    let commitment = PresenceCommitment::from_opening(&opening);
    (commitment, opening)
}

/// Vérifie en temps constant (`ct_eq`) qu'une ouverture [`CommitmentOpening`]
/// correspond exactement à un [`PresenceCommitment`] (engagement, nullifier et époque).
pub fn verify_presence_commitment(
    commitment: &PresenceCommitment,
    opening: &CommitmentOpening,
) -> bool {
    let expected = PresenceCommitment::from_opening(opening);
    let commit_ok = ct_eq(&commitment.commitment, &expected.commitment);
    let nullifier_ok = ct_eq(&commitment.nullifier, &expected.nullifier);
    let epoch_ok = commitment.epoch_15m == expected.epoch_15m;
    commit_ok & nullifier_ok & epoch_ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::sha256;

    const NOW: u64 = 1_798_761_600;
    const SAMPLE_HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn commitment_matches_exact_cross_language_formula() {
        let salt = [0x11u8; 32];
        let place_id = "cafe-lexemple";
        let (commit, opening) = create_presence_commitment(salt, SAMPLE_HASH, place_id, NOW);

        // Construction manuelle octet par octet selon la formule de spécification
        let mut commit_preimage = Vec::new();
        commit_preimage.extend_from_slice(b"PERIMETER-COMMIT-V1\0");
        commit_preimage.extend_from_slice(&salt);
        commit_preimage.extend_from_slice(&(SAMPLE_HASH.len() as u32).to_be_bytes());
        commit_preimage.extend_from_slice(SAMPLE_HASH.as_bytes());
        commit_preimage.extend_from_slice(&(place_id.len() as u32).to_be_bytes());
        commit_preimage.extend_from_slice(place_id.as_bytes());
        commit_preimage.extend_from_slice(&NOW.to_be_bytes());
        assert_eq!(commit.commitment, sha256(&commit_preimage));

        let mut null_preimage = Vec::new();
        null_preimage.extend_from_slice(b"PERIMETER-NULLIFIER-V1\0");
        null_preimage.extend_from_slice(&salt);
        null_preimage.extend_from_slice(&(NOW / 900).to_be_bytes());
        assert_eq!(commit.nullifier, sha256(&null_preimage));
        assert_eq!(commit.epoch_15m, NOW / 900);

        assert!(verify_presence_commitment(&commit, &opening));
    }

    #[test]
    fn commitment_unlinkability_across_epochs_venues_and_salts() {
        let salt_a = [0x11u8; 32];
        let salt_b = [0x22u8; 32];

        // Même époque (t vs t + 100) : même nullifier, engagements distincts
        let (c_t0, _) = create_presence_commitment(salt_a, SAMPLE_HASH, "cafe-a", NOW);
        let (c_t100, _) = create_presence_commitment(salt_a, SAMPLE_HASH, "cafe-a", NOW + 100);
        assert_eq!(c_t0.epoch_15m, c_t100.epoch_15m);
        assert_eq!(c_t0.nullifier, c_t100.nullifier);
        assert_ne!(c_t0.commitment, c_t100.commitment);

        // Époques distinctes (t vs t + 900) : engagement ET nullifier distincts
        let (c_next_epoch, _) =
            create_presence_commitment(salt_a, SAMPLE_HASH, "cafe-a", NOW + 900);
        assert_eq!(c_next_epoch.epoch_15m, c_t0.epoch_15m + 1);
        assert_ne!(c_t0.commitment, c_next_epoch.commitment);
        assert_ne!(c_t0.nullifier, c_next_epoch.nullifier);

        // Lieux distincts : engagements distincts
        let (c_venue_b, _) = create_presence_commitment(salt_a, SAMPLE_HASH, "cafe-b", NOW);
        assert_ne!(c_t0.commitment, c_venue_b.commitment);

        // Sels distincts : engagement ET nullifier non reliables même au même lieu et instant
        let (c_other_salt, _) = create_presence_commitment(salt_b, SAMPLE_HASH, "cafe-a", NOW);
        assert_ne!(c_t0.commitment, c_other_salt.commitment);
        assert_ne!(c_t0.nullifier, c_other_salt.nullifier);

        // Aucune collision sur 16 époques consécutives
        let mut commitments = Vec::new();
        let mut nullifiers = Vec::new();
        for epoch in 0..16u64 {
            let (c, _) =
                create_presence_commitment(salt_a, SAMPLE_HASH, "cafe-a", NOW + epoch * 900);
            commitments.push(c.commitment);
            nullifiers.push(c.nullifier);
        }
        for i in 0..commitments.len() {
            for j in (i + 1)..commitments.len() {
                assert_ne!(commitments[i], commitments[j]);
                assert_ne!(nullifiers[i], nullifiers[j]);
            }
        }
    }

    #[test]
    fn commitment_rejects_tampering_on_every_field() {
        let salt = [0x33u8; 32];
        let (commit, opening) = create_presence_commitment(salt, SAMPLE_HASH, "clinic-nord", NOW);
        assert!(verify_presence_commitment(&commit, &opening));

        // 1. Altération du sel (1 bit)
        let mut bad_salt = opening.clone();
        bad_salt.salt[0] ^= 0x01;
        assert!(!verify_presence_commitment(&commit, &bad_salt));

        // 2. Altération de signal_hash
        let mut bad_hash = opening.clone();
        bad_hash.signal_hash =
            "baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string();
        assert!(!verify_presence_commitment(&commit, &bad_hash));

        // 3. Altération de place_id
        let mut bad_place = opening.clone();
        bad_place.place_id = "clinic-sud".to_string();
        assert!(!verify_presence_commitment(&commit, &bad_place));

        // 4. Altération d'horodatage (±1 s)
        let mut bad_ts = opening.clone();
        bad_ts.timestamp = NOW + 1;
        assert!(!verify_presence_commitment(&commit, &bad_ts));

        // 5. Altération du champ commitment (1 bit)
        let mut bad_commit = commit.clone();
        bad_commit.commitment[31] ^= 0x80;
        assert!(!verify_presence_commitment(&bad_commit, &opening));

        // 6. Altération du nullifier (1 bit)
        let mut bad_nullifier = commit.clone();
        bad_nullifier.nullifier[15] ^= 0x04;
        assert!(!verify_presence_commitment(&bad_nullifier, &opening));

        // 7. Altération d'epoch_15m
        let mut bad_epoch = commit.clone();
        bad_epoch.epoch_15m += 1;
        assert!(!verify_presence_commitment(&bad_epoch, &opening));
    }

    #[test]
    fn commitment_opening_redacts_salt_in_debug_and_zeroizes() {
        let salt = [0xABu8; 32];
        let (commit, mut opening) = create_presence_commitment(salt, SAMPLE_HASH, "gare-est", NOW);
        let dbg = format!("{opening:?}");
        assert!(dbg.contains("[REDACTED]"));
        assert!(!dbg.contains("171") && !dbg.contains("abab"));

        // Vérifie la fonction de zéroïsation directement avant le Drop
        zeroize_bytes(&mut opening.salt);
        assert_eq!(opening.salt, [0u8; 32]);
        assert!(!verify_presence_commitment(&commit, &opening));
    }

    #[test]
    fn commitment_json_round_trip_and_strict_validation() {
        let (commit, opening) =
            create_presence_commitment([0x11u8; 32], SAMPLE_HASH, "cafe-lexemple", NOW);
        let json = commit.to_json();
        let back = PresenceCommitment::from_json(&json).expect("round-trip JSON");
        assert_eq!(back, commit);
        assert!(verify_presence_commitment(&back, &opening));

        // Version inconnue et hex trop court rejetés
        assert!(PresenceCommitment::from_json(
            r#"{"version":"BAD","commitment":"aa","nullifier":"bb","epoch_15m":1}"#
        )
        .is_err());
        assert!(PresenceCommitment::from_json(
            r#"{"version":"PERIMETER-COMMIT-V1","commitment":"aa","nullifier":"bb","epoch_15m":1}"#
        )
        .is_err());
    }
}
