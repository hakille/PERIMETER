//! Parser et sérialiseur JSON RFC 8259 strict, zéro dépendance.
//!
//! Garanties de sécurité :
//! - Descente récursive stricte conforme RFC 8259 (pas de recherche de sous-chaîne).
//! - Profondeur maximale bornée ([`MAX_JSON_DEPTH`] = 32) contre les dénis de service.
//! - Rejet strict des clés dupliquées dans un objet JSON (anti-smuggling).
//! - Rejet des caractères de contrôle non échappés (`0x00..=0x1F`) et des surrogates
//!   UTF-16 non appariés dans `\uXXXX`.
//! - Parsing numérique strict rejetant les zéros de tête, les queues invalides et
//!   les dépassements silencieux.
//! - Sérialisation RFC 8259 échappant tous les caractères de contrôle `0x00..=0x1F`.

use crate::error::{Error, Result};
use std::collections::BTreeMap;

/// Profondeur maximale d'imbrication acceptée pour les objets et tableaux JSON.
pub const MAX_JSON_DEPTH: usize = 32;

/// Taille maximale d'un document JSON parsé (octets). Les charges du
/// protocole sont bien plus petites (signal ≤ 768, reçu ≤ 768, GATT ≤ 770) ;
/// ce plafond borne l'allocation quand `parse_json` reçoit une entrée
/// radio/réseau non fiable sans borne propre (passe d'attaque 2026-12-14).
pub const MAX_JSON_BYTES: usize = 65_536;

/// Valeur JSON RFC 8259.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i128),
    Float(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn is_null(&self) -> bool {
        matches!(self, JsonValue::Null)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            JsonValue::Int(n) => u64::try_from(*n).ok(),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        match self {
            JsonValue::Int(n) => u32::try_from(*n).ok(),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(arr) => Some(arr.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            JsonValue::Object(obj) => Some(obj),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.as_object().and_then(|obj| obj.get(key))
    }

    /// Interprétation « truthy » utilisée par la règle d'or PERIMETER (SPEC.md §4)
    /// pour traiter tout drapeau inconnu actif comme `no-retain: true`.
    pub fn is_truthy(&self) -> bool {
        match self {
            JsonValue::Null => false,
            JsonValue::Bool(b) => *b,
            JsonValue::Int(n) => *n != 0,
            JsonValue::Float(x) => *x != 0.0 && !x.is_nan(),
            JsonValue::String(s) => !s.is_empty(),
            JsonValue::Array(a) => !a.is_empty(),
            JsonValue::Object(o) => !o.is_empty(),
        }
    }

    /// Sérialise cette valeur en JSON RFC 8259 compact.
    pub fn to_json(&self) -> String {
        to_json_string(self)
    }
}

/// Parse un document JSON RFC 8259 complet.
pub fn parse_json(input: &str) -> Result<JsonValue> {
    if input.len() > MAX_JSON_BYTES {
        return Err(Error::InvalidJson(format!(
            "document JSON de {} octets, maximum {MAX_JSON_BYTES}",
            input.len()
        )));
    }
    let mut parser = Parser::new(input);
    parser.skip_ws();
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(Error::InvalidJson(format!(
            "caractères inattendus après la valeur racine à l'octet {}",
            parser.pos
        )));
    }
    Ok(value)
}

/// Échappe une chaîne pour un littéral JSON RFC 8259 (sans guillemets englobants).
/// Échappe `"`, `\` et tous les caractères de contrôle `0x00..=0x1F`.
pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) <= 0x1F => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            other => out.push(other),
        }
    }
    out
}

/// Sérialise une [`JsonValue`] en JSON RFC 8259 compact.
pub fn to_json_string(val: &JsonValue) -> String {
    let mut out = String::new();
    write_json_value(val, &mut out);
    out
}

fn write_json_value(val: &JsonValue, out: &mut String) {
    match val {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(true) => out.push_str("true"),
        JsonValue::Bool(false) => out.push_str("false"),
        JsonValue::Int(n) => {
            use std::fmt::Write as _;
            let _ = write!(out, "{n}");
        }
        JsonValue::Float(x) => {
            if x.is_finite() {
                use std::fmt::Write as _;
                let _ = write!(out, "{x}");
            } else {
                out.push_str("null");
            }
        }
        JsonValue::String(s) => {
            out.push('"');
            out.push_str(&escape_json_str(s));
            out.push('"');
        }
        JsonValue::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json_value(item, out);
            }
            out.push(']');
        }
        JsonValue::Object(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('"');
                out.push_str(&escape_json_str(k));
                out.push_str("\":");
                write_json_value(v, out);
            }
            out.push('}');
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            src,
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue> {
        self.skip_ws();
        let Some(b) = self.peek() else {
            return Err(Error::InvalidJson("fin d'entrée inattendue".to_string()));
        };
        match b {
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b'"' => self.parse_string().map(JsonValue::String),
            b't' => self.parse_literal(b"true", JsonValue::Bool(true)),
            b'f' => self.parse_literal(b"false", JsonValue::Bool(false)),
            b'n' => self.parse_literal(b"null", JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => Err(Error::InvalidJson(format!(
                "caractère inattendu 0x{b:02x} à l'octet {}",
                self.pos
            ))),
        }
    }

    fn parse_literal(&mut self, expected: &[u8], value: JsonValue) -> Result<JsonValue> {
        if self.bytes[self.pos..].starts_with(expected) {
            self.pos += expected.len();
            Ok(value)
        } else {
            Err(Error::InvalidJson(format!(
                "littéral invalide à l'octet {}",
                self.pos
            )))
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue> {
        if depth > MAX_JSON_DEPTH {
            return Err(Error::InvalidJson(format!(
                "profondeur JSON maximale dépassée ({MAX_JSON_DEPTH})"
            )));
        }
        self.pos += 1; // '{'
        self.skip_ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(Error::InvalidJson(format!(
                    "clé de chaîne attendue dans l'objet à l'octet {}",
                    self.pos
                )));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(Error::InvalidJson(format!(
                    "':' attendu après la clé \"{key}\" à l'octet {}",
                    self.pos
                )));
            }
            self.pos += 1; // ':'
            let value = self.parse_value(depth)?;
            if map.insert(key.clone(), value).is_some() {
                return Err(Error::InvalidJson(format!(
                    "clé JSON dupliquée rejetée : \"{key}\""
                )));
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(map));
                }
                _ => {
                    return Err(Error::InvalidJson(format!(
                        "',' ou '}}' attendu dans l'objet à l'octet {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue> {
        if depth > MAX_JSON_DEPTH {
            return Err(Error::InvalidJson(format!(
                "profondeur JSON maximale dépassée ({MAX_JSON_DEPTH})"
            )));
        }
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let value = self.parse_value(depth)?;
            items.push(value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => {
                    return Err(Error::InvalidJson(format!(
                        "',' ou ']' attendu dans le tableau à l'octet {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<String> {
        if self.peek() != Some(b'"') {
            return Err(Error::InvalidJson("guillemet attendu".to_string()));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let Some(esc) = self.peek() else {
                        return Err(Error::InvalidJson("échappement tronqué".to_string()));
                    };
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                // Paire de substitution UTF-16 (high surrogate) : doit être suivie de \uDC00..=\uDFFF.
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return Err(Error::InvalidJson(
                                        "surrogate UTF-16 haut non apparié".to_string(),
                                    ));
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(Error::InvalidJson(
                                        "surrogate UTF-16 bas invalide".to_string(),
                                    ));
                                }
                                let cp = 0x10000
                                    + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                let ch = char::from_u32(cp).ok_or_else(|| {
                                    Error::InvalidJson("point de code Unicode invalide".to_string())
                                })?;
                                out.push(ch);
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                return Err(Error::InvalidJson(
                                    "surrogate UTF-16 bas isolé".to_string(),
                                ));
                            } else {
                                let ch = char::from_u32(code as u32).ok_or_else(|| {
                                    Error::InvalidJson("point de code Unicode invalide".to_string())
                                })?;
                                out.push(ch);
                            }
                        }
                        _ => {
                            return Err(Error::InvalidJson(format!(
                                "séquence d'échappement invalide '\\{}'",
                                esc as char
                            )));
                        }
                    }
                }
                0x00..=0x1F => {
                    return Err(Error::InvalidJson(format!(
                        "caractère de contrôle non échappé 0x{b:02x} dans une chaîne"
                    )));
                }
                _ => {
                    // Copie un caractère UTF-8 complet depuis `&self.src[self.pos..]`.
                    let ch = self.src[self.pos..].chars().next().ok_or_else(|| {
                        Error::InvalidJson("UTF-8 invalide dans une chaîne".to_string())
                    })?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        Err(Error::InvalidJson("chaîne JSON non fermée".to_string()))
    }

    fn parse_hex4(&mut self) -> Result<u16> {
        let Some(slice) = self.bytes.get(self.pos..self.pos + 4) else {
            return Err(Error::InvalidJson(
                "échappement \\uXXXX tronqué".to_string(),
            ));
        };
        let mut val: u16 = 0;
        for &b in slice {
            let d = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => {
                    return Err(Error::InvalidJson(
                        "caractère non hexadécimal dans \\uXXXX".to_string(),
                    ));
                }
            };
            val = (val << 4) | d;
        }
        self.pos += 4;
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<JsonValue> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                // RFC 8259 interdit les zéros de tête comme `01`.
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(Error::InvalidJson(
                        "zéro de tête interdit dans un nombre JSON".to_string(),
                    ));
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => {
                return Err(Error::InvalidJson(format!(
                    "nombre JSON invalide à l'octet {start}"
                )));
            }
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(Error::InvalidJson(
                    "chiffre attendu après le point décimal".to_string(),
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(Error::InvalidJson(
                    "chiffre attendu dans l'exposant".to_string(),
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let raw = &self.src[start..self.pos];
        if is_float {
            let f: f64 = raw
                .parse()
                .map_err(|_| Error::InvalidJson(format!("flottant invalide : {raw}")))?;
            if !f.is_finite() {
                return Err(Error::InvalidJson(format!("flottant non fini : {raw}")));
            }
            Ok(JsonValue::Float(f))
        } else {
            let n: i128 = raw
                .parse()
                .map_err(|_| Error::InvalidJson(format!("entier hors bornes : {raw}")))?;
            Ok(JsonValue::Int(n))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_primitives_and_escapes() {
        let v = parse_json(
            r#"{"s":"a\nb\tc\"\\\/\u0041\uD83D\uDE00","n":42,"neg":-7,"f":3.5,"t":true,"z":null}"#,
        )
        .expect("parse valide");
        assert_eq!(
            v.get("s").and_then(JsonValue::as_str),
            Some("a\nb\tc\"\\/A😀")
        );
        assert_eq!(v.get("n").and_then(JsonValue::as_u64), Some(42));
        assert_eq!(v.get("neg").and_then(JsonValue::as_u64), None);
        assert_eq!(v.get("t").and_then(JsonValue::as_bool), Some(true));
        assert!(v.get("z").is_some_and(JsonValue::is_null));
    }

    #[test]
    fn rejects_duplicate_keys() {
        let err = parse_json(r#"{"a":1,"a":2}"#).unwrap_err();
        assert!(matches!(err, Error::InvalidJson(_)));
    }

    #[test]
    fn enforces_max_depth() {
        let deep = "[".repeat(MAX_JSON_DEPTH + 1) + &"]".repeat(MAX_JSON_DEPTH + 1);
        assert!(parse_json(&deep).is_err());
        let ok = "[".repeat(MAX_JSON_DEPTH) + &"]".repeat(MAX_JSON_DEPTH);
        assert!(parse_json(&ok).is_ok());
    }

    #[test]
    fn rejects_malformed_numbers_and_control_chars() {
        assert!(parse_json("01").is_err());
        assert!(parse_json("123abc").is_err());
        assert!(parse_json("1.").is_err());
        assert!(parse_json("1e").is_err());
        assert!(parse_json("\"\x07\"").is_err());
        assert!(parse_json(r#""\uD800""#).is_err());
        assert!(parse_json(r#"{"a":1,}"#).is_err());
    }

    #[test]
    fn escapes_all_control_characters() {
        let raw = "x\x00\x08\x0c\n\r\t\x1f\"\\";
        let escaped = escape_json_str(raw);
        let parsed = parse_json(&format!("\"{escaped}\"")).expect("round-trip");
        assert_eq!(parsed.as_str(), Some(raw));
    }
}
