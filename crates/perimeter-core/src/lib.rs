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
        format!(
            "{{\"version\":\"{}\",\"subject\":\"{}\",\"flags\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"allow\":[{}],\"expires_at\":{},\"issued_at\":{},\"signature\":{}}}",
            escape_json(&self.version),
            escape_json(&self.subject),
            self.flags.no_face,
            self.flags.no_voice,
            self.flags.no_identify,
            self.flags.no_retain,
            allow.join(","),
            self.expires_at,
            issued,
            sig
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
        let allow = parse_allow(input)?;
        Ok(Signal {
            version,
            subject,
            flags,
            allow,
            expires_at,
            issued_at,
            signature,
        })
    }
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
}
