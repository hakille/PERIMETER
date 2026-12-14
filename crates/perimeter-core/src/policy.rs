//! Moteur de politique PERIMETER : décision de respect en **mode scène**
//! (`honour`, `honour_with_scope`, [`PolicyEngine`]), politique spatiale
//! OpenXR (`../../docs/specs/SPEC-OPENXR.md`) et primitives de masquage
//! pixel sécurisées contre tout débordement arithmétique.
//!
//! Sémantique v1 (décision 2026-12-14, SPEC.md §7.1) : **protection par
//! présence**. Un signal valide protège toute la scène — tous les visages
//! sont floutés, aucune identité n'est retenue dans la scène — tant que le
//! signal est présent. PERIMETER ne sait pas quel visage appartient à
//! l'émetteur et ne prétend pas le savoir : la protection par personne
//! (appariement signal ↔ visage) n'existe pas dans la spec v1, c'est une
//! feuille de route v2+ explicite, jamais une promesse v1.

use crate::ble::BleAdvertisement;
use crate::crypto::Ed25519PublicKey;
use crate::receipt::FlagsHonoured;
use crate::signal::{Flags, Signal, CLOCK_TOLERANCE_SECS};

/// Mode d'appariement déclaré par une décision ou un reçu.
///
/// En v1 il n'existe qu'un mode : [`PairingMode::Scene`]. Un reçu ou une
/// décision revendiquant un mode par personne est non conforme en v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PairingMode {
    /// Protection de toute la scène tant qu'un signal valide est présent.
    #[default]
    Scene,
}

impl PairingMode {
    /// Valeur JSON (`"scene"`).
    pub const fn as_str(&self) -> &'static str {
        "scene"
    }

    /// Parse la valeur JSON ; tout autre mode (dont `"person"`) est rejeté
    /// en v1 plutôt qu'honoré silencieusement.
    pub fn from_str_v1(value: &str) -> Option<Self> {
        match value {
            "scene" => Some(PairingMode::Scene),
            _ => None,
        }
    }
}

/// Rectangle en pixels : `(x, y)` = coin haut-gauche, `w`/`h` = taille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// Style de masquage visuel applicable aux visages / volumes protégés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedactionStyle {
    /// Flou en boîte (rayon 3) — mode de référence.
    Blur,
    /// Pixellisation par blocs carrés (`block_size` × `block_size`).
    Pixelate { block_size: usize },
    /// Remplissage opaque neutre (silhouette) empêchant toute reconstruction.
    Silhouette,
}

/// Régions à flouter pour un signal donné, en **mode scène** : si le signal
/// est valide et demande `no-face`, **toutes** les régions de visages
/// détectées localement sont retournées — pas seulement celle de
/// l'émetteur, que PERIMETER ne sait pas identifier (SPEC.md §7.1).
/// Signal invalide/expiré ou sans `no-face` : aucune région.
pub fn honour(signal: &Signal, now_unix: u64, face_regions: &[Rect]) -> Vec<Rect> {
    // Appareil qui honore : tolérance d'horloge normative ±120 s (I-17).
    if signal.validate_with_clock_tolerance(now_unix).is_err() {
        return Vec::new();
    }
    if !signal.flags.no_face {
        return Vec::new();
    }
    face_regions.to_vec()
}

/// Régions à flouter avec un `scope` **non authentifié** : depuis le
/// durcissement 2026-12-14, prononcer un mot (`"doctor"`) ne lève rien.
/// Cette fonction ne dispense donc jamais du floutage ; elle est conservée
/// pour compatibilité d'appel. Utiliser
/// [`honour_with_authenticated_scope`] avec la clé du lieu.
pub fn honour_with_scope(
    signal: &Signal,
    _scope: Option<&str>,
    now_unix: u64,
    face_regions: &[Rect],
) -> Vec<Rect> {
    honour(signal, now_unix, face_regions)
}

/// Régions à flouter en tenant compte d'une exception `allow` authentifiée
/// (SPEC.md §5) : le floutage de scène n'est levé que si le signal contient
/// une entrée `allow` nommant `scope` **et** l'empreinte de `place_key`,
/// dans sa fenêtre. L'appelant doit prouver la possession du secret du lieu
/// par un reçu signé. Ne lève que `no-face` (ici) / `no-voice` ; jamais
/// `no-identify` ni `no-retain` (voir [`PolicyEngine`]).
pub fn honour_with_authenticated_scope(
    signal: &Signal,
    scope: Option<&str>,
    place_key: &Ed25519PublicKey,
    now_unix: u64,
    face_regions: &[Rect],
) -> Vec<Rect> {
    if signal.validate_with_clock_tolerance(now_unix).is_err() || !signal.flags.no_face {
        return Vec::new();
    }
    if let Some(sc) = scope {
        if signal.allows_authenticated(sc, place_key, now_unix) {
            return Vec::new();
        }
    }
    face_regions.to_vec()
}

/// Décision consolidée d'un [`PolicyEngine`] sur un ensemble de signaux actifs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyDecision {
    /// Toujours [`PairingMode::Scene`] en v1.
    pub pairing: PairingMode,
    /// Union des drapeaux demandés par les signaux actifs, avant
    /// exemption éventuelle : la référence des statuts gradués du reçu.
    pub requested_flags: Flags,
    pub effective_flags: Flags,
    pub blur_faces: bool,
    pub mute_voice: bool,
    pub block_identification: bool,
    pub forbid_retention: bool,
    pub active_signal_count: usize,
    pub scope_exempted: bool,
}

/// Moteur de politique multi-signaux côté capteur / lieu (`SPEC.md` §5 & §7.5).
///
/// Applique la règle « le plus protecteur gagne » sur tous les signaux actifs :
/// une exception `allow` accordée par une personne ne dispense jamais la caméra
/// de respecter le signal d'une autre personne dans le même champ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyEngine {
    pub place_scope: Option<String>,
    /// Clé publique du lieu : sans elle, aucune exemption `allow` n'est
    /// honorée (un `scope` prononcé ne prouve rien).
    pub place_public_key: Option<Ed25519PublicKey>,
    /// Tolérance d'horloge appliquée à la fenêtre de validité des signaux.
    /// Défaut : [`CLOCK_TOLERANCE_SECS`] (120 s, I-17) ; `with_skew`
    /// permet plus strict. L'exemption `allow` reste exacte.
    pub max_skew_secs: u64,
    pub default_style: RedactionStyle,
}

impl Default for PolicyEngine {
    fn default() -> Self {
        Self::new(None)
    }
}

impl PolicyEngine {
    pub fn new(place_scope: Option<String>) -> Self {
        Self {
            place_scope,
            place_public_key: None,
            max_skew_secs: CLOCK_TOLERANCE_SECS,
            default_style: RedactionStyle::Blur,
        }
    }

    /// Déclare la clé publique du lieu pour honorer les entrées `allow`
    /// authentifiées nommant son empreinte. La possession du secret doit
    /// être prouvée à la personne par un reçu signé avec cette clé.
    pub fn with_place_key(mut self, place_public_key: Ed25519PublicKey) -> Self {
        self.place_public_key = Some(place_public_key);
        self
    }

    pub fn with_skew(mut self, max_skew_secs: u64) -> Self {
        self.max_skew_secs = max_skew_secs;
        self
    }

    pub fn with_style(mut self, style: RedactionStyle) -> Self {
        self.default_style = style;
        self
    }

    /// Évalue tous les signaux valides à `now_unix` et consolide les directives.
    pub fn evaluate(&self, signals: &[Signal], now_unix: u64) -> PolicyDecision {
        let mut active_signal_count = 0usize;
        let mut requested = Flags::default();
        let mut effective = Flags::default();
        let mut any_exempted = false;
        let mut all_exempted = true;

        for sig in signals {
            if sig.validate_at(now_unix, self.max_skew_secs).is_err() {
                continue;
            }
            active_signal_count += 1;
            requested = requested.union(sig.flags);
            let exempted = match (self.place_scope.as_deref(), &self.place_public_key) {
                (Some(sc), Some(key)) => sig.allows_authenticated(sc, key, now_unix),
                _ => false,
            };
            if exempted {
                any_exempted = true;
                // SPEC.md §5 : un `allow` authentifié ne lève que `no-face`
                // et `no-voice`, pendant sa fenêtre. `no-identify` et
                // `no-retain` restent en vigueur pour tout le monde,
                // y compris le lieu nommé.
                effective.no_identify |= sig.flags.no_identify;
                effective.no_retain |= sig.flags.no_retain;
            } else {
                all_exempted = false;
                effective = effective.union(sig.flags);
            }
        }

        let scope_exempted = active_signal_count > 0 && any_exempted && all_exempted;
        PolicyDecision {
            pairing: PairingMode::Scene,
            requested_flags: requested,
            effective_flags: effective,
            blur_faces: effective.no_face,
            mute_voice: effective.no_voice,
            block_identification: effective.no_identify,
            forbid_retention: effective.no_retain,
            active_signal_count,
            scope_exempted,
        }
    }

    /// Statuts gradués à déclarer dans un reçu pour cette décision
    /// (SPEC-V2.md §5) : demandé+effectif = `honoured`, levé par
    /// l'exemption de scène authentifiée = `exempted`
    /// (no-face/no-voice seulement), sinon `not-honoured` /
    /// `not-requested`. Le reçu reste lié à un signal par
    /// `signal_hash` ; pour un reçu par signal, recalculer la
    /// cohérence contre ce signal (voir SPEC-V2.md §5).
    pub fn declared_flags_honoured(&self, decision: &PolicyDecision) -> FlagsHonoured {
        FlagsHonoured::from_policy(
            decision.requested_flags,
            decision.effective_flags,
            decision.scope_exempted,
        )
    }

    /// Retourne les régions de visages à masquer selon la décision multi-signaux.
    pub fn evaluate_faces(
        &self,
        signals: &[Signal],
        now_unix: u64,
        face_regions: &[Rect],
    ) -> Vec<Rect> {
        let decision = self.evaluate(signals, now_unix);
        if decision.blur_faces {
            face_regions.to_vec()
        } else {
            Vec::new()
        }
    }
}

// ---------------------------------------------------------------------------
// Politique spatiale / Runtime OpenXR (docs/specs/SPEC-OPENXR.md)
// ---------------------------------------------------------------------------

/// Position 3D dans le repère de session OpenXR (en mètres).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pose3D {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn distance_to(&self, other: &Pose3D) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// Boîte englobante 3D orientée axes (centre + demi-extents en mètres) utilisée
/// par le compositeur passthrough d'un runtime OpenXR.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox3D {
    pub center: Pose3D,
    pub half_extents: Pose3D,
}

impl BoundingBox3D {
    pub fn new(center: Pose3D, half_extents: Pose3D) -> Self {
        Self {
            center,
            half_extents,
        }
    }

    pub fn contains(&self, point: &Pose3D) -> bool {
        (point.x - self.center.x).abs() <= self.half_extents.x.abs()
            && (point.y - self.center.y).abs() <= self.half_extents.y.abs()
            && (point.z - self.center.z).abs() <= self.half_extents.z.abs()
    }
}

/// Observation locale et éphémère d'un tiers dans le champ d'un casque / de lunettes OpenXR.
/// Aucune identité ni empreinte biométrique n'y figure (`SPEC-OPENXR.md` §3).
#[derive(Debug, Clone, PartialEq)]
pub struct BystanderObservation {
    pub ephemeral_id: u32,
    pub signal: Option<Signal>,
    pub advertisement: Option<BleAdvertisement>,
    pub face_region_2d: Option<Rect>,
    pub volume_3d: Option<BoundingBox3D>,
    pub distance_meters: f32,
}

/// Masque de composition passthrough appliqué par le runtime avant toute exposition
/// d'image ou de maillage à une application (`SPEC-OPENXR.md` §2).
#[derive(Debug, Clone, PartialEq)]
pub struct PassthroughMask {
    pub ephemeral_id: u32,
    pub region_2d: Option<Rect>,
    pub volume_3d: Option<BoundingBox3D>,
    pub style: RedactionStyle,
    pub block_identification: bool,
    pub mute_audio_sector: bool,
    pub forbid_mesh_retention: bool,
}

/// Directive complète calculée par le runtime OpenXR pour une trame donnée
/// (`../../docs/specs/SPEC-OPENXR.md` §2).
#[derive(Debug, Clone, PartialEq)]
pub struct OpenXrFrameDirective {
    /// Toujours [`PairingMode::Scene`] en v1 : aucun masque ne prétend
    /// correspondre à la personne émettrice.
    pub pairing: PairingMode,
    /// `true` si au moins un signal/annonce valide protège la scène.
    pub scene_protected: bool,
    /// Union des drapeaux demandés par les sources actives, avant
    /// exemption : référence des statuts gradués du reçu.
    pub requested_flags: Flags,
    /// Union effectivement appliquée après exemption éventuelle.
    pub effective_flags: Flags,
    pub passthrough_masks: Vec<PassthroughMask>,
    pub block_scene_recording: bool,
    pub block_spatial_mesh_persistence: bool,
    pub mute_microphone: bool,
    pub disable_face_recognition: bool,
    pub protected_bystander_count: usize,
    /// Indicateur discret affiché au porteur (CEPD 13 oct. 2026, `SPEC-OPENXR.md` §2).
    pub wearer_indicator: String,
}

/// Évalue une trame OpenXR en **mode scène** (SPEC.md §7.1,
/// `SPEC-OPENXR.md`) : les drapeaux de tous les signaux valides et annonces
/// non expirées présents sont fusionnés (le plus protecteur gagne), puis
/// appliqués à **toute la scène** — chaque région de visage/volume observée
/// est masquée, y compris celle d'une personne sans signal. Aucun
/// appariement signal ↔ visage n'est effectué ni revendiqué.
///
/// `place_scope` seul ne lève rien : utiliser
/// [`evaluate_openxr_frame_authenticated`] avec la clé du lieu.
pub fn evaluate_openxr_frame(
    observations: &[BystanderObservation],
    place_scope: Option<&str>,
    now_unix: u64,
    style: RedactionStyle,
) -> OpenXrFrameDirective {
    evaluate_openxr_frame_authenticated(observations, place_scope, None, now_unix, style)
}

/// Variante avec exception `allow` authentifiée : `no-face`/`no-voice` ne
/// sont levés que si **chaque** source active est un signal valide portant
/// une entrée `allow` nommant `place_scope` et l'empreinte de `place_key`.
/// Une annonce BLE seule (non signée, sans `allow`) bloque l'exemption de
/// scène. `no-identify` et `no-retain` ne sont jamais levés.
pub fn evaluate_openxr_frame_authenticated(
    observations: &[BystanderObservation],
    place_scope: Option<&str>,
    place_key: Option<&Ed25519PublicKey>,
    now_unix: u64,
    style: RedactionStyle,
) -> OpenXrFrameDirective {
    let mut requested = Flags::default();
    let mut effective = Flags::default();
    let mut scene_protected = false;

    for obs in observations {
        // Tolérance normative ±120 s (I-17), signal et annonce alike ;
        // l'exemption `allow` ci-dessous reste à borne exacte.
        let valid_signal = obs
            .signal
            .as_ref()
            .filter(|sig| sig.validate_with_clock_tolerance(now_unix).is_ok());
        let live_adv = obs
            .advertisement
            .filter(|adv| now_unix <= adv.expires_at.saturating_add(CLOCK_TOLERANCE_SECS));

        let exempted = match (valid_signal, place_scope, place_key) {
            (Some(sig), Some(sc), Some(key)) => sig.allows_authenticated(sc, key, now_unix),
            _ => false,
        };

        let mut contribution = Flags::default();
        let mut has_source = false;
        if let Some(sig) = valid_signal {
            requested = requested.union(sig.flags);
        }
        if let Some(adv) = live_adv {
            requested = requested.union(adv.flags);
        }
        if let Some(sig) = valid_signal {
            has_source = true;
            if exempted {
                contribution.no_identify |= sig.flags.no_identify;
                contribution.no_retain |= sig.flags.no_retain;
            } else {
                contribution = contribution.union(sig.flags);
            }
        }
        if let Some(adv) = live_adv {
            has_source = true;
            if exempted {
                // L'annonce de la même fenêtre ne réimpose pas face/voix
                // levés par l'allow authentifié, mais identify/retain tiennent.
                contribution.no_identify |= adv.flags.no_identify;
                contribution.no_retain |= adv.flags.no_retain;
            } else {
                contribution = contribution.union(adv.flags);
            }
        }
        if has_source && contribution.any() {
            scene_protected = true;
        }
        effective = effective.union(contribution);
    }

    let mask_scene = effective.no_face || effective.no_identify || effective.no_retain;
    let mut passthrough_masks = Vec::new();
    if mask_scene {
        for obs in observations {
            if obs.face_region_2d.is_none() && obs.volume_3d.is_none() {
                continue;
            }
            passthrough_masks.push(PassthroughMask {
                ephemeral_id: obs.ephemeral_id,
                region_2d: obs.face_region_2d,
                volume_3d: obs.volume_3d,
                style,
                block_identification: effective.no_identify,
                mute_audio_sector: effective.no_voice,
                forbid_mesh_retention: effective.no_retain,
            });
        }
    }
    let protected_bystander_count = passthrough_masks.len();

    let wearer_indicator = if !scene_protected {
        "no PERIMETER signal in scene".to_string()
    } else if effective.no_retain {
        "scene protected — all faces blurred, nothing stored".to_string()
    } else {
        "scene protected — all faces blurred".to_string()
    };

    OpenXrFrameDirective {
        pairing: PairingMode::Scene,
        scene_protected,
        requested_flags: requested,
        effective_flags: effective,
        passthrough_masks,
        block_scene_recording: effective.no_retain,
        block_spatial_mesh_persistence: effective.no_retain,
        mute_microphone: effective.no_voice,
        disable_face_recognition: effective.no_identify,
        protected_bystander_count,
        wearer_indicator,
    }
}

// ---------------------------------------------------------------------------
// Masquage pixel de référence (sûr contre les débordements arithmétiques)
// ---------------------------------------------------------------------------

/// Box blur (rayon 3) appliqué uniquement dans `regions` d'une image en niveaux
/// de gris (`width` × `height`, 1 octet par pixel). Sécurisé contre les
/// débordements d'indices (`checked_mul` / `saturating_add`).
pub fn blur_region(image: &[u8], width: usize, height: usize, regions: &[Rect]) -> Vec<u8> {
    let mut out = image.to_vec();
    let Some(expected_len) = width.checked_mul(height) else {
        return out;
    };
    if width == 0 || height == 0 || image.len() != expected_len {
        return out;
    }
    const R: usize = 3;
    for region in regions {
        let x0 = region.x.min(width);
        let y0 = region.y.min(height);
        let x1 = region.x.saturating_add(region.w).min(width);
        let y1 = region.y.saturating_add(region.h).min(height);
        for y in y0..y1 {
            let ny0 = y.saturating_sub(R);
            let ny1 = y.saturating_add(R).min(height - 1);
            for x in x0..x1 {
                let nx0 = x.saturating_sub(R);
                let nx1 = x.saturating_add(R).min(width - 1);
                let mut sum: u32 = 0;
                let mut count: u32 = 0;
                for ny in ny0..=ny1 {
                    let row = ny * width;
                    for nx in nx0..=nx1 {
                        sum += image[row + nx] as u32;
                        count += 1;
                    }
                }
                out[y * width + x] = (sum / count.max(1)) as u8;
            }
        }
    }
    out
}

/// Pixellisation par blocs (`block_size` × `block_size`) appliquée uniquement
/// dans `regions` d'une image en niveaux de gris (`width` × `height`).
pub fn pixelate_region(
    image: &[u8],
    width: usize,
    height: usize,
    regions: &[Rect],
    block_size: usize,
) -> Vec<u8> {
    let mut out = image.to_vec();
    let Some(expected_len) = width.checked_mul(height) else {
        return out;
    };
    if width == 0 || height == 0 || image.len() != expected_len {
        return out;
    }
    let step = block_size.max(1);
    for region in regions {
        let x0 = region.x.min(width);
        let y0 = region.y.min(height);
        let x1 = region.x.saturating_add(region.w).min(width);
        let y1 = region.y.saturating_add(region.h).min(height);
        let mut by = y0;
        while by < y1 {
            let by_end = by.saturating_add(step).min(y1);
            let mut bx = x0;
            while bx < x1 {
                let bx_end = bx.saturating_add(step).min(x1);
                let mut sum: u32 = 0;
                let mut count: u32 = 0;
                for y in by..by_end {
                    let row = y * width;
                    for x in bx..bx_end {
                        sum += image[row + x] as u32;
                        count += 1;
                    }
                }
                let avg = (sum / count.max(1)) as u8;
                for y in by..by_end {
                    let row = y * width;
                    for x in bx..bx_end {
                        out[row + x] = avg;
                    }
                }
                bx = bx_end;
            }
            by = by_end;
        }
    }
    out
}

/// Box blur (rayon 3) sur image RGBA (`width` × `height` × 4 octets), floutant
/// les canaux R, G, B dans `regions` tout en préservant le canal alpha intact.
pub fn blur_region_rgba(image: &[u8], width: usize, height: usize, regions: &[Rect]) -> Vec<u8> {
    let mut out = image.to_vec();
    let Some(expected_len) = width.checked_mul(height).and_then(|px| px.checked_mul(4)) else {
        return out;
    };
    if width == 0 || height == 0 || image.len() != expected_len {
        return out;
    }
    const R: usize = 3;
    for region in regions {
        let x0 = region.x.min(width);
        let y0 = region.y.min(height);
        let x1 = region.x.saturating_add(region.w).min(width);
        let y1 = region.y.saturating_add(region.h).min(height);
        for y in y0..y1 {
            let ny0 = y.saturating_sub(R);
            let ny1 = y.saturating_add(R).min(height - 1);
            for x in x0..x1 {
                let nx0 = x.saturating_sub(R);
                let nx1 = x.saturating_add(R).min(width - 1);
                let mut sum_r: u32 = 0;
                let mut sum_g: u32 = 0;
                let mut sum_b: u32 = 0;
                let mut count: u32 = 0;
                for ny in ny0..=ny1 {
                    let row = ny * width;
                    for nx in nx0..=nx1 {
                        let base = (row + nx) * 4;
                        sum_r += image[base] as u32;
                        sum_g += image[base + 1] as u32;
                        sum_b += image[base + 2] as u32;
                        count += 1;
                    }
                }
                let dst = (y * width + x) * 4;
                let denom = count.max(1);
                out[dst] = (sum_r / denom) as u8;
                out[dst + 1] = (sum_g / denom) as u8;
                out[dst + 2] = (sum_b / denom) as u8;
                out[dst + 3] = image[dst + 3];
            }
        }
    }
    out
}

/// Applique un [`RedactionStyle`] donné sur une image en niveaux de gris.
pub fn redact_region(
    image: &[u8],
    width: usize,
    height: usize,
    regions: &[Rect],
    style: RedactionStyle,
) -> Vec<u8> {
    match style {
        RedactionStyle::Blur => blur_region(image, width, height, regions),
        RedactionStyle::Pixelate { block_size } => {
            pixelate_region(image, width, height, regions, block_size)
        }
        RedactionStyle::Silhouette => {
            let mut out = image.to_vec();
            let Some(expected_len) = width.checked_mul(height) else {
                return out;
            };
            if width == 0 || height == 0 || image.len() != expected_len {
                return out;
            }
            for region in regions {
                let x0 = region.x.min(width);
                let y0 = region.y.min(height);
                let x1 = region.x.saturating_add(region.w).min(width);
                let y1 = region.y.saturating_add(region.h).min(height);
                for y in y0..y1 {
                    let row = y * width;
                    for x in x0..x1 {
                        out[row + x] = 128;
                    }
                }
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::AllowEntry;

    fn place_key() -> Ed25519PublicKey {
        Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap()
    }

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
        s.allow
            .push(AllowEntry::for_place("doctor", NOW + 3600, &place_key()));
        // Exemption allow = signal signé Ed25519 vérifié + clé du lieu.
        // Sans le feature, le signal reste non signé et rien n'est levé.
        #[cfg(feature = "ed25519")]
        s.sign_ed25519_with(&crate::crypto::Ed25519SecretKey::from_bytes([7u8; 32]))
            .unwrap();
        s
    }

    #[test]
    fn honour_and_honour_with_scope_behave_correctly() {
        let s = sample_signal();
        let faces = [Rect {
            x: 1,
            y: 1,
            w: 2,
            h: 2,
        }];
        assert_eq!(honour(&s, NOW, &faces), faces.to_vec());
        assert!(honour(&s, NOW + 7200, &faces).is_empty());

        // Scope prononcé sans clé : aucune exemption (mode scène).
        assert_eq!(
            honour_with_scope(&s, Some("doctor"), NOW, &faces),
            faces.to_vec()
        );
        // Allow authentifié + bonne clé du lieu + signature Ed25519
        // vérifiée -> pas de floutage. Sans le feature ed25519 (signal non
        // signé), fail-safe : floutage maintenu.
        assert_eq!(
            honour_with_authenticated_scope(&s, Some("doctor"), &place_key(), NOW, &faces)
                .is_empty(),
            cfg!(feature = "ed25519")
        );
        // Mauvaise clé -> floutage de scène.
        let other = Ed25519PublicKey::from_hex(&"bb".repeat(32)).unwrap();
        assert_eq!(
            honour_with_authenticated_scope(&s, Some("doctor"), &other, NOW, &faces),
            faces.to_vec()
        );
        assert!(honour_with_scope(&s, Some("doctor"), NOW + 7200, &faces).is_empty());
    }

    #[test]
    fn policy_engine_enforces_most_protective_across_bystanders() {
        let s_allows_doc = sample_signal();
        let s_refuses_all = Signal::new(
            "ephemeral-other",
            Flags {
                no_face: true,
                no_voice: false,
                no_identify: true,
                no_retain: true,
            },
            NOW + 3600,
        );

        let engine = PolicyEngine::new(Some("doctor".to_string())).with_place_key(place_key());
        // Seul s_allows_doc -> exempté de blur_faces si sa signature
        // Ed25519 est vérifiable (feature ed25519), sinon fail-safe.
        let d1 = engine.evaluate(std::slice::from_ref(&s_allows_doc), NOW);
        assert_eq!(d1.scope_exempted, cfg!(feature = "ed25519"));
        assert_eq!(d1.blur_faces, !cfg!(feature = "ed25519"));
        assert_eq!(d1.pairing, PairingMode::Scene);
        // allow ne lève jamais no-identify / no-retain.
        assert!(d1.block_identification);
        assert!(d1.forbid_retention);

        // Deux personnes dont une n'autorise pas "doctor" -> le plus protecteur gagne !
        let d2 = engine.evaluate(&[s_allows_doc, s_refuses_all], NOW);
        assert!(!d2.scope_exempted);
        assert!(d2.blur_faces);
        assert!(d2.block_identification);
        assert!(d2.forbid_retention);
        assert_eq!(d2.active_signal_count, 2);
    }

    #[test]
    fn openxr_frame_directive_handles_gatt_ble_and_scope() {
        let s_full = sample_signal();
        let adv_only = BleAdvertisement {
            flags: Flags {
                no_face: true,
                no_voice: false,
                no_identify: true,
                no_retain: true,
            },
            expires_at: NOW + 1800,
            ephemeral_id: 0x0000_0002,
        };
        let obs = vec![
            BystanderObservation {
                ephemeral_id: 0x0000_0001,
                signal: Some(s_full),
                advertisement: None,
                face_region_2d: Some(Rect {
                    x: 10,
                    y: 10,
                    w: 40,
                    h: 40,
                }),
                volume_3d: Some(BoundingBox3D::new(
                    Pose3D::new(0.0, 1.6, -2.5),
                    Pose3D::new(0.3, 0.9, 0.3),
                )),
                distance_meters: 2.5,
            },
            BystanderObservation {
                ephemeral_id: 0x0000_0002,
                signal: None,
                advertisement: Some(adv_only),
                face_region_2d: Some(Rect {
                    x: 80,
                    y: 15,
                    w: 35,
                    h: 35,
                }),
                volume_3d: None,
                distance_meters: 3.1,
            },
        ];

        let dir = evaluate_openxr_frame(&obs, None, NOW, RedactionStyle::Blur);
        assert_eq!(dir.protected_bystander_count, 2);
        assert_eq!(dir.passthrough_masks.len(), 2);
        assert!(dir.block_scene_recording);
        assert!(dir.block_spatial_mesh_persistence);
        assert!(dir.mute_microphone);
        assert!(dir.disable_face_recognition);
        assert!(dir.wearer_indicator.starts_with("scene protected"));
        assert_eq!(dir.pairing, PairingMode::Scene);
        assert!(dir.scene_protected);
    }

    #[test]
    fn blur_pixelate_and_rgba_are_overflow_safe() {
        let mut img = vec![0u8; 36];
        for y in 0..6 {
            for x in 0..6 {
                img[y * 6 + x] = if (x + y) % 2 == 0 { 0 } else { 255 };
            }
        }
        let region = [Rect {
            x: 0,
            y: 0,
            w: 3,
            h: 3,
        }];
        let blurred = blur_region(&img, 6, 6, &region);
        assert!(blurred[0..9]
            .iter()
            .zip(img[0..9].iter())
            .any(|(a, b)| a != b));
        assert_eq!(blurred[5], img[5]);
        assert_eq!(blurred[35], img[35]);

        let pixelated = pixelate_region(&img, 6, 6, &region, 2);
        assert_eq!(pixelated[0], pixelated[1]);
        assert_eq!(pixelated[5], img[5]);

        // Débordement de dimensions ou Rect::MAX : ne panique jamais !
        let extreme = [Rect {
            x: usize::MAX,
            y: usize::MAX,
            w: usize::MAX,
            h: usize::MAX,
        }];
        assert_eq!(blur_region(&img, 6, 6, &extreme), img);
        assert_eq!(blur_region(&img, usize::MAX, 2, &region), img);

        // RGBA : R/G/B floutés, alpha préservé
        let mut rgba = vec![0u8; 6 * 6 * 4];
        for i in 0..36 {
            let v = if i % 2 == 0 { 0 } else { 240 };
            rgba[i * 4] = v;
            rgba[i * 4 + 1] = v;
            rgba[i * 4 + 2] = v;
            rgba[i * 4 + 3] = 200;
        }
        let out_rgba = blur_region_rgba(&rgba, 6, 6, &region);
        assert!(out_rgba[0] != rgba[0]);
        assert_eq!(out_rgba[3], 200);
        assert_eq!(out_rgba[35 * 4], rgba[35 * 4]);
    }
}
