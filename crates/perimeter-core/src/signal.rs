//! Signal PERIMETER-1 / PERIMETER-2 : parsing strict, validation,
//! chaînes canoniques v1/v2/v3, fusion multi-signaux et signatures HMAC / Ed25519.
//!
//! Spécifications : `../../docs/specs/SPEC.md` et `../../docs/specs/SPEC-V2.md`.

use crate::crypto::{
    ct_eq, hex_decode, hex_encode, hmac_sha256, sha256, sign_ed25519_bytes, verify_ed25519_bytes,
    Ed25519PublicKey, Ed25519SecretKey, Ed25519Signature,
};

/// Durée de vie maximale d'un signal, en secondes (SPEC.md §3.1, durcissement
/// 2026-12-14) : `expires_at - issued_at <= 3600`, `issued_at` obligatoire.
/// C'est aussi le mécanisme de révocation : pas de liste centrale, on cesse
/// d'émettre et le dernier signal meurt en au plus une heure.
pub const MAX_SIGNAL_LIFETIME_SECS: u64 = 3600;
/// Nombre maximal d'entrées `allow` dans un signal.
pub const MAX_ALLOW_ENTRIES: usize = 8;
/// Taille maximale du JSON d'un signal, quel que soit le transport (octets).
/// 768 et non 512 : la forme complète durcie (subject 128 bits, une entrée
/// `allow` authentifiée avec empreinte de clé, clé de fenêtre Ed25519 +
/// signature) mesure ~582 octets en JSON compact — un plafond de 512 la
/// rendait impossible. La borne reste stricte contre les abus ; 8 entrées
/// `allow` authentifiées ne tiennent pas dans la forme signée, la limite
/// effective est donc plus basse (assumé, SPEC.md §3.1).
pub const MAX_SIGNAL_JSON_BYTES: usize = 768;
/// Période maximale de rotation des identifiants émis et de la clé de fenêtre
/// présentée (15 minutes, SPEC-V2.md §2.4) : `subject`, `ephemeral_id`, adresse
/// MAC (via l'OS) et clé présentée tournent ensemble, au même instant.
pub const IDENTIFIER_ROTATION_SECS: u64 = 15 * 60;
/// Tolérance d'horloge maximale acceptée par la validation (120 s,
/// spec-hardening I-17). Toute valeur supérieure passée par l'appelant est
/// **plafonnée** à cette borne : un `max_skew_secs` énorme ne doit pas
/// ressusciter un signal expiré depuis des heures (rejeu post-expiration).
pub const MAX_CLOCK_SKEW_SECS: u64 = CLOCK_TOLERANCE_SECS;
/// Tolérance d'horloge normative (spec-hardening I-17, issue #12) : ±120 s,
/// bornes **incluses**, appliquée symétriquement à la fenêtre de validité
/// (`issued_at`/`expires_at`) par les appareils qui honorent un signal et par
/// la vérification de reçu par défaut. Sémantique exacte :
/// - valide si `now + 120 >= issued_at` **et** `now <= expires_at + 120`
///   (à ±119 s et ±120 s : valide ; à ±121 s : invalide) ;
/// - elle ne prolonge **ni** la durée de vie maximale du signal
///   (`expires_at - issued_at <= 3600`, vérifiée au parse), **ni** une
///   exemption `allow` (`until` reste une borne exacte, voir
///   [`Signal::allows_authenticated`]) : elle élargit la protection,
///   jamais l'exemption ;
/// - elle ne s'applique jamais à la validité d'une signature elle-même.
/// Un appelant peut choisir une tolérance plus stricte (jusqu'à 0) via
/// [`Signal::validate_at`] ; appliquer plus de 120 s n'est pas conforme.
pub const CLOCK_TOLERANCE_SECS: u64 = 120;
use crate::error::{Error, Result};
use crate::json::{escape_json_str, parse_json, JsonValue};

/// Noms JSON des 4 drapeaux, dans l'ordre canonique fixe utilisé partout
/// (bitmask signal/BLE, statuts gradués du reçu SPEC-V2.md §5) :
/// `no-face`, `no-voice`, `no-identify`, `no-retain`.
pub const FLAG_NAMES: [&str; 4] = ["no-face", "no-voice", "no-identify", "no-retain"];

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

    /// Les 4 drapeaux dans l'ordre canonique [`FLAG_NAMES`].
    pub fn to_array(self) -> [bool; 4] {
        [self.no_face, self.no_voice, self.no_identify, self.no_retain]
    }

    /// Reconstruit depuis l'ordre canonique [`FLAG_NAMES`].
    pub fn from_array(flags: [bool; 4]) -> Self {
        Flags {
            no_face: flags[0],
            no_voice: flags[1],
            no_identify: flags[2],
            no_retain: flags[3],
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
///
/// Durcissement 2026-12-14 (SPEC.md §5) : une entrée n'est honorée que si elle
/// nomme aussi l'empreinte de la clé publique du lieu autorisé
/// (`place_key_hash`) et que le capteur prouve la possession de cette clé
/// (reçu signé vérifiable). Une entrée sans `place_key_hash` — signaux
/// anciens ou fabriqués — est **ignorée**, jamais honorée sur la seule
/// prononciation du mot `scope`. Elle ne lève que `no-face` et `no-voice`,
/// jamais `no-identify` ni `no-retain`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowEntry {
    /// Ex. `"doctor"`, `"school-camera"`, `"gym"` (charset token, voir
    /// [`check_canonical_token`]).
    pub scope: String,
    /// Horodatage Unix (secondes) après lequel l'autorisation expire.
    /// Doit être `<= expires_at` du signal : un `allow` ne survit jamais au
    /// signal qui le porte (donc au plus 1 heure, pas 24 h).
    pub until: u64,
    /// SHA-256 hex (64 car.) de la clé publique Ed25519 du lieu autorisé.
    /// `None` = entrée non authentifiée, ignorée par toute décision.
    pub place_key_hash: Option<String>,
}

impl AllowEntry {
    /// Entrée non authentifiée : parsée et transportée, mais **jamais
    /// honorée** (compatibilité de lecture des signaux anciens).
    pub fn new(scope: impl Into<String>, until: u64) -> Self {
        AllowEntry { scope: scope.into(), until, place_key_hash: None }
    }

    /// Entrée authentifiée, liée à la clé publique du lieu autorisé.
    pub fn for_place(scope: impl Into<String>, until: u64, place_key: &Ed25519PublicKey) -> Self {
        AllowEntry {
            scope: scope.into(),
            until,
            place_key_hash: Some(place_key_hash(place_key)),
        }
    }
}

/// Empreinte d'une clé publique de lieu : SHA-256 hex des 32 octets de la clé.
/// C'est cette empreinte — jamais un nom de lieu en clair supplémentaire —
/// qu'une entrée `allow` nomme.
pub fn place_key_hash(place_key: &Ed25519PublicKey) -> String {
    hex_encode(&sha256(&place_key.0))
}

/// Vérifie qu'un jeton canonique (`subject`, `allow.scope`, `place_id`)
/// matche `^[a-z0-9][a-z0-9-]{0,63}$` (SPEC.md §3.2). Défense en profondeur :
/// la canonique signée v3 est déjà préfixée par les longueurs, mais un charset
/// fermé supprime toute ambiguïté dans les formes textuelles héritées et les
/// journaux, et borne la taille des champs.
pub(crate) fn check_canonical_token(value: &str, field: &str) -> Result<()> {
    let bytes = value.as_bytes();
    let ok = !bytes.is_empty()
        && bytes.len() <= 64
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
    if !ok {
        return Err(Error::InvalidCanonicalField(format!(
            "{field} doit matcher ^[a-z0-9][a-z0-9-]{{0,63}}$"
        )));
    }
    Ok(())
}

/// Un signal PERIMETER-1 / PERIMETER-2.
///
/// `subject` est un identifiant **éphémère et pseudonyme** aléatoire
/// (≥ 128 bits, ex. `"ephemeral-<32 hex>"` dérivé par
/// [`crate::ble::EphemeralIdRotator`]), jamais choisi par l'utilisateur,
/// jamais un nom, jamais une photo, jamais une empreinte faciale. Il tourne
/// avec `ephemeral_id`, l'adresse MAC et la clé présentée, au plus toutes
/// les 15 minutes ([`IDENTIFIER_ROTATION_SECS`]).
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
    /// Construit un signal expirant à `expires_at`, émis exactement
    /// [`MAX_SIGNAL_LIFETIME_SECS`] plus tôt (fenêtre maximale). Préférer
    /// [`Signal::new_at`] quand l'instant d'émission réel est connu : la
    /// rotation normale réémet toutes les 15 minutes avec
    /// `expires_at` = fin de la fenêtre courante.
    pub fn new(subject: impl Into<String>, flags: Flags, expires_at: u64) -> Self {
        Signal::new_at(
            subject,
            flags,
            expires_at.saturating_sub(MAX_SIGNAL_LIFETIME_SECS),
            expires_at,
        )
    }

    /// Construit un signal émis à `issued_at` (obligatoire) et expirant à
    /// `expires_at`. La validation rejette toute durée > 1 heure.
    pub fn new_at(
        subject: impl Into<String>,
        flags: Flags,
        issued_at: u64,
        expires_at: u64,
    ) -> Self {
        Signal {
            version: "PERIMETER-1".to_string(),
            subject: subject.into(),
            flags,
            allow: Vec::new(),
            expires_at,
            issued_at: Some(issued_at),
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
        check_canonical_token(&self.subject, "subject")?;

        // Durée de vie bornée (révocation = expiration courte + arrêt
        // d'émission ; aucune liste centrale). `issued_at` est obligatoire.
        let issued = self.issued_at.ok_or(Error::MissingField("issued_at"))?;
        if self.expires_at <= issued
            || self.expires_at - issued > MAX_SIGNAL_LIFETIME_SECS
        {
            return Err(Error::InvalidCanonicalField(format!(
                "durée de vie du signal hors bornes : expires_at - issued_at doit être dans 1..={MAX_SIGNAL_LIFETIME_SECS}"
            )));
        }
        if self.expires_at > u64::from(u32::MAX) {
            return Err(Error::TimestampOutOfRange(self.expires_at));
        }

        if self.allow.len() > MAX_ALLOW_ENTRIES {
            return Err(Error::InvalidFlag(format!(
                "allow : {} entrées, maximum {MAX_ALLOW_ENTRIES}",
                self.allow.len()
            )));
        }
        let mut seen: Vec<(&str, u64, Option<&str>)> = Vec::with_capacity(self.allow.len());
        for a in &self.allow {
            check_canonical_token(&a.scope, "allow.scope")?;
            if a.until < issued || a.until > self.expires_at {
                return Err(Error::InvalidFlag(
                    "allow.until doit être dans [issued_at, expires_at]".to_string(),
                ));
            }
            if let Some(hash) = &a.place_key_hash {
                let decoded = hex_decode(hash).filter(|b| b.len() == 32);
                if decoded.is_none() || *hash != hash.to_ascii_lowercase() {
                    return Err(Error::InvalidFlag(
                        "allow.place_key_hash doit être 64 caractères hex minuscules (SHA-256)"
                            .to_string(),
                    ));
                }
            }
            let key = (a.scope.as_str(), a.until, a.place_key_hash.as_deref());
            if seen.contains(&key) {
                return Err(Error::InvalidFlag("allow : entrée dupliquée".to_string()));
            }
            seen.push(key);
        }

        if let Some(sig) = &self.signature {
            if *sig != sig.to_ascii_lowercase()
                || hex_decode(sig).is_none_or(|b| b.len() != 32)
            {
                return Err(Error::InvalidFlag(
                    "signature HMAC doit être 64 caractères hex".to_string(),
                ));
            }
        }
        match self.sig_alg.as_deref() {
            None | Some("hmac-sha256") => {
                // Cohérence anti-downgrade/confusion : des champs Ed25519
                // sans `sig_alg: "ed25519"` rendent le signal invalide,
                // ils ne sont jamais silencieusement ignorés.
                if self.public_key.is_some() || self.signature_v2.is_some() {
                    return Err(Error::InvalidFlag(
                        "public_key/signature_v2 présents sans sig_alg ed25519".to_string(),
                    ));
                }
            }
            Some("ed25519") => {
                match &self.public_key {
                    Some(k) => {
                        // Hex minuscule obligatoire : une même clé en
                        // majuscules donnerait une canonique v3 / un
                        // signal_hash différents (différentiel Rust/JS,
                        // passe d'attaque 2026-12-14).
                        if *k != k.to_ascii_lowercase() {
                            return Err(Error::InvalidFlag(
                                "public_key doit être 64 caractères hex minuscules".to_string(),
                            ));
                        }
                        Ed25519PublicKey::from_hex(k)?;
                    }
                    None => return Err(Error::MissingField("public_key")),
                }
                match &self.signature_v2 {
                    Some(sig) => {
                        if *sig != sig.to_ascii_lowercase() {
                            return Err(Error::InvalidFlag(
                                "signature_v2 doit être 128 caractères hex minuscules"
                                    .to_string(),
                            ));
                        }
                        Ed25519Signature::from_hex(sig)?;
                    }
                    None => return Err(Error::MissingField("signature_v2")),
                }
            }
            Some(alg) => {
                return Err(Error::InvalidFlag(format!("sig_alg inconnu : {alg}")));
            }
        }
        Ok(())
    }

    /// Vérifie la cohérence et la fenêtre temporelle du signal à `now_unix`
    /// avec une tolérance d'horloge `max_skew_secs`.
    pub fn validate_at(&self, now_unix: u64, max_skew_secs: u64) -> Result<()> {
        let max_skew_secs = max_skew_secs.min(MAX_CLOCK_SKEW_SECS);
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

    /// Vérifie la fenêtre de validité avec la tolérance d'horloge normative
    /// [`CLOCK_TOLERANCE_SECS`] (±120 s, bornes incluses, I-17) : c'est le
    /// contrôle qu'un appareil qui honore le signal doit appliquer par défaut.
    pub fn validate_with_clock_tolerance(&self, now_unix: u64) -> Result<()> {
        self.validate_at(now_unix, CLOCK_TOLERANCE_SECS)
    }

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at
    }

    /// Compatibilité de lecture : sans preuve de possession de la clé du
    /// lieu, un `scope` prononcé ne vaut **rien**. Retourne donc toujours
    /// `false` depuis le durcissement 2026-12-14 — utiliser
    /// [`Signal::allows_authenticated`]. Ne jamais réintroduire une
    /// exemption sur le seul mot `scope`.
    pub fn allows(&self, _scope: &str, _now_unix: u64) -> bool {
        false
    }

    /// `true` si une entrée `allow` authentifiée autorise `scope` pour le
    /// lieu détenant la clé `place_key`, à `now_unix` dans la fenêtre.
    ///
    /// **Le signal doit en outre porter une signature Ed25519 de fenêtre
    /// vérifiée** (passe d'attaque 2026-12-14) : `place_key_hash` est
    /// l'empreinte d'une clé *publique*, donc publique — sans signature du
    /// signal, n'importe quel relais pouvait injecter une entrée `allow`
    /// nommant le lieu et lever le floutage (ou dégrader un signal signé en
    /// signal non signé augmenté d'un `allow`). Un signal non signé ou
    /// signé HMAC (invérifiable par un tiers) ne lève donc jamais rien ;
    /// sans le feature `ed25519`, aucune exemption n'est accordée
    /// (fail-safe : flouter). L'appelant (capteur) doit en outre prouver la
    /// possession du secret du lieu par un reçu signé vérifiable.
    /// La tolérance d'horloge (I-17) n'élargit jamais cette exemption :
    /// `now_unix` doit être dans `[issued_at, until]` exactement.
    pub fn allows_authenticated(
        &self,
        scope: &str,
        place_key: &Ed25519PublicKey,
        now_unix: u64,
    ) -> bool {
        self.allows_authenticated_inner(Some(scope), place_key, now_unix)
    }

    /// Variante sans `scope`, pour vérifier une exemption déclarée dans un
    /// reçu gradué (SPEC-V2.md §5) : le reçu ne recopie pas le `scope`
    /// (il peut révéler un contexte, ex. santé), donc la vérification lie
    /// l'exemption à la **clé du lieu** — une entrée `allow` authentifiée
    /// nommant l'empreinte de `place_key`, dans sa fenêtre exacte, sur un
    /// signal Ed25519 vérifié — jamais au mot prononcé. Mêmes garde-fous
    /// que [`Signal::allows_authenticated`].
    pub fn allows_authenticated_any_scope(
        &self,
        place_key: &Ed25519PublicKey,
        now_unix: u64,
    ) -> bool {
        self.allows_authenticated_inner(None, place_key, now_unix)
    }

    fn allows_authenticated_inner(
        &self,
        scope: Option<&str>,
        place_key: &Ed25519PublicKey,
        now_unix: u64,
    ) -> bool {
        if self.validate(now_unix).is_err() {
            return false;
        }
        if !matches!(self.verify_ed25519_signal(), Ok(true)) {
            return false;
        }
        let expected = place_key_hash(place_key);
        self.allow.iter().any(|a| {
            scope.is_none_or(|sc| a.scope == sc)
                && now_unix <= a.until
                && a.place_key_hash
                    .as_deref()
                    .is_some_and(|h| ct_eq(h.as_bytes(), expected.as_bytes()))
        })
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

    /// Chaîne canonique v1 **héritée** (champs séparés par `|`) : conservée
    /// uniquement pour lire/déboguer les anciens vecteurs. Elle n'est plus
    /// signée ni vérifiée depuis le durcissement 2026-12-14 — la forme
    /// signée est [`Signal::canonical_v3`], préfixée par les longueurs.
    /// Ne jamais l'utiliser pour une nouvelle signature.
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

    /// Chaîne canonique v2 **héritée** : conservée uniquement pour
    /// lire/déboguer les anciens vecteurs. Elle n'est plus signée ni
    /// vérifiée (voir [`Signal::canonical_string`]).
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

    /// Représentation canonique v3 — **la seule forme signée** depuis le
    /// durcissement 2026-12-14 (HMAC comme Ed25519).
    ///
    /// Framing binaire sans ambiguïté : domaine `PERIMETER-3\0`, chaque
    /// chaîne variable préfixée par sa longueur u32 BE, entiers u64 BE,
    /// drapeaux en un octet, entrées `allow` triées par
    /// `(scope, until, place_key_hash)` et comptées. Lie explicitement
    /// `issued_at`, `expires_at`, l'algorithme effectif et la clé publique
    /// présentée : deux signaux différents ne peuvent pas produire les
    /// mêmes octets signés, et modifier `issued_at` invalide la signature.
    /// Les signatures antérieures au durcissement (canoniques v1/v2 à
    /// séparateurs) sont invalides — rupture assumée, avant tout pilote.
    pub fn canonical_v3(&self) -> Vec<u8> {
        if self.sig_alg.as_deref() == Some("ed25519") {
            self.canonical_v3_for("ed25519", self.public_key.as_deref())
        } else {
            self.canonical_v3_for("hmac-sha256", None)
        }
    }

    /// Canonique v3 pour un algorithme et une clé présentée explicites
    /// (signature Ed25519 avant que les champs du signal soient remplis).
    pub(crate) fn canonical_v3_for(&self, sig_alg: &str, public_key_hex: Option<&str>) -> Vec<u8> {
        let mut out = Vec::with_capacity(192);
        out.extend_from_slice(b"PERIMETER-3\0");
        write_lp_str(&mut out, &self.version);
        write_lp_str(&mut out, &self.subject);
        out.push(self.flags.to_bitmask());
        // `issued_at` obligatoire : 0 marque « absent », signal invalide par
        // ailleurs — la canonique reste définie et sans collision.
        out.extend_from_slice(&self.issued_at.unwrap_or(0).to_be_bytes());
        out.extend_from_slice(&self.expires_at.to_be_bytes());
        write_lp_str(&mut out, sig_alg);
        // Hex normalisé en minuscules dans la canonique : la même clé /
        // empreinte écrite en majuscules ne doit pas produire d'autres
        // octets signés ni un autre signal_hash (défense en profondeur,
        // validate_structure rejette déjà les majuscules).
        let public_key_norm = public_key_hex.map(|k| k.to_ascii_lowercase());
        write_lp_opt_str(&mut out, public_key_norm.as_deref());
        let mut allow_sorted: Vec<(&str, u64, Option<String>)> = self
            .allow
            .iter()
            .map(|a| {
                (
                    a.scope.as_str(),
                    a.until,
                    a.place_key_hash.as_ref().map(|h| h.to_ascii_lowercase()),
                )
            })
            .collect();
        allow_sorted.sort_unstable();
        out.extend_from_slice(&(allow_sorted.len() as u32).to_be_bytes());
        for (scope, until, hash) in &allow_sorted {
            write_lp_str(&mut out, scope);
            out.extend_from_slice(&until.to_be_bytes());
            write_lp_opt_str(&mut out, hash.as_deref());
        }
        out
    }

    /// Signe le signal avec une clé secrète (HMAC-SHA-256, hex).
    pub fn sign(&mut self, key: &[u8]) {
        let mac = hmac_sha256(key, &self.canonical_v3_for("hmac-sha256", None));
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
        let expected = hmac_sha256(key, &self.canonical_v3_for("hmac-sha256", None));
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
                match &a.place_key_hash {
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
                }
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
    /// sous la limite GATT de 770 octets (`SPEC-GATT.md` §2.2).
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
                match &a.place_key_hash {
                    Some(hash) => {
                        let _ = write!(
                            out,
                            "{{\"scope\":\"{}\",\"until\":{},\"place_key_hash\":\"{}\"}}",
                            escape_json_str(&a.scope),
                            a.until,
                            escape_json_str(hash)
                        );
                    }
                    None => {
                        let _ = write!(
                            out,
                            "{{\"scope\":\"{}\",\"until\":{}}}",
                            escape_json_str(&a.scope),
                            a.until
                        );
                    }
                }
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
        if input.len() > MAX_SIGNAL_JSON_BYTES {
            return Err(Error::InvalidJson(format!(
                "signal JSON de {} octets, maximum {MAX_SIGNAL_JSON_BYTES} quel que soit le transport",
                input.len()
            )));
        }
        let root = parse_json(input)?;
        let obj = root
            .as_object()
            .ok_or_else(|| Error::InvalidJson("le signal doit être un objet JSON".to_string()))?;

        let version = match obj.get("version") {
            Some(v) if !v.is_null() => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("version doit être une chaîne".to_string()))?
                .to_string(),
            _ => return Err(Error::MissingField("version")),
        };
        if version != "PERIMETER-1" {
            return Err(Error::UnsupportedVersion(version));
        }

        let subject = match obj.get("subject") {
            Some(v) if !v.is_null() => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("subject doit être une chaîne".to_string()))?
                .to_string(),
            _ => return Err(Error::MissingField("subject")),
        };

        let expires_at = match obj.get("expires_at") {
            Some(v) if !v.is_null() => v.as_u64().ok_or_else(|| {
                Error::InvalidJson("expires_at doit être un entier positif u64".to_string())
            })?,
            _ => return Err(Error::MissingField("expires_at")),
        };

        let flags = parse_flags_object(obj.get("flags"))?;
        let allow = parse_allow_array(obj.get("allow"))?;

        // `issued_at` obligatoire (durée de vie bornée, révocation par
        // expiration) : absent ou `null` = signal invalide, pas « inconnu ».
        let issued_at = match obj.get("issued_at") {
            None | Some(JsonValue::Null) => return Err(Error::MissingField("issued_at")),
            Some(v) => Some(v.as_u64().ok_or_else(|| {
                Error::InvalidJson("issued_at doit être un entier positif u64".to_string())
            })?),
        };

        // `pairing` n'est pas un champ du signal v1 (mode scène par
        // construction), mais une revendication explicite d'un autre mode
        // — `"person"` — ne doit jamais être silencieusement ignorée.
        match obj.get("pairing") {
            None | Some(JsonValue::Null) => {}
            Some(v) if v.as_str() == Some("scene") => {}
            Some(_) => {
                return Err(Error::InvalidJson(
                    "pairing doit valoir \"scene\" en v1 (pas de mode par personne)".to_string(),
                ))
            }
        }

        // Hex normalisé en minuscules au parse (parité sdk-web) : la forme
        // canonique v3 lie ces chaînes, deux casses du même signal ne
        // doivent pas produire deux formes signées différentes.
        let signature = parse_opt_string(obj.get("signature"), "signature")?
            .map(|h| h.to_ascii_lowercase());
        let sig_alg = parse_opt_string(obj.get("sig_alg"), "sig_alg")?;
        let public_key = parse_opt_string(obj.get("public_key"), "public_key")?
            .map(|h| h.to_ascii_lowercase());
        let signature_v2 = parse_opt_string(obj.get("signature_v2"), "signature_v2")?
            .map(|h| h.to_ascii_lowercase());

        let signal = Signal {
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
        };
        // Parse = validation structurelle complète (parité `parseSignal`
        // sdk-web) : un signal parsé est un signal structurellement valide
        // (charset, durée de vie, `allow`, cohérence sig_alg/clé/signature).
        // Sans ceci, Rust acceptait au parse ce que le SDK rejetait —
        // exactement le différentiel de parseur I-04 que les vecteurs
        // normatifs (sdk-web/test-vectors/) épinglent désormais.
        signal.validate_structure()?;
        Ok(signal)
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
            if arr.len() > MAX_ALLOW_ENTRIES {
                return Err(Error::InvalidJson(format!(
                    "allow : {} entrées, maximum {MAX_ALLOW_ENTRIES}",
                    arr.len()
                )));
            }
            let mut out = Vec::with_capacity(arr.len());
            for entry in arr {
                let obj = entry.as_object().ok_or_else(|| {
                    Error::InvalidJson("chaque entrée allow doit être un objet JSON".to_string())
                })?;
                let scope = match obj.get("scope") {
                    None | Some(JsonValue::Null) => {
                        return Err(Error::MissingField("allow.scope"))
                    }
                    Some(v) => v
                        .as_str()
                        .ok_or_else(|| {
                            Error::InvalidJson("allow.scope doit être une chaîne".to_string())
                        })?
                        .to_string(),
                };
                let until = match obj.get("until") {
                    None | Some(JsonValue::Null) => {
                        return Err(Error::MissingField("allow.until"))
                    }
                    Some(v) => v.as_u64().ok_or_else(|| {
                        Error::InvalidJson(
                            "allow.until doit être un entier positif u64".to_string(),
                        )
                    })?,
                };
                let place_key_hash = parse_opt_string(
                    obj.get("place_key_hash"),
                    "allow.place_key_hash",
                )?
                .map(|h| h.to_ascii_lowercase());
                out.push(AllowEntry { scope, until, place_key_hash });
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

/// Signe un signal en Ed25519 sur la canonique v3 (`../../docs/specs/SPEC-V2.md` §4.2).
pub fn sign_ed25519(signal: &Signal, secret: &Ed25519SecretKey) -> Result<Ed25519Signature> {
    let public_key = secret.public_key()?;
    let message = signal.canonical_v3_for("ed25519", Some(&public_key.to_hex()));
    sign_ed25519_bytes(&message, secret)
}

/// Vérifie une signature Ed25519 de manière stricte (`verify_strict`) sur la canonique v3.
pub fn verify_ed25519(
    signal: &Signal,
    public_key: &Ed25519PublicKey,
    signature: &Ed25519Signature,
) -> Result<bool> {
    let message = signal.canonical_v3_for("ed25519", Some(&public_key.to_hex()));
    verify_ed25519_bytes(&message, public_key, signature)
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
            place_key_hash: None,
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
        let json = r#"{"version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":false,"no-voice":false,"no-identify":false,"no-retain":false,"no-gait":true},"issued_at":1798761600,"expires_at":1798765200}"#;
        let s = Signal::from_json(json).unwrap();
        assert!(s.flags.no_retain);
        assert!(!s.flags.no_face);

        let falsy = r#"{"version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":false,"no-retain":false,"no-gait":false},"issued_at":1798761600,"expires_at":1798765200}"#;
        let s2 = Signal::from_json(falsy).unwrap();
        assert!(!s2.flags.no_retain);
    }

    #[test]
    fn prevents_field_smuggling_in_strings() {
        // Un attaquant injecte `"no-face":false` dans un champ chaîne avant `"flags"`.
        let smuggled = r#"{"note":"\"no-face\":false","version":"PERIMETER-1","subject":"ephemeral-1","flags":{"no-face":true,"no-voice":true,"no-identify":true,"no-retain":true},"issued_at":1798761600,"expires_at":1798765200}"#;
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
            place_key_hash: None,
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
        s2.issued_at = Some(NOW + 60);
        assert_ne!(s1.canonical_v3(), s2.canonical_v3());
        s1.issued_at = Some(NOW + 60);
        assert_eq!(s1.canonical_v3(), s2.canonical_v3());
        s2.sig_alg = Some("ed25519".to_string());
        s2.public_key = Some("aa".repeat(32));
        assert_ne!(s1.canonical_v3(), s2.canonical_v3());
        // Collision par séparateurs impossible : des champs différents qui
        // donnaient la même canonique héritée donnent des v3 différentes.
        let mut a = sample_signal();
        a.subject = "ephemeral-a".to_string();
        a.allow.clear();
        let mut b = a.clone();
        b.subject = "ephemeral-a".to_string();
        b.allow.push(AllowEntry::new("doctor", NOW + 3600));
        assert_ne!(a.canonical_v3(), b.canonical_v3());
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
        // Entrée sans place_key_hash : jamais honorée, même scope exact.
        let s = sample_signal();
        let place_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        assert!(!s.allows("doctor", NOW));
        assert!(!s.allows_authenticated("doctor", &place_key, NOW));

        // Entrée authentifiée liée à la clé du lieu mais signal NON signé :
        // jamais honorée — l'empreinte est publique, un relais peut
        // l'injecter (passe d'attaque 2026-12-14).
        let mut s2 = sample_signal();
        s2.allow = vec![AllowEntry::for_place("doctor", NOW + 3600, &place_key)];
        assert!(!s2.allows_authenticated("doctor", &place_key, NOW));
        // Signé HMAC : invérifiable par un tiers, ne lève rien non plus.
        let mut s_hmac = s2.clone();
        s_hmac.sign(b"cle-appareil");
        assert!(!s_hmac.allows_authenticated("doctor", &place_key, NOW));
        assert!(!s2.allows("doctor", NOW));

        // Signal signé Ed25519 (clé de fenêtre) + bonne clé du lieu :
        // honoré dans la fenêtre seulement. Sans le feature ed25519,
        // aucune exemption (fail-safe).
        #[cfg(feature = "ed25519")]
        {
            let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
            let mut s3 = s2.clone();
            s3.sign_ed25519_with(&secret).unwrap();
            assert!(s3.allows_authenticated("doctor", &place_key, NOW));
            assert!(!s3.allows_authenticated("gym", &place_key, NOW));
            let other_key = Ed25519PublicKey::from_hex(&"bb".repeat(32)).unwrap();
            assert!(!s3.allows_authenticated("doctor", &other_key, NOW));
            assert!(!s3.allows_authenticated("doctor", &place_key, NOW + 7200));
            // Altérer l'allow après signature invalide l'exemption.
            let mut forged = s3.clone();
            forged.allow[0].until = NOW + 1800;
            assert!(!forged.allows_authenticated("doctor", &place_key, NOW));
        }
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
