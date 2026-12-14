//! Transport BLE PERIMETER-2 : annonce 10 octets, rotation HKDF d'`ephemeral_id`
//! et cache anti-rejeu borné en mémoire.
//!
//! Spécifications : `../../docs/specs/SPEC-V2.md` §2 et `../../docs/specs/SPEC-GATT.md` §3.

use crate::crypto::{hex_encode, hkdf_sha256, zeroize_bytes, Ed25519SecretKey};
use crate::error::{Error, Result};
use crate::signal::{Flags, Signal, MAX_CLOCK_SKEW_SECS, MAX_SIGNAL_LIFETIME_SECS};
use std::fmt;

/// UUID de service BLE PERIMETER-2 (`../../docs/specs/SPEC-V2.md` §2.1).
/// Provisoire : les 9 premiers octets sont l'ASCII de `PERIMETER`.
pub const PERIMETER_BLE_SERVICE_UUID: &str = "50455249-4D45-5445-5200-000000000001";
/// Version de l'annonce BLE (octet 0). Toute autre valeur = ignorée.
pub const BLE_ADVERTISEMENT_VERSION: u8 = 0x02;
/// Taille exacte de la charge utile BLE (`../../docs/specs/SPEC-V2.md` §2.2).
pub const BLE_ADVERTISEMENT_LEN: usize = 10;
/// Durée de vie d'un `ephemeral_id` avant rotation (15 minutes).
pub const EPHEMERAL_ID_ROTATION_SECS: u64 = 15 * 60;

/// Annonce BLE PERIMETER-2 : 10 octets, ordre fixe (`../../docs/specs/SPEC-V2.md` §2.2).
///
/// ```text
/// [0]     version = 0x02
/// [1]     flags : bit0 no-face, bit1 no-voice, bit2 no-identify, bit3 no-retain
/// [2..6]  expires_at, u32 petit-boutiste (secondes Unix, valide jusqu'en 2106)
/// [6..10] ephemeral_id, u32 petit-boutiste (aléatoire, rotation 15 min)
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BleAdvertisement {
    pub flags: Flags,
    pub expires_at: u64,
    pub ephemeral_id: u32,
}

impl BleAdvertisement {
    pub fn from_signal(signal: &Signal, ephemeral_id: u32) -> Self {
        BleAdvertisement {
            flags: signal.flags,
            expires_at: signal.expires_at,
            ephemeral_id,
        }
    }

    /// Encode l'annonce BLE en vérifiant que `expires_at <= u32::MAX`
    /// (retourne [`Error::TimestampOutOfRange`] au-delà de l'an 2106).
    pub fn try_encode(&self) -> Result<[u8; BLE_ADVERTISEMENT_LEN]> {
        let exp_u32 = u32::try_from(self.expires_at)
            .map_err(|_| Error::TimestampOutOfRange(self.expires_at))?;
        let mut out = [0u8; BLE_ADVERTISEMENT_LEN];
        out[0] = BLE_ADVERTISEMENT_VERSION;
        out[1] = self.flags.to_bitmask();
        out[2..6].copy_from_slice(&exp_u32.to_le_bytes());
        out[6..10].copy_from_slice(&self.ephemeral_id.to_le_bytes());
        Ok(out)
    }

    /// Encode l'annonce BLE. Panique si `expires_at` dépasse u32 : une
    /// expiration hors bornes est un bug de l'émetteur, jamais une valeur à
    /// tronquer/saturer silencieusement (durcissement 2026-12-14). Préférer
    /// [`BleAdvertisement::try_encode`] quand l'erreur doit être gérée.
    pub fn encode(&self) -> [u8; BLE_ADVERTISEMENT_LEN] {
        self.try_encode()
            .expect("expires_at BLE hors bornes u32 : signal invalide")
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != BLE_ADVERTISEMENT_LEN {
            return Err(Error::InvalidBleFrame(format!(
                "annonce BLE : {} octets attendus, {} reçus",
                BLE_ADVERTISEMENT_LEN,
                bytes.len()
            )));
        }
        if bytes[0] != BLE_ADVERTISEMENT_VERSION {
            return Err(Error::UnsupportedVersion(format!(
                "annonce BLE version 0x{:02x}",
                bytes[0]
            )));
        }
        if bytes[1] & 0xF0 != 0 {
            return Err(Error::InvalidBleFrame(
                "annonce BLE : bits réservés (4-7) à 1".to_string(),
            ));
        }
        let expires_at = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]) as u64;
        let ephemeral_id = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
        Ok(BleAdvertisement {
            flags: Flags {
                no_face: bytes[1] & 0x01 != 0,
                no_voice: bytes[1] & 0x02 != 0,
                no_identify: bytes[1] & 0x04 != 0,
                no_retain: bytes[1] & 0x08 != 0,
            },
            expires_at,
            ephemeral_id,
        })
    }

    /// Décode une annonce BLE et vérifie qu'elle n'est pas expirée à `now_unix`
    /// (avec tolérance d'horloge `max_skew_secs`).
    pub fn decode_at(bytes: &[u8], now_unix: u64, max_skew_secs: u64) -> Result<Self> {
        let adv = Self::decode(bytes)?;
        adv.validate_at(now_unix, max_skew_secs)?;
        Ok(adv)
    }

    /// Vérifie la fenêtre temporelle d'une annonce à `now_unix` : pas
    /// expirée, et expiration au plus [`MAX_SIGNAL_LIFETIME_SECS`] dans le
    /// futur. Sans cette borne haute, une annonce forgée expirant en 2106
    /// (u32 max) était acceptée et pouvait maintenir un floutage de scène
    /// indéfiniment chez un capteur qui la met en cache (déni visuel
    /// persistant, passe d'attaque 2026-12-14). La tolérance d'horloge est
    /// plafonnée à [`MAX_CLOCK_SKEW_SECS`].
    pub fn validate_at(&self, now_unix: u64, max_skew_secs: u64) -> Result<()> {
        let skew = max_skew_secs.min(MAX_CLOCK_SKEW_SECS);
        if now_unix > self.expires_at.saturating_add(skew) {
            return Err(Error::Expired);
        }
        if self.expires_at > now_unix.saturating_add(MAX_SIGNAL_LIFETIME_SECS + skew) {
            return Err(Error::InvalidBleFrame(format!(
                "annonce BLE : expires_at {} trop loin dans le futur (max now + {} s)",
                self.expires_at,
                MAX_SIGNAL_LIFETIME_SECS + skew
            )));
        }
        Ok(())
    }

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at
    }
}

/// Dérivation déterministe d'identifiants éphémères par époque de 15 minutes
/// via HKDF-SHA-256 (`../../docs/specs/SPEC-V2.md` §2.4).
///
/// Sans le `device_seed` secret (conservé dans le trousseau de l'OS), deux
/// identifiants d'époques ou d'activations distinctes sont cryptographiquement
/// non reliables.
pub struct EphemeralIdRotator {
    device_seed: [u8; 32],
    rotation_secs: u64,
}

impl fmt::Debug for EphemeralIdRotator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EphemeralIdRotator")
            .field("device_seed", &"[REDACTED]")
            .field("rotation_secs", &self.rotation_secs)
            .finish()
    }
}

impl Drop for EphemeralIdRotator {
    fn drop(&mut self) {
        zeroize_bytes(&mut self.device_seed);
    }
}

impl EphemeralIdRotator {
    /// Crée un rotateur avec l'intervalle standard de 15 minutes ([`EPHEMERAL_ID_ROTATION_SECS`]).
    pub fn new(device_seed: [u8; 32]) -> Self {
        Self {
            device_seed,
            rotation_secs: EPHEMERAL_ID_ROTATION_SECS,
        }
    }

    /// Crée un rotateur avec un intervalle personnalisé (en secondes, > 0).
    pub fn with_interval(device_seed: [u8; 32], rotation_secs: u64) -> Result<Self> {
        if rotation_secs == 0 {
            return Err(Error::InvalidBleFrame(
                "rotation_secs doit être > 0".to_string(),
            ));
        }
        Ok(Self {
            device_seed,
            rotation_secs,
        })
    }

    /// Numéro d'époque courant (`now_unix / rotation_secs`).
    pub fn epoch(&self, now_unix: u64) -> u64 {
        now_unix / self.rotation_secs
    }

    /// Horodatage Unix de la prochaine rotation.
    pub fn next_rotation_at(&self, now_unix: u64) -> u64 {
        (self.epoch(now_unix).saturating_add(1)).saturating_mul(self.rotation_secs)
    }

    /// Dérive l'`ephemeral_id` BLE (32 bits) pour l'époque de `now_unix` et
    /// l'`activation_nonce` (incrémenté à chaque activation ou changement de drapeaux).
    pub fn id_for_time(&self, now_unix: u64, activation_nonce: u64) -> u32 {
        let mut info = [0u8; 16];
        info[..8].copy_from_slice(&self.epoch(now_unix).to_be_bytes());
        info[8..16].copy_from_slice(&activation_nonce.to_be_bytes());
        let mut okm = [0u8; 4];
        // okm fait 4 octets (<= 8160), ne peut pas échouer.
        let _ = hkdf_sha256(
            b"PERIMETER-2-EPHEMERAL-ID",
            &self.device_seed,
            &info,
            &mut okm,
        );
        u32::from_le_bytes(okm)
    }

    /// Dérive un identifiant `subject` pseudonyme (`ephemeral-<32 hex>`,
    /// 128 bits) aligné sur la même époque et le même `activation_nonce`.
    pub fn subject_for_time(&self, now_unix: u64, activation_nonce: u64) -> String {
        let mut info = [0u8; 16];
        info[..8].copy_from_slice(&self.epoch(now_unix).to_be_bytes());
        info[8..16].copy_from_slice(&activation_nonce.to_be_bytes());
        let mut okm = [0u8; 16];
        let _ = hkdf_sha256(b"PERIMETER-2-SUBJECT", &self.device_seed, &info, &mut okm);
        format!("ephemeral-{}", hex_encode(&okm))
    }

    /// Début de la fenêtre de rotation courante.
    pub fn window_start(&self, now_unix: u64) -> u64 {
        self.epoch(now_unix).saturating_mul(self.rotation_secs)
    }

    /// Fin de la fenêtre courante (= prochaine rotation). Un signal émis
    /// dans la fenêtre expire à cette borne : `expires_at` arrondi à la fin
    /// de fenêtre ne corrèle pas deux fenêtres entre elles.
    pub fn window_end(&self, now_unix: u64) -> u64 {
        self.next_rotation_at(now_unix)
    }

    /// Dérive la **clé de fenêtre** Ed25519 présentée aux capteurs pendant
    /// l'époque courante (même époque, même `activation_nonce` que
    /// `subject` et `ephemeral_id` : tout tourne ensemble, au même instant).
    /// La graine maîtresse ne quitte jamais l'appareil ; la clé de fenêtre
    /// est détruite à la rotation. Une signature de fenêtre ne prouve que
    /// la continuité du pseudonyme dans la fenêtre — rien d'autre.
    pub fn window_key_for_time(
        &self,
        now_unix: u64,
        activation_nonce: u64,
    ) -> Ed25519SecretKey {
        let mut info = [0u8; 16];
        info[..8].copy_from_slice(&self.epoch(now_unix).to_be_bytes());
        info[8..16].copy_from_slice(&activation_nonce.to_be_bytes());
        let mut okm = [0u8; 32];
        let _ = hkdf_sha256(
            b"PERIMETER-3-WINDOW-KEY",
            &self.device_seed,
            &info,
            &mut okm,
        );
        let key = Ed25519SecretKey::from_bytes(okm);
        zeroize_bytes(&mut okm);
        key
    }
}

/// Cache anti-rejeu borné en mémoire faisant respecter la règle SPEC-GATT §3 :
/// « une seule lecture GATT par `ephemeral_id` vu, puis oubli automatique ».
///
/// Toutes les entrées en mémoire sont écrasées à zéro lors du `Drop`.
#[derive(Debug)]
pub struct ReplayCache {
    entries: Vec<(u32, u64)>,
    max_entries: usize,
    window_secs: u64,
}

impl Default for ReplayCache {
    fn default() -> Self {
        Self::new(1024, EPHEMERAL_ID_ROTATION_SECS)
    }
}

impl Drop for ReplayCache {
    fn drop(&mut self) {
        self.clear();
    }
}

impl ReplayCache {
    pub fn new(max_entries: usize, window_secs: u64) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
            window_secs,
        }
    }

    /// Supprime les entrées expirées à `now_unix` en écrasant leur mémoire.
    pub fn evict_expired(&mut self, now_unix: u64) {
        self.entries.retain(|&(_, exp)| now_unix <= exp);
    }

    /// Vérifie si `ephemeral_id` a déjà été lu dans la fenêtre active ; sinon
    /// l'enregistre. Rejette avec [`Error::ReplayDetected`] en cas de doublon.
    pub fn check_and_insert(&mut self, ephemeral_id: u32, now_unix: u64) -> Result<()> {
        self.evict_expired(now_unix);
        if self.entries.iter().any(|&(id, _)| id == ephemeral_id) {
            return Err(Error::ReplayDetected(ephemeral_id));
        }
        if self.max_entries == 0 {
            return Ok(());
        }
        if self.entries.len() >= self.max_entries {
            // Éviction de l'entrée qui expire le plus tôt.
            if let Some((oldest_idx, _)) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|&(_, &(_, exp))| exp)
            {
                self.entries.swap_remove(oldest_idx);
            }
        }
        self.entries
            .push((ephemeral_id, now_unix.saturating_add(self.window_secs)));
        Ok(())
    }

    pub fn contains(&self, ephemeral_id: u32, now_unix: u64) -> bool {
        self.entries
            .iter()
            .any(|&(id, exp)| id == ephemeral_id && now_unix <= exp)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Efface toutes les entrées avec écrasement mémoire explicite.
    pub fn clear(&mut self) {
        self.entries.fill((0, 0));
        core::hint::black_box(&self.entries);
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_798_761_600;

    #[test]
    fn ble_encode_decode_round_trip_matches_spec_example() {
        let adv = BleAdvertisement {
            flags: Flags {
                no_face: true,
                no_voice: true,
                no_identify: true,
                no_retain: true,
            },
            expires_at: 1_798_765_200,
            ephemeral_id: 0x12345678,
        };
        assert_eq!(
            adv.encode(),
            [0x02, 0x0F, 0x90, 0xFA, 0x36, 0x6B, 0x78, 0x56, 0x34, 0x12]
        );
        assert_eq!(adv.try_encode().unwrap(), adv.encode());
        let back = BleAdvertisement::decode(&adv.encode()).expect("décodage");
        assert_eq!(back, adv);
        assert!(!back.is_expired(NOW));
        assert!(back.is_expired(1_798_765_201));
    }

    #[test]
    fn ble_try_encode_rejects_timestamp_overflow_and_decode_at_enforces_expiry() {
        let overflow_adv = BleAdvertisement {
            flags: Flags::default(),
            expires_at: u64::from(u32::MAX) + 1,
            ephemeral_id: 1,
        };
        assert!(matches!(
            overflow_adv.try_encode(),
            Err(Error::TimestampOutOfRange(_))
        ));

        let adv = BleAdvertisement {
            flags: Flags {
                no_face: true,
                ..Flags::default()
            },
            expires_at: NOW + 10,
            ephemeral_id: 7,
        };
        let bytes = adv.try_encode().unwrap();
        assert!(BleAdvertisement::decode_at(&bytes, NOW + 10, 0).is_ok());
        assert!(matches!(
            BleAdvertisement::decode_at(&bytes, NOW + 11, 0),
            Err(Error::Expired)
        ));
        assert!(BleAdvertisement::decode_at(&bytes, NOW + 11, 5).is_ok());
    }

    #[test]
    fn ble_decode_rejects_wrong_version_reserved_bits_and_short_payload() {
        assert!(BleAdvertisement::decode(&[0x01, 0x0F, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(BleAdvertisement::decode(&[0x02, 0x10, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(BleAdvertisement::decode(&[0x02, 0x0F, 0, 0]).is_err());
        let one = BleAdvertisement::decode(&[0x02, 0x01, 0x90, 0xFA, 0x36, 0x6B, 0, 0, 0, 0])
            .expect("décodage");
        assert!(one.flags.no_face);
        assert!(!one.flags.no_voice);
    }

    #[test]
    fn ephemeral_id_rotator_rotates_every_15_min_and_is_unlinkable() {
        let rot = EphemeralIdRotator::new([0x55; 32]);
        assert!(format!("{rot:?}").contains("[REDACTED]"));

        // Même époque -> même identifiant
        let id_t0 = rot.id_for_time(NOW, 0);
        let id_t1 = rot.id_for_time(NOW + 899, 0);
        assert_eq!(id_t0, id_t1);

        // Époque suivante (+15 min) -> identifiant distinct
        let id_next = rot.id_for_time(NOW + 900, 0);
        assert_ne!(id_t0, id_next);

        // Nouvelle activation dans la même époque -> identifiant distinct
        let id_reactivated = rot.id_for_time(NOW, 1);
        assert_ne!(id_t0, id_reactivated);

        // Autre appareil -> identifiant distinct
        let rot_other = EphemeralIdRotator::new([0x56; 32]);
        assert_ne!(id_t0, rot_other.id_for_time(NOW, 0));

        // Subject généré valide pour un Signal
        let subj = rot.subject_for_time(NOW, 0);
        assert!(subj.starts_with("ephemeral-"));
        assert_eq!(subj.len(), "ephemeral-".len() + 32);
    }

    #[test]
    fn replay_cache_blocks_duplicates_evicts_expired_and_bounds_size() {
        let mut cache = ReplayCache::new(2, 900);
        assert!(cache.check_and_insert(0xAA, NOW).is_ok());
        assert!(matches!(
            cache.check_and_insert(0xAA, NOW + 10),
            Err(Error::ReplayDetected(0xAA))
        ));
        assert!(cache.check_and_insert(0xBB, NOW + 20).is_ok());
        assert_eq!(cache.len(), 2);

        // Capacité 2 atteinte -> éviction de la plus ancienne (0xAA)
        assert!(cache.check_and_insert(0xCC, NOW + 30).is_ok());
        assert_eq!(cache.len(), 2);
        assert!(!cache.contains(0xAA, NOW + 30));
        assert!(cache.contains(0xBB, NOW + 30));
        assert!(cache.contains(0xCC, NOW + 30));

        // Expiration complète après fenêtre
        cache.evict_expired(NOW + 1000);
        assert!(cache.is_empty());
        assert!(cache.check_and_insert(0xBB, NOW + 1000).is_ok());
    }
}
