//! Pont UniFFI — implémentation Rust de `perimeter.udl` (interface v0.6,
//! 23 fonctions), portée sur le cœur v0.7.0.
//!
//! STATUT : intégré, compilé et testé côté Rust le 2026-12-14 dans
//! l'arbre unifié (voir `PORT-V07-REPORT.md` et `MERGE.md` à la
//! racine). Liaisons Swift/Kotlin générées, non compilées côté natif.
//!
//! Crate séparée `perimeter-uniffi`
//! (décision documentée dans le rapport : le scaffolding UniFFI est du
//! code FFI `unsafe`, incompatible avec le `#![forbid(unsafe_code)]` du
//! cœur v0.7.0 et le lint workspace `unsafe_code = "forbid"` ; une crate
//! séparée laisse la garantie du cœur intacte).
//!
//! Règles :
//! - Aucune clé secrète ne traverse le pont plus que nécessaire : les
//!   graines Ed25519 (32 octets) ne sont reçues que pour signer, ne sont
//!   jamais loguées, et vivent dans le trousseau de l'OS sur un vrai
//!   appareil.
//! - Les erreurs traversent comme des valeurs : chaque fonction qui peut
//!   échouer rend `PerimeterError` (jamais de panic à travers le pont).
//!   Les charges utiles de `Error` sont abandonnées à la traversée.
//! - Sans le feature `ed25519`, les fonctions de signature refusent avec
//!   `Ed25519NotAvailable` (jamais de fausse signature).
//! - Champs optionnels : `Option<String>` (`null` côté Swift/Kotlin),
//!   plus d'astuce « chaîne vide = absent » (interface v0.6).
//! - `allow_json` mal formé est une ERREUR (`InvalidJson` /
//!   `MissingField` / `InvalidFlag`), plus un tableau vide silencieux :
//!   `validate_signal`, `signal_to_json`, `signal_to_compact_json` et
//!   `signal_canonical_string` sont faillibles dans l'UDL v0.6.
//! - `validate_signal` (sémantique tranchée le 2026-12-14, voir
//!   `MERGE.md` et le `README.md` de cette crate) : `Ok(true)` est le
//!   seul succès ; tout échec lève `PerimeterError` (`Expired`,
//!   `NotYetValid`, structure, `allow_json` mal formé), jamais
//!   `Ok(false)`. L'appelant natif traite toute erreur comme « signal
//!   non valide » (floutage par prudence).

use std::fmt;

use perimeter_core::{
    decode_gatt_receipt, decode_gatt_signal, ed25519_available as core_ed25519_available,
    encode_gatt_receipt, encode_gatt_signal, escape_json_str, parse_json, signal_hash,
    verify_receipt_v2, verify_receipt_v2_signed, AllowEntry, BleAdvertisement, Ed25519PublicKey,
    Ed25519SecretKey, Error, Flags, JsonValue, ReceiptCheck, ReceiptV2, Signal, CORE_VERSION,
    PERIMETER_BLE_SERVICE_UUID, PERIMETER_GATT_RECEIPT_CHAR_UUID, PERIMETER_GATT_SIGNAL_CHAR_UUID,
};

// ---------------------------------------------------------------------------
// Types de l'interface — définis ici, en Rust, par l'utilisateur.
// C'est le contrat du mode UDL d'UniFFI : le scaffolding généré depuis
// `perimeter.udl` ne définit que des placeholders ; les vrais types sont
// ceux-ci, avec exactement les champs et variantes de l'UDL v0.6, dans le
// même ordre.
// ---------------------------------------------------------------------------

/// Un signal PERIMETER-1/2, tel que le pont le voit. `allow_json` est le
/// tableau `allow` sérialisé en JSON ; les champs de signature sont
/// optionnels (`None` = absent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerimeterSignal {
    pub version: String,
    pub subject: String,
    pub no_face: bool,
    pub no_voice: bool,
    pub no_identify: bool,
    pub no_retain: bool,
    pub allow_json: String,
    pub expires_at: u64,
    pub issued_at: Option<u64>,
    pub signature: Option<String>,
    pub sig_alg: Option<String>,
    pub public_key: Option<String>,
    pub signature_v2: Option<String>,
}

/// Une annonce BLE de 10 octets décodée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerimeterAdvertisement {
    pub no_face: bool,
    pub no_voice: bool,
    pub no_identify: bool,
    pub no_retain: bool,
    pub expires_at: u64,
    pub ephemeral_id: u32,
}

/// Un reçu v2. `place_id` et `camera_signature_hex` sont optionnels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerimeterReceipt {
    pub cameras_seen: u32,
    pub honoured: u32,
    pub stored: u32,
    pub timestamp: u64,
    pub place_id: Option<String>,
    pub signal_hash: String,
    pub camera_signature_hex: Option<String>,
}

/// Résultat d'une vérification de reçu. `camera_signature_valid` :
/// `None` = non vérifiée ; `Some(true/false)` = signature vérifiée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerimeterReceiptCheck {
    pub signal_hash_matches: bool,
    pub signal_valid_at_receipt: bool,
    pub stored_is_zero: bool,
    pub honoured_all_seen: bool,
    pub timestamp_not_in_future: bool,
    pub camera_signature_valid: Option<bool>,
    pub ok: bool,
    pub fully_verified_with_signature: bool,
}

/// Erreur typée du pont — 17 variantes, alignées sur `Error` v0.7.0 et
/// sur l'énumération `[Error]` de l'UDL v0.6, dans le même ordre.
/// Variantes struct vides (`{}`), forme attendue par le code FFI généré.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerimeterError {
    InvalidJson {},
    MissingField {},
    UnsupportedVersion {},
    Expired {},
    NotYetValid {},
    BadSignature {},
    InvalidSubject {},
    InvalidFlag {},
    Ed25519NotAvailable {},
    InvalidCanonicalField {},
    InvalidBleFrame {},
    InvalidGattPayload {},
    PayloadTooLarge {},
    TimestampOutOfRange {},
    InvalidKey {},
    ReplayDetected {},
    ChainIntegrityError {},
}

impl fmt::Display for PerimeterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            PerimeterError::InvalidJson { .. } => "InvalidJson",
            PerimeterError::MissingField { .. } => "MissingField",
            PerimeterError::UnsupportedVersion { .. } => "UnsupportedVersion",
            PerimeterError::Expired { .. } => "Expired",
            PerimeterError::NotYetValid { .. } => "NotYetValid",
            PerimeterError::BadSignature { .. } => "BadSignature",
            PerimeterError::InvalidSubject { .. } => "InvalidSubject",
            PerimeterError::InvalidFlag { .. } => "InvalidFlag",
            PerimeterError::Ed25519NotAvailable { .. } => "Ed25519NotAvailable",
            PerimeterError::InvalidCanonicalField { .. } => "InvalidCanonicalField",
            PerimeterError::InvalidBleFrame { .. } => "InvalidBleFrame",
            PerimeterError::InvalidGattPayload { .. } => "InvalidGattPayload",
            PerimeterError::PayloadTooLarge { .. } => "PayloadTooLarge",
            PerimeterError::TimestampOutOfRange { .. } => "TimestampOutOfRange",
            PerimeterError::InvalidKey { .. } => "InvalidKey",
            PerimeterError::ReplayDetected { .. } => "ReplayDetected",
            PerimeterError::ChainIntegrityError { .. } => "ChainIntegrityError",
        };
        write!(f, "PERIMETER UniFFI : {name}")
    }
}

impl std::error::Error for PerimeterError {}

// ---------------------------------------------------------------------------
// Erreurs : `Error` (17 variantes, avec charges utiles) -> `PerimeterError`
// (variantes nues, seules traversant le pont).
// ---------------------------------------------------------------------------

fn map_error(e: Error) -> PerimeterError {
    match e {
        Error::InvalidJson(_) => PerimeterError::InvalidJson {},
        Error::MissingField(_) => PerimeterError::MissingField {},
        Error::UnsupportedVersion(_) => PerimeterError::UnsupportedVersion {},
        Error::Expired => PerimeterError::Expired {},
        Error::NotYetValid => PerimeterError::NotYetValid {},
        Error::BadSignature => PerimeterError::BadSignature {},
        Error::InvalidSubject => PerimeterError::InvalidSubject {},
        Error::InvalidFlag(_) => PerimeterError::InvalidFlag {},
        Error::Ed25519NotAvailable => PerimeterError::Ed25519NotAvailable {},
        Error::InvalidCanonicalField(_) => PerimeterError::InvalidCanonicalField {},
        Error::InvalidBleFrame(_) => PerimeterError::InvalidBleFrame {},
        Error::InvalidGattPayload(_) => PerimeterError::InvalidGattPayload {},
        Error::PayloadTooLarge { .. } => PerimeterError::PayloadTooLarge {},
        Error::TimestampOutOfRange(_) => PerimeterError::TimestampOutOfRange {},
        Error::InvalidKey(_) => PerimeterError::InvalidKey {},
        Error::ReplayDetected(_) => PerimeterError::ReplayDetected {},
        Error::ChainIntegrityError(_) => PerimeterError::ChainIntegrityError {},
    }
}

/// Une graine Ed25519 doit faire exactement 32 octets.
/// (v0.7 : `InvalidKey`, plus précis que l'ancien `InvalidFlag`.)
fn seed_32(seed: Vec<u8>) -> Result<Ed25519SecretKey, PerimeterError> {
    let bytes: [u8; 32] = seed.try_into().map_err(|_| PerimeterError::InvalidKey {})?;
    Ok(Ed25519SecretKey::from_bytes(bytes))
}

// ---------------------------------------------------------------------------
// Conversions record <-> types du cœur.
// ---------------------------------------------------------------------------

/// Parse le tableau `allow` sérialisé (`allow_json`) avec le parser
/// strict public du cœur v0.7.0 (`parse_json`). Remplace l'ancien
/// `parse_allow` privé, disparu côté v0.7.0. Toute malformation est une
/// erreur typée, jamais un tableau vide silencieux.
fn parse_allow_json(allow_json: &str) -> Result<Vec<AllowEntry>, PerimeterError> {
    let value = parse_json(allow_json).map_err(map_error)?;
    let items = value.as_array().ok_or(PerimeterError::InvalidJson {})?;
    let mut allow = Vec::with_capacity(items.len());
    for item in items {
        let obj = item.as_object().ok_or(PerimeterError::InvalidJson {})?;
        let scope = match obj.get("scope") {
            Some(JsonValue::String(s)) => s.clone(),
            Some(_) => return Err(PerimeterError::InvalidFlag {}),
            None => return Err(PerimeterError::MissingField {}),
        };
        let until = match obj.get("until") {
            Some(v) => v.as_u64().ok_or(PerimeterError::InvalidFlag {})?,
            None => return Err(PerimeterError::MissingField {}),
        };
        let place_key_hash = match obj.get("place_key_hash") {
            None | Some(JsonValue::Null) => None,
            Some(JsonValue::String(h)) => Some(h.to_ascii_lowercase()),
            Some(_) => return Err(PerimeterError::InvalidFlag {}),
        };
        allow.push(AllowEntry {
            scope,
            until,
            place_key_hash,
        });
    }
    Ok(allow)
}

/// `PerimeterSignal` (record UniFFI) -> `Signal`. Stricte : un
/// `allow_json` mal formé rend une erreur.
fn signal_from_record(r: &PerimeterSignal) -> Result<Signal, PerimeterError> {
    Ok(Signal {
        version: r.version.clone(),
        subject: r.subject.clone(),
        flags: Flags {
            no_face: r.no_face,
            no_voice: r.no_voice,
            no_identify: r.no_identify,
            no_retain: r.no_retain,
        },
        allow: parse_allow_json(&r.allow_json)?,
        expires_at: r.expires_at,
        issued_at: r.issued_at,
        signature: r.signature.clone(),
        sig_alg: r.sig_alg.clone(),
        public_key: r.public_key.clone(),
        signature_v2: r.signature_v2.clone(),
    })
}

/// `Signal` -> `PerimeterSignal` (record UniFFI).
fn record_from_signal(s: &Signal) -> PerimeterSignal {
    let allow_json = {
        let entries: Vec<String> = s
            .allow
            .iter()
            .map(|a| match &a.place_key_hash {
                Some(hash) => format!(
                    "{{\"scope\":\"{}\",\"until\":{},\"place_key_hash\":\"{}\"}}",
                    escape_json_str(&a.scope),
                    a.until,
                    escape_json_str(hash)
                ),
                None => format!(
                    "{{\"scope\":\"{}\",\"until\":{}}}",
                    escape_json_str(&a.scope),
                    a.until
                ),
            })
            .collect();
        format!("[{}]", entries.join(","))
    };
    PerimeterSignal {
        version: s.version.clone(),
        subject: s.subject.clone(),
        no_face: s.flags.no_face,
        no_voice: s.flags.no_voice,
        no_identify: s.flags.no_identify,
        no_retain: s.flags.no_retain,
        allow_json,
        expires_at: s.expires_at,
        issued_at: s.issued_at,
        signature: s.signature.clone(),
        sig_alg: s.sig_alg.clone(),
        public_key: s.public_key.clone(),
        signature_v2: s.signature_v2.clone(),
    }
}

/// `ReceiptV2` -> `PerimeterReceipt` (record UniFFI).
fn record_from_receipt(r: &ReceiptV2) -> PerimeterReceipt {
    PerimeterReceipt {
        cameras_seen: r.cameras_seen,
        honoured: r.honoured,
        stored: r.stored,
        timestamp: r.timestamp,
        place_id: r.place_id.clone(),
        signal_hash: r.signal_hash.clone(),
        camera_signature_hex: r.camera_signature.as_ref().map(|sig| sig.to_hex()),
    }
}

/// `ReceiptCheck` -> `PerimeterReceiptCheck` (record UniFFI).
fn record_from_check(c: &ReceiptCheck) -> PerimeterReceiptCheck {
    PerimeterReceiptCheck {
        signal_hash_matches: c.signal_hash_matches,
        signal_valid_at_receipt: c.signal_valid_at_receipt,
        stored_is_zero: c.stored_is_zero,
        honoured_all_seen: c.honoured_all_seen,
        timestamp_not_in_future: c.timestamp_not_in_future,
        camera_signature_valid: c.camera_signature_valid,
        ok: c.ok(),
        fully_verified_with_signature: c.fully_verified_with_signature(),
    }
}

// ---------------------------------------------------------------------------
// Métadonnées protocolaires (infaillibles) — exactement les 5
// fonctions de l'UDL v0.6. Les 4 métadonnées supplémentaires listées
// dans `apps-native/BRIDGE.md` (`protocol_version`,
// `gatt_max_payload_bytes`, `gatt_session_timeout_secs`,
// `ephemeral_id_rotation_secs`) ne font PAS partie du contrat :
// décision du 2026-12-14, raisons et valeurs normatives dans le
// `README.md` de cette crate et dans `MERGE.md`.
// ---------------------------------------------------------------------------

pub fn ble_service_uuid() -> String {
    PERIMETER_BLE_SERVICE_UUID.to_string()
}

pub fn gatt_signal_char_uuid() -> String {
    PERIMETER_GATT_SIGNAL_CHAR_UUID.to_string()
}

pub fn gatt_receipt_char_uuid() -> String {
    PERIMETER_GATT_RECEIPT_CHAR_UUID.to_string()
}

pub fn ed25519_available() -> bool {
    core_ed25519_available()
}

pub fn core_version() -> String {
    CORE_VERSION.to_string()
}

// ---------------------------------------------------------------------------
// Signal.
// ---------------------------------------------------------------------------

/// Parse un JSON PERIMETER-1 en record.
pub fn parse_signal(json: String) -> Result<PerimeterSignal, PerimeterError> {
    let signal = Signal::from_json(&json).map_err(map_error)?;
    Ok(record_from_signal(&signal))
}

/// Valide un record à `now_unix`. `Ok(true)` si valide ; l'erreur de
/// validation (`Expired`, `NotYetValid`, structure, `allow_json` mal
/// formé) est propagée — voir l'en-tête du module.
pub fn validate_signal(signal: PerimeterSignal, now_unix: u64) -> Result<bool, PerimeterError> {
    signal_from_record(&signal)?
        .validate(now_unix)
        .map_err(map_error)?;
    Ok(true)
}

/// Sérialise un record en JSON PERIMETER-1 complet.
pub fn signal_to_json(signal: PerimeterSignal) -> Result<String, PerimeterError> {
    Ok(signal_from_record(&signal)?.to_json())
}

/// Sérialise un record en JSON compact (champs optionnels absents
/// omis) — tient sous la limite GATT de 770 octets.
pub fn signal_to_compact_json(signal: PerimeterSignal) -> Result<String, PerimeterError> {
    Ok(signal_from_record(&signal)?.to_compact_json())
}

/// Canonique signée v3 du signal, encodée en hex (durcissement 2026-12-14 :
/// la canonique textuelle v1 à séparateurs n'est plus signée). Le nom UDL
/// est conservé pour le contrat, la valeur est l'hex des octets signés.
pub fn signal_canonical_string(signal: PerimeterSignal) -> Result<String, PerimeterError> {
    Ok(perimeter_core::hex_encode(
        &signal_from_record(&signal)?.canonical_v3(),
    ))
}

// ---------------------------------------------------------------------------
// Signature Ed25519.
// ---------------------------------------------------------------------------

/// Signe un signal JSON en Ed25519 et rend le JSON signé.
/// Sans le feature `ed25519` : `Ed25519NotAvailable`.
pub fn sign_signal_ed25519(signal_json: String, seed: Vec<u8>) -> Result<String, PerimeterError> {
    let mut signal = Signal::from_json(&signal_json).map_err(map_error)?;
    let secret = seed_32(seed)?;
    signal.sign_ed25519_with(&secret).map_err(map_error)?;
    Ok(signal.to_json())
}

/// Vérifie la signature Ed25519 annoncée par un signal JSON. `false` si
/// le signal est mal formé ou si la signature ne correspond pas ;
/// `Ed25519NotAvailable` si la vérification est impossible dans cette
/// build.
pub fn verify_signal_ed25519(signal_json: String) -> Result<bool, PerimeterError> {
    let Ok(signal) = Signal::from_json(&signal_json) else {
        return Ok(false);
    };
    signal.verify_ed25519_signal().map_err(map_error)
}

/// Clé publique Ed25519 (hex, 64 car.) dérivée d'une graine.
/// Sans le feature `ed25519` : `Ed25519NotAvailable`.
pub fn place_public_key(seed: Vec<u8>) -> Result<String, PerimeterError> {
    let secret = seed_32(seed)?;
    let public_key = secret.public_key().map_err(map_error)?;
    Ok(public_key.to_hex())
}

// ---------------------------------------------------------------------------
// BLE.
// ---------------------------------------------------------------------------

/// Encode un signal JSON en annonce BLE de 10 octets.
pub fn ble_encode(signal_json: String, ephemeral_id: u32) -> Result<Vec<u8>, PerimeterError> {
    let signal = Signal::from_json(&signal_json).map_err(map_error)?;
    Ok(BleAdvertisement::from_signal(&signal, ephemeral_id)
        .try_encode()
        .map_err(map_error)?
        .to_vec())
}

/// Décode une annonce BLE de 10 octets.
pub fn ble_decode(bytes: Vec<u8>) -> Result<PerimeterAdvertisement, PerimeterError> {
    let adv = BleAdvertisement::decode(&bytes).map_err(map_error)?;
    Ok(PerimeterAdvertisement {
        no_face: adv.flags.no_face,
        no_voice: adv.flags.no_voice,
        no_identify: adv.flags.no_identify,
        no_retain: adv.flags.no_retain,
        expires_at: adv.expires_at,
        ephemeral_id: adv.ephemeral_id,
    })
}

// ---------------------------------------------------------------------------
// GATT.
// ---------------------------------------------------------------------------

/// Encode un signal JSON en charge GATT (longueur u16 LE + JSON).
pub fn gatt_encode_signal(signal_json: String) -> Result<Vec<u8>, PerimeterError> {
    encode_gatt_signal(&signal_json).map_err(map_error)
}

/// Décode une charge GATT en signal.
pub fn gatt_decode_signal(bytes: Vec<u8>) -> Result<PerimeterSignal, PerimeterError> {
    let signal = decode_gatt_signal(&bytes).map_err(map_error)?;
    Ok(record_from_signal(&signal))
}

/// Encode un reçu JSON en charge GATT.
pub fn gatt_encode_receipt(receipt_json: String) -> Result<Vec<u8>, PerimeterError> {
    encode_gatt_receipt(&receipt_json).map_err(map_error)
}

/// Décode une charge GATT en reçu.
pub fn gatt_decode_receipt(bytes: Vec<u8>) -> Result<PerimeterReceipt, PerimeterError> {
    let receipt = decode_gatt_receipt(&bytes).map_err(map_error)?;
    Ok(record_from_receipt(&receipt))
}

// ---------------------------------------------------------------------------
// Reçu.
// ---------------------------------------------------------------------------

/// Hash SHA-256 (hex) de la chaîne canonique d'un signal JSON.
pub fn receipt_hash(signal_json: String) -> Result<String, PerimeterError> {
    let signal = Signal::from_json(&signal_json).map_err(map_error)?;
    Ok(signal_hash(&signal))
}

/// Vérifie un reçu JSON contre un signal JSON.
pub fn verify_receipt(
    receipt_json: String,
    signal_json: String,
    now_unix: u64,
) -> Result<PerimeterReceiptCheck, PerimeterError> {
    let receipt = ReceiptV2::from_json(&receipt_json).map_err(map_error)?;
    let signal = Signal::from_json(&signal_json).map_err(map_error)?;
    Ok(record_from_check(&verify_receipt_v2(
        &receipt, &signal, now_unix,
    )))
}

/// Signe un reçu JSON avec la clé secrète Ed25519 du lieu et rend le
/// JSON signé. Sans le feature `ed25519` : `Ed25519NotAvailable`.
/// (v0.7 : `sign_with_place_key` rend la clé publique — ignorée ici,
/// l'UDL ne la demande pas.)
pub fn sign_receipt_with_place_key(
    receipt_json: String,
    place_seed: Vec<u8>,
) -> Result<String, PerimeterError> {
    let mut receipt = ReceiptV2::from_json(&receipt_json).map_err(map_error)?;
    let secret = seed_32(place_seed)?;
    let _place_public_key = receipt.sign_with_place_key(&secret).map_err(map_error)?;
    Ok(receipt.to_json())
}

/// Vérifie un reçu JSON contre son signal et la signature Ed25519 du
/// lieu (clé publique hex, 64 car.).
pub fn verify_receipt_signed(
    receipt_json: String,
    signal_json: String,
    place_public_key_hex: String,
    now_unix: u64,
) -> Result<PerimeterReceiptCheck, PerimeterError> {
    let receipt = ReceiptV2::from_json(&receipt_json).map_err(map_error)?;
    let signal = Signal::from_json(&signal_json).map_err(map_error)?;
    let public_key = Ed25519PublicKey::from_hex(&place_public_key_hex).map_err(map_error)?;
    Ok(record_from_check(&verify_receipt_v2_signed(
        &receipt,
        &signal,
        &public_key,
        now_unix,
    )))
}

// ---------------------------------------------------------------------------
// Tests de parité : le vecteur de référence (celui du rapport de fusion
// §1.3 et des vecteurs dorés v0.7.0) vérifié par les fonctions du pont.
// Ces tests n'ont PAS encore tourné sur la base v0.7.0 (voir rapport) :
// ils sont écrits pour être lancés après le feu vert, et les valeurs
// exactes doivent se reproduire à l'identique.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use perimeter_core::{hex_encode, honour, Rect};

    const NOW: u64 = 1_798_761_600; // 2027-01-01 (vecteur doré v0.7.0).

    fn sample_signal() -> Signal {
        let mut s = Signal::new(
            "ephemeral-e2e",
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
    fn metadata_matches_core_constants() {
        assert_eq!(ble_service_uuid(), "50455249-4D45-5445-5200-000000000001");
        assert_eq!(
            gatt_signal_char_uuid(),
            "50455249-4D45-5445-5200-000000000002"
        );
        assert_eq!(
            gatt_receipt_char_uuid(),
            "50455249-4D45-5445-5200-000000000003"
        );
        assert_eq!(core_version(), "0.7.0");
        // Pas `cfg!(feature = "ed25519")` : en build workspace,
        // `perimeter-wasm` active `perimeter-core/ed25519` par défaut et
        // l'unification des features l'allume aussi ici, sans que le
        // flag de cette crate soit levé (vérifié le 2026-12-14 :
        // `cargo test --workspace` échouait sur cette assertion).
        // La vérité est l'état du cœur, auquel le pont délègue.
        assert_eq!(ed25519_available(), perimeter_core::ed25519_available());
    }

    #[test]
    fn parity_signal_ble_gatt_receipt_round_trip() {
        let mut signal = sample_signal();
        signal.sign(b"cle-secrete-appareil");
        let signal_json = signal.to_json();

        // Aller-retour exact, champs optionnels en Option.
        let record = parse_signal(signal_json.clone()).expect("parse_signal");
        assert_eq!(record.version, "PERIMETER-1");
        assert_eq!(record.subject, "ephemeral-e2e");
        assert!(record.no_face && record.no_voice && record.no_identify && record.no_retain);
        assert_eq!(
            record.allow_json,
            r#"[{"scope":"doctor","until":1798765200}]"#
        );
        assert_eq!(record.expires_at, NOW + 3600);
        assert_eq!(record.issued_at, Some(NOW));
        assert_eq!(record.sig_alg, None);
        assert_eq!(record.public_key, None);
        assert_eq!(record.signature_v2, None);
        assert!(record.signature.is_some());
        assert_eq!(
            signal_to_json(record.clone()).expect("signal_to_json"),
            signal_json
        );
        assert_eq!(
            signal_canonical_string(record.clone()).expect("canonical"),
            hex_encode(&signal.canonical_v3())
        );

        // JSON compact : pas de null, aller-retour par le parser strict.
        let compact = signal_to_compact_json(record.clone()).expect("compact");
        assert!(!compact.contains("null"), "compact: {compact}");
        assert_eq!(
            parse_signal(compact).expect("parse compact"),
            record,
            "le JSON compact doit se re-parser à l'identique"
        );

        // Validation faillible : expiré -> Expired, pas false.
        assert!(validate_signal(record.clone(), NOW).expect("validate"));
        assert!(matches!(
            validate_signal(record.clone(), NOW + 7200),
            Err(PerimeterError::Expired { .. })
        ));
        // issued_at dans le futur -> NotYetValid (nouveau en v0.7).
        let mut future = record.clone();
        future.issued_at = Some(NOW + 600);
        assert!(matches!(
            validate_signal(future, NOW),
            Err(PerimeterError::NotYetValid { .. })
        ));
        // allow_json mal formé -> erreur, plus de tableau vide silencieux.
        let mut broken = record.clone();
        broken.allow_json = "pas un tableau".to_string();
        assert!(matches!(
            signal_to_json(broken),
            Err(PerimeterError::InvalidJson { .. })
        ));

        // Erreurs durcies v0.7 (rapport §4.2.9) : variantes exactes.
        assert!(matches!(
            parse_signal("pas du json".to_string()),
            Err(PerimeterError::InvalidJson { .. })
        ));
        assert!(matches!(
            parse_signal(r#"{"version":"PERIMETER-9","subject":"x","expires_at":1}"#.to_string()),
            Err(PerimeterError::UnsupportedVersion { .. })
        ));
        // Clés JSON dupliquées rejetées (anti-smuggling).
        assert!(matches!(
            parse_signal(
                r#"{"version":"PERIMETER-1","version":"PERIMETER-1","subject":"x","expires_at":1798765200}"#
                    .to_string()
            ),
            Err(PerimeterError::InvalidJson { .. })
        ));

        // BLE : octets exacts du vecteur de parité.
        let ble = ble_encode(signal_json.clone(), 0x12345678).expect("ble_encode");
        assert_eq!(hex_encode(&ble), "020f90fa366b78563412");
        let adv = ble_decode(ble).expect("ble_decode");
        assert!(adv.no_face && adv.no_voice && adv.no_identify && adv.no_retain);
        assert_eq!(adv.expires_at, NOW + 3600);
        assert_eq!(adv.ephemeral_id, 0x12345678);
        assert!(matches!(
            ble_decode(vec![0x02, 0x0f]),
            Err(PerimeterError::InvalidBleFrame { .. })
        ));

        // GATT : aller-retour exact, erreur durcie.
        let gatt = gatt_encode_signal(signal_json.clone()).expect("gatt_encode_signal");
        assert_eq!(
            gatt_decode_signal(gatt).expect("gatt_decode_signal"),
            record
        );
        assert!(matches!(
            gatt_decode_signal(vec![0x05, 0x00, b'x']),
            Err(PerimeterError::InvalidGattPayload { .. })
        ));

        // Reçu : hash exact du vecteur de parité, champs optionnels.
        let mut receipt = ReceiptV2::for_signal(&signal, 1, 1, 0, NOW);
        receipt.place_id = Some("cafe-lexemple".to_string());
        let receipt_json = receipt.to_json();
        assert_eq!(
            receipt_hash(signal_json.clone()).expect("receipt_hash"),
            "438ee59e6750806f5c7a23dc6bf078e30cd385561e0100a0548f9f0da7b7cfc5"
        );
        let check =
            verify_receipt(receipt_json.clone(), signal_json.clone(), NOW).expect("verify_receipt");
        assert!(check.ok);
        assert!(check.signal_hash_matches);
        assert!(check.stored_is_zero);
        assert!(!check.fully_verified_with_signature);

        let gatt_r = gatt_encode_receipt(receipt_json).expect("gatt_encode_receipt");
        let receipt_record = gatt_decode_receipt(gatt_r).expect("gatt_decode_receipt");
        assert_eq!(receipt_record.cameras_seen, 1);
        assert_eq!(receipt_record.honoured, 1);
        assert_eq!(receipt_record.stored, 0);
        assert_eq!(receipt_record.place_id.as_deref(), Some("cafe-lexemple"));
        assert_eq!(receipt_record.signal_hash, signal_hash(&signal));
        assert_eq!(receipt_record.camera_signature_hex, None);

        // Le floutage de référence (hors pont) reste cohérent.
        let faces = [Rect {
            x: 10,
            y: 20,
            w: 30,
            h: 40,
        }];
        assert_eq!(honour(&signal, NOW, &faces), faces.to_vec());
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn parity_ed25519_sign_and_place_signed_receipt() {
        let signal_json = sample_signal().to_json();

        let person_pk = place_public_key(vec![11u8; 32]).expect("place_public_key");
        assert_eq!(
            person_pk,
            "66be7e332c7a453332bd9d0a7f7db055f5c5ef1a06ada66d98b39fb6810c473a"
        );

        // Signature Ed25519 déterministe : valeur exacte du vecteur.
        let signed_json =
            sign_signal_ed25519(signal_json, vec![11u8; 32]).expect("sign_signal_ed25519");
        assert!(signed_json.contains(r#""sig_alg":"ed25519""#));
        assert!(signed_json.contains(&format!(r#""public_key":"{person_pk}""#)));
        assert!(signed_json.contains(
            r#""signature_v2":"6fa4875c907eb71f8bed97a1032aecd0d0f1f932b2e84667c5ba2e75b815af49b55c8c6eb6f38643adfdcc02cab4793e365c42665cfabf678631a03ffea1200e""#
        ));
        assert!(verify_signal_ed25519(signed_json.clone()).expect("verify_signal_ed25519"));
        let tampered = signed_json.replace("ephemeral-e2e", "ephemeral-evil");
        assert!(!verify_signal_ed25519(tampered).expect("verify tampered"));

        // Reçu signé par le lieu : valeur exacte du vecteur.
        let place_pk = place_public_key(vec![12u8; 32]).expect("place_public_key");
        assert_eq!(
            place_pk,
            "0b513ad9b4924015ca0902ed079044d3ac5dbec2306f06948c10da8eb6e39f2d"
        );
        let mut signal2 = sample_signal();
        signal2
            .sign_ed25519_with(&Ed25519SecretKey::from_bytes([11u8; 32]))
            .expect("signature du signal");
        let mut receipt = ReceiptV2::for_signal(&signal2, 1, 1, 0, NOW);
        receipt.place_id = Some("cafe-lexemple".to_string());
        let signed_receipt_json = sign_receipt_with_place_key(receipt.to_json(), vec![12u8; 32])
            .expect("sign_receipt_with_place_key");
        // Parité pont ↔ cœur : la signature produite par le pont doit être
        // bit à bit celle du cœur sur le même reçu (la canonique du reçu
        // a évolué avec la graduation PERIMETER-3 ; ne pas figer ici une
        // valeur qui périme à chaque évolution de canonique).
        let mut core_receipt = receipt.clone();
        core_receipt
            .sign_with_place_key(&Ed25519SecretKey::from_bytes([12u8; 32]))
            .expect("signature cœur du reçu");
        let core_signature = core_receipt
            .camera_signature
            .expect("camera_signature cœur")
            .to_hex();
        assert!(signed_receipt_json.contains(&format!(r#""camera_signature":"{core_signature}""#)));
        let check = verify_receipt_signed(
            signed_receipt_json.clone(),
            signal2.to_json(),
            place_pk,
            NOW,
        )
        .expect("verify_receipt_signed");
        assert!(check.ok);
        assert_eq!(check.camera_signature_valid, Some(true));
        assert!(check.fully_verified_with_signature);

        let check2 = verify_receipt_signed(signed_receipt_json, signal2.to_json(), person_pk, NOW)
            .expect("verify_receipt_signed wrong key");
        assert_eq!(check2.camera_signature_valid, Some(false));
        assert!(!check2.fully_verified_with_signature);

        // Graine de mauvaise taille : InvalidKey (v0.7).
        assert!(matches!(
            place_public_key(vec![1u8; 16]),
            Err(PerimeterError::InvalidKey { .. })
        ));
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn parity_ed25519_refuses_without_flag() {
        // En build workspace, l'unification des features (perimeter-wasm
        // active perimeter-core/ed25519 par défaut) peut allumer Ed25519
        // dans le cœur sans lever le flag de cette crate : le refus
        // n'est alors pas testable ici. Il l'est en
        // `cargo test -p perimeter-uniffi` seul (vérifié 2026-12-14).
        if ed25519_available() {
            return;
        }
        assert!(matches!(
            sign_signal_ed25519(sample_signal().to_json(), vec![11u8; 32]),
            Err(PerimeterError::Ed25519NotAvailable { .. })
        ));
        assert!(matches!(
            place_public_key(vec![11u8; 32]),
            Err(PerimeterError::Ed25519NotAvailable { .. })
        ));
    }
}
