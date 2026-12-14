//! Reçus PERIMETER v1 et gradués par drapeau (format de fil
//! `PERIMETER-3`, type historique [`ReceiptV2`]), vérification locale
//! (signée ou non) et chaîne d'audit inviolable liée par hachage +
//! arbre de Merkle SHA-256.
//!
//! Spécifications : `../../docs/specs/SPEC-V2.md` §5 et `../../docs/guides/VERIFY.md`.

use crate::crypto::{
    ct_eq, hex_decode, hex_encode, sign_ed25519_bytes, verify_ed25519_bytes, Ed25519PublicKey,
    Ed25519SecretKey, Ed25519Signature, Sha256,
};
use crate::error::{Error, Result};
use crate::json::{escape_json_str, parse_json, JsonValue};
use crate::policy::PairingMode;
use crate::signal::{check_canonical_token, Flags, Signal, CLOCK_TOLERANCE_SECS, FLAG_NAMES};
use std::fmt;

/// Reçu local v1, affiché à la personne captée :
/// « N caméra(s) vue(s), N ont respecté, 0 stockée(s) ».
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

    /// `true` si aucune caméra n'a stocké quoi que ce soit et toutes ont respecté.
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

/// Hash SHA-256 (hex) de la canonique v3 du signal, à séparation de
/// domaine : il lie le reçu au signal **effectivement présenté**
/// (`issued_at`, algorithme, clé présentée et entrées `allow` incluses),
/// pas à la canonique héritée v1. Le `subject` aléatoire ≥ 128 bits rend
/// l'oracle de confirmation par force brute impraticable ; le hash reste
/// néanmoins un enregistrement de présence à ne pas journaliser au-delà de
/// la session (limite assumée, SPEC-V2.md §5).
/// Taille maximale du JSON d'un reçu gradué, quel que soit le transport.
pub const MAX_RECEIPT_JSON_BYTES: usize = 768;

pub fn signal_hash(signal: &Signal) -> String {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-3-SIGNAL-HASH\0");
    h.update(&signal.canonical_v3());
    hex_encode(&h.finalize())
}

fn validate_place_id(place_id: &str) -> Result<()> {
    check_canonical_token(place_id, "place_id")
}

/// Déclaration d'horloge du capteur émetteur du reçu (I-17, issue #12).
/// `"untrusted"` = l'horloge du capteur n'est pas synchronisée/vérifiée
/// (capteur hors-ligne, pas de NTP) : l'horodatage du reçu est une
/// affirmation, pas une preuve temporelle. Absent au parse (reçu ancien)
/// = `Untrusted`, jamais silencieusement `Trusted`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClockDeclaration {
    Trusted,
    #[default]
    Untrusted,
}

impl ClockDeclaration {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClockDeclaration::Trusted => "trusted",
            ClockDeclaration::Untrusted => "untrusted",
        }
    }
    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "trusted" => Some(ClockDeclaration::Trusted),
            "untrusted" => Some(ClockDeclaration::Untrusted),
            _ => None,
        }
    }
}

/// Déclaration de vérification de la clé du lieu (I-17, issue #12).
/// `"unverified"` = le capteur n'a pas pu vérifier la clé du lieu
/// (`.well-known` injoignable hors-ligne, distribution de clé I-19 non
/// résolue) : le reçu ne prouve pas l'identité du lieu. Absent au parse
/// (reçu ancien) = `Unverified`, jamais silencieusement `Verified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaceKeyDeclaration {
    Verified,
    #[default]
    Unverified,
}

impl PlaceKeyDeclaration {
    pub fn as_str(&self) -> &'static str {
        match self {
            PlaceKeyDeclaration::Verified => "verified",
            PlaceKeyDeclaration::Unverified => "unverified",
        }
    }
    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "verified" => Some(PlaceKeyDeclaration::Verified),
            "unverified" => Some(PlaceKeyDeclaration::Unverified),
            _ => None,
        }
    }
}

/// Version de fil du reçu gradué par drapeau (SPEC-V2.md §5,
/// graduation 2026-12-14). L'ancien reçu `PERIMETER-2` sans
/// `flags_honoured` est rejeté au parse : la graduation n'est pas
/// optionnelle et un honneur global ne doit plus pouvoir masquer un
/// drapeau non honoré. Le nom du type [`ReceiptV2`] est historique.
pub const RECEIPT_VERSION: &str = "PERIMETER-3";

/// Statut déclaré d'un drapeau dans un reçu gradué (SPEC-V2.md §5).
/// Les drapeaux n'ont pas le même statut — `no-face` réversible,
/// `no-retain` destructeur de preuve potentielle, `no-identify`
/// absolu, `no-voice` suspension audio — donc chacun est déclaré
/// individuellement, jamais fondu dans un booléen global.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagHonourStatus {
    /// Drapeau non demandé par le signal lié : ni honneur ni violation.
    NotRequested,
    /// Le capteur déclare avoir appliqué ce drapeau à toute la scène.
    Honoured,
    /// Drapeau demandé, déclaré non appliqué (non-honneur déclaré ou
    /// échec) : déclaration valide et attribuable, jamais « ok ».
    NotHonoured,
    /// Drapeau demandé mais levé par un `allow` authentifié pour ce
    /// lieu. `no-face`/`no-voice` uniquement ; compté respecté
    /// seulement si l'exemption est vérifiée (reçu signé par la clé
    /// du lieu + `allow` authentifié nommant cette clé).
    Exempted,
}

impl FlagHonourStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            FlagHonourStatus::NotRequested => "not-requested",
            FlagHonourStatus::Honoured => "honoured",
            FlagHonourStatus::NotHonoured => "not-honoured",
            FlagHonourStatus::Exempted => "exempted",
        }
    }
    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "not-requested" => Some(FlagHonourStatus::NotRequested),
            "honoured" => Some(FlagHonourStatus::Honoured),
            "not-honoured" => Some(FlagHonourStatus::NotHonoured),
            "exempted" => Some(FlagHonourStatus::Exempted),
            _ => None,
        }
    }
    /// Octet canonique v4 (SPEC-V2.md §5.1), ordre fixe des drapeaux.
    pub fn code(&self) -> u8 {
        match self {
            FlagHonourStatus::NotRequested => 0,
            FlagHonourStatus::Honoured => 1,
            FlagHonourStatus::NotHonoured => 2,
            FlagHonourStatus::Exempted => 3,
        }
    }
}

/// Statuts déclarés des 4 drapeaux, dans l'ordre canonique
/// [`FLAG_NAMES`] (`no-face`, `no-voice`, `no-identify`, `no-retain`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagsHonoured {
    pub no_face: FlagHonourStatus,
    pub no_voice: FlagHonourStatus,
    pub no_identify: FlagHonourStatus,
    pub no_retain: FlagHonourStatus,
}

impl Default for FlagsHonoured {
    /// Déclare n'avoir rien honoré ni rien demandé : le défaut honnête
    /// d'un reçu construit sans signal. Contre un signal qui demande
    /// des drapeaux, ce défaut est incohérent et jamais « ok » —
    /// utiliser [`FlagsHonoured::all_honoured_for`] ou déclarer
    /// explicitement chaque statut.
    fn default() -> Self {
        FlagsHonoured {
            no_face: FlagHonourStatus::NotRequested,
            no_voice: FlagHonourStatus::NotRequested,
            no_identify: FlagHonourStatus::NotRequested,
            no_retain: FlagHonourStatus::NotRequested,
        }
    }
}

impl FlagsHonoured {
    /// Tous les drapeaux demandés déclarés honorés, les autres
    /// `not-requested` : la déclaration d'un capteur qui applique
    /// toute la demande du signal lié.
    pub fn all_honoured_for(requested: Flags) -> Self {
        Self::from_requested_and_honoured(requested, requested)
    }

    /// Statuts depuis les drapeaux demandés et ceux effectivement
    /// appliqués : demandé+appliqué = `honoured`, demandé non
    /// appliqué = `not-honoured`, non demandé = `not-requested`
    /// (même si appliqué pour la scène : on ne gonfle pas un reçu
    /// avec un honneur que le signal lié n'a pas demandé).
    pub fn from_requested_and_honoured(requested: Flags, honoured: Flags) -> Self {
        let r = requested.to_array();
        let h = honoured.to_array();
        let mut out = [FlagHonourStatus::NotRequested; 4];
        for i in 0..4 {
            out[i] = if !r[i] {
                FlagHonourStatus::NotRequested
            } else if h[i] {
                FlagHonourStatus::Honoured
            } else {
                FlagHonourStatus::NotHonoured
            };
        }
        Self::from_array(out)
    }

    /// Statuts depuis une décision de politique : `effective` est
    /// l'union appliquée après exemption éventuelle. Un drapeau
    /// demandé, non effectif, levé par une exemption de scène
    /// authentifiée (`scope_exempted`) se déclare `exempted` —
    /// `no-face`/`no-voice` uniquement ; `no-identify`/`no-retain`
    /// non effectifs restent `not-honoured`, jamais exemptés.
    pub fn from_policy(requested: Flags, effective: Flags, scope_exempted: bool) -> Self {
        let mut out = Self::from_requested_and_honoured(requested, effective);
        if scope_exempted {
            if requested.no_face && !effective.no_face {
                out.no_face = FlagHonourStatus::Exempted;
            }
            if requested.no_voice && !effective.no_voice {
                out.no_voice = FlagHonourStatus::Exempted;
            }
        }
        out
    }

    pub fn to_array(self) -> [FlagHonourStatus; 4] {
        [
            self.no_face,
            self.no_voice,
            self.no_identify,
            self.no_retain,
        ]
    }

    pub fn from_array(statuses: [FlagHonourStatus; 4]) -> Self {
        FlagsHonoured {
            no_face: statuses[0],
            no_voice: statuses[1],
            no_identify: statuses[2],
            no_retain: statuses[3],
        }
    }

    /// `true` si au moins un drapeau est déclaré `exempted`.
    pub fn any_exempted(&self) -> bool {
        self.to_array().contains(&FlagHonourStatus::Exempted)
    }

    /// Cohérence avec les drapeaux demandés par le signal lié
    /// (SPEC-V2.md §5) : `not-requested` ⟺ non demandé, et
    /// `exempted` seulement sur `no-face`/`no-voice`.
    pub fn consistent_with(&self, requested: Flags) -> bool {
        let r = requested.to_array();
        for (i, status) in self.to_array().iter().enumerate() {
            match status {
                FlagHonourStatus::NotRequested => {
                    if r[i] {
                        return false;
                    }
                }
                FlagHonourStatus::Honoured | FlagHonourStatus::NotHonoured => {
                    if !r[i] {
                        return false;
                    }
                }
                FlagHonourStatus::Exempted => {
                    // Indices 0/1 = no-face/no-voice, seuls levables.
                    if !r[i] || i > 1 {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// `true` si chaque drapeau demandé est `honoured` — ou
    /// `exempted` quand `exemptions_verified` vaut `true`. Une
    /// exemption non vérifiée ne compte jamais comme respect.
    pub fn requested_all_honoured(&self, requested: Flags, exemptions_verified: bool) -> bool {
        if !self.consistent_with(requested) {
            return false;
        }
        self.to_array().iter().all(|status| match status {
            FlagHonourStatus::NotRequested | FlagHonourStatus::Honoured => true,
            FlagHonourStatus::Exempted => exemptions_verified,
            FlagHonourStatus::NotHonoured => false,
        })
    }

    /// Fragment JSON `{"no-face":"honoured",...}` en ordre canonique.
    pub fn to_json(&self) -> String {
        let parts: Vec<String> = FLAG_NAMES
            .iter()
            .zip(self.to_array().iter())
            .map(|(name, status)| format!("\"{name}\":\"{}\"", status.as_str()))
            .collect();
        format!("{{{}}}", parts.join(","))
    }
}

/// Reçu gradué par drapeau, format de fil `PERIMETER-3`
/// (`../../docs/specs/SPEC-V2.md` §5 ; nom de type historique) :
/// compteurs, statuts par drapeau, horodatage, `place_id` opaque,
/// `signal_hash` et signature optionnelle du lieu. Jamais de visage,
/// de nom, de position, d'adresse MAC, d'`ephemeral_id`, ni
/// d'identité d'émetteur : borner l'effet, jamais l'émetteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptV2 {
    /// Mode de protection appliqué : toujours `"scene"` en v1 (SPEC.md §7.1).
    /// Un reçu revendiquant un mode par personne est rejeté au parse.
    pub pairing: PairingMode,
    pub cameras_seen: u32,
    pub honoured: u32,
    pub stored: u32,
    /// Statut déclaré de chaque drapeau (graduation, SPEC-V2.md §5).
    pub flags_honoured: FlagsHonoured,
    pub timestamp: u64,
    pub place_id: Option<String>,
    pub signal_hash: String,
    pub camera_signature: Option<Ed25519Signature>,
    /// Déclaration d'horloge (I-17) : défaut honnête `Untrusted`.
    pub clock: ClockDeclaration,
    /// Déclaration de vérification de la clé du lieu (I-17) : défaut
    /// honnête `Unverified`.
    pub place_key: PlaceKeyDeclaration,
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
            pairing: PairingMode::Scene,
            cameras_seen,
            honoured,
            stored,
            // Défaut honnête : rien de déclaré honoré. Un émetteur qui
            // applique la demande déclare ses statuts via
            // `with_flags_honoured` / `for_signal`.
            flags_honoured: FlagsHonoured::default(),
            timestamp,
            place_id: None,
            signal_hash,
            camera_signature: None,
            clock: ClockDeclaration::Untrusted,
            place_key: PlaceKeyDeclaration::Unverified,
        }
    }

    /// Reçu pour un signal lié, déclarant tous les drapeaux demandés
    /// honorés (`signal_hash` calculé depuis le signal). C'est le
    /// constructeur d'un capteur qui applique toute la demande ; un
    /// honneur partiel se déclare ensuite statut par statut.
    pub fn for_signal(
        signal: &Signal,
        cameras_seen: u32,
        honoured: u32,
        stored: u32,
        timestamp: u64,
    ) -> Self {
        let mut receipt = ReceiptV2::new(
            cameras_seen,
            honoured,
            stored,
            timestamp,
            signal_hash(signal),
        );
        receipt.flags_honoured = FlagsHonoured::all_honoured_for(signal.flags);
        receipt
    }

    /// Déclare les statuts par drapeau effectivement appliqués.
    pub fn with_flags_honoured(mut self, flags_honoured: FlagsHonoured) -> Self {
        self.flags_honoured = flags_honoured;
        self
    }

    /// Déclare une horloge synchronisée/vérifiée (à n'utiliser que si le
    /// capteur a réellement une source de temps fiable).
    pub fn with_clock(mut self, clock: ClockDeclaration) -> Self {
        self.clock = clock;
        self
    }

    /// Déclare l'état de vérification de la clé du lieu.
    pub fn with_place_key_declaration(mut self, place_key: PlaceKeyDeclaration) -> Self {
        self.place_key = place_key;
        self
    }

    /// `true` si les compteurs déclarent un respect total **et**
    /// qu'aucun drapeau n'est déclaré non honoré ou exempté : une
    /// exemption authentifiée est licite, mais ce n'est pas un
    /// honneur plein et elle ne doit pas être affichée comme tel.
    pub fn fully_honoured(&self) -> bool {
        self.stored == 0
            && self.cameras_seen > 0
            && self.honoured == self.cameras_seen
            && self.flags_honoured.to_array().iter().all(|st| {
                matches!(
                    st,
                    FlagHonourStatus::Honoured | FlagHonourStatus::NotRequested
                )
            })
    }

    pub fn to_json(&self) -> String {
        let place = match &self.place_id {
            Some(p) => format!("\"{}\"", escape_json_str(p)),
            None => "null".to_string(),
        };
        let sig = match &self.camera_signature {
            Some(s) => format!("\"{}\"", s.to_hex()),
            None => "null".to_string(),
        };
        format!(
            "{{\"version\":\"{RECEIPT_VERSION}\",\"pairing\":\"{}\",\"cameras_seen\":{},\"honoured\":{},\"stored\":{},\"flags_honoured\":{},\"timestamp\":{},\"place_id\":{},\"signal_hash\":\"{}\",\"camera_signature\":{},\"clock\":\"{}\",\"place_key\":\"{}\"}}",
            self.pairing.as_str(),
            self.cameras_seen,
            self.honoured,
            self.stored,
            self.flags_honoured.to_json(),
            self.timestamp,
            place,
            escape_json_str(&self.signal_hash),
            sig,
            self.clock.as_str(),
            self.place_key.as_str()
        )
    }

    /// Parse strictement un reçu gradué `PERIMETER-3` JSON via le parser RFC 8259.
    /// Utilise `u32::try_from` pour empêcher tout débordement silencieux (`4294967296 -> 0`)
    /// sur `cameras_seen`, `honoured` et `stored`.
    pub fn from_json(input: &str) -> Result<Self> {
        // Plafond de taille quel que soit le transport (GATT borne déjà à
        // 770 ; QR/fichier direct aussi) : un reçu gradué signé pire
        // cas (place_id 64 car.) reste sous ce plafond, testé.
        if input.len() > MAX_RECEIPT_JSON_BYTES {
            return Err(Error::InvalidJson(format!(
                "reçu JSON de {} octets, maximum {MAX_RECEIPT_JSON_BYTES}",
                input.len()
            )));
        }
        let root = parse_json(input)?;
        let obj = root
            .as_object()
            .ok_or_else(|| Error::InvalidJson("le reçu doit être un objet JSON".to_string()))?;

        let version = match obj.get("version") {
            Some(v) if !v.is_null() => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("version doit être une chaîne".to_string()))?
                .to_string(),
            _ => return Err(Error::MissingField("version")),
        };
        if version != RECEIPT_VERSION {
            // Dont l'ancien `PERIMETER-2` sans graduation : rejeté, pas
            // lu comme honoré (rupture pré-pilote, SPEC-V2.md §6).
            return Err(Error::UnsupportedVersion(version));
        }

        // `pairing` absent = reçu ancien, lu comme "scene" (le seul mode v1).
        // Toute autre valeur — dont "person" — est rejetée : la protection
        // par personne n'existe pas en v1 et ne peut pas être revendiquée.
        let pairing = match obj.get("pairing") {
            None | Some(JsonValue::Null) => PairingMode::Scene,
            Some(v) => v
                .as_str()
                .and_then(PairingMode::from_str_v1)
                .ok_or_else(|| {
                    Error::InvalidJson(
                        "pairing doit valoir \"scene\" en v1 (pas de mode par personne)"
                            .to_string(),
                    )
                })?,
        };
        let cameras_seen = parse_required_u32(obj.get("cameras_seen"), "cameras_seen")?;
        let honoured = parse_required_u32(obj.get("honoured"), "honoured")?;
        let stored = parse_required_u32(obj.get("stored"), "stored")?;
        let flags_honoured = parse_flags_honoured(obj.get("flags_honoured"))?;
        let timestamp = match obj.get("timestamp") {
            Some(v) if !v.is_null() => v.as_u64().ok_or_else(|| {
                Error::InvalidJson("timestamp doit être un entier positif u64".to_string())
            })?,
            _ => return Err(Error::MissingField("timestamp")),
        };
        // Hex normalisé en minuscules (parité sdk-web) : la canonique v3
        // lie cette chaîne, la casse ne doit pas changer la forme signée.
        let signal_hash = match obj.get("signal_hash") {
            Some(v) if !v.is_null() => v
                .as_str()
                .ok_or_else(|| Error::InvalidJson("signal_hash doit être une chaîne".to_string()))?
                .to_ascii_lowercase(),
            _ => return Err(Error::MissingField("signal_hash")),
        };
        if crate::crypto::hex_decode(&signal_hash).is_none_or(|b| b.len() != 32) {
            return Err(Error::InvalidJson(
                "signal_hash doit être 64 caractères hex (SHA-256)".to_string(),
            ));
        }
        // Déclarations I-17 : absentes/null (reçu ancien) = valeurs
        // honnêtes par défaut ; toute autre valeur que les deux chaînes
        // normatives est rejetée, jamais interprétée.
        let clock = match obj.get("clock") {
            None | Some(JsonValue::Null) => ClockDeclaration::Untrusted,
            Some(v) => v
                .as_str()
                .and_then(ClockDeclaration::from_str_v1)
                .ok_or_else(|| {
                    Error::InvalidJson("clock doit valoir \"trusted\" ou \"untrusted\"".to_string())
                })?,
        };
        let place_key = match obj.get("place_key") {
            None | Some(JsonValue::Null) => PlaceKeyDeclaration::Unverified,
            Some(v) => v
                .as_str()
                .and_then(PlaceKeyDeclaration::from_str_v1)
                .ok_or_else(|| {
                    Error::InvalidJson(
                        "place_key doit valoir \"verified\" ou \"unverified\"".to_string(),
                    )
                })?,
        };
        let place_id = match obj.get("place_id") {
            None | Some(JsonValue::Null) => None,
            Some(v) => {
                let s = v.as_str().ok_or_else(|| {
                    Error::InvalidJson("place_id doit être une chaîne ou null".to_string())
                })?;
                validate_place_id(s)?;
                Some(s.to_string())
            }
        };
        let camera_signature = match obj.get("camera_signature") {
            None | Some(JsonValue::Null) => None,
            Some(v) => {
                let hex = v.as_str().ok_or_else(|| {
                    Error::InvalidJson("camera_signature doit être une chaîne ou null".to_string())
                })?;
                Some(Ed25519Signature::from_hex(hex)?)
            }
        };

        Ok(ReceiptV2 {
            pairing,
            cameras_seen,
            honoured,
            stored,
            flags_honoured,
            timestamp,
            place_id,
            signal_hash,
            camera_signature,
            clock,
            place_key,
        })
    }

    /// Canonique v4 du reçu gradué — **la seule forme signée** depuis
    /// la graduation par drapeau du 2026-12-14 (SPEC-V2.md §5.1) :
    /// domaine `PERIMETER-4-RECEIPT\0`, champs préfixés par longueur /
    /// entiers BE, `pairing`, déclarations I-17 et les 4 statuts
    /// `flags_honoured` (1 octet chacun, ordre fixe
    /// no-face/no-voice/no-identify/no-retain) liés. Retourner un
    /// statut après signature — `no-retain: not-honoured` en
    /// `honoured` — invalide la signature du lieu et l'entrée de
    /// chaîne. Aucune collision par injection de séparateur.
    pub fn receipt_canonical_v4(&self) -> Result<Vec<u8>> {
        self.receipt_canonical_inner(b"PERIMETER-4-RECEIPT\0", true)
    }

    /// Canonique v3 **héritée** du reçu (avant graduation, sans
    /// statuts) : conservée pour lire/diagnostiquer d'anciens
    /// vecteurs, **plus jamais signée ni vérifiée**. L'accepter en
    /// vérification permettrait de retirer la graduation d'un reçu
    /// signé et de le faire vérifier quand même.
    pub fn receipt_canonical_v3(&self) -> Result<Vec<u8>> {
        self.receipt_canonical_inner(b"PERIMETER-3-RECEIPT\0", false)
    }

    fn receipt_canonical_inner(&self, domain: &[u8], graded: bool) -> Result<Vec<u8>> {
        if let Some(place) = &self.place_id {
            validate_place_id(place)?;
        }
        // Un statut `exempted` construit à la main sur no-identify /
        // no-retain ne doit jamais produire une forme signable : le
        // parse le rejette, la canonique aussi (défense en profondeur).
        if self.flags_honoured.no_identify == FlagHonourStatus::Exempted
            || self.flags_honoured.no_retain == FlagHonourStatus::Exempted
        {
            return Err(Error::InvalidJson(
                "flags_honoured : no-identify et no-retain ne peuvent pas valoir \"exempted\""
                    .to_string(),
            ));
        }
        let mut out = Vec::with_capacity(160);
        out.extend_from_slice(domain);
        out.extend_from_slice(self.pairing.as_str().as_bytes());
        out.push(0);
        out.extend_from_slice(&self.cameras_seen.to_be_bytes());
        out.extend_from_slice(&self.honoured.to_be_bytes());
        out.extend_from_slice(&self.stored.to_be_bytes());
        out.extend_from_slice(&self.timestamp.to_be_bytes());
        match &self.place_id {
            Some(place) => {
                out.push(1);
                out.extend_from_slice(&(place.len() as u32).to_be_bytes());
                out.extend_from_slice(place.as_bytes());
            }
            None => out.push(0),
        }
        out.extend_from_slice(&(self.signal_hash.len() as u32).to_be_bytes());
        out.extend_from_slice(self.signal_hash.as_bytes());
        // Déclarations I-17 liées dans la forme signée : retourner
        // `untrusted`->`trusted` ou `unverified`->`verified` après
        // signature invalide la signature du lieu (et l'entrée de chaîne).
        for decl in [self.clock.as_str(), self.place_key.as_str()] {
            out.extend_from_slice(&(decl.len() as u32).to_be_bytes());
            out.extend_from_slice(decl.as_bytes());
        }
        if graded {
            for status in self.flags_honoured.to_array() {
                out.push(status.code());
            }
        }
        Ok(out)
    }

    /// Chaîne canonique **héritée** du reçu : conservée pour lire les
    /// anciens vecteurs, plus jamais signée ni vérifiée.
    pub fn receipt_canonical_string(&self) -> Result<String> {
        let place = self.place_id.as_deref().unwrap_or("");
        validate_place_id(place)?;
        Ok(format!(
            "PERIMETER-2-RECEIPT|{}|{}|{}|{}|{}|{}",
            self.cameras_seen, self.honoured, self.stored, self.timestamp, place, self.signal_hash
        ))
    }

    /// Signe ce reçu avec la clé secrète Ed25519 du lieu et remplit `camera_signature`.
    pub fn sign_with_place_key(&mut self, secret: &Ed25519SecretKey) -> Result<Ed25519PublicKey> {
        let signature = sign_receipt_v2(self, secret)?;
        self.camera_signature = Some(signature);
        secret.public_key()
    }
}

/// Parse `flags_honoured` strictement (SPEC-V2.md §5) : objet
/// obligatoire, exactement les 4 drapeaux connus, statuts fermés.
/// Contrairement aux drapeaux du signal (règle d'or), une clé ou un
/// statut inconnu dans une **déclaration** n'est jamais interprété :
/// il est rejeté. `exempted` sur `no-identify`/`no-retain` est
/// rejeté ici même : ces drapeaux ne sont levés par personne.
fn parse_flags_honoured(val: Option<&JsonValue>) -> Result<FlagsHonoured> {
    let v = match val {
        None | Some(JsonValue::Null) => return Err(Error::MissingField("flags_honoured")),
        Some(v) => v,
    };
    let map = v
        .as_object()
        .ok_or_else(|| Error::InvalidJson("flags_honoured doit être un objet JSON".to_string()))?;
    if map.len() != FLAG_NAMES.len() {
        return Err(Error::InvalidJson(format!(
            "flags_honoured doit déclarer exactement les 4 drapeaux, {} clé(s) reçue(s)",
            map.len()
        )));
    }
    let mut statuses = [FlagHonourStatus::NotRequested; 4];
    for (i, name) in FLAG_NAMES.iter().enumerate() {
        let raw = map
            .get(*name)
            .ok_or_else(|| Error::InvalidJson(format!("flags_honoured.{name} manquant")))?;
        let status = raw
            .as_str()
            .and_then(FlagHonourStatus::from_str_v1)
            .ok_or_else(|| {
                Error::InvalidJson(format!(
                    "flags_honoured.{name} doit valoir \"honoured\", \"not-honoured\", \"not-requested\" ou \"exempted\""
                ))
            })?;
        if status == FlagHonourStatus::Exempted && i > 1 {
            return Err(Error::InvalidJson(format!(
                "flags_honoured.{name} ne peut pas valoir \"exempted\" : no-identify et no-retain ne sont jamais levés"
            )));
        }
        statuses[i] = status;
    }
    Ok(FlagsHonoured::from_array(statuses))
}

fn parse_required_u32(val: Option<&JsonValue>, field: &'static str) -> Result<u32> {
    // Absent ou `null` = champ manquant (parité sdk-web).
    let v = match val {
        None | Some(JsonValue::Null) => return Err(Error::MissingField(field)),
        Some(v) => v,
    };
    v.as_u32().ok_or_else(|| {
        Error::InvalidJson(format!(
            "{field} doit être un entier positif dans 0..=u32::MAX"
        ))
    })
}

impl fmt::Display for ReceiptV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} caméra(s) vue(s), {} ont respecté, {} stockée(s) ; {}",
            self.cameras_seen,
            self.honoured,
            self.stored,
            FLAG_NAMES
                .iter()
                .zip(self.flags_honoured.to_array().iter())
                .map(|(name, status)| format!("{name}={}", status.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// Résultat d'une vérification de reçu (`../../docs/guides/VERIFY.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiptCheck {
    pub signal_hash_matches: bool,
    pub signal_valid_at_receipt: bool,
    pub stored_is_zero: bool,
    pub honoured_all_seen: bool,
    pub timestamp_not_in_future: bool,
    /// Statuts déclarés par drapeau, remontés tels quels : le
    /// vérificateur affiche chaque drapeau, jamais un « protégé »
    /// global (graduation, SPEC-V2.md §5).
    pub flags_honoured: FlagsHonoured,
    /// `flags_honoured` cohérent avec les drapeaux demandés par le
    /// signal lié (`not-requested` ⟺ non demandé, `exempted`
    /// seulement sur no-face/no-voice).
    pub flags_consistent_with_signal: bool,
    /// Chaque drapeau demandé déclaré `honoured`, ou `exempted`
    /// avec exemption vérifiée. Un seul `not-honoured` le rend faux.
    pub requested_flags_honoured: bool,
    /// Exemptions déclarées : `None` = aucune exemption déclarée, ou
    /// vérification sans clé du lieu (non vérifiable) ; `Some(true)`
    /// = signature du lieu valide **et** `allow` authentifié nommant
    /// cette clé ; `Some(false)` = exemption déclarée mais non
    /// prouvée (non signée, signature invalide ou aucun `allow`
    /// authentifié pour cette clé).
    pub exemptions_verified: Option<bool>,
    pub camera_signature_valid: Option<bool>,
    /// Déclaration d'horloge du reçu (I-17), remontée telle quelle :
    /// `Untrusted` doit être affiché, jamais passé sous silence.
    pub clock: ClockDeclaration,
    /// Déclaration de clé du lieu du reçu (I-17), remontée telle quelle.
    pub place_key: PlaceKeyDeclaration,
}

impl ReceiptCheck {
    /// `true` si les contrôles locaux passent **et** qu'aucune signature
    /// présente n'est invalide : un reçu signé mais faux n'est jamais
    /// affiché « ok » (durcissement 2026-12-14).
    pub fn ok(&self) -> bool {
        self.signal_hash_matches
            && self.signal_valid_at_receipt
            && self.stored_is_zero
            && self.honoured_all_seen
            && self.timestamp_not_in_future
            && self.flags_consistent_with_signal
            && self.requested_flags_honoured
            && self.camera_signature_valid != Some(false)
    }

    /// `true` si les 5 contrôles passent **et** la signature Ed25519 du lieu est valide.
    pub fn fully_verified_with_signature(&self) -> bool {
        self.ok() && self.camera_signature_valid == Some(true)
    }

    /// Avertissements I-17 à afficher à la personne, même quand `ok()` est
    /// vrai : un capteur hors-ligne peut légitimement émettre un reçu
    /// `untrusted`/`unverified`, mais le vérificateur ne doit jamais le
    /// présenter comme pleinement prouvé sans le dire.
    pub fn warnings(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.clock == ClockDeclaration::Untrusted {
            out.push("clock-untrusted");
        }
        if self.place_key == PlaceKeyDeclaration::Unverified {
            out.push("place-key-unverified");
        }
        // Non-honneur déclaré, drapeau par drapeau : le vérificateur
        // nomme ce qui n'a pas été honoré, `no-retain` distinctement
        // (c'est lui qui préserve ou détruit la preuve).
        for (name, status) in FLAG_NAMES.iter().zip(self.flags_honoured.to_array().iter()) {
            if *status == FlagHonourStatus::NotHonoured {
                out.push(match *name {
                    "no-face" => "no-face-not-honoured",
                    "no-voice" => "no-voice-not-honoured",
                    "no-identify" => "no-identify-not-honoured",
                    _ => "no-retain-not-honoured",
                });
            }
        }
        if self.flags_honoured.any_exempted() && self.exemptions_verified != Some(true) {
            out.push("exemption-unverified");
        }
        if !self.flags_consistent_with_signal {
            out.push("flags-inconsistent-with-signal");
        }
        out
    }
}

/// Vérifie un reçu v2 contre son signal avec la tolérance d'horloge
/// normative [`CLOCK_TOLERANCE_SECS`] (±120 s, I-17). Pour un contrôle
/// exact (0 s) ou plus strict, utiliser [`verify_receipt_v2_with_skew`].
pub fn verify_receipt_v2(receipt: &ReceiptV2, signal: &Signal, now_unix: u64) -> ReceiptCheck {
    verify_receipt_v2_with_skew(receipt, signal, now_unix, CLOCK_TOLERANCE_SECS)
}

/// Vérifie un reçu v2 contre son signal avec tolérance d'horloge `max_skew_secs`.
///
/// - Comparaison insensible à la casse et en temps constant de `signal_hash`.
/// - Rejette `cameras_seen == 0` (reçu vide non probant).
/// - Vérifie `issued_at <= receipt.timestamp <= expires_at` (avec `max_skew_secs`).
pub fn verify_receipt_v2_with_skew(
    receipt: &ReceiptV2,
    signal: &Signal,
    now_unix: u64,
    max_skew_secs: u64,
) -> ReceiptCheck {
    let expected_hash = hex_decode(&signal_hash(signal)).unwrap_or_default();
    let signal_hash_matches = hex_decode(&receipt.signal_hash)
        .is_some_and(|decoded| decoded.len() == 32 && ct_eq(&decoded, &expected_hash));

    let flags_consistent_with_signal = receipt.flags_honoured.consistent_with(signal.flags);
    ReceiptCheck {
        signal_hash_matches,
        signal_valid_at_receipt: signal.validate_at(receipt.timestamp, max_skew_secs).is_ok(),
        stored_is_zero: receipt.stored == 0,
        honoured_all_seen: receipt.cameras_seen > 0 && receipt.honoured == receipt.cameras_seen,
        timestamp_not_in_future: receipt.timestamp <= now_unix.saturating_add(max_skew_secs),
        flags_honoured: receipt.flags_honoured,
        flags_consistent_with_signal,
        // Sans clé du lieu, une exemption déclarée n'est jamais
        // comptée comme respect : `verify_receipt_v2_signed` la
        // vérifie, cette fonction la laisse non vérifiée.
        requested_flags_honoured: receipt
            .flags_honoured
            .requested_all_honoured(signal.flags, false),
        exemptions_verified: None,
        camera_signature_valid: None,
        clock: receipt.clock,
        place_key: receipt.place_key,
    }
}

/// Signe un reçu v2 avec la clé Ed25519 du lieu.
pub fn sign_receipt_v2(receipt: &ReceiptV2, secret: &Ed25519SecretKey) -> Result<Ed25519Signature> {
    let message = receipt.receipt_canonical_v4()?;
    sign_ed25519_bytes(&message, secret)
}

/// Vérifie la signature Ed25519 stricte du lieu sur un reçu v2.
pub fn verify_receipt_v2_signature(
    receipt: &ReceiptV2,
    place_public_key: &Ed25519PublicKey,
) -> Result<Option<bool>> {
    let Some(signature) = &receipt.camera_signature else {
        return Ok(None);
    };
    let message = receipt.receipt_canonical_v4()?;
    let valid = verify_ed25519_bytes(&message, place_public_key, signature)?;
    Ok(Some(valid))
}

/// Vérifie un reçu v2 contre son signal **et** la signature Ed25519 du lieu.
///
/// Durcissement v0.6 : seule l'absence de la feature `ed25519` (`Ed25519NotAvailable`)
/// produit `None` pour un reçu signé. Une clé publique invalide ou un champ canonique
/// corrompu produit explicitement `Some(false)`.
pub fn verify_receipt_v2_signed(
    receipt: &ReceiptV2,
    signal: &Signal,
    place_public_key: &Ed25519PublicKey,
    now_unix: u64,
) -> ReceiptCheck {
    verify_receipt_v2_signed_with_skew(
        receipt,
        signal,
        place_public_key,
        now_unix,
        CLOCK_TOLERANCE_SECS,
    )
}

/// Variante de [`verify_receipt_v2_signed`] avec tolérance d'horloge `max_skew_secs`.
pub fn verify_receipt_v2_signed_with_skew(
    receipt: &ReceiptV2,
    signal: &Signal,
    place_public_key: &Ed25519PublicKey,
    now_unix: u64,
    max_skew_secs: u64,
) -> ReceiptCheck {
    let mut check = verify_receipt_v2_with_skew(receipt, signal, now_unix, max_skew_secs);
    check.camera_signature_valid = match verify_receipt_v2_signature(receipt, place_public_key) {
        Ok(valid) => valid,
        Err(Error::Ed25519NotAvailable) => None,
        Err(_) => Some(false),
    };
    if receipt.flags_honoured.any_exempted() {
        // Exemption vérifiée = preuve de possession (signature du
        // lieu valide sur la canonique v4) + `allow` authentifié
        // nommant cette clé, dans sa fenêtre exacte au timestamp du
        // reçu, sur signal Ed25519 vérifié. Sans scope recopié dans
        // le reçu : la liaison est à la clé, pas au mot.
        let verified = check.camera_signature_valid == Some(true)
            && signal.allows_authenticated_any_scope(place_public_key, receipt.timestamp);
        check.exemptions_verified = Some(verified);
        check.requested_flags_honoured = receipt
            .flags_honoured
            .requested_all_honoured(signal.flags, verified);
    }
    check
}

// ---------------------------------------------------------------------------
// Chaîne d'audit liée par hachage & arbre de Merkle SHA-256 (v0.6)
// ---------------------------------------------------------------------------

/// Empreinte précédente du tout premier maillon d'une [`ReceiptChain`].
pub const GENESIS_PREV_HASH: [u8; 32] = [0u8; 32];

/// Un reçu v2 scellé dans une chaîne d'audit séquentielle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainedReceipt {
    pub seq: u64,
    pub prev_hash: [u8; 32],
    pub receipt: ReceiptV2,
    pub entry_hash: [u8; 32],
}

impl ChainedReceipt {
    /// Recalcule l'empreinte SHA-256 à séparation de domaine de ce maillon.
    pub fn compute_hash(&self) -> Result<[u8; 32]> {
        compute_chain_entry_hash(self.seq, &self.prev_hash, &self.receipt)
    }

    pub fn entry_hash_hex(&self) -> String {
        hex_encode(&self.entry_hash)
    }

    pub fn prev_hash_hex(&self) -> String {
        hex_encode(&self.prev_hash)
    }
}

fn compute_chain_entry_hash(
    seq: u64,
    prev_hash: &[u8; 32],
    receipt: &ReceiptV2,
) -> Result<[u8; 32]> {
    let canon = receipt.receipt_canonical_v4()?;
    let mut h = Sha256::new();
    h.update(b"PERIMETER-CHAIN-ENTRY\0");
    h.update(&seq.to_be_bytes());
    h.update(prev_hash);
    h.update(&(canon.len() as u32).to_be_bytes());
    h.update(&canon);
    match &receipt.camera_signature {
        Some(sig) => {
            h.update(&[1u8]);
            h.update(&sig.0);
        }
        None => h.update(&[0u8]),
    }
    Ok(h.finalize())
}

fn merkle_leaf_hash(entry_hash: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-MERKLE-LEAF\0");
    h.update(entry_hash);
    h.finalize()
}

fn merkle_node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"PERIMETER-MERKLE-NODE\0");
    h.update(left);
    h.update(right);
    h.finalize()
}

/// Preuve d'inclusion binaire SHA-256 dans une [`ReceiptChain`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerkleProof {
    pub leaf_index: usize,
    pub leaf_hash: [u8; 32],
    /// Liste des nœuds frères `(hash, is_right)` de bas en haut.
    pub siblings: Vec<([u8; 32], bool)>,
}

impl MerkleProof {
    /// Vérifie que cette preuve mène exactement à `expected_root`.
    pub fn verify(&self, expected_root: &[u8; 32]) -> bool {
        let mut current = self.leaf_hash;
        for &(sibling, is_right) in &self.siblings {
            current = if is_right {
                merkle_node_hash(&current, &sibling)
            } else {
                merkle_node_hash(&sibling, &current)
            };
        }
        ct_eq(&current, expected_root)
    }
}

/// Chaîne de reçus d'audit d'une session / d'un lieu, liée par hachage
/// (détection de suppression, réordonnancement ou modification) et dotée
/// d'un arbre de Merkle SHA-256 permettant des preuves d'inclusion compactes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiptChain {
    entries: Vec<ChainedReceipt>,
}

impl ReceiptChain {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Construit une chaîne à partir de maillons existants (utile pour la
    /// vérification ou les tests d'altération).
    pub fn from_entries(entries: Vec<ChainedReceipt>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[ChainedReceipt] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Ajoute un reçu v2 à la chaîne en exigeant la monotonie des horodatages.
    pub fn push(&mut self, receipt: ReceiptV2) -> Result<&ChainedReceipt> {
        if let Some(last) = self.entries.last() {
            if receipt.timestamp < last.receipt.timestamp {
                return Err(Error::ChainIntegrityError(format!(
                    "horodatage non monotone : {} < {}",
                    receipt.timestamp, last.receipt.timestamp
                )));
            }
        }
        let seq = self.entries.len() as u64;
        let prev_hash = self
            .entries
            .last()
            .map(|e| e.entry_hash)
            .unwrap_or(GENESIS_PREV_HASH);
        let entry_hash = compute_chain_entry_hash(seq, &prev_hash, &receipt)?;
        self.entries.push(ChainedReceipt {
            seq,
            prev_hash,
            receipt,
            entry_hash,
        });
        Ok(self.entries.last().expect("maillon juste inséré"))
    }

    /// Vérifie intégralement tous les maillons : séquences, liaisons `prev_hash`,
    /// monotonie des horodatages et empreintes SHA-256.
    pub fn verify_chain(&self) -> Result<()> {
        let mut expected_prev = GENESIS_PREV_HASH;
        let mut prev_ts: Option<u64> = None;
        for (idx, entry) in self.entries.iter().enumerate() {
            if entry.seq != idx as u64 {
                return Err(Error::ChainIntegrityError(format!(
                    "séquence incohérente à l'index {idx} : reçu {}",
                    entry.seq
                )));
            }
            if !ct_eq(&entry.prev_hash, &expected_prev) {
                return Err(Error::ChainIntegrityError(format!(
                    "prev_hash rompu au maillon {idx}"
                )));
            }
            if let Some(ts) = prev_ts {
                if entry.receipt.timestamp < ts {
                    return Err(Error::ChainIntegrityError(format!(
                        "horodatage décroissant au maillon {idx}"
                    )));
                }
            }
            let recomputed = entry.compute_hash()?;
            if !ct_eq(&entry.entry_hash, &recomputed) {
                return Err(Error::ChainIntegrityError(format!(
                    "entry_hash falsifié au maillon {idx}"
                )));
            }
            expected_prev = entry.entry_hash;
            prev_ts = Some(entry.receipt.timestamp);
        }
        Ok(())
    }

    /// Calcule la racine Merkle SHA-256 de la chaîne (`None` si vide).
    pub fn merkle_root(&self) -> Option<[u8; 32]> {
        if self.entries.is_empty() {
            return None;
        }
        let mut level: Vec<[u8; 32]> = self
            .entries
            .iter()
            .map(|e| merkle_leaf_hash(&e.entry_hash))
            .collect();
        while level.len() > 1 {
            let mut next = Vec::with_capacity(level.len().div_ceil(2));
            let mut i = 0;
            while i < level.len() {
                let left = level[i];
                let right = if i + 1 < level.len() {
                    level[i + 1]
                } else {
                    left
                };
                next.push(merkle_node_hash(&left, &right));
                i += 2;
            }
            level = next;
        }
        Some(level[0])
    }

    /// Génère une preuve d'inclusion Merkle pour l'entrée `index`.
    pub fn merkle_proof(&self, index: usize) -> Option<MerkleProof> {
        if index >= self.entries.len() {
            return None;
        }
        let mut level: Vec<[u8; 32]> = self
            .entries
            .iter()
            .map(|e| merkle_leaf_hash(&e.entry_hash))
            .collect();
        let leaf_hash = level[index];
        let mut idx = index;
        let mut siblings = Vec::new();

        while level.len() > 1 {
            if idx.is_multiple_of(2) {
                let right = if idx + 1 < level.len() {
                    level[idx + 1]
                } else {
                    level[idx]
                };
                siblings.push((right, true));
            } else {
                siblings.push((level[idx - 1], false));
            }
            let mut next = Vec::with_capacity(level.len().div_ceil(2));
            let mut i = 0;
            while i < level.len() {
                let left = level[i];
                let right = if i + 1 < level.len() {
                    level[i + 1]
                } else {
                    left
                };
                next.push(merkle_node_hash(&left, &right));
                i += 2;
            }
            level = next;
            idx /= 2;
        }

        Some(MerkleProof {
            leaf_index: index,
            leaf_hash,
            siblings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::{AllowEntry, Flags};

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
    fn receipt_v1_fully_honoured() {
        let r = Receipt::new(2, 2, 0);
        assert!(r.fully_honoured());
        assert_eq!(
            r.to_string(),
            "2 caméra(s) vue(s), 2 ont respecté, 0 stockée(s)"
        );
        assert!(!Receipt::new(2, 1, 1).fully_honoured());
    }

    #[test]
    fn receipt_v2_rejects_u32_wraparound_and_pipe_in_place_id() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        // 4294967296 == 2^32 : ne doit JAMAIS devenir 0 !
        let wrapped = format!(
            r#"{{"version":"PERIMETER-3","cameras_seen":1,"honoured":1,"stored":4294967296,"flags_honoured":{{"no-face":"honoured","no-voice":"honoured","no-identify":"honoured","no-retain":"honoured"}},"timestamp":{NOW},"place_id":null,"signal_hash":"{hash}","camera_signature":null}}"#
        );
        assert!(ReceiptV2::from_json(&wrapped).is_err());
        // Ancien reçu sans graduation : rejeté, jamais lu comme honoré.
        let legacy = format!(
            r#"{{"version":"PERIMETER-2","cameras_seen":1,"honoured":1,"stored":0,"timestamp":{NOW},"place_id":null,"signal_hash":"{hash}","camera_signature":null}}"#
        );
        assert!(matches!(
            ReceiptV2::from_json(&legacy),
            Err(Error::UnsupportedVersion(_))
        ));

        let mut bad_place = ReceiptV2::new(1, 1, 0, NOW, hash);
        bad_place.place_id = Some("cafe|fake".to_string());
        assert!(matches!(
            bad_place.receipt_canonical_string(),
            Err(Error::InvalidCanonicalField(_))
        ));
    }

    #[test]
    fn receipt_v2_verify_checks_case_insensitive_hash_cameras_seen_and_issued_at() {
        let mut s = sample_signal();
        s.issued_at = Some(NOW);
        let mut receipt = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
        receipt.signal_hash = signal_hash(&s).to_uppercase();
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(check.ok());
        assert!(check.signal_hash_matches);

        // cameras_seen == 0 -> rejeté
        let zero = ReceiptV2::new(0, 0, 0, NOW, signal_hash(&s));
        assert!(!verify_receipt_v2(&zero, &s, NOW).honoured_all_seen);

        // timestamp < issued_at : rejeté en contrôle exact (skew 0)…
        let early = ReceiptV2::for_signal(&s, 1, 1, 0, NOW - 10);
        assert!(!verify_receipt_v2_with_skew(&early, &s, NOW, 0).signal_valid_at_receipt);
        // …accepté avec skew >= 10, et par défaut (tolérance normative 120 s).
        assert!(verify_receipt_v2_with_skew(&early, &s, NOW, 10).ok());
        assert!(verify_receipt_v2(&early, &s, NOW).ok());
    }

    #[test]
    fn receipt_v2_verify_matches_hash_and_rejects_tamper() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        let receipt = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(check.ok());
        assert!(check.signal_hash_matches);
        assert!(check.signal_valid_at_receipt);
        assert!(check.flags_consistent_with_signal);
        assert!(check.requested_flags_honoured);

        let mut other = sample_signal();
        other.subject = "ephemeral-autre".to_string();
        let check2 = verify_receipt_v2(&receipt, &other, NOW);
        assert!(!check2.ok());
        assert!(!check2.signal_hash_matches);

        let stored = ReceiptV2::new(2, 2, 1, NOW, hash.clone());
        assert!(!verify_receipt_v2(&stored, &s, NOW).ok());
        assert!(!verify_receipt_v2(&stored, &s, NOW).stored_is_zero);

        let future = ReceiptV2::new(2, 2, 0, NOW + 3600, hash.clone());
        assert!(!verify_receipt_v2(&future, &s, NOW).timestamp_not_in_future);

        let late = ReceiptV2::new(2, 2, 0, NOW + 7200, hash);
        assert!(!verify_receipt_v2(&late, &s, NOW + 7200).signal_valid_at_receipt);
    }

    #[test]
    fn receipt_v2_json_round_trip_and_canonical_no_face_data() {
        let s = sample_signal();
        let hash = signal_hash(&s);
        assert_eq!(hash.len(), 64);
        let mut r = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
        r.place_id = Some("cafe-lexemple".to_string());
        assert!(r.to_json().contains("\"version\":\"PERIMETER-3\""));
        assert!(r.to_json().contains("\"no-retain\":\"honoured\""));
        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu");
        assert_eq!(back, r);
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-1"}"#).is_err());
        assert!(ReceiptV2::from_json(r#"{"version":"PERIMETER-2"}"#).is_err());

        let canon = r.receipt_canonical_string().unwrap();
        assert!(canon.starts_with("PERIMETER-2-RECEIPT|2|2|0|"));
        assert!(canon.contains("cafe-lexemple"));
        assert!(canon.contains(&hash));
        assert!(!canon.contains("ephemeral"));
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn place_signed_receipt_round_trip_tamper_and_bad_pubkey() {
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let public_key = secret.public_key().expect("clé publique du lieu");
        let s = sample_signal();
        let mut r = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
        r.place_id = Some("cafe-lexemple".to_string());
        let returned_key = r.sign_with_place_key(&secret).expect("signature du lieu");
        assert_eq!(returned_key, public_key);

        let back = ReceiptV2::from_json(&r.to_json()).expect("parse du reçu signé");
        assert_eq!(back, r);

        let check = verify_receipt_v2_signed(&back, &s, &public_key, NOW);
        assert!(check.ok());
        assert_eq!(check.camera_signature_valid, Some(true));
        assert!(check.fully_verified_with_signature());

        let mut tampered = back.clone();
        tampered.stored = 1;
        let check2 = verify_receipt_v2_signed(&tampered, &s, &public_key, NOW);
        assert_eq!(check2.camera_signature_valid, Some(false));
        assert!(!check2.fully_verified_with_signature());

        let other_key = Ed25519SecretKey::from_bytes([10u8; 32])
            .public_key()
            .unwrap();
        let check3 = verify_receipt_v2_signed(&back, &s, &other_key, NOW);
        assert_eq!(check3.camera_signature_valid, Some(false));

        // Clé publique invalide (non-point sur Ed25519) -> Some(false), jamais None !
        let invalid_point = Ed25519PublicKey([
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0x7f,
        ]);
        let check_bad_pk = verify_receipt_v2_signed(&back, &s, &invalid_point, NOW);
        assert_eq!(check_bad_pk.camera_signature_valid, Some(false));

        let unsigned = ReceiptV2::for_signal(&s, 2, 2, 0, NOW);
        let check4 = verify_receipt_v2_signed(&unsigned, &s, &public_key, NOW);
        assert_eq!(check4.camera_signature_valid, None);
        assert!(check4.ok());
        assert!(!check4.fully_verified_with_signature());
    }

    #[test]
    #[cfg(not(feature = "ed25519"))]
    fn place_sign_refuses_honestly_without_ed25519() {
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let s = sample_signal();
        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        assert!(matches!(
            r.sign_with_place_key(&secret),
            Err(Error::Ed25519NotAvailable)
        ));
        r.camera_signature = Some(Ed25519Signature::from_hex(&"cc".repeat(64)).unwrap());
        let public_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        let check = verify_receipt_v2_signed(&r, &s, &public_key, NOW);
        assert_eq!(check.camera_signature_valid, None);
    }

    #[test]
    fn receipt_chain_merkle_proofs_and_tamper_detection() {
        let s = sample_signal();
        let h = signal_hash(&s);
        let mut chain = ReceiptChain::new();
        assert!(chain.merkle_root().is_none());

        for i in 0..5u64 {
            let mut r = ReceiptV2::new(2, 2, 0, NOW + i * 60, h.clone());
            r.place_id = Some(format!("salle-{i}"));
            chain.push(r).unwrap();
        }
        assert!(chain.verify_chain().is_ok());

        let root = chain.merkle_root().unwrap();
        for idx in 0..chain.len() {
            let proof = chain.merkle_proof(idx).unwrap();
            assert!(proof.verify(&root));
            let mut bad_root = root;
            bad_root[0] ^= 0x80;
            assert!(!proof.verify(&bad_root));
        }

        // Altération d'un reçu intermédiaire -> verify_chain échoue !
        let mut entries = chain.entries().to_vec();
        entries[2].receipt.stored = 1;
        let tampered = ReceiptChain::from_entries(entries);
        assert!(matches!(
            tampered.verify_chain(),
            Err(Error::ChainIntegrityError(_))
        ));
    }

    #[test]
    fn graduated_receipt_partial_honour_is_named_and_never_ok() {
        // Le cas doctrine : flou honoré, rétention NON honorée. Le
        // compteur global dit 2/2, la graduation dit la vérité.
        let s = sample_signal();
        let mut flags = FlagsHonoured::all_honoured_for(s.flags);
        flags.no_retain = FlagHonourStatus::NotHonoured;
        let receipt = ReceiptV2::for_signal(&s, 2, 2, 0, NOW).with_flags_honoured(flags);
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(!check.ok());
        assert!(check.flags_consistent_with_signal);
        assert!(!check.requested_flags_honoured);
        assert_eq!(check.flags_honoured.no_face, FlagHonourStatus::Honoured);
        assert_eq!(
            check.flags_honoured.no_retain,
            FlagHonourStatus::NotHonoured
        );
        assert!(check.warnings().contains(&"no-retain-not-honoured"));
        assert!(!receipt.fully_honoured());
        // Aller-retour JSON : les statuts survivent au parse.
        let back = ReceiptV2::from_json(&receipt.to_json()).unwrap();
        assert_eq!(back.flags_honoured, flags);
    }

    #[test]
    fn graduated_receipt_inconsistent_statuses_are_never_ok() {
        let s = sample_signal();
        // Cacher une demande en not-requested.
        let mut hidden = FlagsHonoured::all_honoured_for(s.flags);
        hidden.no_identify = FlagHonourStatus::NotRequested;
        let receipt = ReceiptV2::for_signal(&s, 1, 1, 0, NOW).with_flags_honoured(hidden);
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(!check.ok());
        assert!(!check.flags_consistent_with_signal);
        assert!(check.warnings().contains(&"flags-inconsistent-with-signal"));

        // Gonfler un honneur non demandé.
        let mut partial = sample_signal();
        partial.flags.no_voice = false;
        let inflated =
            ReceiptV2::for_signal(&partial, 1, 1, 0, NOW).with_flags_honoured(FlagsHonoured {
                no_voice: FlagHonourStatus::Honoured,
                ..FlagsHonoured::all_honoured_for(partial.flags)
            });
        let check2 = verify_receipt_v2(&inflated, &partial, NOW);
        assert!(!check2.ok());
        assert!(!check2.flags_consistent_with_signal);
        // Le même signal avec no-voice not-requested est ok.
        let honest = ReceiptV2::for_signal(&partial, 1, 1, 0, NOW);
        assert_eq!(
            honest.flags_honoured.no_voice,
            FlagHonourStatus::NotRequested
        );
        assert!(verify_receipt_v2(&honest, &partial, NOW).ok());
    }

    #[test]
    fn graduated_receipt_parse_is_strict() {
        let s = sample_signal();
        let good = ReceiptV2::for_signal(&s, 1, 1, 0, NOW).to_json();
        // flags_honoured absent.
        let absent = good.replace(
            &format!(
                ",\"flags_honoured\":{}",
                FlagsHonoured::all_honoured_for(s.flags).to_json()
            ),
            "",
        );
        assert!(matches!(
            ReceiptV2::from_json(&absent),
            Err(Error::MissingField("flags_honoured"))
        ));
        // Statut inconnu, clé inconnue, drapeau manquant : rejetés.
        assert!(ReceiptV2::from_json(
            &good.replace("\"no-face\":\"honoured\"", "\"no-face\":\"blurred\"")
        )
        .is_err());
        assert!(ReceiptV2::from_json(&good.replace("\"no-face\"", "\"no-gps\"")).is_err());
        assert!(ReceiptV2::from_json(&good.replace(",\"no-retain\":\"honoured\"", "")).is_err());
        // exempted sur no-retain / no-identify : rejeté au parse.
        assert!(ReceiptV2::from_json(
            &good.replace("\"no-retain\":\"honoured\"", "\"no-retain\":\"exempted\"")
        )
        .is_err());
        assert!(ReceiptV2::from_json(&good.replace(
            "\"no-identify\":\"honoured\"",
            "\"no-identify\":\"exempted\""
        ))
        .is_err());
        // exempted sur no-face parse (la vérification décidera).
        assert!(ReceiptV2::from_json(
            &good.replace("\"no-face\":\"honoured\"", "\"no-face\":\"exempted\"")
        )
        .is_ok());
        // Booléen au lieu de statut : rejeté, pas coercé.
        assert!(ReceiptV2::from_json(
            &good.replace("\"no-face\":\"honoured\"", "\"no-face\":true")
        )
        .is_err());
    }

    #[test]
    fn graduated_receipt_exemption_needs_signed_verified_allow() {
        // Exemption déclarée mais non signée : jamais comptée ok.
        let s = sample_signal();
        let mut flags = FlagsHonoured::all_honoured_for(s.flags);
        flags.no_face = FlagHonourStatus::Exempted;
        flags.no_voice = FlagHonourStatus::Exempted;
        let receipt = ReceiptV2::for_signal(&s, 1, 1, 0, NOW).with_flags_honoured(flags);
        let check = verify_receipt_v2(&receipt, &s, NOW);
        assert!(!check.ok());
        assert_eq!(check.exemptions_verified, None);
        assert!(check.warnings().contains(&"exemption-unverified"));
        assert!(!receipt.fully_honoured());
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn graduated_receipt_exemption_verified_with_place_key_and_allow() {
        use crate::signal::AllowEntry;
        let place_secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let place_key = place_secret.public_key().unwrap();
        let person_secret = Ed25519SecretKey::from_bytes([7u8; 32]);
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
        s.issued_at = Some(NOW);
        s.allow
            .push(AllowEntry::for_place("doctor", NOW + 3600, &place_key));
        s.sign_ed25519_with(&person_secret).unwrap();

        let mut flags = FlagsHonoured::all_honoured_for(s.flags);
        flags.no_face = FlagHonourStatus::Exempted;
        flags.no_voice = FlagHonourStatus::Exempted;
        let mut receipt = ReceiptV2::for_signal(&s, 1, 1, 0, NOW).with_flags_honoured(flags);
        receipt.place_id = Some("cabinet".to_string());
        receipt.sign_with_place_key(&place_secret).unwrap();

        let check = verify_receipt_v2_signed(&receipt, &s, &place_key, NOW);
        assert_eq!(check.exemptions_verified, Some(true));
        assert!(check.requested_flags_honoured);
        assert!(check.ok());
        assert!(check.fully_verified_with_signature());
        // Exempté licite mais pas « honneur plein ».
        assert!(!receipt.fully_honoured());

        // Même reçu, autre clé de lieu : signature invalide, exemption non prouvée.
        let other_key = Ed25519SecretKey::from_bytes([10u8; 32])
            .public_key()
            .unwrap();
        let check2 = verify_receipt_v2_signed(&receipt, &s, &other_key, NOW);
        assert_eq!(check2.exemptions_verified, Some(false));
        assert!(!check2.ok());

        // Signal sans allow authentifié pour cette clé : exemption forgée.
        let mut forged = s.clone();
        forged.allow.clear();
        forged.sign_ed25519_with(&person_secret).unwrap();
        let mut receipt2 = ReceiptV2::for_signal(&forged, 1, 1, 0, NOW).with_flags_honoured(flags);
        receipt2.sign_with_place_key(&place_secret).unwrap();
        let check3 = verify_receipt_v2_signed(&receipt2, &forged, &place_key, NOW);
        assert_eq!(check3.exemptions_verified, Some(false));
        assert!(!check3.ok());
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn graduated_status_tamper_breaks_place_signature_and_chain() {
        let secret = Ed25519SecretKey::from_bytes([9u8; 32]);
        let public_key = secret.public_key().unwrap();
        let s = sample_signal();
        let mut flags = FlagsHonoured::all_honoured_for(s.flags);
        flags.no_retain = FlagHonourStatus::NotHonoured;
        let mut receipt = ReceiptV2::for_signal(&s, 1, 1, 0, NOW).with_flags_honoured(flags);
        receipt.sign_with_place_key(&secret).unwrap();
        // Retourner no-retain en honoured après signature : invalide.
        let mut tampered = receipt.clone();
        tampered.flags_honoured.no_retain = FlagHonourStatus::Honoured;
        let check = verify_receipt_v2_signed(&tampered, &s, &public_key, NOW);
        assert_eq!(check.camera_signature_valid, Some(false));
        assert!(!check.ok());
        // La canonique v4 lie les statuts ; la v3 héritée les ignore
        // (c'est pourquoi elle n'est plus jamais vérifiée).
        assert_ne!(
            receipt.receipt_canonical_v4().unwrap(),
            tampered.receipt_canonical_v4().unwrap()
        );
        assert_eq!(
            receipt.receipt_canonical_v3().unwrap(),
            tampered.receipt_canonical_v3().unwrap()
        );
        assert!(receipt
            .receipt_canonical_v4()
            .unwrap()
            .starts_with(b"PERIMETER-4-RECEIPT\0"));
    }

    #[test]
    fn graduated_receipt_worst_case_fits_size_bounds() {
        // Pire cas : place_id 64 car., signature présente, statuts les
        // plus longs, déclarations les plus longues.
        let s = sample_signal();
        let mut receipt =
            ReceiptV2::for_signal(&s, 1, 1, 0, NOW).with_flags_honoured(FlagsHonoured {
                no_face: FlagHonourStatus::NotRequested,
                no_voice: FlagHonourStatus::NotRequested,
                no_identify: FlagHonourStatus::NotRequested,
                no_retain: FlagHonourStatus::NotRequested,
            });
        receipt.place_id = Some("a".repeat(64));
        receipt.camera_signature = Some(Ed25519Signature::from_hex(&"ab".repeat(64)).unwrap());
        receipt.clock = ClockDeclaration::Untrusted;
        receipt.place_key = PlaceKeyDeclaration::Unverified;
        let json = receipt.to_json();
        assert!(
            json.len() <= MAX_RECEIPT_JSON_BYTES,
            "reçu gradué pire cas {} octets > {MAX_RECEIPT_JSON_BYTES}",
            json.len()
        );
        assert!(ReceiptV2::from_json(&json).is_ok());
    }
}
