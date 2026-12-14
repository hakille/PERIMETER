//! Coordinateur de maillage spatial multi-capteurs et journal de transparence de lieu (v0.7.0).
//!
//! Modélise un lieu réel (`place_id`) équipé de N capteurs hétérogènes
//! ([`SensorKind::ArGlasses`], [`SensorKind::FixedCamera`], [`SensorKind::DeliveryRobot`],
//! [`SensorKind::MedicalDevice`]) disposant éventuellement d'un périmètre `scope`
//! distinct (ex. `Some("doctor")` pour un dispositif médical).
//!
//! Le [`SpatialMeshCoordinator`] :
//! 1. Déduplique les observations entrantes via [`ReplayCache`] (`SPEC-GATT.md` §3).
//! 2. Fusionne les signaux de proximité (`Signal` + `BleAdvertisement` + `Pose3D` / `BoundingBox3D`).
//! 3. Évalue chaque capteur avec [`evaluate_openxr_frame`] et [`honour_with_scope`]
//!    (un `MedicalDevice` avec `scope: Some("doctor")` honore `allow: doctor` tandis que
//!    les `FixedCamera` et `ArGlasses` floutent).
//! 4. Scelle les reçus [`ReceiptV2`] dans une [`ReceiptChain`] inviolable avec arbre
//!    de Merkle SHA-256 (et signature Ed25519 du lieu lorsque disponible) pour produire
//!    un [`VenueAuditBundle`] vérifiable par [`verify_venue_bundle`].

use crate::ble::{BleAdvertisement, ReplayCache};
use crate::crypto::{ct_eq, hex_encode, Ed25519PublicKey, Ed25519SecretKey, Sha256};
use crate::error::{Error, Result};
use crate::json::escape_json_str;
use crate::policy::{
    evaluate_openxr_frame_authenticated, honour_with_authenticated_scope, BoundingBox3D,
    BystanderObservation, OpenXrFrameDirective, Pose3D, Rect, RedactionStyle,
};
use crate::receipt::{signal_hash, verify_receipt_v2_signature, ReceiptChain, ReceiptV2};
use crate::signal::Signal;
use std::fmt;

/// Catégorie matérielle d'un capteur membre du maillage spatial d'un lieu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorKind {
    ArGlasses,
    FixedCamera,
    DeliveryRobot,
    MedicalDevice,
}

impl SensorKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            SensorKind::ArGlasses => "ar-glasses",
            SensorKind::FixedCamera => "fixed-camera",
            SensorKind::DeliveryRobot => "delivery-robot",
            SensorKind::MedicalDevice => "medical-device",
        }
    }
}

impl fmt::Display for SensorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Capteur enregistré au sein d'un lieu géré par [`SpatialMeshCoordinator`].
#[derive(Debug, Clone, PartialEq)]
pub struct MeshSensor {
    pub id: String,
    pub kind: SensorKind,
    pub scope: Option<String>,
    /// Clé publique du lieu pour ce capteur : sans elle, son `scope` ne
    /// lève aucune exemption `allow` (SPEC.md §5).
    pub place_public_key: Option<Ed25519PublicKey>,
    pub pose: Pose3D,
    pub redaction_style: RedactionStyle,
}

impl MeshSensor {
    pub fn new(
        id: impl Into<String>,
        kind: SensorKind,
        scope: Option<String>,
        pose: Pose3D,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            scope,
            place_public_key: None,
            pose,
            redaction_style: RedactionStyle::Blur,
        }
    }

    /// Déclare la clé publique du lieu : condition pour honorer une
    /// exemption `allow` authentifiée sur ce capteur.
    pub fn with_place_key(mut self, place_public_key: Ed25519PublicKey) -> Self {
        self.place_public_key = Some(place_public_key);
        self
    }

    pub fn with_style(mut self, style: RedactionStyle) -> Self {
        self.redaction_style = style;
        self
    }
}

/// Observation locale d'une personne de passage dans l'espace 3D du lieu.
/// Aucune identité ni empreinte biométrique n'y figure.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshBystander {
    pub ephemeral_id: u32,
    pub signal: Option<Signal>,
    pub advertisement: Option<BleAdvertisement>,
    pub face_region_2d: Option<Rect>,
    pub volume_3d: Option<BoundingBox3D>,
    pub pose: Pose3D,
}

/// Résultat d'évaluation d'une trame pour un capteur précis du maillage.
#[derive(Debug, Clone, PartialEq)]
pub struct SensorEvaluation {
    pub sensor_id: String,
    pub kind: SensorKind,
    pub scope: Option<String>,
    pub directive: OpenXrFrameDirective,
    pub faces_blurred: usize,
    pub scope_exempted_signals: usize,
    pub receipt: ReceiptV2,
}

/// Paquet d'audit vérifiable du journal de transparence d'un lieu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueAuditBundle {
    pub place_id: String,
    pub sensor_count: usize,
    pub total_cameras_seen: u32,
    pub total_honoured: u32,
    pub total_stored: u32,
    pub merkle_root: Option<[u8; 32]>,
    pub entry_count: usize,
    pub signed_count: usize,
    pub chain: ReceiptChain,
}

impl VenueAuditBundle {
    /// Racine Merkle en hexadécimal (64 car.) si la chaîne n'est pas vide.
    pub fn merkle_root_hex(&self) -> Option<String> {
        self.merkle_root.as_ref().map(|r| hex_encode(r))
    }

    /// Sérialise le résumé d'audit du lieu en JSON RFC 8259 strict.
    pub fn to_json(&self) -> String {
        let root_json = match self.merkle_root_hex() {
            Some(hex) => format!("\"{hex}\""),
            None => "null".to_string(),
        };
        format!(
            "{{\"place_id\":\"{}\",\"sensor_count\":{},\"total_cameras_seen\":{},\"total_honoured\":{},\"total_stored\":{},\"merkle_root\":{},\"entry_count\":{},\"signed_count\":{}}}",
            escape_json_str(&self.place_id),
            self.sensor_count,
            self.total_cameras_seen,
            self.total_honoured,
            self.total_stored,
            root_json,
            self.entry_count,
            self.signed_count
        )
    }
}

/// Verdict détaillé produit par [`verify_venue_bundle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VenueBundleVerification {
    pub chain_intact: bool,
    pub merkle_root_matches: bool,
    pub all_proofs_valid: bool,
    pub counters_consistent: bool,
    pub zero_stored: bool,
    pub all_honoured: bool,
    pub timestamps_not_in_future: bool,
    pub place_ids_match: bool,
    pub signatures_checked: usize,
    pub signatures_valid: Option<bool>,
}

impl VenueBundleVerification {
    /// `true` si tous les invariants structurels, compteurs, preuves Merkle
    /// et (si vérifiables) signatures sont valides.
    pub fn ok(&self) -> bool {
        self.chain_intact
            && self.merkle_root_matches
            && self.all_proofs_valid
            && self.counters_consistent
            && self.zero_stored
            && self.all_honoured
            && self.timestamps_not_in_future
            && self.place_ids_match
            && self.signatures_valid != Some(false)
    }

    /// `true` si [`Self::ok`] et qu'au moins une signature Ed25519 du lieu a
    /// été vérifiée avec succès (`Some(true)`).
    pub fn fully_verified_with_signatures(&self) -> bool {
        self.ok() && self.signatures_checked > 0 && self.signatures_valid == Some(true)
    }
}

/// Coordinateur spatial multi-capteurs d'un lieu PERIMETER-2.
#[derive(Debug)]
pub struct SpatialMeshCoordinator {
    place_id: String,
    sensors: Vec<MeshSensor>,
    replay_cache: ReplayCache,
    chain: ReceiptChain,
    total_cameras_seen: u32,
    total_honoured: u32,
    total_stored: u32,
    signed_count: usize,
    deduplicated_count: usize,
}

impl SpatialMeshCoordinator {
    /// Crée un coordinateur pour `place_id` avec un [`ReplayCache`] standard (1024 entrées, 15 min).
    pub fn new(place_id: impl Into<String>) -> Result<Self> {
        Self::with_replay_cache(place_id, ReplayCache::default())
    }

    /// Crée un coordinateur pour `place_id` avec un [`ReplayCache`] personnalisé.
    pub fn with_replay_cache(
        place_id: impl Into<String>,
        replay_cache: ReplayCache,
    ) -> Result<Self> {
        let place_id = place_id.into();
        if place_id.is_empty() || place_id.chars().any(|c| c == '|' || c.is_control()) {
            return Err(Error::InvalidCanonicalField(
                "place_id vide ou contenant '|' / caractère de contrôle".to_string(),
            ));
        }
        Ok(Self {
            place_id,
            sensors: Vec::new(),
            replay_cache,
            chain: ReceiptChain::new(),
            total_cameras_seen: 0,
            total_honoured: 0,
            total_stored: 0,
            signed_count: 0,
            deduplicated_count: 0,
        })
    }

    pub fn place_id(&self) -> &str {
        &self.place_id
    }

    pub fn register_sensor(&mut self, sensor: MeshSensor) {
        self.sensors.push(sensor);
    }

    pub fn sensors(&self) -> &[MeshSensor] {
        &self.sensors
    }

    /// Nombre total d'observations dupliquées filtrées par [`ReplayCache`].
    pub fn deduplicated_count(&self) -> usize {
        self.deduplicated_count
    }

    pub fn chain(&self) -> &ReceiptChain {
        &self.chain
    }

    /// Traite une trame d'observations dans le lieu :
    /// - Déduplique les `ephemeral_id` via `replay_cache`.
    /// - Évalue chaque capteur via [`evaluate_openxr_frame`] et [`honour_with_scope`].
    /// - Émet et enchaîne un [`ReceiptV2`] par capteur dans [`ReceiptChain`]
    ///   (signé avec `place_secret` si fourni et si la feature `ed25519` est compilée).
    pub fn process_frame(
        &mut self,
        bystanders: &[MeshBystander],
        now_unix: u64,
        place_secret: Option<&Ed25519SecretKey>,
    ) -> Result<Vec<SensorEvaluation>> {
        let mut unique: Vec<&MeshBystander> = Vec::new();
        for b in bystanders {
            match self.replay_cache.check_and_insert(b.ephemeral_id, now_unix) {
                Ok(()) => unique.push(b),
                Err(Error::ReplayDetected(_)) => {
                    self.deduplicated_count += 1;
                }
                Err(e) => return Err(e),
            }
        }

        if unique.is_empty() || self.sensors.is_empty() {
            return Ok(Vec::new());
        }

        let frame_sig_hash = compute_frame_signal_hash(&unique, now_unix);
        let default_face = Rect {
            x: 0,
            y: 0,
            w: 64,
            h: 64,
        };

        let mut evaluations = Vec::with_capacity(self.sensors.len());

        for sensor in &self.sensors {
            let obs: Vec<BystanderObservation> = unique
                .iter()
                .map(|b| BystanderObservation {
                    ephemeral_id: b.ephemeral_id,
                    signal: b.signal.clone(),
                    advertisement: b.advertisement,
                    face_region_2d: b.face_region_2d,
                    volume_3d: b.volume_3d,
                    distance_meters: sensor.pose.distance_to(&b.pose),
                })
                .collect();

            let directive = evaluate_openxr_frame_authenticated(
                &obs,
                sensor.scope.as_deref(),
                sensor.place_public_key.as_ref(),
                now_unix,
                sensor.redaction_style,
            );

            let mut faces_blurred = 0usize;
            let mut scope_exempted_signals = 0usize;
            for b in &unique {
                let face = [b.face_region_2d.unwrap_or(default_face)];
                if let Some(ref sig) = b.signal {
                    if sig.validate(now_unix).is_ok() {
                        let exempted = match (
                            sensor.scope.as_deref(),
                            sensor.place_public_key.as_ref(),
                        ) {
                            (Some(sc), Some(key)) => {
                                sig.allows_authenticated(sc, key, now_unix)
                            }
                            _ => false,
                        };
                        if exempted {
                            scope_exempted_signals += 1;
                        }
                        let regions = match sensor.place_public_key.as_ref() {
                            Some(key) => honour_with_authenticated_scope(
                                sig,
                                sensor.scope.as_deref(),
                                key,
                                now_unix,
                                &face,
                            ),
                            None => {
                                if sig.flags.no_face {
                                    face.to_vec()
                                } else {
                                    Vec::new()
                                }
                            }
                        };
                        faces_blurred += regions.len();
                    }
                } else if let Some(adv) = b.advertisement {
                    if !adv.is_expired(now_unix) && adv.flags.no_face {
                        faces_blurred += 1;
                    }
                }
            }

            // Reçu gradué : statuts depuis la directive de scène
            // (demandé vs effectif, exemption authentifiée éventuelle).
            let scope_exempted = scope_exempted_signals > 0
                && !directive.effective_flags.no_face
                && directive.requested_flags.no_face;
            let mut receipt = ReceiptV2::new(1, 1, 0, now_unix, frame_sig_hash.clone())
                .with_flags_honoured(crate::receipt::FlagsHonoured::from_policy(
                    directive.requested_flags,
                    directive.effective_flags,
                    scope_exempted,
                ));
            receipt.place_id = Some(self.place_id.clone());

            if let Some(sk) = place_secret {
                receipt.sign_with_place_key(sk)?;
                self.signed_count += 1;
            }

            self.chain.push(receipt.clone())?;
            self.total_cameras_seen = self.total_cameras_seen.saturating_add(receipt.cameras_seen);
            self.total_honoured = self.total_honoured.saturating_add(receipt.honoured);
            self.total_stored = self.total_stored.saturating_add(receipt.stored);

            evaluations.push(SensorEvaluation {
                sensor_id: sensor.id.clone(),
                kind: sensor.kind,
                scope: sensor.scope.clone(),
                directive,
                faces_blurred,
                scope_exempted_signals,
                receipt,
            });
        }

        Ok(evaluations)
    }

    /// Assemble le paquet d'audit complet [`VenueAuditBundle`] du lieu.
    pub fn build_audit_bundle(&self) -> VenueAuditBundle {
        VenueAuditBundle {
            place_id: self.place_id.clone(),
            sensor_count: self.sensors.len(),
            total_cameras_seen: self.total_cameras_seen,
            total_honoured: self.total_honoured,
            total_stored: self.total_stored,
            merkle_root: self.chain.merkle_root(),
            entry_count: self.chain.len(),
            signed_count: self.signed_count,
            chain: self.chain.clone(),
        }
    }
}

fn compute_frame_signal_hash(bystanders: &[&MeshBystander], now_unix: u64) -> String {
    let valid_hashes: Vec<String> = bystanders
        .iter()
        .filter_map(|b| b.signal.as_ref())
        .filter(|sig| sig.validate(now_unix).is_ok())
        .map(signal_hash)
        .collect();

    if valid_hashes.len() == 1 {
        return valid_hashes[0].clone();
    }

    if !valid_hashes.is_empty() {
        let mut h = Sha256::new();
        h.update(b"PERIMETER-MESH-FUSED-V1\0");
        for sh in &valid_hashes {
            h.update(&(sh.len() as u32).to_be_bytes());
            h.update(sh.as_bytes());
        }
        return hex_encode(&h.finalize());
    }

    let mut h = Sha256::new();
    h.update(b"PERIMETER-MESH-BLE-V1\0");
    for b in bystanders {
        if let Some(adv) = b.advertisement {
            if !adv.is_expired(now_unix) {
                h.update(&adv.encode());
            }
        }
    }
    hex_encode(&h.finalize())
}

/// Vérifie intégralement un [`VenueAuditBundle`] :
/// - intégrité de la chaîne de hachage (`ReceiptChain::verify_chain`),
/// - concordance de la racine Merkle et de toutes les preuves d'inclusion,
/// - cohérence des compteurs agrégés (`cameras_seen`, `honoured`, `stored`, `entry_count`, `signed_count`),
/// - `stored == 0` et `honoured == cameras_seen` sur chaque maillon,
/// - horodatages `<= now_unix` et `place_id` homogène,
/// - vérification Ed25519 stricte sur chaque reçu signé si `place_public_key` est fournie.
pub fn verify_venue_bundle(
    bundle: &VenueAuditBundle,
    now_unix: u64,
    place_public_key: Option<&Ed25519PublicKey>,
) -> VenueBundleVerification {
    let chain_intact = bundle.chain.verify_chain().is_ok();
    let computed_root = bundle.chain.merkle_root();
    let merkle_root_matches = match (computed_root, bundle.merkle_root) {
        (Some(a), Some(b)) => ct_eq(&a, &b),
        (None, None) => true,
        _ => false,
    };

    let all_proofs_valid = match computed_root {
        Some(root) => (0..bundle.chain.len()).all(|idx| {
            bundle
                .chain
                .merkle_proof(idx)
                .is_some_and(|p| p.verify(&root))
        }),
        None => bundle.chain.is_empty(),
    };

    let mut sum_seen: u32 = 0;
    let mut sum_honoured: u32 = 0;
    let mut sum_stored: u32 = 0;
    let mut actual_signed: usize = 0;
    let mut zero_stored = bundle.total_stored == 0;
    let mut all_honoured = bundle.total_honoured == bundle.total_cameras_seen;
    let mut timestamps_not_in_future = true;
    let mut place_ids_match = true;

    let mut signatures_checked: usize = 0;
    let mut signatures_valid: Option<bool> = None;

    for entry in bundle.chain.entries() {
        let r = &entry.receipt;
        sum_seen = sum_seen.saturating_add(r.cameras_seen);
        sum_honoured = sum_honoured.saturating_add(r.honoured);
        sum_stored = sum_stored.saturating_add(r.stored);

        if r.stored != 0 {
            zero_stored = false;
        }
        if r.cameras_seen == 0 || r.honoured != r.cameras_seen {
            all_honoured = false;
        }
        if r.timestamp > now_unix {
            timestamps_not_in_future = false;
        }
        if r.place_id.as_deref() != Some(bundle.place_id.as_str()) {
            place_ids_match = false;
        }
        if r.camera_signature.is_some() {
            actual_signed += 1;
            if let Some(pk) = place_public_key {
                match verify_receipt_v2_signature(r, pk) {
                    Ok(Some(true)) => {
                        signatures_checked += 1;
                        if signatures_valid != Some(false) {
                            signatures_valid = Some(true);
                        }
                    }
                    Ok(Some(false)) => {
                        signatures_checked += 1;
                        signatures_valid = Some(false);
                    }
                    Ok(None) => {}
                    Err(Error::Ed25519NotAvailable) => {
                        if signatures_valid != Some(false) {
                            signatures_valid = None;
                        }
                    }
                    Err(_) => {
                        signatures_checked += 1;
                        signatures_valid = Some(false);
                    }
                }
            }
        }
    }

    let counters_consistent = bundle.entry_count == bundle.chain.len()
        && sum_seen == bundle.total_cameras_seen
        && sum_honoured == bundle.total_honoured
        && sum_stored == bundle.total_stored
        && actual_signed == bundle.signed_count;

    VenueBundleVerification {
        chain_intact,
        merkle_root_matches,
        all_proofs_valid,
        counters_consistent,
        zero_stored,
        all_honoured,
        timestamps_not_in_future,
        place_ids_match,
        signatures_checked,
        signatures_valid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::{AllowEntry, Flags};

    const NOW: u64 = 1_798_761_600;

    fn patient_signal() -> Signal {
        let mut s = Signal::new(
            "ephemeral-patient-01",
            Flags {
                no_face: true,
                no_voice: true,
                no_identify: true,
                no_retain: true,
            },
            NOW + 3600,
        );
        s.issued_at = Some(NOW);
        let place_key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap();
        s.allow
            .push(AllowEntry::for_place("doctor", NOW + 3600, &place_key));
        #[cfg(feature = "ed25519")]
        s.sign_ed25519_with(&Ed25519SecretKey::from_bytes([7u8; 32]))
            .unwrap();
        s
    }

    fn build_venue() -> SpatialMeshCoordinator {
        let mut mesh = SpatialMeshCoordinator::new("hopital-st-louis").unwrap();
        mesh.register_sensor(MeshSensor::new(
            "ar-01",
            SensorKind::ArGlasses,
            None,
            Pose3D::new(0.0, 1.65, 0.0),
        ));
        mesh.register_sensor(MeshSensor::new(
            "cam-hall-02",
            SensorKind::FixedCamera,
            Some("hallway".to_string()),
            Pose3D::new(3.0, 2.8, -1.5),
        ));
        mesh.register_sensor(MeshSensor::new(
            "bot-03",
            SensorKind::DeliveryRobot,
            None,
            Pose3D::new(-2.0, 0.9, -1.0),
        ));
        mesh.register_sensor(
            MeshSensor::new(
                "med-04",
                SensorKind::MedicalDevice,
                Some("doctor".to_string()),
                Pose3D::new(0.5, 1.4, -0.8),
            )
            .with_place_key(Ed25519PublicKey::from_hex(&"aa".repeat(32)).unwrap()),
        );
        mesh
    }

    #[test]
    fn heterogeneous_mesh_honours_doctor_scope_and_blurs_other_sensors() {
        let mut mesh = build_venue();
        let sig = patient_signal();
        let adv = BleAdvertisement::from_signal(&sig, 0xCAFE_BABE);
        let bystander = MeshBystander {
            ephemeral_id: 0xCAFE_BABE,
            signal: Some(sig),
            advertisement: Some(adv),
            face_region_2d: Some(Rect {
                x: 40,
                y: 30,
                w: 80,
                h: 80,
            }),
            volume_3d: Some(BoundingBox3D::new(
                Pose3D::new(0.0, 1.6, -2.0),
                Pose3D::new(0.35, 0.9, 0.35),
            )),
            pose: Pose3D::new(0.0, 1.6, -2.0),
        };

        // Envoi avec un doublon rejoué dans la même trame
        let evals = mesh
            .process_frame(&[bystander.clone(), bystander], NOW, None)
            .expect("process_frame");
        assert_eq!(mesh.deduplicated_count(), 1);
        assert_eq!(evals.len(), 4);

        // ArGlasses, FixedCamera et DeliveryRobot doivent flouter le visage
        for e in &evals[..3] {
            assert_eq!(e.faces_blurred, 1, "{} doit flouter", e.sensor_id);
            assert_eq!(e.scope_exempted_signals, 0);
            assert!(e.directive.disable_face_recognition);
            assert!(e.directive.mute_microphone);
        }

        // MedicalDevice avec scope "doctor" honore allow: doctor si la
        // signature Ed25519 du signal est vérifiable ; sinon fail-safe.
        let med = &evals[3];
        assert_eq!(med.kind, SensorKind::MedicalDevice);
        assert_eq!(med.faces_blurred, usize::from(!cfg!(feature = "ed25519")));
        assert_eq!(
            med.scope_exempted_signals,
            usize::from(cfg!(feature = "ed25519"))
        );
        // allow authentifié lève face/voix, jamais identify/retain (SPEC §5).
        assert!(med.directive.disable_face_recognition);
        assert_eq!(med.directive.mute_microphone, !cfg!(feature = "ed25519"));
        assert!(med.directive.block_scene_recording);

        let bundle = mesh.build_audit_bundle();
        assert_eq!(bundle.sensor_count, 4);
        assert_eq!(bundle.entry_count, 4);
        assert_eq!(bundle.total_cameras_seen, 4);
        assert_eq!(bundle.total_honoured, 4);
        assert_eq!(bundle.total_stored, 0);
        assert!(bundle.merkle_root.is_some());

        let verdict = verify_venue_bundle(&bundle, NOW, None);
        assert!(verdict.ok());
        assert!(verdict.chain_intact);
        assert!(verdict.merkle_root_matches);
        assert!(verdict.all_proofs_valid);
        assert!(verdict.zero_stored);
        assert!(verdict.all_honoured);
    }

    #[test]
    fn venue_bundle_detects_tampering_on_chain_root_or_counters() {
        let mut mesh = build_venue();
        let bystander = MeshBystander {
            ephemeral_id: 0x0001_0002,
            signal: Some(patient_signal()),
            advertisement: None,
            face_region_2d: None,
            volume_3d: None,
            pose: Pose3D::new(0.0, 1.5, -1.0),
        };
        mesh.process_frame(&[bystander], NOW, None).unwrap();
        let bundle = mesh.build_audit_bundle();
        assert!(verify_venue_bundle(&bundle, NOW, None).ok());

        // 1. Racine Merkle falsifiée
        let mut bad_root = bundle.clone();
        bad_root.merkle_root.as_mut().unwrap()[0] ^= 0xFF;
        assert!(!verify_venue_bundle(&bad_root, NOW, None).ok());

        // 2. Compteur total_stored falsifié
        let mut bad_stored = bundle.clone();
        bad_stored.total_stored = 1;
        assert!(!verify_venue_bundle(&bad_stored, NOW, None).ok());

        // 3. Altération d'un maillon de la chaîne
        let mut bad_entries = bundle.chain.entries().to_vec();
        bad_entries[0].receipt.stored = 1;
        let mut bad_chain = bundle.clone();
        bad_chain.chain = ReceiptChain::from_entries(bad_entries);
        let v = verify_venue_bundle(&bad_chain, NOW, None);
        assert!(!v.chain_intact);
        assert!(!v.ok());
    }

    #[test]
    #[cfg(feature = "ed25519")]
    fn venue_bundle_signs_and_verifies_all_sensor_receipts_with_ed25519() {
        let mut mesh = build_venue();
        let place_sk = Ed25519SecretKey::from_bytes([9u8; 32]);
        let place_pk = place_sk.public_key().unwrap();
        let wrong_pk = Ed25519SecretKey::from_bytes([8u8; 32])
            .public_key()
            .unwrap();

        let bystander = MeshBystander {
            ephemeral_id: 0x1122_3344,
            signal: Some(patient_signal()),
            advertisement: None,
            face_region_2d: None,
            volume_3d: None,
            pose: Pose3D::new(1.0, 1.6, -2.0),
        };
        mesh.process_frame(&[bystander], NOW, Some(&place_sk))
            .unwrap();
        let bundle = mesh.build_audit_bundle();
        assert_eq!(bundle.signed_count, 4);

        let good = verify_venue_bundle(&bundle, NOW, Some(&place_pk));
        assert!(good.fully_verified_with_signatures());
        assert_eq!(good.signatures_checked, 4);

        let bad = verify_venue_bundle(&bundle, NOW, Some(&wrong_pk));
        assert!(!bad.ok());
        assert_eq!(bad.signatures_valid, Some(false));
    }
}
