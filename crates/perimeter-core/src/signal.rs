//! Signal PERIMETER-1 / PERIMETER-2 : parsing strict, validation,
//! chaînes canoniques v1/v2/v3, fusion multi-signaux et signatures HMAC / Ed25519.
//!
//! Spécifications : `../../docs/specs/SPEC.md` et `../../docs/specs/SPEC-V2.md`.

use crate::crypto::{
    ct_eq, hex_decode, hex_encode, hmac_sha256, sign_ed25519_bytes, verify_ed25519_bytes,
    Ed25519PublicKey, Ed25519SecretKey, Ed25519Signature,
};
use crate::error::{Error, Result};
use crate::json::{escape_json_str, parse_json, JsonValue};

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

    /// Combine deux jeux de drapeaux selon la règle « le plus protecteur gagne »
    /// (`../../docs/specs/SPEC.md` §7.5).
    pub fn union(self, other: Flags) -> Flags {
        Flags {
            no_face: self.no_face || other.no_face,
            no_voice: self.no_voice || other.no_voice,
            no_identify: self.no_identify || other.no_identify,
            no_retain: self.no_retain || other.no_retain,
        }
    }

    /// Encode les 4 drapeaux dans le quartet bas (bits 0..3) utilisé en BLE / v3.
    pub fn to_bitmask(&self) -> u8 {
        (self.no_face as u8)
            | ((self.no_voice as u8) << 1)
            | ((self.no_identify as u8) << 2)
            | ((self.no_retain as u8) << 3)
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

/// Vérifie qu'un champ inclus dans les chaînes canoniques ne contient aucun
/// délimiteur (`|`, `:`, `,`) ni caractère de contrôle (prévention de l'injection
/// de délimiteurs canoniques).
pub(crate) fn check_canonical_token(value: &str, field: &str) -> Result<()> {
    if value
        .chars()
        .any(|c| matches!(c, '|' | ':' | ',') || c.is_control())
    {
        return Err(Error::InvalidCanonicalField(format!(
            "{field} contient un caractère interdit"
        )));
    }
    Ok(())
}

/// Un signal PERIMETER-1 / PERIMETER-2.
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
    /// Algorithme de signature (`"ed25519"` ou `"hmac-sha256"`).
    /// `None` = `"hmac-sha256"` (compatibilité v0.1).
    pub sig_alg: Option<String>,
    /// Clé publique Ed25519, hex 64 car. (32 octets), présente si `sig_alg == "ed25519"`.
    pub public_key: Option<String>,
    /// Signature Ed25519, hex 128 car. (64 octets).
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

    /// Valide la structure du signal indépendamment de l'horloge :
    /// version, `subject`, absence de délimiteurs canoniques, `issued_at <= expires_at`,
    /// entrées `allow`, et format Ed25519 si annoncé.
    pub fn validate_structure(&self) -> Result<()> {
        if self.version != "PERIMETER-1" {
            return Err(Error::UnsupportedVersion(self.version.clone()));
        }
        if self.subject.is_empty() || self.subject.len() > 128 {
            return Err(Error::InvalidSubject);
        }
        if self.subject.chars().any(|c| c.is_whitespace()) {
            return Err(Error::InvalidSubject);
        }
        check_canonical_token(&self.subject, "subject")?;

        if let Some(issued) = self.issued_at {
            if issued > self.expires_at {
                return Err(Error::InvalidCanonicalField(
                    "issued_at supérieur à expires_at".to_string(),
                ));
            }
        }

        for a in &self.allow {
            if a.scope.is_empty() {
                return Err(Error::InvalidFlag("allow.scope vide".to_string()));
            }
            if a.scope.len() > 128 {
                return Err(Error::InvalidFlag(
                    "allow.scope > 128 caractères".to_string(),
                ));
            }
            check_canonical_token(&a.scope, "allow.scope")?;
        }

        if let Some(alg) = &self.sig_alg {
            if alg != "ed25519" && alg != "hmac-sha256" {
                return Err(Error::InvalidFlag(format!("sig_alg inconnu : {alg}")));
            }
            if alg == "ed25519" {
                match &self.public_key {
                    Some(k) => {
                        Ed25519PublicKey::from_hex(k)?;
                    }
                    None => {
                        return Err(Error::MissingField("public_key"));
                    }
                }
                match &self.signature_v2 {
                    Some(s) => {
                        Ed25519Signature::from_hex(s)?;
                    }
                    None => {
                        return Err(Error::MissingField("signature_v2"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Vérifie la cohérence et la fenêtre temporelle du signal à `now_unix`
    /// avec une tolérance d'horloge `max_skew_secs`.
    pub fn validate_at(&self, now_unix: u64, max_skew_secs: u64) -> Result<()> {
        self.validate_structure()?;
        if let Some(issued) = self.issued_at {
            if now_unix.saturating_add(max_skew_secs) < issued {
                return Err(Error::NotYetValid);
            }
        }
        if now_unix > self.expires_at.saturating_add(max_skew_secs) {
            return Err(Error::Expired);
        }
        Ok(())
    }

    /// Vérifie la cohérence du signal à `now_unix` (sans tolérance d'horloge, sans vérifier la signature).
    pub fn validate(&self, now_unix: u64) -> Result<()> {
        self.validate_at(now_unix, 0)
    }

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at
    }

    /// `true` si `scope` est explicitement autorisé et non expiré.
    /// Une autorisation ne lève jamais `no-retain` pour un tiers :
    /// elle ne vaut que pour le lieu / l'usage nommé.
    pub fn allows(&self, scope: &str, now_unix: u64) -> bool {
        if let Some(issued) = self.issued_at {
            if now_unix < issued {
                return false;
            }
        }
        self.allow
            .iter()
            .any(|a| a.scope == scope && now_unix <= a.until && now_unix <= self.expires_at)
    }

    /// Fusionne plusieurs signaux actifs à `now_unix` selon la règle
    /// « en cas de conflit, le drapeau le plus protecteur gagne »
    /// (`../../docs/specs/SPEC.md` §7.5).
    /// Retourne `None` si aucun signal n'est valide à `now_unix`.
    pub fn merge(signals: &[Signal], now_unix: u64) -> Option<Flags> {
        let mut merged: Option<Flags> = None;
        for sig in signals {
            if sig.validate(now_unix).is_ok() {
                merged = Some(match merged {
                    Some(acc) => acc.union(sig.flags),
                    None => sig.flags,
                });
            }
        }
        merged
    }

    /// Chaîne canonique v1 signée en HMAC-SHA-256 : champs triés, séparés par `|`.
    /// Conservée à l'identique pour compatibilité avec les vecteurs dorés v1.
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

    /// Chaîne canonique v2 (`../../docs/specs/SPEC-V2.md` §4.2) signée en Ed25519.
    /// Conservée à l'identique pour compatibilité avec les vecteurs dorés v2.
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

    /// Représentation canonique v3 (v0.6) : framing binaire préfixé par longueur,
    /// à séparation de domaine (`PERIMETER-3\0`), liant explicitement `issued_at`,
    /// `sig_alg` et `public_key` en plus de tous les champs v1.
    /// Totalement immunisée contre toute collision de délimiteurs.
    pub fn canonical_v3(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(128);
        out.extend_from_slice(b"PERIMETER-3\0");
        write_lp_str(&mut out, &self.version);
        write_lp_str(&mut out, &self.subject);
        out.push(self.flags.to_bitmask());
        out.extend_from_slice(&self.expires_at.to_be_bytes());
        match self.issued_at {
            Some(ts) => {
                out.push(1);
                out.extend_from_slice(&ts.to_be_bytes());
            }
            None => out.push(0),
        }
        write_lp_opt_str(&mut out, self.sig_alg.as_deref());
        write_lp_opt_str(&mut out, self.public_key.as_deref());

        let mut allow_sorted: Vec<(&str, u64)> = self
            .allow
            .iter()
            .map(|a| (a.scope.as_str(), a.until))
            .collect();
        allow_sorted.sort_unstable();
        out.extend_from_slice(&(allow_sorted.len() as u32).to_be_bytes());
        for (scope, until) in allow_sorted {
            write_lp_str(&mut out, scope);
            out.extend_from_slice(&until.to_be_bytes());
        }
        out
    }

    /// Signe le signal avec une clé secrète (HMAC-SHA-256, hex).
    pub fn sign(&mut self, key: &[u8]) {
        let mac = hmac_sha256(key, self.canonical_string().as_bytes());
        self.signature = Some(hex_encode(&mac));
    }

    /// Vérifie la signature HMAC-SHA-256 en décodant les 32 octets et en comparant
    /// en temps constant (`ct_eq`). Retourne `false` si aucune signature n'est présente.
    pub fn verify(&self, key: &[u8]) -> bool {
        let Some(sig_hex) = &self.signature else {
            return false;
        };
        let Some(sig_bytes) = hex_decode(sig_hex) else {
            return false;
        };
        if sig_bytes.len() != 32 {
            return false;
        }
        let expected = hmac_sha256(key, self.canonical_string().as_bytes());
        ct_eq(&sig_bytes, &expected)
    }

    /// Signe ce signal en Ed25519 et remplit `sig_alg`, `public_key` et `signature_v2`.
    pub fn sign_ed25519_with(&mut self, secret: &Ed25519SecretKey) -> Result<()> {
        let public_key = secret.public_key()?;
        let signature = sign_ed25519(self, secret)?;
        self.sig_alg = Some("ed25519".to_string());
        self.public_key = Some(public_key.to_hex());
        self.signature_v2 = Some(signature.to_hex());
        Ok(())
    }

    /// Vérifie la signature Ed25519 stricte annoncée par ce signal.
    /// `Ok(false)` si le signal n'annonce pas Ed25519 ou si les champs sont
    /// absents / mal formés ; `Err(Ed25519NotAvailable)` sans le feature `ed25519`.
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

    /// Sérialise en JSON PERIMETER-1 complet (avec champs optionnels `null` explicites).
    pub fn to_json(&self) -> String {
        let allow: Vec<String> = self
            .allow
            .iter()
            .map(|a| {
                format!(
                    "{{\"scope\":\"{}\",\"until\":{}}}",
                    escape_json_str(&a.scope),
                    a.until
                )
            })
            .collect();
        let issued = match self.issued_at {
            Some(t) => t.to_string(),
            None => "null".to_string(),
        };
        let opt_json = |v: &Option<String>| match v {
            Some(s) => format!("\"{}\"", escape_json_str(s)),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"{}\",\"subject\":\"{}\",\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"allow\":[{}],\"expires_at\":{},\"issued_at\":{},\"signature\":{},\"sig_alg\":{},\"public_key\":{},\"signature_v2\":{}}}",
            escape_json_str(&self.version),
            escape_json_str(&self.subject),
            self.flags.no_face,
            self.flags.no_voice,
            self.flags.no_identify,
            self.flags.no_retain,
            allow.join(","),
            self.expires_at,
            issued,
            opt_json(&self.signature),
            opt_json(&self.sig_alg),
            opt_json(&self.public_key),
            opt_json(&self.signature_v2)
        )
    }

    /// Sérialise en JSON PERIMETER-1 compact en omettant les champs optionnels `None`
    /// (et `allow` vide) afin qu'un signal double-signé HMAC + Ed25519 tienne
    /// confortablement sous la limite GATT de 512 octets (`SPEC-GATT.md` §2.2).
    pub fn to_compact_json(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::with_capacity(256);
        let _ = write!(
            out,
            "{{\"version\":\"{}\",\"subject\":\"{}\",\"flags\":{{",
            escape_json_str(&self.version),
            escape_json_str(&self.subject),
        );
        let mut first_flag = true;
        for (name, val) in [
            ("no-face", self.flags.no_face),
            ("no-voice", self.flags.no_voice),
            ("no-identify", self.flags.no_identify),
            ("no-retain", self.flags.no_retain),
        ] {
            if val {
                if !first_flag {
                    out.push(',');
                }
                first_flag = false;
                let _ = write!(out, "\"{name}\":true");
            }
        }
        out.push('}');
        if !self.allow.is_empty() {
            out.push_str(",\"allow\":[");
            for (i, a) in self.allow.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(
                    out,
                    "{{\"scope\":\"{}\",\"until\":{}}}",
                    escape_json_str(&a.scope),
                    a.until
                );
            }
            out.push(']');
        }
        let _ = write!(out, ",\"expires_at\":{}", self.expires_at);
        if let Some(issued) = self.issued_at {
            let _ = write!(out, ",\"issued_at\":{issued}");
        }
        if let Some(ref s) = self.signature {
            let _ = write!(out, ",\"signature\":\"{}\"", escape_json_str(s));
        }
        if let Some(ref alg) = self.sig_alg {
            let _ = write!(out, ",\"sig_alg\":\"{}\"", escape_json_str(alg));
        }
        if let Some(ref pk) = self.public_key {
            let _ = write!(out, ",\"public_key\":\"{}\"", escape_json_str(pk));
        }
        if let Some(ref sig2) = self.signature_v2 {
            let _ = write!(out, ",\"signature_v2\":\"{}\"", escape_json_str(sig2));
        }
        out.push('}');
        out
    }

    /// Parse strictement un JSON PERIMETER-1 via le parser RFC 8259.
    ///
    /// - Rejette les clés dupliquées et la contrebande de champs dans des chaînes.
    /// - Ignore les champs inconnus à la racine (SPEC.md §3.1).
    /// - Applique la règle d'or sur les drapeaux inconnus dans `"flags"` : tout
    ///   drapeau inconnu « truthy » active `no_retain = true` (SPEC.md §4).
    pub fn from_json(input: &str) -> Result<Self> {
        let root = parse_json(input)?;
        let obj = root
            .as_object()
            .ok_or_else(|| Error::InvalidJson("le signal doit être un objet JSON".to_string()))?;

        let version = match obj.get("version") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("version doit être une chaîne".to_string()))?
                .to_string(),
            None => return Err(Error::MissingField("version")),
        };
        if version != "PERIMETER-1" {
            return Err(Error::UnsupportedVersion(version));
        }

        let subject = match obj.get("subject") {
            Some(v) => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("subject doit être une chaîne".to_string()))?
                .to_string(),
            None => return Err(Error::MissingField("subject")),
        };

        let expires_at = match obj.get("expires_at") {
            Some(v) => v.as_u64().ok_or_else(|| {
                Error::InvalidJson("expires_at doit être un entier positif u64".to_string())
            })?,
            None => return Err(Error::MissingField("expires_at")),
        };

        let flags = parse_flags_object(obj.get("flags"))?;
        let allow = parse_allow_array(obj.get("allow"))?;

        let issued_at = match obj.get("issued_at") {
            None | Some(JsonValue::Null) => None,
            Some(v) => Some(v.as_u64().ok_or_else(|| {
                Error::InvalidJson("issued_at doit être un entier positif u64 ou null".to_string())
            })?),
        };

        let signature = parse_opt_string(obj.get("signature"), "signature")?;
        let sig_alg = parse_opt_string(obj.get("sig_alg"), "sig_alg")?;
        let public_key = parse_opt_string(obj.get("public_key"), "public_key")?;
        let signature_v2 = parse_opt_string(obj.get("signature_v2"), "signature_v2")?;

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

fn parse_opt_string(val: Option<&JsonValue>, field: &str) -> Result<Option<String>> {
    match val {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| Error::InvalidJson(format!("{field} doit être une chaîne ou null"))),
    }
}

fn parse_flags_object(val: Option<&JsonValue>) -> Result<Flags> {
    let Some(flags_val) = val else {
        return Err(Error::MissingField("flags"));
    };
    let map = flags_val
        .as_object()
        .ok_or_else(|| Error::InvalidFlag("flags doit être un objet JSON".to_string()))?;
    let mut flags = Flags::default();
    let mut unknown_truthy = false;
    for (k, v) in map {
        match k.as_str() {
            "no-face" => {
                flags.no_face = v.as_bool().ok_or_else(|| {
                    Error::InvalidFlag("no-face doit être un booléen".to_string())
                })?;
            }
            "no-voice" => {
                flags.no_voice = v.as_bool().ok_or_else(|| {
                    Error::InvalidFlag("no-voice doit être un booléen".to_string())
                })?;
            }
            "no-identify" => {
                flags.no_identify = v.as_bool().ok_or_else(|| {
                    Error::InvalidFlag("no-identify doit être un booléen".to_string())
                })?;
            }
            "no-retain" => {
                flags.no_retain = v.as_bool().ok_or_else(|| {
                    Error::InvalidFlag("no-retain doit être un booléen".to_string())
                })?;
            }
            // Règle d'or (SPEC.md §4) : un drapeau inconnu actif est traité
            // comme `no-retain: true`, quel que soit l'ordre des clés.
            _ => {
                if v.is_truthy() {
                    unknown_truthy = true;
                }
            }
        }
    }
    if unknown_truthy {
        flags.no_retain = true;
    }
    Ok(flags)
}

fn parse_allow_array(val: Option<&JsonValue>) -> Result<Vec<AllowEntry>> {
    match val {
        None | Some(JsonValue::Null) => Ok(Vec::new()),
        Some(v) => {
            let arr = v
                .as_array()
                .ok_or_else(|| Error::InvalidJson("allow doit être un tableau JSON".to_string()))?;
            let mut out = Vec::with_capacity(arr.len());
            for entry in arr {
                let obj = entry.as_object().ok_or_else(|| {
                    Error::InvalidJson("chaque entrée allow doit être un objet JSON".to_string())
                })?;
                let scope = obj
                    .get("scope")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        Error::InvalidJson("allow.scope manquant ou non chaîne".to_string())
                    })?
                    .to_string();
                let until = obj
                    .get("until")
                    .and_then(JsonValue::as_u64)
                    .ok_or_else(|| {
                        Error::InvalidJson("allow.until manquant ou non entier u64".to_string())
                    })?;
                out.push(AllowEntry { scope, until });
            }
            Ok(out)
        }
    }
}

fn write_lp_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    out.extend_from_slice(&(b.len() as u32).to_be_bytes());
    out.extend_from_slice(b);
}

fn write_lp_opt_str(out: &mut Vec<u8>, s: Option<&str>) {
    match s {
        Some(v) => {
            out.push(1);
            write_lp_str(out, v);
        }
        None => out.push(0),
    }
}

/// Signe un signal en Ed25519 (`../../docs/specs/SPEC-V2.md` §4.5).
pub fn sign_ed25519(signal: &Signal, secret: &Ed25519SecretKey) -> Result<Ed25519Signature> {
    let public_key = secret.public_key()?;
    let message = signal.ed25519_canonical_string(&public_key);
    sign_ed25519_bytes(message.as_bytes(), secret)
}

/// Vérifie une signature Ed25519 de manière stricte (`verify_strict`) sur la chaîne canonique v2.
pub fn verify_ed25519(
    signal: &Signal,
    public_key: &Ed25519PublicKey,
    signature: &Ed25519Signature,
) -> Result<bool> {
    let message = signal.ed25519_canonical_string(public_key);
    verify_ed25519_bytes(message.as_bytes(), public_key, signature)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        });
        s
    }

    #[test]
    fn json_round_trip_full_and_compact() {
        let s = sample_signal();
        assert_eq!(Signal::from_json(&s.to_json()).unwrap(), s);
        assert_eq!(Signal::from_json(&s.to_compact_json()).unwrap(), s);
        assert!(s.to_compact_json().len() < s.to_json().len());
    }

    #[test]
    fn json_parse_rejects_wrong_version_and_missing_fields() {
        let json = r#"{"version":"PERIMETER-2","subject":"x","flags":{"no-face":true},"allow":[],"expires_at":1798761600}"#;
        assert!(matches!(
            Signal::from_json(json),
            Err(Error::UnsupportedVersion(_))
        ));
        assert!(Signal::from_json(r#"{"version":"PERIMETER-1"}"#).is_err());
        assert!(Signal::from_json(r#"{"version":"PERIMETER-1","subject":"x"}"#).is_err());
    }

    #[test]
    fn golden_rule_unknown_truthy_flag_sets_no_retain() {
        let json = r#"{"version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":false,"no-voice":false,"no-identify":false,"no-retain":false,"no-gait":true},"expires_at":1798765200}"#;
        let s = Signal::from_json(json).unwrap();
        assert!(s.flags.no_retain);
        assert!(!s.flags.no_face);

        let falsy = r#"{"version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":false,"no-retain":false,"no-gait":false},"expires_at":1798765200}"#;
        let s2 = Signal::from_json(falsy).unwrap();
        assert!(!s2.flags.no_retain);
    }

    #[test]
    fn prevents_field_smuggling_in_strings() {
        // Un attaquant injecte `"no-face":false` dans un champ chaîne avant `"flags"`.
        let smuggled = r#"{"note":"\"no-face\":false","version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"expires_at":1798765200}"#;
        let s = Signal::from_json(smuggled).unwrap();
        assert!(s.flags.no_face);
    }

    #[test]
    fn rejects_canonical_delimiter_injection() {
        let bad_subj = Signal::new("ephemeral|0|0|0|0|9999999999|", Flags::default(), NOW + 100);
        assert!(matches!(
            bad_subj.validate(NOW),
            Err(Error::InvalidCanonicalField(_))
        ));

        let mut bad_scope = sample_signal();
        bad_scope.allow.push(AllowEntry {
            scope: "doc:1,gym".to_string(),
            until: NOW + 100,
        });
        assert!(matches!(
            bad_scope.validate(NOW),
            Err(Error::InvalidCanonicalField(_))
        ));
    }

    #[test]
    fn validate_at_enforces_issued_at_and_skew() {
        let mut s = sample_signal();
        s.issued_at = Some(NOW + 10);
        assert!(matches!(s.validate(NOW), Err(Error::NotYetValid)));
        assert!(s.validate_at(NOW, 10).is_ok());

        s.issued_at = Some(s.expires_at + 1);
        assert!(matches!(
            s.validate(NOW),
            Err(Error::InvalidCanonicalField(_))
        ));
    }

    #[test]
    fn merge_picks_most_protective_flags_across_valid_signals() {
        let mut s1 = Signal::new(
            "ephemeral-a",
            Flags {
                no_face: true,
                ..Flags::default()
            },
            NOW + 100,
        );
        let s2 = Signal::new(
            "ephemeral-b",
            Flags {
                no_voice: true,
                no_retain: true,
                ..Flags::default()
            },
            NOW + 100,
        );
        let expired = Signal::new(
            "ephemeral-old",
            Flags {
                no_identify: true,
                ..Flags::default()
            },
            NOW - 1,
        );
        let merged = Signal::merge(&[s1.clone(), s2, expired], NOW).unwrap();
        assert!(merged.no_face);
        assert!(merged.no_voice);
        assert!(!merged.no_identify);
        assert!(merged.no_retain);

        s1.expires_at = NOW - 1;
        assert_eq!(Signal::merge(&[s1], NOW), None);
    }

    #[test]
    fn canonical_v3_binds_issued_at_sig_alg_and_public_key() {
        let mut s1 = sample_signal();
        let mut s2 = sample_signal();
        s2.issued_at = Some(NOW);
        assert_ne!(s1.canonical_v3(), s2.canonical_v3());
        s1.issued_at = Some(NOW);
        assert_eq!(s1.canonical_v3(), s2.canonical_v3());
        s2.sig_alg = Some("ed25519".to_string());
        assert_ne!(s1.canonical_v3(), s2.canonical_v3());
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
    fn ed25519_canonical_string_differs_from_v1_and_includes_key() {
        let s = sample_signal();
        let key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let canon = s.ed25519_canonical_string(&key);
        assert!(canon.starts_with("PERIMETER-2|"));
        assert!(canon.ends_with(&"aa".repeat(32)));
        assert_ne!(canon, s.canonical_string());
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
        let mut bad = s.clone();
        bad.sig_alg = Some("rsa".to_string());
        assert!(bad.validate(NOW).is_err());
        let mut bad2 = s.clone();
        bad2.public_key = Some("aa".to_string());
        assert!(bad2.validate(NOW).is_err());
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn ed25519_sign_and_verify_refuse_honestly() {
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
        let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
        let public_key = secret.public_key().expect("clé publique");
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
        let mut tampered = s.clone();
        tampered.flags.no_face = false;
        assert!(!verify_ed25519(&tampered, &public_key, &sig).expect("vérification"));
        let other_key = Ed25519SecretKey::from_bytes([8u8; 32])
            .public_key()
            .unwrap();
        assert!(!verify_ed25519(&s, &other_key, &sig).expect("vérification"));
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
        let back = Signal::from_json(&s.to_json()).expect("parse");
        assert!(back.verify_ed25519_signal().expect("vérification"));
        let plain = sample_signal();
        assert!(!plain.verify_ed25519_signal().expect("vérification"));
    }
}
