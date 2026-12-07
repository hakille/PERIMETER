//! PERIMETER-1 — cœur de référence.
//!
//! Zéro dépendance externe. Tout est local : aucune donnée n'est
//! envoyée, aucun visage n'est uploadé, l'appariement est éphémère.
//!
//! Contenu :
//! - [`Signal`] : parse / validation d'un signal JSON PERIMETER-1.
//! - Signature / vérification HMAC-SHA-256 (SHA-256 implémenté ici).
//!   En v0.1 la clé est un secret d'appareil. La signature Ed25519
//!   via EUDI Wallet est prévue en v0.2 (voir SPEC.md §6).
//! - v0.2 (SPEC-V2.md) : format BLE exact ([`BleAdvertisement`]),
//!   interface Ed25519 ([`Ed25519PublicKey`], [`Ed25519Signature`],
//!   chaîne canonique v2) et reçu v2 ([`ReceiptV2`]).
//! - v0.3 : Ed25519 **réel** derrière le feature flag `ed25519`
//!   (`ed25519-dalek` 2.x, pur Rust). Sans le flag, la crate
//!   reste zéro-dépendance et `sign_ed25519` / `verify_ed25519`
//!   refusent explicitement avec [`Error::Ed25519NotAvailable`]
//!   — jamais de fausse signature. Avec le flag, les mêmes
//!   fonctions signent et vérifient vraiment (voir §4.5 SPEC-V2).
//!   Vérification de reçu : [`verify_receipt_v2`].
//! - v0.4 : reçus signés par le lieu (clé Ed25519 du lieu,
//!   [`ReceiptV2::sign_with_place_key`], vérification signée
//!   [`verify_receipt_v2_signed`]), lecture GATT du signal
//!   complet ([`encode_gatt_signal`] / [`decode_gatt_signal`],
//!   voir SPEC-GATT.md), interface UniFFI (`perimeter.udl`).
//! - v0.5 : échange complet simulé de bout en bout
//!   (`tests/e2e_exchange.rs`, CLI `perimeter exchange`) :
//!   signal → annonce BLE → lecture GATT → floutage → reçu
//!   (signé par le lieu avec le flag) → vérification.
//!   Aucune radio : le transport est simulé, jamais testé
//!   entre deux appareils réels.
//! - [`blur_region`] / [`honour`] : floutage de référence.
//! - [`Receipt`] : reçu local (« 2 caméras vues, 2 ont respecté, 0 stocké »).

use std::fmt;

// ---------------------------------------------------------------------------
// Erreurs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidJson(String),
    MissingField(&'static str),
    UnsupportedVersion(String),
    Expired,
    BadSignature,
    InvalidSubject,
    InvalidFlag(String),
    /// Ed25519 demandé mais non disponible dans cette build :
    /// la vraie cryptographie Ed25519 n'est pas implémentée ici
    /// (voir SPEC-V2.md §4.5 — dépendance `ed25519-dalek` à venir,
    /// feature flag `ed25519`). Ne jamais contourner ce refus en
    /// fabriquant une fausse signature.
    Ed25519NotAvailable,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidJson(m) => write!(f, "JSON invalide : {m}"),
            Error::MissingField(name) => write!(f, "champ manquant : {name}"),
            Error::UnsupportedVersion(v) => write!(f, "version non supportée : {v}"),
            Error::Expired => write!(f, "signal expiré"),
            Error::BadSignature => write!(f, "signature invalide"),
            Error::InvalidSubject => write!(f, "subject invalide (vide ou > 128 caractères)"),
            Error::InvalidFlag(m) => write!(f, "drapeau invalide : {m}"),
            Error::Ed25519NotAvailable => write!(
                f,
                "Ed25519 non disponible dans cette build : la cryptographie Ed25519 n'est pas implémentée ici (voir SPEC-V2.md §4.5 — dépendance ed25519-dalek à venir, feature flag ed25519)"
            ),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------------------
// Signal
// ---------------------------------------------------------------------------

/// Les 4 drapeaux PERIMETER-1. Tous à `false` = « aucun refus ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flags {
    pub no_face: bool,
    pub no_voice: bool,
    pub no_identify: bool,
    pub no_retain: bool,
}

impl Flags {
    /// `true` si au moins un refus est demandé.
    pub fn any(&self) -> bool {
        self.no_face || self.no_voice || self.no_identify || self.no_retain
    }
    /// `true` si le signal ne demande rien (inutile, mais valide).
    pub fn none(&self) -> bool {
        !self.any()
    }
}

/// Une exception explicite : un lieu / un usage autorisé, avec fin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowEntry {
    /// Ex. `"doctor"`, `"school-camera"`, `"gym"`.
    pub scope: String,
    /// Horodatage Unix (secondes) après lequel l'autorisation expire.
    pub until: u64,
}

/// Un signal PERIMETER-1.
///
/// `subject` est un identifiant **éphémère et pseudonyme**
/// (ex. `"ephemeral-abc123"`), jamais un nom, jamais une photo,
/// jamais une empreinte faciale. Il change à chaque session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    pub version: String,
    pub subject: String,
    pub flags: Flags,
    pub allow: Vec<AllowEntry>,
    /// Horodatage Unix (secondes) d'expiration du signal.
    pub expires_at: u64,
    pub issued_at: Option<u64>,
    /// Signature hexadécimale HMAC-SHA-256, optionnelle en v0.1.
    pub signature: Option<String>,
    /// v0.2 (SPEC-V2.md §4.2) : algorithme de signature,
    /// `"ed25519"` ou `"hmac-sha256"`. `None` = `"hmac-sha256"`
    /// (compatibilité v0.1).
    pub sig_alg: Option<String>,
    /// v0.2 : clé publique Ed25519, hex 64 car. (32 octets),
    /// présente si `sig_alg` vaut `"ed25519"`.
    pub public_key: Option<String>,
    /// v0.2 : signature Ed25519, hex 128 car. (64 octets).
    pub signature_v2: Option<String>,
}

impl Signal {
    pub fn new(subject: impl Into<String>, flags: Flags, expires_at: u64) -> Self {
        Signal {
            version: "PERIMETER-1".to_string(),
            subject: subject.into(),
            flags,
            allow: Vec::new(),
            expires_at,
            issued_at: None,
            signature: None,
            sig_alg: None,
            public_key: None,
            signature_v2: None,
        }
    }

    /// Vérifie la cohérence du signal (sans vérifier la signature).
    pub fn validate(&self, now_unix: u64) -> Result<()> {
        if self.version != "PERIMETER-1" {
            return Err(Error::UnsupportedVersion(self.version.clone()));
        }
        if self.subject.is_empty() || self.subject.len() > 128 {
            return Err(Error::InvalidSubject);
        }
        if self.subject.chars().any(|c| c.is_whitespace()) {
            return Err(Error::InvalidSubject);
        }
        if now_unix > self.expires_at {
            return Err(Error::Expired);
        }
        for a in &self.allow {
            if a.scope.is_empty() {
                return Err(Error::InvalidFlag("allow.scope vide".to_string()));
            }
        }
        // v0.2 : si Ed25519 est annoncé, la clé et la signature
        // doivent avoir le bon format (32 / 64 octets en hex).
        if let Some(alg) = &self.sig_alg {
            if alg != "ed25519" && alg != "hmac-sha256" {
                return Err(Error::InvalidFlag(format!("sig_alg inconnu : {alg}")));
            }
            if alg == "ed25519" {
                match &self.public_key {
                    Some(k) => {
                        Ed25519PublicKey::from_hex(k).map_err(|e| e)?;
                    }
                    None => {
                        return Err(Error::MissingField("public_key"));
                    }
                }
                match &self.signature_v2 {
                    Some(s) => {
                        Ed25519Signature::from_hex(s).map_err(|e| e)?;
                    }
                    None => {
                        return Err(Error::MissingField("signature_v2"));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at
    }

    /// `true` si `scope` est explicitement autorisé et non expiré.
    /// Une autorisation ne lève jamais `no-retain` pour un tiers :
    /// elle ne vaut que pour le lieu / l'usage nommé.
    pub fn allows(&self, scope: &str, now_unix: u64) -> bool {
        self.allow
            .iter()
            .any(|a| a.scope == scope && now_unix <= a.until && now_unix <= self.expires_at)
    }

    /// Chaîne canonique signée : champs triés, séparés par `|`.
    /// C'est elle — et seulement elle — qui est signée.
    pub fn canonical_string(&self) -> String {
        let mut allow: Vec<String> = self
            .allow
            .iter()
            .map(|a| format!("{}:{}", a.scope, a.until))
            .collect();
        allow.sort();
        format!(
            "PERIMETER-1|{}|{}|{}|{}|{}|{}|{}",
            self.subject,
            self.flags.no_face as u8,
            self.flags.no_voice as u8,
            self.flags.no_identify as u8,
            self.flags.no_retain as u8,
            self.expires_at,
            allow.join(",")
        )
    }

    /// Signe le signal avec une clé secrète (HMAC-SHA-256, hex).
    pub fn sign(&mut self, key: &[u8]) {
        let mac = hmac_sha256(key, self.canonical_string().as_bytes());
        self.signature = Some(hex_encode(&mac));
    }

    /// Vérifie la signature. `false` si aucune signature n'est présente.
    pub fn verify(&self, key: &[u8]) -> bool {
        match &self.signature {
            Some(sig) => {
                let expected = hex_encode(&hmac_sha256(key, self.canonical_string().as_bytes()));
                // Comparaison en temps constant (simple, sans dépendance).
                sig.len() == expected.len()
                    && sig
                        .as_bytes()
                        .iter()
                        .zip(expected.as_bytes().iter())
                        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                        == 0
            }
            None => false,
        }
    }

    /// Sérialise en JSON PERIMETER-1 (format de `from_json`).
    pub fn to_json(&self) -> String {
        let allow: Vec<String> = self
            .allow
            .iter()
            .map(|a| format!("{{\"scope\":\"{}\",\"until\":{}}}", escape_json(&a.scope), a.until))
            .collect();
        let issued = match self.issued_at {
            Some(t) => t.to_string(),
            None => "null".to_string(),
        };
        let sig = match &self.signature {
            Some(s) => format!("\"{}\"", escape_json(s)),
            None => "null".to_string(),
        };
        let opt_json = |v: &Option<String>| match v {
            Some(s) => format!("\"{}\"", escape_json(s)),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"{}\",\"subject\":\"{}\",\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"allow\":[{}],\"expires_at\":{},\"issued_at\":{},\"signature\":{},\"sig_alg\":{},\"public_key\":{},\"signature_v2\":{}}}",
            escape_json(&self.version),
            escape_json(&self.subject),
            self.flags.no_face,
            self.flags.no_voice,
            self.flags.no_identify,
            self.flags.no_retain,
            allow.join(","),
            self.expires_at,
            issued,
            sig,
            opt_json(&self.sig_alg),
            opt_json(&self.public_key),
            opt_json(&self.signature_v2)
        )
    }

    /// Chaîne canonique v2 (SPEC-V2.md §4.2) : c'est elle — et
    /// seulement elle — qui est signée en Ed25519. Le préfixe
    /// `PERIMETER-2` et la clé publique en suffixe font qu'une
    /// signature v2 n'est jamais valable comme signature v0.1.
    pub fn ed25519_canonical_string(&self, public_key: &Ed25519PublicKey) -> String {
        let mut allow: Vec<String> = self
            .allow
            .iter()
            .map(|a| format!("{}:{}", a.scope, a.until))
            .collect();
        allow.sort();
        format!(
            "PERIMETER-2|{}|{}|{}|{}|{}|{}|{}|{}",
            self.subject,
            self.flags.no_face as u8,
            self.flags.no_voice as u8,
            self.flags.no_identify as u8,
            self.flags.no_retain as u8,
            self.expires_at,
            allow.join(","),
            public_key.to_hex()
        )
    }

    /// Parse un JSON PERIMETER-1. Tolère l'ordre des champs et les
    /// champs inconnus (ignorés). Exige `version` et `subject`.
    pub fn from_json(input: &str) -> Result<Self> {
        let version = get_str_field(input, "version")
            .ok_or(Error::MissingField("version"))?;
        if version != "PERIMETER-1" {
            return Err(Error::UnsupportedVersion(version));
        }
        let subject = get_str_field(input, "subject").ok_or(Error::MissingField("subject"))?;
        let flags = Flags {
            no_face: get_bool_field(input, "no-face").unwrap_or(false),
            no_voice: get_bool_field(input, "no-voice").unwrap_or(false),
            no_identify: get_bool_field(input, "no-identify").unwrap_or(false),
            no_retain: get_bool_field(input, "no-retain").unwrap_or(false),
        };
        let expires_at = get_u64_field(input, "expires_at").ok_or(Error::MissingField("expires_at"))?;
        let issued_at = get_u64_field(input, "issued_at");
        let signature = get_str_field(input, "signature");
        let sig_alg = get_str_field(input, "sig_alg");
        let public_key = get_str_field(input, "public_key");
        let signature_v2 = get_str_field(input, "signature_v2");
        let allow = parse_allow(input)?;
        Ok(Signal {
            version,
            subject,
            flags,
            allow,
            expires_at,
            issued_at,
            signature,
            sig_alg,
            public_key,
            signature_v2,
        })
    }
}

// ---------------------------------------------------------------------------
// PERIMETER-2 : BLE, Ed25519 (format), reçu v2
// ---------------------------------------------------------------------------

/// UUID de service BLE PERIMETER-2 (SPEC-V2.md §2.1).
/// Provisoire : les 9 premiers octets sont l'ASCII de `PERIMETER`.
/// Non attribué par le Bluetooth SIG — à valider avant standardisation.
pub const PERIMETER_BLE_SERVICE_UUID: &str = "50455249-4D45-5445-5200-000000000001";
/// Version de l'annonce BLE (octet 0). Toute autre valeur = ignorée.
pub const BLE_ADVERTISEMENT_VERSION: u8 = 0x02;
/// Taille exacte de la charge utile BLE (SPEC-V2.md §2.2).
pub const BLE_ADVERTISEMENT_LEN: usize = 10;
/// Durée de vie d'un `ephemeral_id` avant rotation (15 minutes).
pub const EPHEMERAL_ID_ROTATION_SECS: u64 = 15 * 60;
/// Durée de vie maximale d'une clé Ed25519 (30 jours).
pub const ED25519_KEY_LIFETIME_SECS: u64 = 30 * 24 * 3600;

/// Annonce BLE PERIMETER-2 : 10 octets, ordre fixe (SPEC-V2.md §2.2).
///
/// ```text
/// [0]    version = 0x02
/// [1]    flags : bit0 no-face, bit1 no-voice, bit2 no-identify, bit3 no-retain
/// [2..6] expires_at, u32 petit-boutiste (secondes Unix)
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

    pub fn encode(&self) -> [u8; BLE_ADVERTISEMENT_LEN] {
        let mut out = [0u8; BLE_ADVERTISEMENT_LEN];
        out[0] = BLE_ADVERTISEMENT_VERSION;
        out[1] = (self.flags.no_face as u8)
            | ((self.flags.no_voice as u8) << 1)
            | ((self.flags.no_identify as u8) << 2)
            | ((self.flags.no_retain as u8) << 3);
        out[2..6].copy_from_slice(&(self.expires_at as u32).to_le_bytes());
        out[6..10].copy_from_slice(&self.ephemeral_id.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != BLE_ADVERTISEMENT_LEN {
            return Err(Error::InvalidJson(format!(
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
            return Err(Error::InvalidFlag(
                "annonce BLE : bits réservés (4-7) à 1".to_string(),
            ));
        }
        let expires_at =
            u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]) as u64;
        let ephemeral_id =
            u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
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

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at
    }
}

/// Clé publique Ed25519 : 32 octets, format réel et validé.
/// Ne contient aucune identité : une clé tournante (§4.3 SPEC-V2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ed25519PublicKey(pub [u8; 32]);

impl Ed25519PublicKey {
    pub fn from_hex(hex: &str) -> Result<Self> {
        let bytes = hex_decode(hex).ok_or_else(|| {
            Error::InvalidFlag("public_key Ed25519 : hex invalide".to_string())
        })?;
        if bytes.len() != 32 {
            return Err(Error::InvalidFlag(format!(
                "public_key Ed25519 : 32 octets attendus, {} reçus",
                bytes.len()
            )));
        }
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        Ok(Ed25519PublicKey(out))
    }

    pub fn to_hex(&self) -> String {
        hex_encode(&self.0)
    }
}

/// Signature Ed25519 : 64 octets, format réel et validé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ed25519Signature(pub [u8; 64]);

impl Ed25519Signature {
    pub fn from_hex(hex: &str) -> Result<Self> {
        let bytes = hex_decode(hex).ok_or_else(|| {
            Error::InvalidFlag("signature Ed25519 : hex invalide".to_string())
        })?;
        if bytes.len() != 64 {
            return Err(Error::InvalidFlag(format!(
                "signature Ed25519 : 64 octets attendus, {} reçus",
                bytes.len()
            )));
        }
        let mut out = [0u8; 64];
        out.copy_from_slice(&bytes);
        Ok(Ed25519Signature(out))
    }

    pub fn to_hex(&self) -> String {
        hex_encode(&self.0)
    }
}

fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    let hex = hex.trim();
    if hex.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    let bytes = hex.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
        i += 2;
    }
    Some(out)
}

/// Clé secrète Ed25519 : 32 octets (graine).
///
/// La clé privée ne quitte jamais l'appareil : sur un vrai
/// appareil, ces 32 octets viennent du générateur aléatoire de
/// l'OS (Keychain / Keystore) et vivent dans le trousseau —
/// jamais dans un fichier, jamais dans le cloud, jamais dans
/// un reçu. Ici, `from_bytes` prend la graine telle quelle ;
/// la génération aléatoire appartient au code de l'app, pas à
/// cette crate. Ne jamais mettre une vraie clé secrète dans un
/// test, un log ou un reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ed25519SecretKey(pub [u8; 32]);

impl Ed25519SecretKey {
    /// Construit la clé secrète depuis 32 octets (graine).
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Ed25519SecretKey(bytes)
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.0
    }

    /// Clé publique dérivée de cette clé secrète.
    /// Sans le feature `ed25519`, refuse explicitement.
    pub fn public_key(&self) -> Result<Ed25519PublicKey> {
        #[cfg(feature = "ed25519")]
        {
            let signing = ed25519_dalek::SigningKey::from_bytes(&self.0);
            Ok(Ed25519PublicKey(signing.verifying_key().to_bytes()))
        }
        #[cfg(not(feature = "ed25519"))]
        {
            Err(Error::Ed25519NotAvailable)
        }
    }
}

/// Signe un signal en Ed25519 (v0.3, SPEC-V2.md §4.5).
///
/// Avec le feature flag `ed25519` : signature **réelle**
/// (`ed25519-dalek` 2.x) de la chaîne canonique v2 du signal.
/// La clé publique est dérivée de `secret` et doit correspondre
/// à celle annoncée dans le signal.
///
/// Sans le flag : refuse toujours avec
/// [`Error::Ed25519NotAvailable`], pour ne jamais produire une
/// fausse signature.
pub fn sign_ed25519(
    signal: &Signal,
    secret: &Ed25519SecretKey,
) -> Result<Ed25519Signature> {
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::Signer;
        let public_key = secret.public_key()?;
        let signing = ed25519_dalek::SigningKey::from_bytes(&secret.0);
        let message = signal.ed25519_canonical_string(&public_key);
        Ok(Ed25519Signature(signing.sign(message.as_bytes()).to_bytes()))
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (signal, secret);
        Err(Error::Ed25519NotAvailable)
    }
}

/// Vérifie une signature Ed25519 (v0.3, SPEC-V2.md §4.5).
///
/// Avec le feature flag `ed25519` : vérification **réelle**
/// avec la clé publique annoncée, sur la chaîne canonique v2.
/// Rend `Ok(true)` si la signature est valide, `Ok(false)` si
/// elle ne correspond pas (signal modifié, mauvaise clé).
///
/// Sans le flag : refuse toujours avec
/// [`Error::Ed25519NotAvailable`] : on ne vérifie jamais une
/// signature comme valide sans vraie cryptographie.
pub fn verify_ed25519(
    signal: &Signal,
    public_key: &Ed25519PublicKey,
    signature: &Ed25519Signature,
) -> Result<bool> {
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::{Signature, Verifier, VerifyingKey};
        let verifying = VerifyingKey::from_bytes(&public_key.0)
            .map_err(|_| Error::InvalidFlag("public_key Ed25519 invalide".to_string()))?;
        let sig = Signature::from_bytes(&signature.0);
        let message = signal.ed25519_canonical_string(public_key);
        Ok(verifying.verify(message.as_bytes(), &sig).is_ok())
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (signal, public_key, signature);
        Err(Error::Ed25519NotAvailable)
    }
}

impl Signal {
    /// Signe ce signal en Ed25519 et remplit `sig_alg`,
    /// `public_key` et `signature_v2` (v0.3).
    pub fn sign_ed25519_with(&mut self, secret: &Ed25519SecretKey) -> Result<()> {
        let public_key = secret.public_key()?;
        let signature = sign_ed25519(self, secret)?;
        self.sig_alg = Some("ed25519".to_string());
        self.public_key = Some(public_key.to_hex());
        self.signature_v2 = Some(signature.to_hex());
        Ok(())
    }

    /// Vérifie la signature Ed25519 annoncée par ce signal
    /// (champs `public_key` / `signature_v2`). `Ok(false)` si
    /// le signal n'annonce pas Ed25519 ou si les champs sont
    /// absents / mal formés ; `Err(Ed25519NotAvailable)` sans
    /// le feature `ed25519`.
    pub fn verify_ed25519_signal(&self) -> Result<bool> {
        if self.sig_alg.as_deref() != Some("ed25519") {
            return Ok(false);
        }
        let (Some(pk), Some(sig)) = (&self.public_key, &self.signature_v2) else {
            return Ok(false);
        };
        let Ok(public_key) = Ed25519PublicKey::from_hex(pk) else {
            return Ok(false);
        };
        let Ok(signature) = Ed25519Signature::from_hex(sig) else {
            return Ok(false);
        };
        verify_ed25519(self, &public_key, &signature)
    }
}

/// Rotation des clés Ed25519 (SPEC-V2.md §4.3) : une clé vit 30
/// jours maximum ; l'ancienne est conservée 7 jours pour
/// vérification seulement, puis effacée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRotation {
    /// Horodatage Unix (secondes) de création de la clé courante.
    pub created_at: u64,
}

impl KeyRotation {
    pub fn new(created_at: u64) -> Self {
        KeyRotation { created_at }
    }
    /// `true` si la clé doit être tournée (30 jours écoulés).
    pub fn needs_rotation(&self, now_unix: u64) -> bool {
        now_unix.saturating_sub(self.created_at) >= ED25519_KEY_LIFETIME_SECS
    }
    /// `true` si l'ancienne clé peut encore servir à vérifier
    /// (7 jours après rotation), `false` après : elle est effacée.
    pub fn old_key_still_verifiable(&self, rotated_at: u64, now_unix: u64) -> bool {
        now_unix.saturating_sub(rotated_at) <= 7 * 24 * 3600
    }
}

/// Hash SHA-256 (hex) de la chaîne canonique d'un signal : il prouve
/// *quel* signal a été respecté, sans révéler le signal. Utilisé
/// par le reçu v2 (`signal_hash`). Ne contient ni visage, ni nom.
pub fn signal_hash(signal: &Signal) -> String {
    hex_encode(&sha256(signal.canonical_string().as_bytes()))
}

/// Reçu v2 (SPEC-V2.md §5) : comme le reçu v1, plus horodatage,
/// `place_id` opaque, hash du signal et signature optionnelle de
/// la caméra. Jamais de visage, de nom, de position, d'adresse MAC
/// ni d'`ephemeral_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptV2 {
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
        self.stored == 0 && self.honoured == self.cameras_seen
    }

    pub fn to_json(&self) -> String {
        let place = match &self.place_id {
            Some(p) => format!("\"{}\"", escape_json(p)),
            None => "null".to_string(),
        };
        let sig = match &self.camera_signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"PERIMETER-2\",\"cameras_seen\":{},\"honoured\":{},\"stored\":{},\"timestamp\":{},\"place_id\":{},\"signal_hash\":\"{}\",\"camera_signature\":{}}}",
            self.cameras_seen,
            self.honoured,
            self.stored,
            self.timestamp,
            place,
            escape_json(&self.signal_hash),
            sig
        )
    }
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

impl ReceiptV2 {
    /// Parse un JSON de reçu v2 (format de `to_json`).
    /// Tolère les champs inconnus ; exige `version`,
    /// `cameras_seen`, `honoured`, `stored`, `timestamp` et
    /// `signal_hash`. `camera_signature` est optionnelle.
    pub fn from_json(input: &str) -> Result<Self> {
        let version = get_str_field(input, "version").ok_or(Error::MissingField("version"))?;
        if version != "PERIMETER-2" {
            return Err(Error::UnsupportedVersion(version));
        }
        let cameras_seen = get_u64_field(input, "cameras_seen")
            .ok_or(Error::MissingField("cameras_seen"))? as u32;
        let honoured = get_u64_field(input, "honoured")
            .ok_or(Error::MissingField("honoured"))? as u32;
        let stored = get_u64_field(input, "stored")
            .ok_or(Error::MissingField("stored"))? as u32;
        let timestamp = get_u64_field(input, "timestamp")
            .ok_or(Error::MissingField("timestamp"))?;
        let signal_hash = get_str_field(input, "signal_hash")
            .ok_or(Error::MissingField("signal_hash"))?;
        let place_id = get_str_field(input, "place_id");
        let camera_signature = match get_str_field(input, "camera_signature") {
            Some(hex) => Some(Ed25519Signature::from_hex(&hex)?),
            None => None,
        };
        Ok(ReceiptV2 {
            cameras_seen,
            honoured,
            stored,
            timestamp,
            place_id,
            signal_hash,
            camera_signature,
        })
    }
}

/// Résultat d'une vérification de reçu (v0.3, voir VERIFY.md).
/// Chaque champ est un contrôle indépendant : un reçu peut être
/// cohérent sur le hash mais invalide parce qu'il a stocké des
/// images, par exemple. `ok()` n'est vrai que si tout passe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiptCheck {
    /// Le `signal_hash` du reçu égale le hash du signal fourni.
    pub signal_hash_matches: bool,
    /// Le signal était valide (non expiré, champs corrects) au
    /// moment du reçu.
    pub signal_valid_at_receipt: bool,
    /// `stored == 0` : rien n'a été retenu.
    pub stored_is_zero: bool,
    /// `honoured == cameras_seen` : toutes les caméras vues ont
    /// respecté le signal.
    pub honoured_all_seen: bool,
    /// Le reçu n'est pas daté dans le futur.
    pub timestamp_not_in_future: bool,
    /// Signature Ed25519 du lieu (`camera_signature`), v0.4 :
    /// - `None` = reçu non signé, ou clé publique du lieu non
    ///   fournie, ou cryptographie Ed25519 non disponible dans
    ///   cette build — la signature n'a pas été vérifiée.
    /// - `Some(true)` = signature valide avec la clé du lieu.
    /// - `Some(false)` = signature présente mais invalide
    ///   (reçu modifié après signature, ou mauvaise clé de lieu).
    pub camera_signature_valid: Option<bool>,
}

impl ReceiptCheck {
    /// `true` si tous les contrôles passent.
    pub fn ok(&self) -> bool {
        self.signal_hash_matches
            && self.signal_valid_at_receipt
            && self.stored_is_zero
            && self.honoured_all_seen
            && self.timestamp_not_in_future
    }

    /// `true` si les 5 contrôles passent **et** la signature
    /// Ed25519 du lieu a été vérifiée avec sa clé publique
    /// (`camera_signature_valid == Some(true)`). C'est le
    /// verdict le plus fort de PERIMETER : il prouve que le
    /// reçu vient bien du lieu qui publie cette clé — pas
    /// qu'une caméra n'a pas menti (voir VERIFY.md).
    pub fn fully_verified_with_signature(&self) -> bool {
        self.ok() && self.camera_signature_valid == Some(true)
    }
}

/// Vérifie un reçu v2 contre le signal qu'il prétend respecter
/// (v0.3, voir VERIFY.md). Tout est local : aucun envoi.
///
/// Ce que ça prouve : le reçu parle bien de *ce* signal (hash),
/// le signal était valide à ce moment-là, et le reçu affirme
/// que rien n'a été stocké et que toutes les caméras vues ont
/// respecté. Ce que ça ne prouve PAS : qu'une caméra n'a pas
/// menti dans son reçu, ni qu'aucune autre caméra (non vue)
/// n'a enregistré — un reçu est une affirmation vérifiable,
/// pas une preuve physique. La signature Ed25519 du lieu
/// (`camera_signature`) n'est pas vérifiée ici :
/// `camera_signature_valid` vaut `None`. Pour la vérifier, il
/// faut la clé publique du lieu — voir
/// [`verify_receipt_v2_signed`] (v0.4).
pub fn verify_receipt_v2(
    receipt: &ReceiptV2,
    signal: &Signal,
    now_unix: u64,
) -> ReceiptCheck {
    ReceiptCheck {
        signal_hash_matches: receipt.signal_hash == signal_hash(signal),
        signal_valid_at_receipt: signal.validate(receipt.timestamp).is_ok(),
        stored_is_zero: receipt.stored == 0,
        honoured_all_seen: receipt.honoured == receipt.cameras_seen,
        timestamp_not_in_future: receipt.timestamp <= now_unix,
        camera_signature_valid: None,
    }
}


// ---------------------------------------------------------------------------
// v0.4 : reçus signés par le lieu + lecture GATT (SPEC-GATT.md)
// ---------------------------------------------------------------------------

impl ReceiptV2 {
    /// Chaîne canonique signée par le lieu (v0.4, SPEC-V2.md §5.1) :
    /// c'est elle — et seulement elle — qui est signée par la clé
    /// Ed25519 du lieu. Elle ne contient aucune donnée faciale :
    /// compteurs, horodatage, `place_id` opaque et hash du signal.
    /// Le `signal_hash` prouve *quel* signal a été respecté sans
    /// révéler le signal ; l'`ephemeral_id` n'y figure jamais.
    pub fn receipt_canonical_string(&self) -> String {
        format!(
            "PERIMETER-2-RECEIPT|{}|{}|{}|{}|{}|{}",
            self.cameras_seen,
            self.honoured,
            self.stored,
            self.timestamp,
            self.place_id.as_deref().unwrap_or(""),
            self.signal_hash
        )
    }

    /// Signe ce reçu avec la clé secrète Ed25519 du lieu et remplit
    /// `camera_signature` (v0.4). Rend la clé publique du lieu, à
    /// publier sur la page du lieu et dans son
    /// `.well-known/perimeter` (voir PLACE.md §4).
    ///
    /// Avec le feature flag `ed25519` : signature **réelle**.
    /// Sans le flag : refuse avec [`Error::Ed25519NotAvailable`]
    /// — jamais de fausse signature de lieu.
    pub fn sign_with_place_key(
        &mut self,
        secret: &Ed25519SecretKey,
    ) -> Result<Ed25519PublicKey> {
        let signature = sign_receipt_v2(self, secret)?;
        self.camera_signature = Some(signature);
        secret.public_key()
    }
}

/// Signe un reçu v2 avec la clé Ed25519 du lieu (v0.4).
///
/// Avec le feature flag `ed25519` : signature **réelle**
/// (`ed25519-dalek` 2.x) de la chaîne canonique du reçu
/// ([`ReceiptV2::receipt_canonical_string`]).
///
/// Sans le flag : refuse toujours avec
/// [`Error::Ed25519NotAvailable`].
pub fn sign_receipt_v2(
    receipt: &ReceiptV2,
    secret: &Ed25519SecretKey,
) -> Result<Ed25519Signature> {
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::Signer;
        let signing = ed25519_dalek::SigningKey::from_bytes(&secret.0);
        let message = receipt.receipt_canonical_string();
        Ok(Ed25519Signature(signing.sign(message.as_bytes()).to_bytes()))
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (receipt, secret);
        Err(Error::Ed25519NotAvailable)
    }
}

/// Vérifie la signature Ed25519 du lieu sur un reçu v2 (v0.4).
///
/// Rend `Ok(None)` si le reçu n'est pas signé (rien à vérifier),
/// `Ok(Some(true))` si la signature est valide avec la clé
/// publique du lieu, `Ok(Some(false))` si la signature est
/// présente mais ne correspond pas (reçu modifié après signature,
/// mauvaise clé de lieu).
///
/// Sans le feature flag `ed25519` : refuse avec
/// [`Error::Ed25519NotAvailable`] — on ne déclare jamais une
/// signature valide sans vraie cryptographie.
pub fn verify_receipt_v2_signature(
    receipt: &ReceiptV2,
    place_public_key: &Ed25519PublicKey,
) -> Result<Option<bool>> {
    let Some(signature) = &receipt.camera_signature else {
        return Ok(None);
    };
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::{Signature, Verifier, VerifyingKey};
        let verifying = VerifyingKey::from_bytes(&place_public_key.0)
            .map_err(|_| Error::InvalidFlag("clé publique du lieu Ed25519 invalide".to_string()))?;
        let sig = Signature::from_bytes(&signature.0);
        let message = receipt.receipt_canonical_string();
        Ok(Some(verifying.verify(message.as_bytes(), &sig).is_ok()))
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (place_public_key, signature);
        Err(Error::Ed25519NotAvailable)
    }
}

/// Vérifie un reçu v2 contre son signal **et** la signature
/// Ed25519 du lieu (v0.4, voir VERIFY.md). C'est la vérification
/// complète : les 5 contrôles de [`verify_receipt_v2`], plus
/// `camera_signature_valid` :
/// - `Some(true)` : le reçu vient bien du lieu qui publie
///   cette clé publique (reçu non modifié après signature).
/// - `Some(false)` : signature présente mais invalide.
/// - `None` : reçu non signé, ou cryptographie Ed25519 non
///   disponible dans cette build — la signature n'a pas pu
///   être vérifiée (elle n'est pas déclarée invalide pour
///   autant).
///
/// Même limite que la vérification non signée : un reçu signé
/// prouve son origine, pas qu'une caméra n'a pas menti.
pub fn verify_receipt_v2_signed(
    receipt: &ReceiptV2,
    signal: &Signal,
    place_public_key: &Ed25519PublicKey,
    now_unix: u64,
) -> ReceiptCheck {
    let mut check = verify_receipt_v2(receipt, signal, now_unix);
    check.camera_signature_valid = match verify_receipt_v2_signature(receipt, place_public_key) {
        Ok(valid) => valid,
        Err(_) => None,
    };
    check
}

// ---------------------------------------------------------------------------
// v0.4 : lecture GATT du signal complet (SPEC-GATT.md)
// ---------------------------------------------------------------------------

/// UUID de la caractéristique GATT « signal complet » (SPEC-GATT.md §2).
/// Même préfixe que l'UUID de service, suffixe `...0002`.
pub const PERIMETER_GATT_SIGNAL_CHAR_UUID: &str = "50455249-4D45-5445-5200-000000000002";
/// UUID de la caractéristique GATT « reçu » (SPEC-GATT.md §2).
/// Même préfixe que l'UUID de service, suffixe `...0003`.
pub const PERIMETER_GATT_RECEIPT_CHAR_UUID: &str = "50455249-4D45-5445-5200-000000000003";
/// Taille maximale d'une charge GATT (signal ou reçu), en octets :
/// 2 octets de longueur + JSON. Un signal PERIMETER-2 complet
/// tient largement dedans ; au-delà, la charge est rejetée.
pub const GATT_MAX_PAYLOAD_BYTES: usize = 512;
/// Durée maximale d'une session GATT (connexion + lectures),
/// en secondes : au-delà, la caméra se déconnecte (SPEC-GATT.md §3).
pub const GATT_SESSION_TIMEOUT_SECS: u64 = 5;

/// Encode un signal JSON en charge GATT (v0.4, SPEC-GATT.md §2.2) :
/// 2 octets de longueur (u16 petit-boutiste) + JSON UTF-8.
/// Rejette un JSON vide ou de plus de `GATT_MAX_PAYLOAD_BYTES`
/// octets au total.
pub fn encode_gatt_signal(signal_json: &str) -> Result<Vec<u8>> {
    encode_gatt_payload(signal_json)
}

/// Décode une charge GATT en signal PERIMETER (v0.4) : vérifie
/// la longueur annoncée, l'UTF-8, puis parse et valide le JSON
/// comme un signal (`Signal::from_json`). Rejette une charge
/// tronquée, trop longue, ou un JSON qui n'est pas un signal.
pub fn decode_gatt_signal(bytes: &[u8]) -> Result<Signal> {
    let json = decode_gatt_payload(bytes)?;
    Signal::from_json(&json)
}

/// Encode un reçu JSON en charge GATT (v0.4, SPEC-GATT.md §2.2) :
/// même format que le signal (longueur u16 LE + JSON UTF-8).
pub fn encode_gatt_receipt(receipt_json: &str) -> Result<Vec<u8>> {
    encode_gatt_payload(receipt_json)
}

/// Décode une charge GATT en reçu v2 (v0.4) : vérifie la longueur
/// annoncée, l'UTF-8, puis parse le JSON comme un reçu
/// (`ReceiptV2::from_json`).
pub fn decode_gatt_receipt(bytes: &[u8]) -> Result<ReceiptV2> {
    let json = decode_gatt_payload(bytes)?;
    ReceiptV2::from_json(&json)
}

fn encode_gatt_payload(json: &str) -> Result<Vec<u8>> {
    let bytes = json.as_bytes();
    if bytes.is_empty() {
        return Err(Error::InvalidJson("charge GATT vide".to_string()));
    }
    if bytes.len() + 2 > GATT_MAX_PAYLOAD_BYTES {
        return Err(Error::InvalidJson(format!(
            "charge GATT trop longue : {} octets, maximum {}",
            bytes.len() + 2,
            GATT_MAX_PAYLOAD_BYTES
        )));
    }
    let mut out = Vec::with_capacity(bytes.len() + 2);
    out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(out)
}

fn decode_gatt_payload(bytes: &[u8]) -> Result<String> {
    if bytes.len() < 2 {
        return Err(Error::InvalidJson(
            "charge GATT trop courte : 2 octets de longueur attendus".to_string(),
        ));
    }
    let declared = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    if declared + 2 > GATT_MAX_PAYLOAD_BYTES {
        return Err(Error::InvalidJson(format!(
            "charge GATT annoncée trop longue : {} octets, maximum {}",
            declared + 2,
            GATT_MAX_PAYLOAD_BYTES
        )));
    }
    if bytes.len() != declared + 2 {
        return Err(Error::InvalidJson(format!(
            "charge GATT tronquée : {} octets annoncés, {} reçus",
            declared,
            bytes.len().saturating_sub(2)
        )));
    }
    String::from_utf8(bytes[2..].to_vec())
        .map_err(|_| Error::InvalidJson("charge GATT : JSON non UTF-8".to_string()))
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Cherche `"name":"valeur"` (avec espaces éventuels) et rend `valeur`.
/// Rend `None` si le champ est `null` ou absent.
fn get_str_field(input: &str, name: &str) -> Option<String> {
    let key = format!("\"{name}\"");
    let mut rest = input;
    while let Some(pos) = rest.find(&key) {
        let after = &rest[pos + key.len()..];
        let after = after.trim_start();
        if !after.starts_with(':') {
            rest = &rest[pos + key.len()..];
            continue;
        }
        let after = after[1..].trim_start();
        if after.starts_with("null") {
            return None;
        }
        if !after.starts_with('"') {
            return None;
        }
        let mut out = String::new();
        let mut chars = after[1..].chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(n) = chars.next() {
                        out.push(match n {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            other => other,
                        });
                    }
                }
                '"' => return Some(out),
                other => out.push(other),
            }
        }
        return None;
    }
    None
}

fn get_bool_field(input: &str, name: &str) -> Option<bool> {
    let key = format!("\"{name}\"");
    let pos = input.find(&key)?;
    let after = input[pos + key.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    if after.starts_with("true") {
        Some(true)
    } else if after.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn get_u64_field(input: &str, name: &str) -> Option<u64> {
    let key = format!("\"{name}\"");
    let pos = input.find(&key)?;
    let after = input[pos + key.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    if after.starts_with("null") {
        return None;
    }
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

fn parse_allow(input: &str) -> Result<Vec<AllowEntry>> {
    let mut out = Vec::new();
    // On ne parse que le tableau "allow" : on découpe à partir de sa clé.
    let key = "\"allow\"";
    let Some(pos) = input.find(key) else {
        return Ok(out);
    };
    let after = &input[pos + key.len()..];
    let Some(start) = after.find('[') else {
        return Ok(out);
    };
    let Some(end) = after[start..].find(']') else {
        return Err(Error::InvalidJson("tableau allow non fermé".to_string()));
    };
    let body = &after[start + 1..start + end];
    // Chaque entrée est {"scope":"…","until":…} — on les repère par "scope".
    let mut rest = body;
    while let Some(p) = rest.find("\"scope\"") {
        let chunk = &rest[p..];
        let scope = get_str_field(chunk, "scope")
            .ok_or_else(|| Error::InvalidJson("allow.scope manquant".to_string()))?;
        let until = get_u64_field(chunk, "until")
            .ok_or_else(|| Error::InvalidJson("allow.until manquant".to_string()))?;
        out.push(AllowEntry { scope, until });
        // Avancer après cette entrée.
        let next = chunk.find('}').map(|i| i + 1).unwrap_or(chunk.len());
        rest = &chunk[next..];
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// SHA-256 (implémentation standard, sans dépendance) + HMAC
// ---------------------------------------------------------------------------

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 d'un message. Vecteur de test : sha256("") =
/// e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.
pub fn sha256(message: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (message.len() as u64) * 8;
    let mut padded = message.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha256(key);
        k[..32].copy_from_slice(&hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = k[i] ^ 0x36;
        opad[i] = k[i] ^ 0x5c;
    }
    let mut inner = ipad.to_vec();
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);
    let mut outer = opad.to_vec();
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ---------------------------------------------------------------------------
// Floutage de référence
// ---------------------------------------------------------------------------

/// Rectangle en pixels : (x, y) = coin haut-gauche, w/h = taille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// Régions à flouter pour un signal donné, à partir des régions de
/// visages détectées localement par la caméra.
/// - signal expiré ou sans `no-face` : aucune région (rien à flouter).
/// - sinon : toutes les régions de visages de la personne émettrice.
///
/// La détection elle-même n'est PAS dans cette crate : c'est le
/// travail de la caméra. Cette fonction ne fait que décider
/// *quoi* flouter, jamais *qui* c'est.
pub fn honour(signal: &Signal, now_unix: u64, face_regions: &[Rect]) -> Vec<Rect> {
    if signal.is_expired(now_unix) {
        return Vec::new();
    }
    if !signal.flags.no_face {
        return Vec::new();
    }
    face_regions.to_vec()
}

/// Box blur (rayon 3) appliqué uniquement dans `regions` d'une image
/// en niveaux de gris (`width` × `height`, 1 octet par pixel).
/// Le reste de l'image est inchangé. Fonction de référence :
/// un vrai produit utilisera le flou du GPU / de la caméra.
pub fn blur_region(image: &[u8], width: usize, height: usize, regions: &[Rect]) -> Vec<u8> {
    let mut out = image.to_vec();
    if image.len() != width * height {
        return out;
    }
    const R: isize = 3;
    for region in regions {
        let x0 = region.x.min(width);
        let y0 = region.y.min(height);
        let x1 = (region.x + region.w).min(width);
        let y1 = (region.y + region.h).min(height);
        for y in y0..y1 {
            for x in x0..x1 {
                let mut sum: u32 = 0;
                let mut count: u32 = 0;
                for dy in -R..=R {
                    for dx in -R..=R {
                        let nx = x as isize + dx;
                        let ny = y as isize + dy;
                        if nx >= 0 && ny >= 0 && (nx as usize) < width && (ny as usize) < height {
                            sum += image[ny as usize * width + nx as usize] as u32;
                            count += 1;
                        }
                    }
                }
                out[y * width + x] = (sum / count.max(1)) as u8;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Reçu
// ---------------------------------------------------------------------------

/// Reçu local, affiché à la personne captée :
/// « N caméras vues, N ont respecté, 0 stocké ».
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
    /// `true` si aucune caméra n'a stocké quoi que ce soit.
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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_798_761_600; // 2027-01-01 environ.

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
        });
        s
    }

    #[test]
    fn sha256_empty_matches_known_vector() {
        assert_eq!(
            hex_encode(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_abc_matches_known_vector() {
        assert_eq!(
            hex_encode(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn json_round_trip() {
        let s = sample_signal();
        let json = s.to_json();
        let back = Signal::from_json(&json).expect("parse du JSON généré");
        assert_eq!(back, s);
    }

    #[test]
    fn json_parse_rejects_wrong_version() {
        let json = r#"{"version":"PERIMETER-2","subject":"x","flags":{"no-face":true},"allow":[],"expires_at":1798761600}"#;
        assert!(matches!(
            Signal::from_json(json),
            Err(Error::UnsupportedVersion(_))
        ));
    }

    #[test]
    fn json_parse_requires_subject_and_expiry() {
        assert!(Signal::from_json(r#"{"version":"PERIMETER-1"}"#).is_err());
        assert!(Signal::from_json(r#"{"version":"PERIMETER-1","subject":"x"}"#).is_err());
    }

    #[test]
    fn validate_accepts_fresh_and_rejects_expired() {
        let s = sample_signal();
        assert!(s.validate(NOW).is_ok());
        assert!(matches!(s.validate(NOW + 7200), Err(Error::Expired)));
    }

    #[test]
    fn validate_rejects_blank_subject() {
        let s = Signal::new("", Flags::default(), NOW + 100);
        assert!(matches!(s.validate(NOW), Err(Error::InvalidSubject)));
    }

    #[test]
    fn sign_and_verify_round_trip_and_tamper() {
        let mut s = sample_signal();
        s.sign(b"cle-secrete-appareil");
        assert!(s.verify(b"cle-secrete-appareil"));
        assert!(!s.verify(b"mauvaise-cle"));
        let mut tampered = s.clone();
        tampered.flags.no_face = false;
        assert!(!tampered.verify(b"cle-secrete-appareil"));
    }

    #[test]
    fn allow_scopes_work_and_expire() {
        let s = sample_signal();
        assert!(s.allows("doctor", NOW));
        assert!(!s.allows("gym", NOW));
        assert!(!s.allows("doctor", NOW + 7200));
    }

    #[test]
    fn honour_returns_faces_only_when_no_face_and_fresh() {
        let s = sample_signal();
        let faces = [Rect {
            x: 1,
            y: 1,
            w: 2,
            h: 2,
        }];
        assert_eq!(honour(&s, NOW, &faces), faces.to_vec());
        assert!(honour(&s, NOW + 7200, &faces).is_empty());
        let mut plain = Signal::new("ephemeral-x", Flags::default(), NOW + 100);
        plain.flags.no_face = false;
        assert!(honour(&plain, NOW, &faces).is_empty());
    }

    #[test]
    fn blur_changes_region_and_leaves_rest_alone() {
        // Image 6x6 : damier fort contraste, pour que le flou change les pixels.
        let mut img = vec![0u8; 36];
        for y in 0..6 {
            for x in 0..6 {
                img[y * 6 + x] = if (x + y) % 2 == 0 { 0 } else { 255 };
            }
        }
        let out = blur_region(
            &img,
            6,
            6,
            &[Rect {
                x: 0,
                y: 0,
                w: 3,
                h: 3,
            }],
        );
        // Au moins un pixel de la région a changé.
        assert!(out[0..9].iter().zip(img[0..9].iter()).any(|(a, b)| a != b));
        // Hors région : inchangé.
        assert_eq!(out[5], img[5]);
        assert_eq!(out[35], img[35]);
    }

    #[test]
    fn blur_with_no_regions_is_identity() {
        let img = vec![10u8, 20, 30, 40];
        assert_eq!(blur_region(&img, 2, 2, &[]), img);
    }

    #[test]
    fn receipt_fully_honoured() {
        let r = Receipt::new(2, 2, 0);
        assert!(r.fully_honoured());
        assert_eq!(r.to_string(), "2 caméra(s) vue(s), 2 ont respecté, 0 stockée(s)");
        assert!(!Receipt::new(2, 1, 1).fully_honoured());
    }

    // --- v0.2 : BLE, Ed25519 (format), reçu v2 ---

    #[test]
    fn ble_encode_decode_round_trip_matches_spec_example() {
        // Exemple SPEC-V2.md §2.2 : 02 0F 90 FA 36 6B 78 56 34 12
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
        let back = BleAdvertisement::decode(&adv.encode()).expect("décodage");
        assert_eq!(back, adv);
        assert!(!back.is_expired(NOW));
        assert!(back.is_expired(1_798_765_201));
    }

    #[test]
    fn ble_decode_rejects_wrong_version_reserved_bits_and_short_payload() {
        assert!(BleAdvertisement::decode(&[0x01, 0x0F, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(BleAdvertisement::decode(&[0x02, 0x10, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(BleAdvertisement::decode(&[0x02, 0x0F, 0, 0]).is_err());
        // Un seul drapeau : masque 0x01 = no-face seul.
        let one = BleAdvertisement::decode(&[0x02, 0x01, 0x90, 0xFA, 0x36, 0x6B, 0, 0, 0, 0])
            .expect("décodage");
        assert!(one.flags.no_face);
        assert!(!one.flags.no_voice);
    }

    #[test]
    fn ble_from_signal_uses_signal_flags_and_expiry() {
        let s = sample_signal();
        let adv = BleAdvertisement::from_signal(&s, 42);
        assert_eq!(adv.flags, s.flags);
        assert_eq!(adv.expires_at, s.expires_at);
        assert_eq!(adv.ephemeral_id, 42);
        assert_eq!(PERIMETER_BLE_SERVICE_UUID, "50455249-4D45-5445-5200-000000000001");
    }

    #[test]
    fn ed25519_format_validation_accepts_good_lengths_and_rejects_bad() {
        let key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).expect("clé 32 octets");
        assert_eq!(key.to_hex(), "aa".repeat(32));
        assert!(Ed25519PublicKey::from_hex(&"aa".repeat(31)).is_err());
        assert!(Ed25519PublicKey::from_hex("zz").is_err());
        let sig = Ed25519Signature::from_hex(&"bb".repeat(64)).expect("sig 64 octets");
        assert_eq!(sig.to_hex(), "bb".repeat(64));
        assert!(Ed25519Signature::from_hex(&"bb".repeat(63)).is_err());
    }

    #[test]
    fn ed25519_canonical_string_differs_from_v1_and_includes_key() {
        let s = sample_signal();
        let key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let canon = s.ed25519_canonical_string(&key);
        assert!(canon.starts_with("PERIMETER-2|"));
        assert!(canon.ends_with(&"aa".repeat(32)));
        assert_ne!(canon, s.canonical_string());
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn ed25519_sign_and_verify_refuse_honestly() {
        // Ligne rouge SPEC-V2 §4.5 : jamais de fausse signature.
        // Sans le feature flag, on refuse — même avec une vraie clé.
        let s = sample_signal();
        let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
        let key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let sig = Ed25519Signature::from_hex(&"bb".repeat(64)).unwrap();
        assert!(matches!(
            sign_ed25519(&s, &secret),
            Err(Error::Ed25519NotAvailable)
        ));
        assert!(matches!(
            verify_ed25519(&s, &key, &sig),
            Err(Error::Ed25519NotAvailable)
        ));
        assert!(matches!(
            secret.public_key(),
            Err(Error::Ed25519NotAvailable)
        ));
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn ed25519_sign_verify_round_trip_and_tamper() {
        // Graine fixe : le test est déterministe (pas de RNG).
        let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
        let public_key = secret.public_key().expect("clé publique");
        // Même graine -> même clé publique ; autre graine -> autre clé.
        assert_eq!(
            Ed25519SecretKey::from_bytes([7u8; 32])
                .public_key()
                .unwrap(),
            public_key
        );
        assert_ne!(
            Ed25519SecretKey::from_bytes([8u8; 32])
                .public_key()
                .unwrap(),
            public_key
        );
        let s = sample_signal();
        let sig = sign_ed25519(&s, &secret).expect("signature réelle");
        assert_eq!(sig.to_hex().len(), 128);
        assert!(verify_ed25519(&s, &public_key, &sig).expect("vérification"));
        // Signal modifié -> signature invalide.
        let mut tampered = s.clone();
        tampered.flags.no_face = false;
        assert!(!verify_ed25519(&tampered, &public_key, &sig).expect("vérification"));
        // Mauvaise clé publique -> signature invalide.
        let other_key = Ed25519SecretKey::from_bytes([8u8; 32])
            .public_key()
            .unwrap();
        assert!(!verify_ed25519(&s, &other_key, &sig).expect("vérification"));
        // Signature modifiée -> invalide.
        let mut bad_bytes = sig.0;
        bad_bytes[0] ^= 0x01;
        let bad_sig = Ed25519Signature(bad_bytes);
        assert!(!verify_ed25519(&s, &public_key, &bad_sig).expect("vérification"));
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn ed25519_signal_helpers_round_trip() {
        let secret = Ed25519SecretKey::from_bytes([42u8; 32]);
        let mut s = sample_signal();
        s.sign_ed25519_with(&secret).expect("signature du signal");
        assert_eq!(s.sig_alg.as_deref(), Some("ed25519"));
        assert!(s.validate(NOW).is_ok());
        assert!(s.verify_ed25519_signal().expect("vérification"));
        // Aller-retour JSON : la signature survit au transport.
        let back = Signal::from_json(&s.to_json()).expect("parse");
        assert!(back.verify_ed25519_signal().expect("vérification"));
        // Sans Ed25519 annoncé : verify_ed25519_signal rend false, pas d'erreur.
        let plain = sample_signal();
        assert!(!plain.verify_ed25519_signal().expect("vérification"));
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
        // Autre signal -> hash différent -> échec.
        let mut other = sample_signal();
        other.subject = "ephemeral-autre".to_string();
        let check2 = verify_receipt_v2(&receipt, &other, NOW);
        assert!(!check2.ok());
        assert!(!check2.signal_hash_matches);
        // Reçu qui a stocké -> échec, même avec le bon hash.
        let stored = ReceiptV2::new(2, 2, 1, NOW, hash.clone());
        assert!(!verify_receipt_v2(&stored, &s, NOW).ok());
        assert!(!verify_receipt_v2(&stored, &s, NOW).stored_is_zero);
        // Reçu daté dans le futur -> échec.
        let future = ReceiptV2::new(2, 2, 0, NOW + 3600, hash.clone());
        assert!(!verify_receipt_v2(&future, &s, NOW).timestamp_not_in_future);
        // Reçu émis après l'expiration du signal -> signal invalide à ce moment.
        let late = ReceiptV2::new(2, 2, 0, NOW + 7200, hash);
        assert!(!verify_receipt_v2(&late, &s, NOW + 7200).signal_valid_at_receipt);
    }

    #[test]
    fn receipt_v2_json_round_trip() {
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu");
        assert_eq!(back, r);
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-1"}"#).is_err());
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-2"}"#).is_err());
    }

    #[test]
    fn signal_v2_json_round_trip_and_validate() {
        let mut s = sample_signal();
        s.sig_alg = Some("ed25519".to_string());
        s.public_key = Some("aa".repeat(32));
        s.signature_v2 = Some("bb".repeat(64));
        assert!(s.validate(NOW).is_ok());
        let back = Signal::from_json(&s.to_json()).expect("parse v2");
        assert_eq!(back, s);
        // sig_alg inconnu rejeté.
        let mut bad = s.clone();
        bad.sig_alg = Some("rsa".to_string());
        assert!(bad.validate(NOW).is_err());
        // Clé trop courte rejetée.
        let mut bad2 = s.clone();
        bad2.public_key = Some("aa".to_string());
        assert!(bad2.validate(NOW).is_err());
    }

    #[test]
    fn key_rotation_30_days_and_old_key_7_days() {
        let k = KeyRotation::new(NOW);
        assert!(!k.needs_rotation(NOW + 29 * 24 * 3600));
        assert!(k.needs_rotation(NOW + 30 * 24 * 3600));
        assert!(k.old_key_still_verifiable(NOW, NOW + 7 * 24 * 3600));
        assert!(!k.old_key_still_verifiable(NOW, NOW + 7 * 24 * 3600 + 1));
    }

    #[test]
    fn receipt_v2_hash_and_json_contain_no_face_data() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        assert_eq!(hash.len(), 64);
        assert_eq!(hash, hex_encode(&sha256(s.canonical_string().as_bytes())));
        let mut r = ReceiptV2::new(2, 2, 0, NOW, hash.clone());
        r.place_id = Some("cafe-lexemple".to_string());
        assert!(r.fully_honoured());
        let json = r.to_json();
        assert!(json.contains("\"version\":\"PERIMETER-2\""));
        assert!(json.contains(&hash));
        assert!(json.contains("cafe-lexemple"));
        assert!(!json.contains("ephemeral"));
        assert!(!json.contains("Léa"));
    }

    // --- v0.4 : reçus signés par le lieu + GATT ---

    #[test]
    fn receipt_canonical_string_is_deterministic_and_excludes_face_data() {
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let canon = r.receipt_canonical_string();
        assert_eq!(canon, r.receipt_canonical_string());
        assert!(canon.starts_with("PERIMETER-2-RECEIPT|2|2|0|"));
        assert!(canon.contains("cafe-lexemple"));
        assert!(canon.contains(&signal_hash(&s)));
        assert!(!canon.contains("ephemeral"));
        assert!(!canon.contains("Léa"));
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn place_signed_receipt_round_trip_and_tamper() {
        // Graine fixe : le test est déterministe (pas de RNG).
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let public_key = secret.public_key().expect("clé publique du lieu");
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let returned_key = r.sign_with_place_key(&secret).expect("signature du lieu");
        assert_eq!(returned_key, public_key);
        assert!(r.camera_signature.is_some());
        // Aller-retour JSON : la signature survit au transport.
        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu signé");
        assert_eq!(back, r);
        // Vérification complète : 5 contrôles + signature du lieu.
        let check = verify_receipt_v2_signed(&back, &s, &public_key, NOW);
        assert!(check.ok());
        assert_eq!(check.camera_signature_valid, Some(true));
        assert!(check.fully_verified_with_signature());
        // Reçu modifié après signature -> signature invalide.
        let mut tampered = back.clone();
        tampered.stored = 1;
        let check2 = verify_receipt_v2_signed(&tampered, &s, &public_key, NOW);
        assert_eq!(check2.camera_signature_valid, Some(false));
        assert!(!check2.fully_verified_with_signature());
        assert!(!check2.ok());
        // Mauvaise clé de lieu -> signature invalide.
        let other_key = Ed25519SecretKey::from_bytes([10u8; 32])
            .public_key()
            .unwrap();
        let check3 = verify_receipt_v2_signed(&back, &s, &other_key, NOW);
        assert_eq!(check3.camera_signature_valid, Some(false));
        // Reçu non signé -> signature non vérifiée (None, pas false).
        let unsigned = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        let check4 = verify_receipt_v2_signed(&unsigned, &s, &public_key, NOW);
        assert_eq!(check4.camera_signature_valid, None);
        assert!(check4.ok());
        assert!(!check4.fully_verified_with_signature());
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn place_sign_refuses_honestly_without_ed25519() {
        // Sans le flag, signer un reçu refuse — jamais de fausse
        // signature de lieu (ligne rouge SPEC-V2 §4.5).
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        assert!(matches!(
            r.sign_with_place_key(&secret),
            Err(Error::Ed25519NotAvailable)
        ));
        assert!(r.camera_signature.is_none());
        // Un reçu qui porterait une signature ne peut pas être
        // vérifié dans cette build : None, pas false.
        r.camera_signature = Some(Ed25519Signature::from_hex(&"cc".repeat(64)).unwrap());
        let public_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let check = verify_receipt_v2_signed(&r, &s, &public_key, NOW);
        assert_eq!(check.camera_signature_valid, None);
    }

    #[test]
    fn gatt_signal_encode_decode_round_trip() {
        let s = sample_signal();
        let json = s.to_json();
        let bytes = encode_gatt_signal(&json).expect("encodage GATT");
        // 2 octets de longueur (petit-boutiste) + JSON.
        assert_eq!(bytes.len(), json.len() + 2);
        assert_eq!(
            u16::from_le_bytes([bytes[0], bytes[1]]) as usize,
            json.len()
        );
        let back = decode_gatt_signal(&bytes).expect("décodage GATT");
        assert_eq!(back, s);
    }

    #[test]
    fn gatt_receipt_encode_decode_round_trip() {
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let bytes = encode_gatt_receipt(&r.to_json()).expect("encodage GATT");
        let back = decode_gatt_receipt(&bytes).expect("décodage GATT");
        assert_eq!(back, r);
    }

    #[test]
    fn gatt_encode_rejects_too_long_truncated_and_bad_json() {
        // Trop long : rejeté à l'encodage.
        let long = "x".repeat(GATT_MAX_PAYLOAD_BYTES);
        assert!(encode_gatt_signal(&long).is_err());
        assert!(encode_gatt_receipt(&long).is_err());
        // Vide : rejeté.
        assert!(encode_gatt_signal("").is_err());
        // Tronqué : longueur annoncée > octets reçus.
        let good = encode_gatt_signal(&sample_signal().to_json()).unwrap();
        assert!(decode_gatt_signal(&good[..good.len() - 3]).is_err());
        // Longueur annoncée mensongère (trop grande).
        let mut lying = good.clone();
        lying[0] = 0xFF;
        lying[1] = 0xFF;
        assert!(decode_gatt_signal(&lying).is_err());
        // JSON valide mais pas un signal : rejeté au parse.
        let not_signal = encode_gatt_signal(r#"{"version":"AUTRE"}"#).unwrap();
        assert!(decode_gatt_signal(&not_signal).is_err());
        let not_receipt = encode_gatt_receipt(r#"{"version":"PERIMETER-1"}"#).unwrap();
        assert!(decode_gatt_receipt(&not_receipt).is_err());
        // Charge de moins de 2 octets : rejetée.
        assert!(decode_gatt_signal(&[0x01]).is_err());
    }

    #[test]
    fn gatt_uuids_share_service_prefix_and_timeouts() {
        // Les caractéristiques partagent le préfixe de l'UUID de
        // service (SPEC-GATT.md §2) : même service, suffixes
        // ...0002 (signal) et ...0003 (reçu).
        let service_prefix = &PERIMETER_BLE_SERVICE_UUID[..27];
        assert!(PERIMETER_GATT_SIGNAL_CHAR_UUID.starts_with(service_prefix));
        assert!(PERIMETER_GATT_RECEIPT_CHAR_UUID.starts_with(service_prefix));
        assert!(PERIMETER_GATT_SIGNAL_CHAR_UUID.ends_with("0002"));
        assert!(PERIMETER_GATT_RECEIPT_CHAR_UUID.ends_with("0003"));
        assert_eq!(GATT_MAX_PAYLOAD_BYTES, 512);
        assert_eq!(GATT_SESSION_TIMEOUT_SECS, 5);
    }
}
