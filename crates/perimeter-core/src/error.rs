//! Erreurs typées de `perimeter-core`.
//!
//! Chaque opération faillible retourne [`Result<T>`] avec une erreur
//! explicite et actionnable — jamais de panique sur une entrée externe.

use std::fmt;

/// Erreur de protocole, de cryptographie ou de validation PERIMETER.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidJson(String),
    MissingField(&'static str),
    UnsupportedVersion(String),
    Expired,
    NotYetValid,
    BadSignature,
    InvalidSubject,
    InvalidFlag(String),
    /// Ed25519 demandé mais non disponible dans cette build :
    /// la vraie cryptographie Ed25519 nécessite le feature flag `ed25519`
    /// (`ed25519-dalek` 2.x, voir `../../docs/specs/SPEC-V2.md` §4.5).
    /// Ne jamais contourner ce refus en fabriquant une fausse signature.
    Ed25519NotAvailable,
    /// Champ contenant un caractère délimiteur ou de contrôle interdit
    /// dans les chaînes canoniques (`|`, `:`, `,`, contrôles ASCII).
    InvalidCanonicalField(String),
    /// Trame BLE invalide (taille, bits réservés ou encodage).
    InvalidBleFrame(String),
    /// Charge utile GATT invalide (en-tête, troncature, MTU ou UTF-8).
    InvalidGattPayload(String),
    /// Charge utile dépassant la limite protocolaire.
    PayloadTooLarge {
        actual: usize,
        max: usize,
    },
    /// Horodatage hors bornes représentables (ex. > `u32::MAX` pour BLE).
    TimestampOutOfRange(u64),
    /// Clé cryptographique invalide (hex, longueur ou point de courbe).
    InvalidKey(String),
    /// Rejeu détecté sur un `ephemeral_id` déjà lu dans la fenêtre active.
    ReplayDetected(u32),
    /// Intégrité d'une chaîne d'audit ou preuve Merkle rompue.
    ChainIntegrityError(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidJson(m) => write!(f, "JSON invalide : {m}"),
            Error::MissingField(name) => write!(f, "champ manquant : {name}"),
            Error::UnsupportedVersion(v) => write!(f, "version non supportée : {v}"),
            Error::Expired => write!(f, "signal expiré"),
            Error::NotYetValid => write!(f, "signal pas encore valide (issued_at dans le futur)"),
            Error::BadSignature => write!(f, "signature invalide"),
            Error::InvalidSubject => {
                write!(f, "subject invalide (vide, > 128 caractères ou espaces)")
            }
            Error::InvalidFlag(m) => write!(f, "drapeau invalide : {m}"),
            Error::Ed25519NotAvailable => write!(
                f,
                "Ed25519 non disponible dans cette build : activer le feature flag `ed25519` (voir docs/specs/SPEC-V2.md §4.5)"
            ),
            Error::InvalidCanonicalField(m) => {
                write!(f, "champ canonique invalide (caractère interdit) : {m}")
            }
            Error::InvalidBleFrame(m) => write!(f, "trame BLE invalide : {m}"),
            Error::InvalidGattPayload(m) => write!(f, "charge GATT invalide : {m}"),
            Error::PayloadTooLarge { actual, max } => {
                write!(f, "charge trop longue : {actual} octets, maximum {max}")
            }
            Error::TimestampOutOfRange(ts) => {
                write!(f, "horodatage hors bornes : {ts}")
            }
            Error::InvalidKey(m) => write!(f, "clé invalide : {m}"),
            Error::ReplayDetected(id) => {
                write!(f, "rejeu détecté pour ephemeral_id 0x{id:08x}")
            }
            Error::ChainIntegrityError(m) => {
                write!(f, "intégrité de la chaîne d'audit rompue : {m}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Résultat standard de `perimeter-core`.
pub type Result<T> = std::result::Result<T, Error>;
