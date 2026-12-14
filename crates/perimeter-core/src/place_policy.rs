//! Politique de lieu signée, révocation, non-honneur déclaré et
//! durcissement `allow` (vague anti-abus du 2026-12-14).
//!
//! Spécification : `../../docs/specs/SPEC-PLACE-POLICY.md`.
//! Doctrine : `../../docs/vision/abus/04-DOCTRINE-ANTI-ABUS.md` —
//! borner l'effet, jamais l'émetteur ; aucune identification des
//! émetteurs ; `warn-only` n'est pas honorer et ne porte jamais
//! l'étiquette de conformité ; le non-honneur légitime se déclare.
//!
//! Trois documents signés Ed25519 par la clé du lieu / du capteur,
//! forme canonique binaire dans le style v3 du signal et du reçu
//! (domaine séparé terminé par `\0`, chaînes préfixées par leur
//! longueur u32 BE, entiers u64 BE, énumérations en un octet,
//! listes comptées u32 et triées) :
//!
//! - [`PlacePolicy`] : ce qu'un lieu déclare honorer, drapeau par
//!   drapeau, zones fixes déclarées, scopes `allow` opaques
//!   déclarés, validité bornée (30 jours maximum), numéro de
//!   séquence monotone anti-rollback. Le plancher protocolaire
//!   ([`PROTOCOL_FLOOR_ID`]) juge l'étiquette : un seul drapeau en
//!   `warn-only` / `not-honoured`, un `allow` exigé à l'entrée, un
//!   scope lisible ou une durée d'`allow` au-dessus du plancher
//!   refusent l'étiquette — le document reste parsable, car une
//!   déclaration honnête d'un lieu faible vaut mieux qu'un mensonge,
//!   mais il n'est jamais étiqueté conforme.
//! - [`PlacePolicyRevocation`] : révocation signée d'une politique
//!   précise (hash canonique + séquence).
//! - [`NonHonourDeclaration`] : un capteur qui n'honore pas (ou
//!   seulement avertit) le déclare dans un document signé
//!   attribuable à sa clé, validité bornée à 1 heure. Déclarer ne
//!   crée aucun droit ; ne pas déclarer en n'honorant pas est un
//!   mensonge attribuable, pas une conformité.
//!
//! Durcissement `allow` (parades §4.1) : scopes opaques
//! (`s-` + 128 bits hex, publiés dans la politique signée, copiés
//! par l'émetteur — un scope « doctor » révèle un contexte de santé
//! à tout lecteur du signal), durée stricte ≤ 15 minutes (une
//! fenêtre de rotation), exemption seulement dans les limites
//! déclarées par la politique signée du lieu
//! ([`allow_exemption_under_policy`]), portée par drapeau appliquée
//! côté capteur depuis la politique. L'exemption reste celle du
//! durcissement 2026-12-14 : signal Ed25519 de fenêtre vérifié +
//! empreinte de clé du lieu, toutes sources actives, jamais
//! `no-identify` / `no-retain`.
//!
//! Limites honnêtes : une signature attribue une déclaration à une
//! clé, elle ne prouve pas le comportement d'une caméra ; un lieu
//! peut signer une politique fausse. `place_id` est un pseudonyme
//! choisi par le lieu, mais `place_id` + clé publique relient les
//! politiques d'un même lieu entre elles — c'est voulu : le lieu
//! est un acteur public, contrairement à l'émetteur. Aucun champ
//! de ces documents ne nomme ni n'identifie un émetteur.

use crate::crypto::{
    hex_encode, sha256, sign_ed25519_bytes, verify_ed25519_bytes, Ed25519PublicKey,
    Ed25519SecretKey, Ed25519Signature,
};
use crate::error::{Error, Result};
use crate::json::{escape_json_str, parse_json, JsonValue};
use crate::signal::{check_canonical_token, Flags, Signal};

/// Version de fil du document de politique de lieu.
pub const PLACE_POLICY_VERSION: &str = "PERIMETER-PLACE-1";
/// Version de fil du document de révocation de politique.
pub const PLACE_POLICY_REVOCATION_VERSION: &str = "PERIMETER-PLACE-REVOCATION-1";
/// Version de fil de la déclaration de non-honneur.
pub const NON_HONOUR_VERSION: &str = "PERIMETER-NON-HONOUR-1";
/// Identifiant du plancher sémantique protocolaire jugé ici.
/// Un plancher inconnu refuse l'étiquette (jamais d'étiquette sur
/// une sémantique que le vérificateur ne connaît pas).
pub const PROTOCOL_FLOOR_ID: &str = "perimeter-floor-1";
/// Taille maximale du JSON d'une politique / révocation /
/// déclaration (octets).
pub const MAX_PLACE_POLICY_JSON_BYTES: usize = 8192;
/// Validité maximale d'une politique signée : 30 jours, alignée sur
/// la durée de vie recommandée d'une clé de lieu (SPEC-V2 §4.3).
/// Une politique ne survit jamais indéfiniment à son contexte :
/// le lieu republie, avec une séquence supérieure.
pub const MAX_PLACE_POLICY_VALIDITY_SECS: u64 = 30 * 24 * 3600;
/// Validité maximale d'une déclaration de non-honneur : 1 heure,
/// comme un signal. Le non-honneur se redéclare, il ne s'installe pas.
pub const MAX_NON_HONOUR_VALIDITY_SECS: u64 = 3600;
/// Nombre maximal de zones fixes déclarées.
pub const MAX_PLACE_ZONES: usize = 32;
/// Nombre maximal de scopes `allow` déclarés.
pub const MAX_PLACE_ALLOW_SCOPES: usize = 16;
/// Durée maximale d'un `allow` au plancher protocolaire : 15
/// minutes, une fenêtre de rotation d'identifiants. Le fil tolère
/// jusqu'à la durée du signal (1 h) en lecture ; au-dessus de
/// 900 s, ni l'étiquette ni l'exemption stricte ne s'appliquent.
pub const MAX_ALLOW_DURATION_FLOOR_SECS: u64 = 15 * 60;

// ---------------------------------------------------------------------------
// Énumérations de politique
// ---------------------------------------------------------------------------

/// Ce qu'un lieu déclare faire pour un drapeau donné.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagPolicy {
    /// Honore le drapeau en mode scène quand un signal est présent.
    Honour,
    /// Protège même sans signal (plus protecteur que le plancher,
    /// ex. vestiaires). Toujours permis, jamais requis.
    Always,
    /// Avertit seulement (le porteur, l'émetteur) sans protéger.
    /// Ce n'est **pas** honorer : jamais d'étiquette, reçu
    /// `warned` / déclaration de non-honneur, jamais « honoré ».
    WarnOnly,
    /// N'honore pas ce drapeau, et le déclare.
    NotHonoured,
}

impl FlagPolicy {
    pub fn as_str(&self) -> &'static str {
        match self {
            FlagPolicy::Honour => "honour",
            FlagPolicy::Always => "always",
            FlagPolicy::WarnOnly => "warn-only",
            FlagPolicy::NotHonoured => "not-honoured",
        }
    }

    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "honour" => Some(FlagPolicy::Honour),
            "always" => Some(FlagPolicy::Always),
            "warn-only" => Some(FlagPolicy::WarnOnly),
            "not-honoured" => Some(FlagPolicy::NotHonoured),
            _ => None,
        }
    }

    /// `true` si cette déclaration atteint le plancher protocolaire.
    pub fn meets_floor(&self) -> bool {
        matches!(self, FlagPolicy::Honour | FlagPolicy::Always)
    }

    fn canonical_byte(&self) -> u8 {
        match self {
            FlagPolicy::Honour => 1,
            FlagPolicy::Always => 2,
            FlagPolicy::WarnOnly => 3,
            FlagPolicy::NotHonoured => 4,
        }
    }
}

/// Politique déclarée, drapeau par drapeau. Les quatre sont
/// obligatoires dans le document : pas de défaut silencieux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceFlagPolicies {
    pub no_face: FlagPolicy,
    pub no_voice: FlagPolicy,
    pub no_identify: FlagPolicy,
    pub no_retain: FlagPolicy,
}

impl PlaceFlagPolicies {
    /// Les quatre drapeaux honorés en mode scène (le cas conforme).
    pub fn honour_all() -> Self {
        PlaceFlagPolicies {
            no_face: FlagPolicy::Honour,
            no_voice: FlagPolicy::Honour,
            no_identify: FlagPolicy::Honour,
            no_retain: FlagPolicy::Honour,
        }
    }

    fn entries(&self) -> [(&'static str, FlagPolicy); 4] {
        [
            ("no-face", self.no_face),
            ("no-voice", self.no_voice),
            ("no-identify", self.no_identify),
            ("no-retain", self.no_retain),
        ]
    }
}

/// Mode d'une zone **fixe et déclarée** du lieu. Les zones
/// dynamiques définies par la position des personnes sont rejetées
/// par la doctrine (protection par personne déguisée) : ce format
/// ne sait exprimer que des zones nommées, stables, publiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneMode {
    /// Protection permanente, signal ou non (vestiaires, sanitaires).
    AlwaysProtect,
    /// Honneur en mode scène quand un signal est présent.
    HonourScene,
    /// Avertissement seul dans cette zone : non-honneur déclaré.
    WarnOnly,
    /// Zone exclue déclarée (ex. caméras de sécurité, SPEC.md §10).
    NotHonoured,
}

impl ZoneMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ZoneMode::AlwaysProtect => "always-protect",
            ZoneMode::HonourScene => "honour-scene",
            ZoneMode::WarnOnly => "warn-only",
            ZoneMode::NotHonoured => "not-honoured",
        }
    }

    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "always-protect" => Some(ZoneMode::AlwaysProtect),
            "honour-scene" => Some(ZoneMode::HonourScene),
            "warn-only" => Some(ZoneMode::WarnOnly),
            "not-honoured" => Some(ZoneMode::NotHonoured),
            _ => None,
        }
    }

    /// `true` si la zone est une exclusion déclarée (sous le plancher).
    pub fn is_declared_exclusion(&self) -> bool {
        matches!(self, ZoneMode::WarnOnly | ZoneMode::NotHonoured)
    }

    fn canonical_byte(&self) -> u8 {
        match self {
            ZoneMode::AlwaysProtect => 1,
            ZoneMode::HonourScene => 2,
            ZoneMode::WarnOnly => 3,
            ZoneMode::NotHonoured => 4,
        }
    }
}

/// Une zone fixe déclarée du lieu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceZone {
    /// Jeton opaque choisi par le lieu (`^[a-z0-9][a-z0-9-]{0,63}$`),
    /// ex. `"vestiaires"`, `"securite-entree"`. Jamais une coordonnée.
    pub zone_id: String,
    pub mode: ZoneMode,
}

/// Un scope `allow` déclaré par le lieu dans sa politique signée.
///
/// Le scope conforme au plancher est **opaque** : `s-` + 128 bits
/// hex aléatoires générés par le lieu, publiés ici, copiés par
/// l'émetteur dans son signal. Un scope lisible (« doctor ») reste
/// parsable en lecture mais refuse l'étiquette et l'exemption
/// stricte : il révèle un contexte à tout lecteur du signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceAllowScope {
    pub scope: String,
    /// Portée minimale par drapeau : ce scope ne lève que les
    /// drapeaux déclarés ici. `no-identify` / `no-retain` ne sont
    /// jamais levables, ce format ne sait pas les exprimer.
    pub waives_no_face: bool,
    pub waives_no_voice: bool,
    /// Durée maximale d'`allow` acceptée sous ce scope (secondes).
    /// Plancher : ≤ [`MAX_ALLOW_DURATION_FLOOR_SECS`].
    pub max_duration_secs: u64,
}

/// Niveau d'honneur déclaré d'une politique, jugé au plancher.
/// Seul [`HonourLevel::Conforming`] peut porter l'étiquette
/// PERIMETER, et seulement si signature, validité, non-révocation
/// et anti-rollback passent aussi (voir [`check_place_policy`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HonourLevel {
    /// Les quatre drapeaux au plancher, aucun `allow` exigé,
    /// scopes opaques et durées bornées.
    Conforming,
    /// Honore certains drapeaux, en avertit / n'honore pas
    /// d'autres, ou enfreint une règle d'étiquette. Déclaré,
    /// jamais étiqueté conforme.
    DeclaredPartial,
    /// N'honore aucun drapeau au plancher (`warn-only` /
    /// `not-honoured` partout). Un lieu qui avertit seulement
    /// est ici, jamais « conforme ».
    DeclaredNonHonour,
}

impl HonourLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            HonourLevel::Conforming => "conforming",
            HonourLevel::DeclaredPartial => "declared-partial",
            HonourLevel::DeclaredNonHonour => "declared-non-honour",
        }
    }
}

/// Avertissement structuré d'une vérification de politique.
/// Codes stables, affichables tels quels côté émetteur avant
/// d'entrer dans le lieu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacePolicyWarning {
    /// Drapeau en avertissement seul : ce n'est pas honorer.
    FlagWarnOnly(&'static str),
    /// Drapeau déclaré non honoré.
    FlagNotHonoured(&'static str),
    /// Le lieu exige un `allow` pour entrer : il neutralise le
    /// protocole, étiquette refusée (parades §4.2).
    RequiresAllowForEntry,
    /// Scope `allow` lisible : révèle un contexte.
    NonOpaqueAllowScope(String),
    /// Durée d'`allow` déclarée au-dessus du plancher (900 s).
    AllowDurationAboveFloor(String),
    /// Plancher protocolaire inconnu du vérificateur.
    UnknownFloor(String),
    /// Zone exclue / en avertissement seul, déclarée : l'étiquette
    /// ne vaut que hors ces zones, et doit le dire.
    DeclaredExclusionZone(String),
    /// Politique pas encore valide / expirée à l'instant vérifié.
    NotCurrentlyValid,
    /// Politique révoquée par une révocation signée valide.
    Revoked,
    /// Séquence inférieure à la plus haute déjà vue (rollback),
    /// ou même séquence pour un hash différent (fork).
    RollbackOrFork,
    /// Signature absente ou invalide.
    SignatureInvalid,
}

impl PlacePolicyWarning {
    pub fn code(&self) -> String {
        match self {
            PlacePolicyWarning::FlagWarnOnly(f) => format!("flag-warn-only:{f}"),
            PlacePolicyWarning::FlagNotHonoured(f) => format!("flag-not-honoured:{f}"),
            PlacePolicyWarning::RequiresAllowForEntry => "requires-allow-for-entry".to_string(),
            PlacePolicyWarning::NonOpaqueAllowScope(s) => format!("non-opaque-allow-scope:{s}"),
            PlacePolicyWarning::AllowDurationAboveFloor(s) => {
                format!("allow-duration-above-floor:{s}")
            }
            PlacePolicyWarning::UnknownFloor(f) => format!("unknown-floor:{f}"),
            PlacePolicyWarning::DeclaredExclusionZone(z) => {
                format!("declared-exclusion-zone:{z}")
            }
            PlacePolicyWarning::NotCurrentlyValid => "not-currently-valid".to_string(),
            PlacePolicyWarning::Revoked => "revoked".to_string(),
            PlacePolicyWarning::RollbackOrFork => "rollback-or-fork".to_string(),
            PlacePolicyWarning::SignatureInvalid => "signature-invalid".to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers de forme canonique (style v3 : domaine \0, lp u32 BE, u64 BE)
// ---------------------------------------------------------------------------

fn write_lp_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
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

fn check_lower_hex(value: &str, hex_len: usize, field: &str) -> Result<()> {
    let ok = value.len() == hex_len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !ok {
        return Err(Error::InvalidFlag(format!(
            "{field} doit être {hex_len} caractères hex minuscules"
        )));
    }
    Ok(())
}

fn check_bounded_text(value: &str, field: &str) -> Result<()> {
    if value.is_empty() || value.len() > 256 || value.chars().any(|c| c.is_control()) {
        return Err(Error::InvalidFlag(format!(
            "{field} doit être un texte de 1..=256 octets sans caractère de contrôle"
        )));
    }
    Ok(())
}

/// `true` si `scope` est un scope `allow` opaque conforme au
/// plancher : `s-` suivi de 128 bits hex minuscules. Généré
/// aléatoirement par le lieu, publié dans sa politique signée,
/// copié par l'émetteur. Il ne révèle aucun contexte ; le
/// `place_key_hash` du signal nomme déjà le lieu pseudonymement.
pub fn is_opaque_allow_scope(scope: &str) -> bool {
    match scope.strip_prefix("s-") {
        Some(hex) => {
            hex.len() == 32
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        }
        None => false,
    }
}

// ---------------------------------------------------------------------------
// Politique de lieu signée
// ---------------------------------------------------------------------------

/// Politique de lieu signée (`PERIMETER-PLACE-1`).
///
/// Publiée par le lieu (`.well-known/perimeter`, QR à l'entrée,
/// balise de déclaration) et identique pour tous les visiteurs :
/// une politique qui varierait par visiteur deviendrait un profil.
/// Le reçu d'un capteur du lieu devrait citer [`PlacePolicy::policy_hash`]
/// pour lier la déclaration de comportement à la politique en vigueur
/// (point de jonction avec les reçus gradués).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacePolicy {
    /// Pseudonyme du lieu, choisi par lui. Pas d'adresse, pas de GPS.
    pub place_id: String,
    /// Clé publique Ed25519 du lieu : la même que celle dont
    /// l'empreinte authentifie les `allow` et qui signe les reçus.
    pub place_public_key: Ed25519PublicKey,
    /// Séquence monotone (≥ 1) : chaque republication incrémente.
    /// Le client qui a vu une séquence refuse les inférieures.
    pub policy_seq: u64,
    pub issued_at: u64,
    /// `issued_at < expires_at ≤ issued_at + 30 jours`.
    pub expires_at: u64,
    /// Plancher sémantique revendiqué, ex. [`PROTOCOL_FLOOR_ID`].
    pub floor: String,
    pub flags: PlaceFlagPolicies,
    /// Zones fixes déclarées (≤ 32, `zone_id` uniques).
    pub zones: Vec<PlaceZone>,
    /// Scopes `allow` déclarés (≤ 16, uniques).
    pub allow_scopes: Vec<PlaceAllowScope>,
    /// `true` si le lieu exige un `allow` pour entrer / travailler /
    /// être soigné. Doit être déclaré ; refuse l'étiquette.
    pub requires_allow_for_entry: bool,
    /// Hash canonique (SHA-256 hex) de la politique remplacée, si
    /// le lieu chaîne ses politiques (journal de transparence).
    pub supersedes: Option<String>,
    /// Contact droits du lieu (texte borné, sans contrôle).
    pub contact: Option<String>,
    /// Page publique de politique (`https://` uniquement).
    pub policy_url: Option<String>,
    /// Signature Ed25519 du lieu sur [`PlacePolicy::canonical_bytes`].
    /// Absente = document non signé : lisible, jamais étiqueté.
    pub signature: Option<Ed25519Signature>,
}

impl PlacePolicy {
    /// Valide la structure indépendamment de l'horloge et de la
    /// signature. Ne juge pas l'étiquette : un lieu faible mais
    /// honnête produit un document valide, jugé
    /// [`HonourLevel::DeclaredPartial`] ou
    /// [`HonourLevel::DeclaredNonHonour`] par [`check_place_policy`].
    pub fn validate_structure(&self) -> Result<()> {
        check_canonical_token(&self.place_id, "place_id")?;
        if self.policy_seq == 0 {
            return Err(Error::InvalidFlag("policy_seq doit être >= 1".to_string()));
        }
        if self.expires_at <= self.issued_at
            || self.expires_at - self.issued_at > MAX_PLACE_POLICY_VALIDITY_SECS
        {
            return Err(Error::InvalidFlag(format!(
                "validité de politique hors bornes : expires_at - issued_at doit être dans 1..={MAX_PLACE_POLICY_VALIDITY_SECS}"
            )));
        }
        if self.expires_at > u64::from(u32::MAX) {
            return Err(Error::TimestampOutOfRange(self.expires_at));
        }
        check_canonical_token(&self.floor, "floor")?;
        if self.zones.len() > MAX_PLACE_ZONES {
            return Err(Error::InvalidFlag(format!(
                "zones : {} entrées, maximum {MAX_PLACE_ZONES}",
                self.zones.len()
            )));
        }
        let mut zone_ids: Vec<&str> = Vec::with_capacity(self.zones.len());
        for z in &self.zones {
            check_canonical_token(&z.zone_id, "zones[].zone_id")?;
            if zone_ids.contains(&z.zone_id.as_str()) {
                return Err(Error::InvalidFlag("zones : zone_id dupliqué".to_string()));
            }
            zone_ids.push(&z.zone_id);
        }
        if self.allow_scopes.len() > MAX_PLACE_ALLOW_SCOPES {
            return Err(Error::InvalidFlag(format!(
                "allow_scopes : {} entrées, maximum {MAX_PLACE_ALLOW_SCOPES}",
                self.allow_scopes.len()
            )));
        }
        let mut scopes: Vec<&str> = Vec::with_capacity(self.allow_scopes.len());
        for s in &self.allow_scopes {
            check_canonical_token(&s.scope, "allow_scopes[].scope")?;
            if !s.waives_no_face && !s.waives_no_voice {
                return Err(Error::InvalidFlag(
                    "allow_scopes[].waives doit lever au moins no-face ou no-voice".to_string(),
                ));
            }
            if s.max_duration_secs == 0 || s.max_duration_secs > 3600 {
                return Err(Error::InvalidFlag(
                    "allow_scopes[].max_duration_secs doit être dans 1..=3600".to_string(),
                ));
            }
            if scopes.contains(&s.scope.as_str()) {
                return Err(Error::InvalidFlag(
                    "allow_scopes : scope dupliqué".to_string(),
                ));
            }
            scopes.push(&s.scope);
        }
        if let Some(h) = &self.supersedes {
            check_lower_hex(h, 64, "supersedes")?;
        }
        if let Some(c) = &self.contact {
            check_bounded_text(c, "contact")?;
        }
        if let Some(u) = &self.policy_url {
            check_bounded_text(u, "policy_url")?;
            if !u.starts_with("https://") {
                return Err(Error::InvalidFlag(
                    "policy_url doit commencer par https://".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Forme canonique signée — la seule forme signée/vérifiée.
    /// Domaine `PERIMETER-PLACE-POLICY-1\0`, puis dans l'ordre :
    /// lp(version), lp(place_id), lp(place_public_key hex),
    /// u64 policy_seq, u64 issued_at, u64 expires_at, lp(floor),
    /// 4 octets drapeaux (no-face, no-voice, no-identify,
    /// no-retain), u32 nombre de zones puis zones triées par
    /// zone_id (lp + octet mode), u32 nombre de scopes puis
    /// scopes triés (lp + octet waives bit0=no-face bit1=no-voice
    /// et u64 max_duration_secs), octet requires_allow_for_entry,
    /// puis opt-lp supersedes, opt-lp contact, opt-lp policy_url.
    ///
    /// L'ordre JSON des zones/scopes ne change donc pas les octets.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(320);
        out.extend_from_slice(b"PERIMETER-PLACE-POLICY-1\0");
        write_lp_str(&mut out, PLACE_POLICY_VERSION);
        write_lp_str(&mut out, &self.place_id);
        write_lp_str(&mut out, &self.place_public_key.to_hex());
        out.extend_from_slice(&self.policy_seq.to_be_bytes());
        out.extend_from_slice(&self.issued_at.to_be_bytes());
        out.extend_from_slice(&self.expires_at.to_be_bytes());
        write_lp_str(&mut out, &self.floor);
        for (_, p) in self.flags.entries() {
            out.push(p.canonical_byte());
        }
        let mut zones: Vec<&PlaceZone> = self.zones.iter().collect();
        zones.sort_by(|a, b| a.zone_id.cmp(&b.zone_id));
        out.extend_from_slice(&(zones.len() as u32).to_be_bytes());
        for z in zones {
            write_lp_str(&mut out, &z.zone_id);
            out.push(z.mode.canonical_byte());
        }
        let mut scopes: Vec<&PlaceAllowScope> = self.allow_scopes.iter().collect();
        scopes.sort_by(|a, b| a.scope.cmp(&b.scope));
        out.extend_from_slice(&(scopes.len() as u32).to_be_bytes());
        for s in scopes {
            write_lp_str(&mut out, &s.scope);
            out.push((s.waives_no_face as u8) | ((s.waives_no_voice as u8) << 1));
            out.extend_from_slice(&s.max_duration_secs.to_be_bytes());
        }
        out.push(self.requires_allow_for_entry as u8);
        write_lp_opt_str(&mut out, self.supersedes.as_deref());
        write_lp_opt_str(&mut out, self.contact.as_deref());
        write_lp_opt_str(&mut out, self.policy_url.as_deref());
        out
    }

    /// Hash de la politique : SHA-256 hex de la forme canonique.
    /// C'est ce hash qu'un reçu cite et qu'une révocation nomme.
    pub fn policy_hash(&self) -> String {
        hex_encode(&sha256(&self.canonical_bytes()))
    }

    /// Signe avec la clé secrète du lieu et aligne
    /// `place_public_key` sur elle.
    pub fn sign_with(&mut self, secret: &Ed25519SecretKey) -> Result<()> {
        self.validate_structure()?;
        self.place_public_key = secret.public_key()?;
        self.signature = Some(sign_ed25519_bytes(&self.canonical_bytes(), secret)?);
        Ok(())
    }

    /// `Ok(true)` si la signature présente vérifie sous
    /// `place_public_key`. Absente = `Ok(false)`. Sans le feature
    /// `ed25519` : `Err(Ed25519NotAvailable)`, jamais un faux vrai.
    pub fn verify_signature(&self) -> Result<bool> {
        match &self.signature {
            None => Ok(false),
            Some(sig) => verify_ed25519_bytes(&self.canonical_bytes(), &self.place_public_key, sig),
        }
    }

    /// Niveau d'honneur déclaré, jugé au plancher, indépendamment
    /// de la signature et de l'horloge. Les zones exclues déclarées
    /// ne dégradent pas le niveau (caméras de sécurité exclues,
    /// SPEC.md §10) mais sont remontées en avertissement par
    /// [`check_place_policy`] : l'étiquette vaut hors ces zones.
    pub fn honour_level(&self) -> HonourLevel {
        let entries = self.flags.entries();
        let at_floor = entries.iter().filter(|(_, p)| p.meets_floor()).count();
        if at_floor == 0 {
            return HonourLevel::DeclaredNonHonour;
        }
        let label_rules_ok = at_floor == 4
            && self.floor == PROTOCOL_FLOOR_ID
            && !self.requires_allow_for_entry
            && self.allow_scopes.iter().all(|s| {
                is_opaque_allow_scope(&s.scope)
                    && s.max_duration_secs <= MAX_ALLOW_DURATION_FLOOR_SECS
            });
        if label_rules_ok {
            HonourLevel::Conforming
        } else {
            HonourLevel::DeclaredPartial
        }
    }

    /// Sérialise en JSON `PERIMETER-PLACE-1` (ordre de champs fixe).
    pub fn to_json(&self) -> String {
        let flags = self
            .flags
            .entries()
            .iter()
            .map(|(name, p)| format!("\"{name}\":\"{}\"", p.as_str()))
            .collect::<Vec<_>>()
            .join(",");
        let zones = self
            .zones
            .iter()
            .map(|z| {
                format!(
                    "{{\"zone_id\":\"{}\",\"mode\":\"{}\"}}",
                    escape_json_str(&z.zone_id),
                    z.mode.as_str()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let scopes = self
            .allow_scopes
            .iter()
            .map(|s| {
                let mut waives = Vec::new();
                if s.waives_no_face {
                    waives.push("\"no-face\"");
                }
                if s.waives_no_voice {
                    waives.push("\"no-voice\"");
                }
                format!(
                    "{{\"scope\":\"{}\",\"waives\":[{}],\"max_duration_secs\":{}}}",
                    escape_json_str(&s.scope),
                    waives.join(","),
                    s.max_duration_secs
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let opt = |v: &Option<String>| match v {
            Some(s) => format!("\"{}\"", escape_json_str(s)),
            None => "null".to_string(),
        };
        let sig = match &self.signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"{PLACE_POLICY_VERSION}\",\"place_id\":\"{}\",\"place_public_key\":\"{}\",\"policy_seq\":{},\"issued_at\":{},\"expires_at\":{},\"floor\":\"{}\",\"flags\":{{{flags}}},\"zones\":[{zones}],\"allow_scopes\":[{scopes}],\"requires_allow_for_entry\":{},\"supersedes\":{},\"contact\":{},\"policy_url\":{},\"signature\":{sig}}}",
            escape_json_str(&self.place_id),
            self.place_public_key.to_hex(),
            self.policy_seq,
            self.issued_at,
            self.expires_at,
            escape_json_str(&self.floor),
            self.requires_allow_for_entry,
            opt(&self.supersedes),
            opt(&self.contact),
            opt(&self.policy_url),
        )
    }

    /// Parse strictement un document JSON de politique.
    /// Champs inconnus **rejetés** (contrairement au signal) :
    /// un champ non lié par la signature ne doit pas pouvoir être
    /// affiché comme s'il était déclaré par le lieu.
    pub fn from_json(input: &str) -> Result<Self> {
        let obj = parse_document_object(input, PLACE_POLICY_VERSION)?;
        reject_unknown_keys(
            &obj,
            &[
                "version",
                "place_id",
                "place_public_key",
                "policy_seq",
                "issued_at",
                "expires_at",
                "floor",
                "flags",
                "zones",
                "allow_scopes",
                "requires_allow_for_entry",
                "supersedes",
                "contact",
                "policy_url",
                "signature",
            ],
        )?;
        let flags_obj = required_object(&obj, "flags")?;
        reject_unknown_keys(
            flags_obj,
            &["no-face", "no-voice", "no-identify", "no-retain"],
        )?;
        let flag = |name: &'static str| -> Result<FlagPolicy> {
            let v = required_str(flags_obj, name)?;
            FlagPolicy::from_str_v1(v).ok_or_else(|| {
                Error::InvalidFlag(format!("flags.{name} : valeur inconnue « {v} »"))
            })
        };
        let mut zones = Vec::new();
        if let Some(arr) = optional_array(&obj, "zones")? {
            for item in arr {
                let z = as_object(item, "zones[]")?;
                reject_unknown_keys(z, &["zone_id", "mode"])?;
                let mode_raw = required_str(z, "mode")?;
                let mode = ZoneMode::from_str_v1(mode_raw).ok_or_else(|| {
                    Error::InvalidFlag(format!("zones[].mode : valeur inconnue « {mode_raw} »"))
                })?;
                zones.push(PlaceZone {
                    zone_id: required_str(z, "zone_id")?.to_string(),
                    mode,
                });
            }
        }
        let mut allow_scopes = Vec::new();
        if let Some(arr) = optional_array(&obj, "allow_scopes")? {
            for item in arr {
                let s = as_object(item, "allow_scopes[]")?;
                reject_unknown_keys(s, &["scope", "waives", "max_duration_secs"])?;
                let waives = required_array(s, "waives")?;
                let (mut face, mut voice) = (false, false);
                for w in waives {
                    match w.as_str() {
                        Some("no-face") if !face => face = true,
                        Some("no-voice") if !voice => voice = true,
                        // no-identify / no-retain ne sont jamais levables :
                        // les nommer ici est une erreur, pas une option.
                        Some(other) => {
                            return Err(Error::InvalidFlag(format!(
                                "allow_scopes[].waives : « {other} » non levable (seuls no-face/no-voice, sans doublon)"
                            )))
                        }
                        None => {
                            return Err(Error::InvalidFlag(
                                "allow_scopes[].waives : chaînes attendues".to_string(),
                            ))
                        }
                    }
                }
                allow_scopes.push(PlaceAllowScope {
                    scope: required_str(s, "scope")?.to_string(),
                    waives_no_face: face,
                    waives_no_voice: voice,
                    max_duration_secs: required_u64(s, "max_duration_secs")?,
                });
            }
        }
        let policy = PlacePolicy {
            place_id: required_str(&obj, "place_id")?.to_string(),
            place_public_key: parse_public_key(&obj, "place_public_key")?,
            policy_seq: required_u64(&obj, "policy_seq")?,
            issued_at: required_u64(&obj, "issued_at")?,
            expires_at: required_u64(&obj, "expires_at")?,
            floor: required_str(&obj, "floor")?.to_string(),
            flags: PlaceFlagPolicies {
                no_face: flag("no-face")?,
                no_voice: flag("no-voice")?,
                no_identify: flag("no-identify")?,
                no_retain: flag("no-retain")?,
            },
            zones,
            allow_scopes,
            requires_allow_for_entry: required_bool(&obj, "requires_allow_for_entry")?,
            supersedes: optional_str(&obj, "supersedes")?,
            contact: optional_str(&obj, "contact")?,
            policy_url: optional_str(&obj, "policy_url")?,
            signature: parse_optional_signature(&obj)?,
        };
        policy.validate_structure()?;
        Ok(policy)
    }
}

// ---------------------------------------------------------------------------
// Parsing strict partagé (documents de lieu)
// ---------------------------------------------------------------------------

type JsonObject = std::collections::BTreeMap<String, JsonValue>;

fn parse_document_object(input: &str, expected_version: &str) -> Result<JsonObject> {
    if input.len() > MAX_PLACE_POLICY_JSON_BYTES {
        return Err(Error::PayloadTooLarge {
            actual: input.len(),
            max: MAX_PLACE_POLICY_JSON_BYTES,
        });
    }
    let value = parse_json(input)?;
    let obj = match value {
        JsonValue::Object(map) => map,
        _ => {
            return Err(Error::InvalidJson(
                "document : objet JSON attendu".to_string(),
            ))
        }
    };
    match obj.get("version").and_then(|v| v.as_str()) {
        Some(v) if v == expected_version => Ok(obj),
        Some(v) => Err(Error::UnsupportedVersion(v.to_string())),
        None => Err(Error::MissingField("version")),
    }
}

fn reject_unknown_keys(obj: &JsonObject, allowed: &[&str]) -> Result<()> {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(Error::InvalidFlag(format!(
                "champ inconnu rejeté (non lié par la signature) : {key}"
            )));
        }
    }
    Ok(())
}

fn as_object<'a>(value: &'a JsonValue, field: &str) -> Result<&'a JsonObject> {
    value
        .as_object()
        .ok_or_else(|| Error::InvalidJson(format!("{field} : objet attendu")))
}

fn required_object<'a>(obj: &'a JsonObject, field: &'static str) -> Result<&'a JsonObject> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Err(Error::MissingField(field)),
        Some(v) => as_object(v, field),
    }
}

fn required_str<'a>(obj: &'a JsonObject, field: &'static str) -> Result<&'a str> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Err(Error::MissingField(field)),
        Some(v) => v
            .as_str()
            .ok_or_else(|| Error::InvalidJson(format!("{field} : chaîne attendue"))),
    }
}

fn optional_str(obj: &JsonObject, field: &'static str) -> Result<Option<String>> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| Error::InvalidJson(format!("{field} : chaîne ou null attendu"))),
    }
}

fn required_u64(obj: &JsonObject, field: &'static str) -> Result<u64> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Err(Error::MissingField(field)),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| Error::InvalidJson(format!("{field} : entier >= 0 attendu"))),
    }
}

fn required_bool(obj: &JsonObject, field: &'static str) -> Result<bool> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Err(Error::MissingField(field)),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| Error::InvalidJson(format!("{field} : booléen attendu"))),
    }
}

fn required_array<'a>(obj: &'a JsonObject, field: &'static str) -> Result<&'a [JsonValue]> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Err(Error::MissingField(field)),
        Some(v) => v
            .as_array()
            .ok_or_else(|| Error::InvalidJson(format!("{field} : tableau attendu"))),
    }
}

fn optional_array<'a>(obj: &'a JsonObject, field: &'static str) -> Result<Option<&'a [JsonValue]>> {
    match obj.get(field) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_array()
            .map(Some)
            .ok_or_else(|| Error::InvalidJson(format!("{field} : tableau attendu"))),
    }
}

fn parse_public_key(obj: &JsonObject, field: &'static str) -> Result<Ed25519PublicKey> {
    let hex = required_str(obj, field)?;
    check_lower_hex(hex, 64, field)?;
    Ed25519PublicKey::from_hex(hex)
}

fn parse_optional_signature(obj: &JsonObject) -> Result<Option<Ed25519Signature>> {
    match obj.get("signature") {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => {
            let hex = v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("signature : chaîne hex attendue".to_string()))?;
            check_lower_hex(hex, 128, "signature")?;
            Ok(Some(Ed25519Signature::from_hex(hex)?))
        }
    }
}

// ---------------------------------------------------------------------------
// Vérification d'une politique (signature + validité + plancher + révocation)
// ---------------------------------------------------------------------------

/// Plus haute politique déjà vue pour un lieu, à conserver côté
/// client (localement, jamais envoyée) pour l'anti-rollback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenPlacePolicy {
    pub policy_seq: u64,
    pub policy_hash: String,
}

/// Résultat complet d'une vérification de politique de lieu.
/// `may_use_perimeter_label` est le seul booléen qui autorise
/// l'étiquette / le badge « lieu qui respecte PERIMETER », et il
/// exige tout : structure, signature vérifiée, validité courante,
/// niveau [`HonourLevel::Conforming`], non-révoquée, pas de
/// rollback. `warn-only` n'y arrive jamais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacePolicyCheck {
    pub signature_valid: bool,
    pub currently_valid: bool,
    pub revoked: bool,
    pub rollback_or_fork: bool,
    pub honour_level: HonourLevel,
    pub may_use_perimeter_label: bool,
    /// Zones exclues / avertissement seul déclarées : l'étiquette,
    /// si elle est accordée, vaut hors ces zones et doit le dire.
    pub has_declared_exclusions: bool,
    pub policy_hash: String,
    pub warnings: Vec<PlacePolicyWarning>,
}

/// Vérifie une politique à `now_unix`, contre des révocations
/// connues et la plus haute politique déjà vue pour ce lieu.
/// Aucune tolérance d'horloge : une politique de lieu se republie,
/// elle ne se prolonge pas par tolérance (contrairement à la
/// protection d'un signal, I-17, qui élargit le flou).
pub fn check_place_policy(
    policy: &PlacePolicy,
    now_unix: u64,
    revocations: &[PlacePolicyRevocation],
    highest_seen: Option<&SeenPlacePolicy>,
) -> Result<PlacePolicyCheck> {
    policy.validate_structure()?;
    let mut warnings = Vec::new();
    for (name, p) in policy.flags.entries() {
        match p {
            FlagPolicy::WarnOnly => warnings.push(PlacePolicyWarning::FlagWarnOnly(name)),
            FlagPolicy::NotHonoured => warnings.push(PlacePolicyWarning::FlagNotHonoured(name)),
            FlagPolicy::Honour | FlagPolicy::Always => {}
        }
    }
    if policy.floor != PROTOCOL_FLOOR_ID {
        warnings.push(PlacePolicyWarning::UnknownFloor(policy.floor.clone()));
    }
    if policy.requires_allow_for_entry {
        warnings.push(PlacePolicyWarning::RequiresAllowForEntry);
    }
    for s in &policy.allow_scopes {
        if !is_opaque_allow_scope(&s.scope) {
            warnings.push(PlacePolicyWarning::NonOpaqueAllowScope(s.scope.clone()));
        }
        if s.max_duration_secs > MAX_ALLOW_DURATION_FLOOR_SECS {
            warnings.push(PlacePolicyWarning::AllowDurationAboveFloor(s.scope.clone()));
        }
    }
    let mut has_declared_exclusions = false;
    for z in &policy.zones {
        if z.mode.is_declared_exclusion() {
            has_declared_exclusions = true;
            warnings.push(PlacePolicyWarning::DeclaredExclusionZone(z.zone_id.clone()));
        }
    }
    // Fail-safe : sans Ed25519 disponible, signature non vérifiée,
    // donc pas d'étiquette — jamais un vrai par défaut.
    let signature_valid = matches!(policy.verify_signature(), Ok(true));
    if !signature_valid {
        warnings.push(PlacePolicyWarning::SignatureInvalid);
    }
    let currently_valid = now_unix >= policy.issued_at && now_unix <= policy.expires_at;
    if !currently_valid {
        warnings.push(PlacePolicyWarning::NotCurrentlyValid);
    }
    let policy_hash = policy.policy_hash();
    let revoked = revocations.iter().any(|r| r.revokes(policy));
    if revoked {
        warnings.push(PlacePolicyWarning::Revoked);
    }
    let rollback_or_fork = match highest_seen {
        Some(seen) => {
            policy.policy_seq < seen.policy_seq
                || (policy.policy_seq == seen.policy_seq && policy_hash != seen.policy_hash)
        }
        None => false,
    };
    if rollback_or_fork {
        warnings.push(PlacePolicyWarning::RollbackOrFork);
    }
    let honour_level = policy.honour_level();
    let may_use_perimeter_label = signature_valid
        && currently_valid
        && !revoked
        && !rollback_or_fork
        && honour_level == HonourLevel::Conforming;
    Ok(PlacePolicyCheck {
        signature_valid,
        currently_valid,
        revoked,
        rollback_or_fork,
        honour_level,
        may_use_perimeter_label,
        has_declared_exclusions,
        policy_hash,
        warnings,
    })
}

// ---------------------------------------------------------------------------
// Révocation signée d'une politique
// ---------------------------------------------------------------------------

/// Motif déclaré d'une révocation (code fermé, pas de texte libre :
/// rien à y glisser sur une personne).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevocationReason {
    KeyCompromise,
    PolicyError,
    PlaceClosed,
    Superseded,
}

impl RevocationReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            RevocationReason::KeyCompromise => "key-compromise",
            RevocationReason::PolicyError => "policy-error",
            RevocationReason::PlaceClosed => "place-closed",
            RevocationReason::Superseded => "superseded",
        }
    }

    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "key-compromise" => Some(RevocationReason::KeyCompromise),
            "policy-error" => Some(RevocationReason::PolicyError),
            "place-closed" => Some(RevocationReason::PlaceClosed),
            "superseded" => Some(RevocationReason::Superseded),
            _ => None,
        }
    }

    fn canonical_byte(&self) -> u8 {
        match self {
            RevocationReason::KeyCompromise => 1,
            RevocationReason::PolicyError => 2,
            RevocationReason::PlaceClosed => 3,
            RevocationReason::Superseded => 4,
        }
    }
}

/// Révocation signée d'une politique précise, par la clé du lieu.
///
/// Limite assumée : si la clé est compromise, l'attaquant peut
/// aussi signer des révocations (déni de déclaration) et de
/// fausses politiques ; le remède est la rotation de clé avec
/// passation signée (`KeyHandoff`) et une séquence supérieure,
/// pas une autorité centrale de révocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacePolicyRevocation {
    pub place_id: String,
    pub place_public_key: Ed25519PublicKey,
    /// Hash canonique de la politique révoquée.
    pub revoked_policy_hash: String,
    pub policy_seq: u64,
    pub issued_at: u64,
    pub reason: RevocationReason,
    pub signature: Option<Ed25519Signature>,
}

impl PlacePolicyRevocation {
    pub fn validate_structure(&self) -> Result<()> {
        check_canonical_token(&self.place_id, "place_id")?;
        check_lower_hex(&self.revoked_policy_hash, 64, "revoked_policy_hash")?;
        if self.policy_seq == 0 {
            return Err(Error::InvalidFlag("policy_seq doit être >= 1".to_string()));
        }
        if self.issued_at > u64::from(u32::MAX) {
            return Err(Error::TimestampOutOfRange(self.issued_at));
        }
        Ok(())
    }

    /// Domaine `PERIMETER-PLACE-REVOCATION-1\0`, lp(version),
    /// lp(place_id), lp(place_public_key hex),
    /// lp(revoked_policy_hash), u64 policy_seq, u64 issued_at,
    /// octet motif.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(192);
        out.extend_from_slice(b"PERIMETER-PLACE-REVOCATION-1\0");
        write_lp_str(&mut out, PLACE_POLICY_REVOCATION_VERSION);
        write_lp_str(&mut out, &self.place_id);
        write_lp_str(&mut out, &self.place_public_key.to_hex());
        write_lp_str(&mut out, &self.revoked_policy_hash);
        out.extend_from_slice(&self.policy_seq.to_be_bytes());
        out.extend_from_slice(&self.issued_at.to_be_bytes());
        out.push(self.reason.canonical_byte());
        out
    }

    pub fn sign_with(&mut self, secret: &Ed25519SecretKey) -> Result<()> {
        self.validate_structure()?;
        self.place_public_key = secret.public_key()?;
        self.signature = Some(sign_ed25519_bytes(&self.canonical_bytes(), secret)?);
        Ok(())
    }

    pub fn verify_signature(&self) -> Result<bool> {
        match &self.signature {
            None => Ok(false),
            Some(sig) => verify_ed25519_bytes(&self.canonical_bytes(), &self.place_public_key, sig),
        }
    }

    /// `true` si cette révocation, signature vérifiée, nomme
    /// exactement cette politique (même lieu, même clé, même
    /// séquence, même hash). Une révocation forgée ou d'un autre
    /// lieu ne révoque rien.
    pub fn revokes(&self, policy: &PlacePolicy) -> bool {
        self.place_id == policy.place_id
            && self.place_public_key == policy.place_public_key
            && self.policy_seq == policy.policy_seq
            && self.revoked_policy_hash == policy.policy_hash()
            && matches!(self.verify_signature(), Ok(true))
    }

    pub fn to_json(&self) -> String {
        let sig = match &self.signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"{PLACE_POLICY_REVOCATION_VERSION}\",\"place_id\":\"{}\",\"place_public_key\":\"{}\",\"revoked_policy_hash\":\"{}\",\"policy_seq\":{},\"issued_at\":{},\"reason\":\"{}\",\"signature\":{sig}}}",
            escape_json_str(&self.place_id),
            self.place_public_key.to_hex(),
            escape_json_str(&self.revoked_policy_hash),
            self.policy_seq,
            self.issued_at,
            self.reason.as_str(),
        )
    }

    pub fn from_json(input: &str) -> Result<Self> {
        let obj = parse_document_object(input, PLACE_POLICY_REVOCATION_VERSION)?;
        reject_unknown_keys(
            &obj,
            &[
                "version",
                "place_id",
                "place_public_key",
                "revoked_policy_hash",
                "policy_seq",
                "issued_at",
                "reason",
                "signature",
            ],
        )?;
        let reason_raw = required_str(&obj, "reason")?;
        let revocation = PlacePolicyRevocation {
            place_id: required_str(&obj, "place_id")?.to_string(),
            place_public_key: parse_public_key(&obj, "place_public_key")?,
            revoked_policy_hash: required_str(&obj, "revoked_policy_hash")?.to_string(),
            policy_seq: required_u64(&obj, "policy_seq")?,
            issued_at: required_u64(&obj, "issued_at")?,
            reason: RevocationReason::from_str_v1(reason_raw).ok_or_else(|| {
                Error::InvalidFlag(format!("reason : valeur inconnue « {reason_raw} »"))
            })?,
            signature: parse_optional_signature(&obj)?,
        };
        revocation.validate_structure()?;
        Ok(revocation)
    }
}

// ---------------------------------------------------------------------------
// Non-honneur déclaré
// ---------------------------------------------------------------------------

/// Motif fonctionnel déclaré d'un non-honneur. On distingue par
/// fonction et déclaration, jamais par statut du capteur
/// (doctrine §5 : pas de catégories privilégiées presse/sécurité).
/// Le motif ne crée aucun droit et n'autorise rien : il rend le
/// refus visible et discutable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonHonourReason {
    Safety,
    LegalObligation,
    Medical,
    News,
    SecurityCameras,
    OtherDeclared,
}

impl NonHonourReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            NonHonourReason::Safety => "safety",
            NonHonourReason::LegalObligation => "legal-obligation",
            NonHonourReason::Medical => "medical",
            NonHonourReason::News => "news",
            NonHonourReason::SecurityCameras => "security-cameras",
            NonHonourReason::OtherDeclared => "other-declared",
        }
    }

    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "safety" => Some(NonHonourReason::Safety),
            "legal-obligation" => Some(NonHonourReason::LegalObligation),
            "medical" => Some(NonHonourReason::Medical),
            "news" => Some(NonHonourReason::News),
            "security-cameras" => Some(NonHonourReason::SecurityCameras),
            "other-declared" => Some(NonHonourReason::OtherDeclared),
            _ => None,
        }
    }

    fn canonical_byte(&self) -> u8 {
        match self {
            NonHonourReason::Safety => 1,
            NonHonourReason::LegalObligation => 2,
            NonHonourReason::Medical => 3,
            NonHonourReason::News => 4,
            NonHonourReason::SecurityCameras => 5,
            NonHonourReason::OtherDeclared => 6,
        }
    }
}

/// Déclaration signée de non-honneur (`PERIMETER-NON-HONOUR-1`) :
/// une caméra qui refuse d'honorer — ou qui avertit seulement —
/// le déclare, drapeau par drapeau, dans un document attribuable
/// à sa clé. C'est l'alternative déclarée à l'interrupteur
/// d'urgence rejeté par la doctrine.
///
/// `flags_not_honoured` liste ce qui n'est **pas** honoré ; le
/// reste n'est pas revendiqué honoré (un reçu gradué dit ce qui
/// l'a été — point de jonction). Au moins un drapeau doit être
/// déclaré non honoré, sinon ce document n'a pas lieu d'être.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonHonourDeclaration {
    /// Pseudonyme du lieu, si le capteur appartient à un lieu
    /// déclaré. `None` = capteur pseudonyme par sa seule clé.
    pub place_id: Option<String>,
    /// Clé publique du capteur / du lieu signataire.
    pub sensor_public_key: Ed25519PublicKey,
    pub declared_at: u64,
    /// `declared_at < expires_at ≤ declared_at + 1 heure`.
    pub expires_at: u64,
    /// Drapeaux déclarés non honorés (`true` = non honoré).
    pub flags_not_honoured: Flags,
    pub reason: NonHonourReason,
    /// `true` si l'émetteur a été averti (mode `warn-only` :
    /// avertir sans protéger). Reste un non-honneur, jamais
    /// étiqueté conforme, reçu `warned` pas `blurred`.
    pub warned_emitter: bool,
    /// Hash du signal entendu, si la déclaration répond à un
    /// signal précis. Enregistrement de présence : ne pas
    /// journaliser ni publier brut (SPEC-TRANSPARENCY.md).
    pub signal_hash: Option<String>,
    /// Hash de la politique de lieu en vigueur, si déclarée.
    pub policy_hash: Option<String>,
    pub signature: Option<Ed25519Signature>,
}

impl NonHonourDeclaration {
    pub fn validate_structure(&self) -> Result<()> {
        if let Some(place) = &self.place_id {
            check_canonical_token(place, "place_id")?;
        }
        if self.expires_at <= self.declared_at
            || self.expires_at - self.declared_at > MAX_NON_HONOUR_VALIDITY_SECS
        {
            return Err(Error::InvalidFlag(format!(
                "validité de non-honneur hors bornes : expires_at - declared_at doit être dans 1..={MAX_NON_HONOUR_VALIDITY_SECS}"
            )));
        }
        if self.expires_at > u64::from(u32::MAX) {
            return Err(Error::TimestampOutOfRange(self.expires_at));
        }
        if !self.flags_not_honoured.any() {
            return Err(Error::InvalidFlag(
                "flags_not_honoured : au moins un drapeau non honoré doit être déclaré".to_string(),
            ));
        }
        if let Some(h) = &self.signal_hash {
            check_lower_hex(h, 64, "signal_hash")?;
        }
        if let Some(h) = &self.policy_hash {
            check_lower_hex(h, 64, "policy_hash")?;
        }
        Ok(())
    }

    /// Domaine `PERIMETER-NON-HONOUR-1\0`, lp(version),
    /// opt-lp(place_id), lp(sensor_public_key hex),
    /// u64 declared_at, u64 expires_at, octet drapeaux non
    /// honorés (bitmask signal), octet motif, octet
    /// warned_emitter, opt-lp(signal_hash), opt-lp(policy_hash).
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(224);
        out.extend_from_slice(b"PERIMETER-NON-HONOUR-1\0");
        write_lp_str(&mut out, NON_HONOUR_VERSION);
        write_lp_opt_str(&mut out, self.place_id.as_deref());
        write_lp_str(&mut out, &self.sensor_public_key.to_hex());
        out.extend_from_slice(&self.declared_at.to_be_bytes());
        out.extend_from_slice(&self.expires_at.to_be_bytes());
        out.push(self.flags_not_honoured.to_bitmask());
        out.push(self.reason.canonical_byte());
        out.push(self.warned_emitter as u8);
        write_lp_opt_str(&mut out, self.signal_hash.as_deref());
        write_lp_opt_str(&mut out, self.policy_hash.as_deref());
        out
    }

    pub fn sign_with(&mut self, secret: &Ed25519SecretKey) -> Result<()> {
        self.validate_structure()?;
        self.sensor_public_key = secret.public_key()?;
        self.signature = Some(sign_ed25519_bytes(&self.canonical_bytes(), secret)?);
        Ok(())
    }

    pub fn verify_signature(&self) -> Result<bool> {
        match &self.signature {
            None => Ok(false),
            Some(sig) => {
                verify_ed25519_bytes(&self.canonical_bytes(), &self.sensor_public_key, sig)
            }
        }
    }

    pub fn to_json(&self) -> String {
        let opt = |v: &Option<String>| match v {
            Some(s) => format!("\"{}\"", escape_json_str(s)),
            None => "null".to_string(),
        };
        let sig = match &self.signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        let f = &self.flags_not_honoured;
        format!(
            "{{\"version\":\"{NON_HONOUR_VERSION}\",\"place_id\":{},\"sensor_public_key\":\"{}\",\"declared_at\":{},\"expires_at\":{},\"flags_not_honoured\":{{\"no-face\":{},\"no-voice\":{},\"no-identify\":{},\"no-retain\":{}}},\"reason\":\"{}\",\"warned_emitter\":{},\"signal_hash\":{},\"policy_hash\":{},\"signature\":{sig}}}",
            opt(&self.place_id),
            self.sensor_public_key.to_hex(),
            self.declared_at,
            self.expires_at,
            f.no_face,
            f.no_voice,
            f.no_identify,
            f.no_retain,
            self.reason.as_str(),
            self.warned_emitter,
            opt(&self.signal_hash),
            opt(&self.policy_hash),
        )
    }

    pub fn from_json(input: &str) -> Result<Self> {
        let obj = parse_document_object(input, NON_HONOUR_VERSION)?;
        reject_unknown_keys(
            &obj,
            &[
                "version",
                "place_id",
                "sensor_public_key",
                "declared_at",
                "expires_at",
                "flags_not_honoured",
                "reason",
                "warned_emitter",
                "signal_hash",
                "policy_hash",
                "signature",
            ],
        )?;
        let flags_obj = required_object(&obj, "flags_not_honoured")?;
        reject_unknown_keys(
            flags_obj,
            &["no-face", "no-voice", "no-identify", "no-retain"],
        )?;
        let flag = |name: &'static str| -> Result<bool> {
            match flags_obj.get(name) {
                None => Ok(false),
                Some(v) => v.as_bool().ok_or_else(|| {
                    Error::InvalidJson(format!("flags_not_honoured.{name} : booléen attendu"))
                }),
            }
        };
        let reason_raw = required_str(&obj, "reason")?;
        let declaration = NonHonourDeclaration {
            place_id: optional_str(&obj, "place_id")?,
            sensor_public_key: parse_public_key(&obj, "sensor_public_key")?,
            declared_at: required_u64(&obj, "declared_at")?,
            expires_at: required_u64(&obj, "expires_at")?,
            flags_not_honoured: Flags {
                no_face: flag("no-face")?,
                no_voice: flag("no-voice")?,
                no_identify: flag("no-identify")?,
                no_retain: flag("no-retain")?,
            },
            reason: NonHonourReason::from_str_v1(reason_raw).ok_or_else(|| {
                Error::InvalidFlag(format!("reason : valeur inconnue « {reason_raw} »"))
            })?,
            warned_emitter: required_bool(&obj, "warned_emitter")?,
            signal_hash: optional_str(&obj, "signal_hash")?,
            policy_hash: optional_str(&obj, "policy_hash")?,
            signature: parse_optional_signature(&obj)?,
        };
        declaration.validate_structure()?;
        Ok(declaration)
    }
}

/// Résultat d'une vérification de déclaration de non-honneur.
/// `attributable` = signature vérifiée : la déclaration est liée
/// à une clé ; elle ne nomme une personne ou un lieu que si cette
/// clé est publiée par eux. Elle ne prouve pas le comportement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonHonourCheck {
    pub signature_valid: bool,
    pub currently_valid: bool,
    pub attributable: bool,
}

pub fn check_non_honour(
    declaration: &NonHonourDeclaration,
    now_unix: u64,
) -> Result<NonHonourCheck> {
    declaration.validate_structure()?;
    let signature_valid = matches!(declaration.verify_signature(), Ok(true));
    Ok(NonHonourCheck {
        signature_valid,
        currently_valid: now_unix >= declaration.declared_at && now_unix <= declaration.expires_at,
        attributable: signature_valid,
    })
}

// ---------------------------------------------------------------------------
// Durcissement allow (parades §4.1) : opaque, minimal, borné
// ---------------------------------------------------------------------------

/// Avertissement émetteur sur une entrée `allow`, à afficher
/// **avant** émission : dé-protéger peut coûter une preuve et
/// révéler un contexte, protéger ne coûte rien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllowWarning {
    /// Scope lisible (« doctor ») : révèle un contexte à tout
    /// lecteur du signal. Préférer le scope opaque publié dans la
    /// politique signée du lieu.
    ReadableScope,
    /// Entrée sans `place_key_hash` : jamais honorée (lecture
    /// seule), l'émetteur croit peut-être le contraire.
    UnauthenticatedEntry,
    /// Durée au-dessus du plancher (900 s) : exemption stricte
    /// refusée, étiquette du lieu refusée si déclarée ainsi.
    DurationAboveFloor(u64),
}

impl AllowWarning {
    pub fn code(&self) -> String {
        match self {
            AllowWarning::ReadableScope => "readable-scope".to_string(),
            AllowWarning::UnauthenticatedEntry => "unauthenticated-entry".to_string(),
            AllowWarning::DurationAboveFloor(secs) => {
                format!("duration-above-floor:{secs}")
            }
        }
    }
}

/// Évaluation d'une entrée `allow` d'un signal, côté émetteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowAssessment {
    pub scope: String,
    pub opaque_scope: bool,
    pub authenticated: bool,
    /// `until - issued_at` du signal porteur (secondes).
    pub duration_secs: u64,
    pub warnings: Vec<AllowWarning>,
}

/// Évalue chaque entrée `allow` d'un signal pour l'affichage
/// émetteur (geste explicite, journal local des `allow` actifs :
/// l'interface montre ce qui va être dé-protégé, pour quel lieu
/// pseudonyme, jusqu'à quand, et ce que le scope révèle).
pub fn assess_allow_entries(signal: &Signal) -> Vec<AllowAssessment> {
    let issued = signal.issued_at.unwrap_or(0);
    signal
        .allow
        .iter()
        .map(|a| {
            let opaque_scope = is_opaque_allow_scope(&a.scope);
            let authenticated = a.place_key_hash.is_some();
            let duration_secs = a.until.saturating_sub(issued);
            let mut warnings = Vec::new();
            if !opaque_scope {
                warnings.push(AllowWarning::ReadableScope);
            }
            if !authenticated {
                warnings.push(AllowWarning::UnauthenticatedEntry);
            }
            if duration_secs > MAX_ALLOW_DURATION_FLOOR_SECS {
                warnings.push(AllowWarning::DurationAboveFloor(duration_secs));
            }
            AllowAssessment {
                scope: a.scope.clone(),
                opaque_scope,
                authenticated,
                duration_secs,
                warnings,
            }
        })
        .collect()
}

/// Exemption `allow` stricte au plancher : en plus de
/// [`Signal::allows_authenticated`] (signature Ed25519 de fenêtre
/// vérifiée + empreinte de clé du lieu + fenêtre exacte), le
/// scope doit être **opaque** et la durée ≤ 900 s. Un scope
/// lisible ou une heure d'exemption ne lèvent rien ici, même si
/// le chemin historique les honorerait : fail-safe, flouter.
pub fn allow_exemption_strict(
    signal: &Signal,
    scope: &str,
    place_key: &Ed25519PublicKey,
    now_unix: u64,
) -> bool {
    if !is_opaque_allow_scope(scope) {
        return false;
    }
    let issued = match signal.issued_at {
        Some(t) => t,
        None => return false,
    };
    let duration_ok = signal.allow.iter().any(|a| {
        a.scope == scope && a.until.saturating_sub(issued) <= MAX_ALLOW_DURATION_FLOOR_SECS
    });
    duration_ok && signal.allows_authenticated(scope, place_key, now_unix)
}

/// Exemption accordée sous une politique de lieu signée, avec sa
/// portée minimale par drapeau. Le capteur n'applique que les
/// drapeaux déclarés levables par ce scope ; `no-identify` et
/// `no-retain` ne sont jamais levés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllowExemption {
    pub waives_no_face: bool,
    pub waives_no_voice: bool,
}

/// Exemption seulement dans les limites déclarées par la
/// politique signée du lieu : politique signée vérifiée, en
/// vigueur, non révoquée ; scope déclaré dans la politique,
/// opaque ; durée de l'entrée ≤ durée déclarée du scope et
/// ≤ plancher ; exemption authentifiée du signal pour la clé du
/// lieu. Tout le reste retourne `None` (flouter). La règle
/// toutes-sources de la scène reste à l'appelant : une seule
/// source sans exemption bloque l'exemption de scène.
pub fn allow_exemption_under_policy(
    signal: &Signal,
    policy: &PlacePolicy,
    now_unix: u64,
    revocations: &[PlacePolicyRevocation],
) -> Option<AllowExemption> {
    let check = check_place_policy(policy, now_unix, revocations, None).ok()?;
    if !check.signature_valid || !check.currently_valid || check.revoked {
        return None;
    }
    let issued = signal.issued_at?;
    for declared in &policy.allow_scopes {
        if !is_opaque_allow_scope(&declared.scope)
            || declared.max_duration_secs > MAX_ALLOW_DURATION_FLOOR_SECS
        {
            continue;
        }
        let entry_ok = signal.allow.iter().any(|a| {
            a.scope == declared.scope
                && a.until.saturating_sub(issued) <= declared.max_duration_secs
        });
        if entry_ok
            && signal.allows_authenticated(&declared.scope, &policy.place_public_key, now_unix)
        {
            return Some(AllowExemption {
                waives_no_face: declared.waives_no_face,
                waives_no_voice: declared.waives_no_voice,
            });
        }
    }
    None
}

/// `true` si une entrée `allow` nomme ce lieu par empreinte de
/// clé — aide d'affichage émetteur (« allow actif pour ce lieu »)
/// sans jamais identifier l'émetteur. Ne vaut pas exemption :
/// seule [`allow_exemption_under_policy`] / [`allow_exemption_strict`]
/// lèvent quoi que ce soit.
pub fn allow_names_place(signal: &Signal, place_key: &Ed25519PublicKey) -> bool {
    let expected = crate::signal::place_key_hash(place_key);
    signal.allow.iter().any(|a| {
        a.place_key_hash
            .as_deref()
            .is_some_and(|h| crate::crypto::ct_eq(h.as_bytes(), expected.as_bytes()))
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::AllowEntry;

    const NOW: u64 = 1_798_761_600;
    const OPAQUE: &str = "s-0123456789abcdef0123456789abcdef";

    fn unsigned_policy() -> PlacePolicy {
        PlacePolicy {
            place_id: "cafe-exemple".to_string(),
            place_public_key: Ed25519PublicKey([9u8; 32]),
            policy_seq: 3,
            issued_at: NOW,
            expires_at: NOW + 7 * 24 * 3600,
            floor: PROTOCOL_FLOOR_ID.to_string(),
            flags: PlaceFlagPolicies::honour_all(),
            zones: vec![
                PlaceZone {
                    zone_id: "vestiaires".to_string(),
                    mode: ZoneMode::AlwaysProtect,
                },
                PlaceZone {
                    zone_id: "securite-entree".to_string(),
                    mode: ZoneMode::NotHonoured,
                },
            ],
            allow_scopes: vec![PlaceAllowScope {
                scope: OPAQUE.to_string(),
                waives_no_face: true,
                waives_no_voice: false,
                max_duration_secs: 900,
            }],
            requires_allow_for_entry: false,
            supersedes: None,
            contact: Some("droits@cafe-exemple.fr".to_string()),
            policy_url: Some("https://cafe-exemple.fr/perimeter".to_string()),
            signature: None,
        }
    }

    #[cfg(feature = "ed25519")]
    fn signed_policy() -> (PlacePolicy, Ed25519SecretKey) {
        let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
        let mut policy = unsigned_policy();
        policy.sign_with(&secret).expect("signature politique");
        (policy, secret)
    }

    #[test]
    fn honour_level_floor_warn_only_is_never_conforming() {
        let mut p = unsigned_policy();
        assert_eq!(p.honour_level(), HonourLevel::Conforming);

        // Un seul drapeau en avertissement seul : partiel, pas d'étiquette.
        p.flags.no_face = FlagPolicy::WarnOnly;
        assert_eq!(p.honour_level(), HonourLevel::DeclaredPartial);

        // Avertissement seul partout : non-honneur déclaré.
        p.flags = PlaceFlagPolicies {
            no_face: FlagPolicy::WarnOnly,
            no_voice: FlagPolicy::WarnOnly,
            no_identify: FlagPolicy::WarnOnly,
            no_retain: FlagPolicy::WarnOnly,
        };
        assert_eq!(p.honour_level(), HonourLevel::DeclaredNonHonour);

        // Plus protecteur que le plancher : toujours conforme.
        p.flags = PlaceFlagPolicies {
            no_face: FlagPolicy::Always,
            no_voice: FlagPolicy::Honour,
            no_identify: FlagPolicy::Honour,
            no_retain: FlagPolicy::Always,
        };
        assert_eq!(p.honour_level(), HonourLevel::Conforming);

        // Allow exigé à l'entrée : étiquette refusée.
        p.requires_allow_for_entry = true;
        assert_eq!(p.honour_level(), HonourLevel::DeclaredPartial);
        p.requires_allow_for_entry = false;

        // Scope lisible ou durée au-dessus du plancher : refusée.
        p.allow_scopes[0].scope = "doctor".to_string();
        assert_eq!(p.honour_level(), HonourLevel::DeclaredPartial);
        p.allow_scopes[0].scope = OPAQUE.to_string();
        p.allow_scopes[0].max_duration_secs = 3600;
        assert_eq!(p.honour_level(), HonourLevel::DeclaredPartial);
        p.allow_scopes[0].max_duration_secs = 900;

        // Plancher inconnu : refusée.
        p.floor = "perimeter-floor-99".to_string();
        assert_eq!(p.honour_level(), HonourLevel::DeclaredPartial);
    }

    #[test]
    fn structure_bounds_and_strict_parse() {
        let mut p = unsigned_policy();
        p.expires_at = p.issued_at + MAX_PLACE_POLICY_VALIDITY_SECS + 1;
        assert!(p.validate_structure().is_err());
        p.expires_at = p.issued_at;
        assert!(p.validate_structure().is_err());
        p = unsigned_policy();
        p.zones.push(p.zones[0].clone());
        assert!(p.validate_structure().is_err(), "zone dupliquée");
        p = unsigned_policy();
        p.policy_url = Some("javascript:alert(1)".to_string());
        assert!(p.validate_structure().is_err());

        // Aller-retour JSON : canonique et hash identiques.
        let p = unsigned_policy();
        let parsed = PlacePolicy::from_json(&p.to_json()).expect("parse politique");
        assert_eq!(parsed, p);
        assert_eq!(parsed.policy_hash(), p.policy_hash());

        // Champ inconnu rejeté : non lié par la signature.
        let smuggled = p.to_json().replace(
            "\"signature\":null}",
            "\"signature\":null,\"honours_everything\":true}",
        );
        assert!(PlacePolicy::from_json(&smuggled).is_err());

        // Drapeau manquant : pas de défaut silencieux.
        let missing = p.to_json().replace("\"no-retain\":\"honour\",", "");
        let missing = missing.replace(",\"no-retain\":\"honour\"", "");
        assert!(PlacePolicy::from_json(&missing).is_err());

        // waives no-identify : jamais levable, erreur de parse.
        let bad_waive = p
            .to_json()
            .replace("\"waives\":[\"no-face\"]", "\"waives\":[\"no-identify\"]");
        assert!(PlacePolicy::from_json(&bad_waive).is_err());

        // Ordre des zones dans le JSON : même canonique.
        let mut reordered = unsigned_policy();
        reordered.zones.reverse();
        assert_eq!(reordered.canonical_bytes(), p.canonical_bytes());

        // Vecteur doré (SPEC-PLACE-POLICY.md §8, recalculé
        // indépendamment en Python) : verrouille la canonique.
        assert_eq!(p.canonical_bytes().len(), 336);
        assert_eq!(
            p.policy_hash(),
            "f29767d50ed602714965c3e1b550b25d5ff659f0e3099aea915aa50066869bc6"
        );
    }

    #[test]
    fn opaque_scope_format() {
        assert!(is_opaque_allow_scope(OPAQUE));
        assert!(!is_opaque_allow_scope("doctor"));
        assert!(!is_opaque_allow_scope("s-0123"));
        assert!(!is_opaque_allow_scope("s-0123456789ABCDEF0123456789abcdef"));
        assert!(!is_opaque_allow_scope("x-0123456789abcdef0123456789abcdef"));
    }

    #[cfg(feature = "ed25519")]
    #[test]
    fn signed_policy_label_requires_everything() {
        let (policy, _secret) = signed_policy();
        let check = check_place_policy(&policy, NOW + 60, &[], None).expect("check");
        assert!(check.signature_valid);
        assert!(check.currently_valid);
        assert_eq!(check.honour_level, HonourLevel::Conforming);
        assert!(check.may_use_perimeter_label);
        // Zone sécurité exclue déclarée : étiquette hors zone, dite.
        assert!(check.has_declared_exclusions);
        assert!(check
            .warnings
            .iter()
            .any(|w| w.code() == "declared-exclusion-zone:securite-entree"));

        // Falsification après signature : plus d'étiquette.
        let mut tampered = policy.clone();
        tampered.flags.no_retain = FlagPolicy::WarnOnly;
        let check = check_place_policy(&tampered, NOW + 60, &[], None).expect("check");
        assert!(!check.signature_valid);
        assert!(!check.may_use_perimeter_label);

        // Expirée / pas encore valide : plus d'étiquette.
        let check = check_place_policy(&policy, policy.expires_at + 1, &[], None).expect("check");
        assert!(!check.currently_valid && !check.may_use_perimeter_label);
        let check = check_place_policy(&policy, policy.issued_at - 1, &[], None).expect("check");
        assert!(!check.currently_valid && !check.may_use_perimeter_label);

        // Non signée : lisible, jamais étiquetée.
        let mut unsigned = policy.clone();
        unsigned.signature = None;
        let check = check_place_policy(&unsigned, NOW + 60, &[], None).expect("check");
        assert!(!check.signature_valid && !check.may_use_perimeter_label);

        // Warn-only signé honnêtement : déclaré, jamais étiqueté.
        let secret = Ed25519SecretKey::from_bytes([7u8; 32]);
        let mut warn = unsigned_policy();
        warn.flags.no_face = FlagPolicy::WarnOnly;
        warn.sign_with(&secret).expect("signature warn-only");
        let check = check_place_policy(&warn, NOW + 60, &[], None).expect("check");
        assert!(check.signature_valid);
        assert_eq!(check.honour_level, HonourLevel::DeclaredPartial);
        assert!(!check.may_use_perimeter_label);
        assert!(check
            .warnings
            .iter()
            .any(|w| w.code() == "flag-warn-only:no-face"));
    }

    #[cfg(feature = "ed25519")]
    #[test]
    fn revocation_and_rollback_refuse_label() {
        let (policy, secret) = signed_policy();
        let mut revocation = PlacePolicyRevocation {
            place_id: policy.place_id.clone(),
            place_public_key: policy.place_public_key,
            revoked_policy_hash: policy.policy_hash(),
            policy_seq: policy.policy_seq,
            issued_at: NOW + 120,
            reason: RevocationReason::PolicyError,
            signature: None,
        };
        revocation.sign_with(&secret).expect("signature révocation");
        let parsed =
            PlacePolicyRevocation::from_json(&revocation.to_json()).expect("parse révocation");
        assert_eq!(parsed, revocation);

        let check =
            check_place_policy(&policy, NOW + 180, &[revocation.clone()], None).expect("check");
        assert!(check.revoked && !check.may_use_perimeter_label);

        // Révocation d'une autre clé : ne révoque rien.
        let other = Ed25519SecretKey::from_bytes([8u8; 32]);
        let mut forged = revocation.clone();
        forged.sign_with(&other).expect("signature autre clé");
        let check = check_place_policy(&policy, NOW + 180, &[forged], None).expect("check");
        assert!(!check.revoked && check.may_use_perimeter_label);

        // Rollback : séquence inférieure à la plus haute vue.
        let seen = SeenPlacePolicy {
            policy_seq: policy.policy_seq + 1,
            policy_hash: "0".repeat(64),
        };
        let check = check_place_policy(&policy, NOW + 60, &[], Some(&seen)).expect("check");
        assert!(check.rollback_or_fork && !check.may_use_perimeter_label);

        // Fork : même séquence, autre hash.
        let seen = SeenPlacePolicy {
            policy_seq: policy.policy_seq,
            policy_hash: "0".repeat(64),
        };
        let check = check_place_policy(&policy, NOW + 60, &[], Some(&seen)).expect("check");
        assert!(check.rollback_or_fork && !check.may_use_perimeter_label);

        // Même politique déjà vue : pas un rollback.
        let seen = SeenPlacePolicy {
            policy_seq: policy.policy_seq,
            policy_hash: policy.policy_hash(),
        };
        let check = check_place_policy(&policy, NOW + 60, &[], Some(&seen)).expect("check");
        assert!(!check.rollback_or_fork && check.may_use_perimeter_label);
    }

    #[cfg(feature = "ed25519")]
    #[test]
    fn non_honour_declaration_is_attributable_and_bounded() {
        let secret = Ed25519SecretKey::from_bytes([11u8; 32]);
        let mut decl = NonHonourDeclaration {
            place_id: Some("cafe-exemple".to_string()),
            sensor_public_key: Ed25519PublicKey([0u8; 32]),
            declared_at: NOW,
            expires_at: NOW + 900,
            flags_not_honoured: Flags {
                no_face: true,
                no_voice: false,
                no_identify: false,
                no_retain: true,
            },
            reason: NonHonourReason::SecurityCameras,
            warned_emitter: true,
            signal_hash: Some("a".repeat(64)),
            policy_hash: None,
            signature: None,
        };
        decl.sign_with(&secret).expect("signature non-honneur");
        let parsed = NonHonourDeclaration::from_json(&decl.to_json()).expect("parse non-honneur");
        assert_eq!(parsed, decl);
        let check = check_non_honour(&decl, NOW + 60).expect("check");
        assert!(check.signature_valid && check.currently_valid && check.attributable);
        let check = check_non_honour(&decl, NOW + 901).expect("check");
        assert!(!check.currently_valid);

        // Falsifier le motif ou le warned casse la signature.
        let mut tampered = decl.clone();
        tampered.warned_emitter = false;
        assert!(
            !check_non_honour(&tampered, NOW + 60)
                .expect("check")
                .signature_valid
        );

        // Aucun drapeau déclaré : document sans objet, rejeté.
        let mut empty = decl.clone();
        empty.flags_not_honoured = Flags::default();
        assert!(empty.validate_structure().is_err());

        // Validité > 1 h : rejetée, le non-honneur se redéclare.
        let mut long = decl.clone();
        long.expires_at = NOW + MAX_NON_HONOUR_VALIDITY_SECS + 1;
        assert!(long.validate_structure().is_err());
    }

    #[cfg(feature = "ed25519")]
    #[test]
    fn allow_strict_and_under_policy() {
        let (policy, _place_secret) = signed_policy();
        let place_key = policy.place_public_key;
        let person = Ed25519SecretKey::from_bytes([21u8; 32]);
        let flags = Flags {
            no_face: true,
            no_voice: true,
            no_identify: true,
            no_retain: true,
        };

        // Cas conforme : scope opaque déclaré, 15 min, signal signé.
        let mut signal = Signal::new_at("ephemeral-allow-test", flags, NOW, NOW + 900);
        signal.allow = vec![AllowEntry::for_place(OPAQUE, NOW + 900, &place_key)];
        signal.sign_ed25519_with(&person).expect("signature signal");
        assert!(allow_exemption_strict(
            &signal,
            OPAQUE,
            &place_key,
            NOW + 60
        ));
        let exemption =
            allow_exemption_under_policy(&signal, &policy, NOW + 60, &[]).expect("exemption");
        // Portée minimale déclarée : no-face seulement, pas no-voice.
        assert!(exemption.waives_no_face && !exemption.waives_no_voice);
        assert!(allow_names_place(&signal, &place_key));

        // Scope lisible : l'historique l'honorerait, le strict non.
        let mut readable = Signal::new_at("ephemeral-allow-test", flags, NOW, NOW + 900);
        readable.allow = vec![AllowEntry::for_place("doctor", NOW + 900, &place_key)];
        readable
            .sign_ed25519_with(&person)
            .expect("signature signal");
        assert!(readable.allows_authenticated("doctor", &place_key, NOW + 60));
        assert!(!allow_exemption_strict(
            &readable,
            "doctor",
            &place_key,
            NOW + 60
        ));
        assert!(allow_exemption_under_policy(&readable, &policy, NOW + 60, &[]).is_none());

        // Durée 1 h : au-dessus du plancher, refusée en strict.
        let mut long = Signal::new_at("ephemeral-allow-test", flags, NOW, NOW + 3600);
        long.allow = vec![AllowEntry::for_place(OPAQUE, NOW + 3600, &place_key)];
        long.sign_ed25519_with(&person).expect("signature signal");
        assert!(!allow_exemption_strict(&long, OPAQUE, &place_key, NOW + 60));
        assert!(allow_exemption_under_policy(&long, &policy, NOW + 60, &[]).is_none());

        // Scope opaque non déclaré dans la politique : refusé sous politique.
        let other_opaque = "s-fedcba9876543210fedcba9876543210";
        let mut undeclared = Signal::new_at("ephemeral-allow-test", flags, NOW, NOW + 900);
        undeclared.allow = vec![AllowEntry::for_place(other_opaque, NOW + 900, &place_key)];
        undeclared
            .sign_ed25519_with(&person)
            .expect("signature signal");
        assert!(allow_exemption_strict(
            &undeclared,
            other_opaque,
            &place_key,
            NOW + 60
        ));
        assert!(allow_exemption_under_policy(&undeclared, &policy, NOW + 60, &[]).is_none());

        // Politique falsifiée après signature : aucune exemption dessous.
        let mut tampered_policy = policy.clone();
        tampered_policy.allow_scopes[0].max_duration_secs = 3600;
        assert!(allow_exemption_under_policy(&signal, &tampered_policy, NOW + 60, &[]).is_none());

        // Évaluation émetteur : avertissements avant émission.
        let assessments = assess_allow_entries(&readable);
        assert_eq!(assessments.len(), 1);
        assert!(!assessments[0].opaque_scope && assessments[0].authenticated);
        assert!(assessments[0]
            .warnings
            .iter()
            .any(|w| w.code() == "readable-scope"));
        let mut unauth = Signal::new_at("ephemeral-allow-test", flags, NOW, NOW + 3600);
        unauth.allow = vec![AllowEntry::new("doctor", NOW + 3600)];
        let assessments = assess_allow_entries(&unauth);
        let codes: Vec<String> = assessments[0].warnings.iter().map(|w| w.code()).collect();
        assert!(codes.contains(&"readable-scope".to_string()));
        assert!(codes.contains(&"unauthenticated-entry".to_string()));
        assert!(codes.contains(&"duration-above-floor:3600".to_string()));
    }
}
