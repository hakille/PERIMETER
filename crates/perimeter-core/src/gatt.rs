//! Protocole GATT PERIMETER-2 : framing longueur u16 LE + JSON, découpage/réassemblage
//! ATT MTU et machine à états sans-I/O [`GattSession`].
//!
//! Spécification : `../../docs/specs/SPEC-GATT.md`.

use crate::ble::{BleAdvertisement, ReplayCache};
use crate::error::{Error, Result};
use crate::receipt::{signal_hash, ReceiptV2};
use crate::signal::{Flags, Signal};

/// UUID de la caractéristique GATT « signal complet » (`../../docs/specs/SPEC-GATT.md` §2).
pub const PERIMETER_GATT_SIGNAL_CHAR_UUID: &str = "50455249-4D45-5445-5200-000000000002";
/// UUID de la caractéristique GATT « reçu » (`../../docs/specs/SPEC-GATT.md` §2).
pub const PERIMETER_GATT_RECEIPT_CHAR_UUID: &str = "50455249-4D45-5445-5200-000000000003";
/// Taille maximale d'une charge GATT (2 octets de longueur u16 LE + JSON UTF-8).
pub const GATT_MAX_PAYLOAD_BYTES: usize = 770;
/// Délai maximum de connexion GATT en secondes (`SPEC-GATT.md` §3 étape 2).
pub const GATT_CONNECT_TIMEOUT_SECS: u64 = 3;
/// Délai maximum de lecture d'une caractéristique GATT en secondes (`SPEC-GATT.md` §3 étape 4).
pub const GATT_READ_TIMEOUT_SECS: u64 = 2;
/// Durée totale maximale d'une session GATT en secondes (`SPEC-GATT.md` §3 étape 6).
pub const GATT_SESSION_TIMEOUT_SECS: u64 = 5;
/// MTU BLE par défaut (23 octets = 3 octets d'en-tête ATT + 20 octets utiles, `SPEC-GATT.md` §6).
pub const ATT_DEFAULT_MTU: usize = 23;
/// Taille de l'en-tête ATT (opcode + handle) retranchée du MTU.
pub const ATT_HEADER_BYTES: usize = 3;

/// Encode un signal JSON en charge GATT (2 octets u16 LE + JSON UTF-8).
///
/// Si `signal_json` dépasse 768 octets mais représente un [`Signal`] valide dont
/// la forme compacte (`Signal::to_compact_json`) tient dans 768 octets, la forme
/// compacte est automatiquement utilisée afin que les signaux Ed25519 tiennent
/// sous la limite GATT de 770 octets.
pub fn encode_gatt_signal(signal_json: &str) -> Result<Vec<u8>> {
    if signal_json.is_empty() {
        return Err(Error::InvalidGattPayload("charge GATT vide".to_string()));
    }
    if signal_json.len() + 2 <= GATT_MAX_PAYLOAD_BYTES {
        return encode_gatt_payload(signal_json);
    }
    if let Ok(sig) = Signal::from_json(signal_json) {
        let compact = sig.to_compact_json();
        if compact.len() + 2 <= GATT_MAX_PAYLOAD_BYTES {
            return encode_gatt_payload(&compact);
        }
    }
    Err(Error::PayloadTooLarge {
        actual: signal_json.len() + 2,
        max: GATT_MAX_PAYLOAD_BYTES,
    })
}

/// Encode directement un [`Signal`] en charge GATT via [`Signal::to_compact_json`],
/// garantissant la taille minimale pour les signaux signés Ed25519 / HMAC.
pub fn encode_gatt_signal_compact(signal: &Signal) -> Result<Vec<u8>> {
    encode_gatt_payload(&signal.to_compact_json())
}

/// Décode une charge GATT en [`Signal`] : vérifie la longueur annoncée (`> 0` et
/// `<= 768`), l'UTF-8, parse en JSON strict et valide la structure du signal
/// (`Signal::validate_structure`).
pub fn decode_gatt_signal(bytes: &[u8]) -> Result<Signal> {
    let json = decode_gatt_payload(bytes)?;
    let signal = Signal::from_json(&json)?;
    signal.validate_structure()?;
    Ok(signal)
}

/// Décode une charge GATT en [`Signal`] et valide son horodatage à `now_unix`
/// avec tolérance `max_skew_secs`.
pub fn decode_gatt_signal_at(bytes: &[u8], now_unix: u64, max_skew_secs: u64) -> Result<Signal> {
    let signal = decode_gatt_signal(bytes)?;
    signal.validate_at(now_unix, max_skew_secs)?;
    Ok(signal)
}

/// Encode un reçu JSON en charge GATT (2 octets u16 LE + JSON UTF-8).
pub fn encode_gatt_receipt(receipt_json: &str) -> Result<Vec<u8>> {
    encode_gatt_payload(receipt_json)
}

/// Décode une charge GATT en [`ReceiptV2`] : rejette `declared == 0`, troncature,
/// dépassement de taille, UTF-8 invalide ou reçu mal formé.
pub fn decode_gatt_receipt(bytes: &[u8]) -> Result<ReceiptV2> {
    let json = decode_gatt_payload(bytes)?;
    ReceiptV2::from_json(&json)
}

fn encode_gatt_payload(json: &str) -> Result<Vec<u8>> {
    let bytes = json.as_bytes();
    if bytes.is_empty() {
        return Err(Error::InvalidGattPayload("charge GATT vide".to_string()));
    }
    if bytes.len() + 2 > GATT_MAX_PAYLOAD_BYTES {
        return Err(Error::PayloadTooLarge {
            actual: bytes.len() + 2,
            max: GATT_MAX_PAYLOAD_BYTES,
        });
    }
    let mut out = Vec::with_capacity(bytes.len() + 2);
    out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(out)
}

fn decode_gatt_payload(bytes: &[u8]) -> Result<String> {
    if bytes.len() < 2 {
        return Err(Error::InvalidGattPayload(
            "charge GATT trop courte : 2 octets de longueur attendus".to_string(),
        ));
    }
    let declared = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    if declared == 0 {
        return Err(Error::InvalidGattPayload(
            "charge GATT vide (longueur annoncée = 0)".to_string(),
        ));
    }
    if declared + 2 > GATT_MAX_PAYLOAD_BYTES {
        return Err(Error::PayloadTooLarge {
            actual: declared + 2,
            max: GATT_MAX_PAYLOAD_BYTES,
        });
    }
    if bytes.len() != declared + 2 {
        return Err(Error::InvalidGattPayload(format!(
            "charge GATT tronquée ou excédentaire : {} octets annoncés, {} reçus",
            declared,
            bytes.len().saturating_sub(2)
        )));
    }
    String::from_utf8(bytes[2..].to_vec())
        .map_err(|_| Error::InvalidGattPayload("charge GATT : JSON non UTF-8".to_string()))
}

// ---------------------------------------------------------------------------
// Découpage et réassemblage ATT MTU (SPEC-GATT.md §6)
// ---------------------------------------------------------------------------

/// Découpe une charge GATT encodée en fragments ATT de taille `mtu - 3`
/// (par défaut `mtu = 23` -> fragments de 20 octets, `SPEC-GATT.md` §6).
pub fn chunk_att_payload(payload: &[u8], mtu: usize) -> Result<Vec<Vec<u8>>> {
    if mtu <= ATT_HEADER_BYTES {
        return Err(Error::InvalidGattPayload(format!(
            "MTU ATT trop petit : {mtu} (minimum {})",
            ATT_HEADER_BYTES + 1
        )));
    }
    if payload.is_empty() {
        return Err(Error::InvalidGattPayload(
            "charge ATT vide à découper".to_string(),
        ));
    }
    if payload.len() > GATT_MAX_PAYLOAD_BYTES {
        return Err(Error::PayloadTooLarge {
            actual: payload.len(),
            max: GATT_MAX_PAYLOAD_BYTES,
        });
    }
    let chunk_size = mtu - ATT_HEADER_BYTES;
    Ok(payload.chunks(chunk_size).map(|c| c.to_vec()).collect())
}

/// État retourné après ajout d'un fragment ATT dans [`AttReassembler`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttReassemblyState {
    Incomplete {
        received: usize,
        expected: Option<usize>,
    },
    Complete(Vec<u8>),
}

/// Réassembleur incrémental de fragments ATT vers une charge GATT complète,
/// avec validation anticipée de l'en-tête 2 octets u16 LE et borne stricte à 770 octets.
#[derive(Debug, Default, Clone)]
pub struct AttReassembler {
    buf: Vec<u8>,
    expected_total: Option<usize>,
}

impl AttReassembler {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            expected_total: None,
        }
    }

    pub fn reset(&mut self) {
        self.buf.clear();
        self.expected_total = None;
    }

    pub fn push_chunk(&mut self, chunk: &[u8]) -> Result<AttReassemblyState> {
        if chunk.is_empty() {
            return Err(Error::InvalidGattPayload("fragment ATT vide".to_string()));
        }
        let next_len = self.buf.len().saturating_add(chunk.len());
        if next_len > GATT_MAX_PAYLOAD_BYTES {
            self.reset();
            return Err(Error::PayloadTooLarge {
                actual: next_len,
                max: GATT_MAX_PAYLOAD_BYTES,
            });
        }
        self.buf.extend_from_slice(chunk);

        if self.expected_total.is_none() && self.buf.len() >= 2 {
            let declared = u16::from_le_bytes([self.buf[0], self.buf[1]]) as usize;
            if declared == 0 {
                self.reset();
                return Err(Error::InvalidGattPayload(
                    "en-tête ATT longueur 0 rejeté".to_string(),
                ));
            }
            if declared + 2 > GATT_MAX_PAYLOAD_BYTES {
                self.reset();
                return Err(Error::PayloadTooLarge {
                    actual: declared + 2,
                    max: GATT_MAX_PAYLOAD_BYTES,
                });
            }
            self.expected_total = Some(declared + 2);
        }

        if let Some(expected) = self.expected_total {
            if self.buf.len() > expected {
                let got = self.buf.len();
                self.reset();
                return Err(Error::InvalidGattPayload(format!(
                    "fragments ATT excédentaires : {got} octets reçus, {expected} attendus"
                )));
            }
            if self.buf.len() == expected {
                let complete = std::mem::take(&mut self.buf);
                self.expected_total = None;
                return Ok(AttReassemblyState::Complete(complete));
            }
        }

        Ok(AttReassemblyState::Incomplete {
            received: self.buf.len(),
            expected: self.expected_total,
        })
    }
}

// ---------------------------------------------------------------------------
// Machine à états sans-I/O GattSession (SPEC-GATT.md §3)
// ---------------------------------------------------------------------------

/// Action de sécurité par défaut recommandée au pipeline caméra (`SPEC.md` §4 & `SPEC-GATT.md` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailSafeAction {
    /// En cas de doute (timeout, erreur, caractéristique absente), flouter par prudence.
    BlurOnDoubt,
    /// Signal complet lu et validé : appliquer ses drapeaux / exceptions.
    HonourSignal,
    /// Annonce expirée ou absente : aucune action requise.
    Ignore,
}

/// Issue finale d'une session GATT une fois déconnectée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GattOutcome {
    Verified {
        signal: Box<Signal>,
        ed25519_verified: Option<bool>,
        receipt: Option<Box<ReceiptV2>>,
    },
    FallbackToAdvertisement {
        flags: Flags,
        reason: String,
        action: FailSafeAction,
    },
    TimedOut {
        stage: &'static str,
        action: FailSafeAction,
    },
    Rejected {
        reason: String,
        action: FailSafeAction,
    },
}

/// États du cycle de vie d'une session GATT caméra (`SPEC-GATT.md` §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GattState {
    Scanning,
    Connecting {
        started_at: u64,
    },
    Discovering {
        started_at: u64,
    },
    ReadingSignal {
        started_at: u64,
        read_started_at: u64,
    },
    Verifying {
        started_at: u64,
    },
    ReadingReceipt {
        started_at: u64,
        read_started_at: u64,
    },
    Disconnected {
        outcome: Box<GattOutcome>,
    },
}

/// Machine à états sans-I/O d'une session GATT côté caméra (`SPEC-GATT.md` §3).
///
/// Applique strictement :
/// - délai de connexion : 3 s (`GATT_CONNECT_TIMEOUT_SECS`) ;
/// - délai de lecture : 2 s (`GATT_READ_TIMEOUT_SECS`) ;
/// - durée totale de session : 5 s (`GATT_SESSION_TIMEOUT_SECS`) ;
/// - repli sûr (`FailSafeAction::BlurOnDoubt`) sur tout échec ou expiration après
///   détection d'une annonce BLE valide.
#[derive(Debug, Clone)]
pub struct GattSession {
    state: GattState,
    advertisement: Option<BleAdvertisement>,
    verified_signal: Option<Signal>,
    ed25519_verified: Option<bool>,
    connect_timeout_secs: u64,
    read_timeout_secs: u64,
    total_timeout_secs: u64,
}

impl Default for GattSession {
    fn default() -> Self {
        Self::new()
    }
}

impl GattSession {
    pub fn new() -> Self {
        Self {
            state: GattState::Scanning,
            advertisement: None,
            verified_signal: None,
            ed25519_verified: None,
            connect_timeout_secs: GATT_CONNECT_TIMEOUT_SECS,
            read_timeout_secs: GATT_READ_TIMEOUT_SECS,
            total_timeout_secs: GATT_SESSION_TIMEOUT_SECS,
        }
    }

    pub fn state(&self) -> &GattState {
        &self.state
    }

    pub fn outcome(&self) -> Option<&GattOutcome> {
        match &self.state {
            GattState::Disconnected { outcome } => Some(outcome.as_ref()),
            _ => None,
        }
    }

    fn adv_flags(&self) -> Flags {
        self.advertisement.map(|a| a.flags).unwrap_or(Flags {
            no_face: true,
            no_voice: false,
            no_identify: false,
            no_retain: true,
        })
    }

    fn fail_safe_for_adv(&self) -> FailSafeAction {
        if self.advertisement.is_some_and(|a| a.flags.any()) {
            FailSafeAction::BlurOnDoubt
        } else {
            FailSafeAction::Ignore
        }
    }

    /// Étape 1 -> 2 : réception d'une annonce BLE PERIMETER-2.
    /// Vérifie l'expiration et, si fourni, le [`ReplayCache`] anti-rejeu.
    pub fn on_advertisement(
        &mut self,
        adv: BleAdvertisement,
        now_unix: u64,
        replay_cache: Option<&mut ReplayCache>,
    ) -> Result<()> {
        if !matches!(self.state, GattState::Scanning) {
            return Err(Error::InvalidGattPayload(
                "session GATT déjà démarrée".to_string(),
            ));
        }
        // Fenêtre temporelle bornée des deux côtés : expirée, ou expiration
        // forgée trop loin dans le futur (déni visuel persistant).
        if let Err(e) = adv.validate_at(now_unix, 0) {
            self.state = GattState::Disconnected {
                outcome: Box::new(GattOutcome::Rejected {
                    reason: format!("annonce BLE hors fenêtre : {e}"),
                    action: FailSafeAction::Ignore,
                }),
            };
            return Err(e);
        }
        // Annonce sans aucun drapeau : rien à honorer, ne pas ouvrir de
        // connexion GATT (churn gratuit pour un attaquant qui inonde).
        if adv.flags.none() {
            self.state = GattState::Disconnected {
                outcome: Box::new(GattOutcome::Rejected {
                    reason: "annonce BLE sans drapeau actif".to_string(),
                    action: FailSafeAction::Ignore,
                }),
            };
            return Err(Error::InvalidBleFrame(
                "annonce BLE sans drapeau actif".to_string(),
            ));
        }
        if let Some(cache) = replay_cache {
            cache.check_and_insert(adv.ephemeral_id, now_unix)?;
        }
        self.advertisement = Some(adv);
        self.state = GattState::Connecting {
            started_at: now_unix,
        };
        Ok(())
    }

    /// Étape 2 -> 3 : connexion GATT établie.
    pub fn on_connected(&mut self, now_unix: u64) -> FailSafeAction {
        let GattState::Connecting { started_at } = self.state else {
            return self.on_error("transition on_connected hors état Connecting");
        };
        if now_unix.saturating_sub(started_at) > self.connect_timeout_secs {
            return self.timeout("connect");
        }
        if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
            return self.timeout("session");
        }
        self.state = GattState::Discovering { started_at };
        FailSafeAction::BlurOnDoubt
    }

    /// Étape 3 -> 4 : découverte du service PERIMETER et de la caractéristique signal.
    pub fn on_service_discovered(
        &mut self,
        has_signal_char: bool,
        now_unix: u64,
    ) -> FailSafeAction {
        let GattState::Discovering { started_at } = self.state else {
            return self.on_error("transition on_service_discovered hors état Discovering");
        };
        if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
            return self.timeout("session");
        }
        if !has_signal_char {
            return self.fallback("caractéristique GATT signal absente (badge BLE simple)");
        }
        self.state = GattState::ReadingSignal {
            started_at,
            read_started_at: now_unix,
        };
        FailSafeAction::BlurOnDoubt
    }

    /// Étapes 4 -> 5 -> 6/7 : lecture de la charge signal, décodage, validation et vérification Ed25519.
    pub fn on_signal_read(&mut self, payload: &[u8], now_unix: u64) -> FailSafeAction {
        let GattState::ReadingSignal {
            started_at,
            read_started_at,
        } = self.state
        else {
            return self.on_error("transition on_signal_read hors état ReadingSignal");
        };
        if now_unix.saturating_sub(read_started_at) > self.read_timeout_secs {
            return self.timeout("read_signal");
        }
        if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
            return self.timeout("session");
        }
        self.state = GattState::Verifying { started_at };

        let signal = match decode_gatt_signal_at(payload, now_unix, 0) {
            Ok(s) => s,
            Err(e) => return self.fallback(format!("signal GATT invalide : {e}")),
        };

        // Liaison annonce ↔ signal (passe d'attaque 2026-12-14) : le signal
        // lu doit porter les mêmes drapeaux et la même expiration que
        // l'annonce qui a déclenché la session. Sans cela, un pair qui
        // usurpe l'ephemeral_id d'une victime (ou relaie son annonce) puis
        // sert un signal vide/exempté faisait lever le floutage de scène
        // (bait-and-switch). En cas d'écart : repli sur l'annonce, flouter.
        if let Some(adv) = self.advertisement {
            if signal.flags != adv.flags || signal.expires_at != adv.expires_at {
                return self
                    .fallback("signal GATT incohérent avec l'annonce BLE (drapeaux/expiration)");
            }
        }

        let ed25519_verified = if signal.sig_alg.as_deref() == Some("ed25519") {
            match signal.verify_ed25519_signal() {
                Ok(true) => Some(true),
                Ok(false) => {
                    return self.fallback("signature Ed25519 du signal invalide");
                }
                Err(Error::Ed25519NotAvailable) => None,
                Err(e) => return self.fallback(format!("erreur vérification Ed25519 : {e}")),
            }
        } else {
            None
        };

        self.verified_signal = Some(signal);
        self.ed25519_verified = ed25519_verified;
        self.state = GattState::ReadingReceipt {
            started_at,
            read_started_at: now_unix,
        };
        FailSafeAction::HonourSignal
    }

    /// Étape 7 -> Déconnexion : lecture optionnelle du reçu gradué.
    pub fn on_receipt_read(&mut self, payload: &[u8], now_unix: u64) -> FailSafeAction {
        let GattState::ReadingReceipt {
            started_at,
            read_started_at,
        } = self.state
        else {
            return self.on_error("transition on_receipt_read hors état ReadingReceipt");
        };
        if now_unix.saturating_sub(read_started_at) > self.read_timeout_secs {
            return self.timeout("read_receipt");
        }
        if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
            return self.timeout("session");
        }
        let Some(signal) = self.verified_signal.take() else {
            return self.fallback("signal vérifié manquant");
        };
        // Le reçu doit être lié à CE signal (signal_hash) et daté dans sa
        // fenêtre : un reçu d'un autre signal/une autre visite est écarté,
        // jamais présenté comme preuve pour cette session.
        let expected_hash = signal_hash(&signal);
        let receipt = decode_gatt_receipt(payload)
            .ok()
            .filter(|r| {
                r.signal_hash.eq_ignore_ascii_case(&expected_hash)
                    && signal.issued_at.is_some_and(|i| i <= r.timestamp)
                    && r.timestamp <= signal.expires_at
            })
            .map(Box::new);
        self.state = GattState::Disconnected {
            outcome: Box::new(GattOutcome::Verified {
                signal: Box::new(signal),
                ed25519_verified: self.ed25519_verified,
                receipt,
            }),
        };
        FailSafeAction::HonourSignal
    }

    /// Termine proprement la session après vérification du signal sans lire de reçu GATT.
    pub fn finish_without_receipt(&mut self) -> FailSafeAction {
        if !matches!(self.state, GattState::ReadingReceipt { .. }) {
            return self.on_error("finish_without_receipt hors état ReadingReceipt");
        }
        let Some(signal) = self.verified_signal.take() else {
            return self.fallback("signal vérifié manquant");
        };
        self.state = GattState::Disconnected {
            outcome: Box::new(GattOutcome::Verified {
                signal: Box::new(signal),
                ed25519_verified: self.ed25519_verified,
                receipt: None,
            }),
        };
        FailSafeAction::HonourSignal
    }

    /// Vérifie les délais (3 s connexion, 2 s lecture, 5 s session totale) à `now_unix`.
    /// Retourne `Some(FailSafeAction::BlurOnDoubt)` si un délai est dépassé.
    pub fn tick(&mut self, now_unix: u64) -> Option<FailSafeAction> {
        match self.state {
            GattState::Connecting { started_at } => {
                if now_unix.saturating_sub(started_at) > self.connect_timeout_secs {
                    return Some(self.timeout("connect"));
                }
                if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
                    return Some(self.timeout("session"));
                }
            }
            GattState::Discovering { started_at } | GattState::Verifying { started_at } => {
                if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
                    return Some(self.timeout("session"));
                }
            }
            GattState::ReadingSignal {
                started_at,
                read_started_at,
            } => {
                if now_unix.saturating_sub(read_started_at) > self.read_timeout_secs {
                    return Some(self.timeout("read_signal"));
                }
                if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
                    return Some(self.timeout("session"));
                }
            }
            GattState::ReadingReceipt {
                started_at,
                read_started_at,
            } => {
                if now_unix.saturating_sub(read_started_at) > self.read_timeout_secs {
                    return Some(self.timeout("read_receipt"));
                }
                if now_unix.saturating_sub(started_at) > self.total_timeout_secs {
                    return Some(self.timeout("session"));
                }
            }
            GattState::Scanning | GattState::Disconnected { .. } => {}
        }
        None
    }

    /// Gère une déconnexion radio ou erreur de transport (SPEC-GATT §3 : repli sûr).
    pub fn on_error(&mut self, reason: impl Into<String>) -> FailSafeAction {
        self.fallback(reason)
    }

    fn fallback(&mut self, reason: impl Into<String>) -> FailSafeAction {
        let action = self.fail_safe_for_adv();
        let flags = self.adv_flags();
        self.state = GattState::Disconnected {
            outcome: Box::new(GattOutcome::FallbackToAdvertisement {
                flags,
                reason: reason.into(),
                action,
            }),
        };
        action
    }

    fn timeout(&mut self, stage: &'static str) -> FailSafeAction {
        let action = self.fail_safe_for_adv();
        self.state = GattState::Disconnected {
            outcome: Box::new(GattOutcome::TimedOut { stage, action }),
        };
        action
    }
}

// ---------------------------------------------------------------------------
// Limitation de débit GATT (SPEC-GATT.md §3, issue #15 / I-10)
// ---------------------------------------------------------------------------

/// Fenêtre de limitation de débit GATT (secondes).
pub const GATT_RATE_LIMIT_WINDOW_SECS: u64 = 60;
/// Connexions GATT acceptées par pair et par fenêtre : **1** (SPEC-GATT §3).
pub const GATT_RATE_LIMIT_PER_PEER: usize = 1;
/// Plafond global de débuts de session GATT par fenêtre, tous pairs
/// confondus. Sans lui, un attaquant qui tourne ses `ephemeral_id`
/// contourne la limite par pair et épuise batterie/CPU en connexions.
/// 30/min = une session toutes les 2 s en moyenne ; au-delà, le capteur
/// reste en protection d'annonce (flouter) sans se connecter.
pub const GATT_RATE_LIMIT_GLOBAL: usize = 30;
/// Nombre maximal de pairs suivis simultanément (mémoire bornée).
pub const GATT_RATE_LIMIT_MAX_PEERS: usize = 256;

/// Limiteur de débit de sessions GATT, sans I/O, temps injecté.
///
/// Deux bornes, fenêtre glissante de [`GATT_RATE_LIMIT_WINDOW_SECS`] :
/// par pair ([`GATT_RATE_LIMIT_PER_PEER`]) et globale
/// ([`GATT_RATE_LIMIT_GLOBAL`]). `peer_key` est une clé opaque choisie par
/// l'appelant (ex. `ephemeral_id` côté capteur, empreinte éphémère de
/// l'adresse côté émetteur) : elle n'est conservée que le temps de la
/// fenêtre, puis oubliée — aucun identifiant stable n'est retenu au-delà.
/// Sous inondation, [`GattRateLimiter::try_acquire`] refuse proprement
/// avec le délai avant réessai ; la protection ne dépend pas de la
/// connexion (annonce = flouter), donc refuser ne crée pas de fuite.
#[derive(Debug, Default)]
pub struct GattRateLimiter {
    /// (peer_key, débuts de session dans la fenêtre)
    peers: Vec<(u64, Vec<u64>)>,
    /// Débuts de session globaux dans la fenêtre.
    global_starts: Vec<u64>,
}

impl GattRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    fn prune(&mut self, now_unix: u64) {
        let cutoff = now_unix.saturating_sub(GATT_RATE_LIMIT_WINDOW_SECS);
        self.global_starts.retain(|&t| t > cutoff);
        for (_, starts) in &mut self.peers {
            starts.retain(|&t| t > cutoff);
        }
        self.peers.retain(|(_, starts)| !starts.is_empty());
    }

    /// Tente de démarrer une session pour `peer_key` à `now_unix`.
    /// `Ok(())` = autorisé (et comptabilisé) ; `Err(retry_after_secs)` =
    /// refusé, réessayer dans ce délai. La première lecture légitime
    /// d'un pair n'est jamais refusée par la borne par-pair.
    pub fn try_acquire(&mut self, peer_key: u64, now_unix: u64) -> std::result::Result<(), u64> {
        self.prune(now_unix);
        if let Some((_, starts)) = self.peers.iter().find(|(k, _)| *k == peer_key) {
            if starts.len() >= GATT_RATE_LIMIT_PER_PEER {
                let oldest = starts.iter().min().copied().unwrap_or(now_unix);
                return Err((oldest + GATT_RATE_LIMIT_WINDOW_SECS)
                    .saturating_sub(now_unix)
                    .max(1));
            }
        } else if self.peers.len() >= GATT_RATE_LIMIT_MAX_PEERS {
            // Table pleine : refuser les nouveaux pairs plutôt qu'évincer
            // (évincer rouvrirait la limite par pair sous inondation).
            return Err(GATT_RATE_LIMIT_WINDOW_SECS);
        }
        if self.global_starts.len() >= GATT_RATE_LIMIT_GLOBAL {
            let oldest = self.global_starts.iter().min().copied().unwrap_or(now_unix);
            return Err((oldest + GATT_RATE_LIMIT_WINDOW_SECS)
                .saturating_sub(now_unix)
                .max(1));
        }
        match self.peers.iter_mut().find(|(k, _)| *k == peer_key) {
            Some((_, starts)) => starts.push(now_unix),
            None => self.peers.push((peer_key, vec![now_unix])),
        }
        self.global_starts.push(now_unix);
        Ok(())
    }

    /// Nombre de pairs actuellement suivis (0 après expiration de la fenêtre).
    pub fn tracked_peers(&mut self, now_unix: u64) -> usize {
        self.prune(now_unix);
        self.peers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::receipt::signal_hash;
    use crate::signal::AllowEntry;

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
    fn gatt_signal_and_receipt_round_trip() {
        let s = sample_signal();
        let json = s.to_json();
        let bytes = encode_gatt_signal(&json).expect("encodage GATT");
        assert_eq!(bytes.len(), json.len() + 2);
        assert_eq!(
            u16::from_le_bytes([bytes[0], bytes[1]]) as usize,
            json.len()
        );
        assert_eq!(decode_gatt_signal(&bytes).expect("décodage GATT"), s);

        let mut r = ReceiptV2::new(2, 2, 0, NOW, signal_hash(&s));
        r.place_id = Some("cafe-lexemple".to_string());
        let r_bytes = encode_gatt_receipt(&r.to_json()).expect("encodage GATT reçu");
        assert_eq!(decode_gatt_receipt(&r_bytes).expect("décodage reçu"), r);
    }

    #[test]
    fn gatt_rejects_zero_declared_truncated_oversized_and_invalid_signal_structure() {
        // declared == 0 rejeté
        assert!(decode_gatt_signal(&[0x00, 0x00]).is_err());
        assert!(decode_gatt_receipt(&[0x00, 0x00]).is_err());
        // Trop long
        let long = "x".repeat(GATT_MAX_PAYLOAD_BYTES);
        assert!(encode_gatt_signal(&long).is_err());
        assert!(encode_gatt_receipt(&long).is_err());
        assert!(encode_gatt_signal("").is_err());
        // Tronqué
        let good = encode_gatt_signal(&sample_signal().to_json()).unwrap();
        assert!(decode_gatt_signal(&good[..good.len() - 3]).is_err());
        // Longueur mensongère
        let mut lying = good.clone();
        lying[0] = 0xFF;
        lying[1] = 0xFF;
        assert!(decode_gatt_signal(&lying).is_err());
        // Pas un signal valide (version ou subject avec délimiteur `|`)
        let not_signal = encode_gatt_signal(r#"{"version":"AUTRE"}"#).unwrap();
        assert!(decode_gatt_signal(&not_signal).is_err());
        let bad_subj = Signal::new("bad|subject", Flags::default(), NOW + 100);
        let framed_bad = encode_gatt_signal(&bad_subj.to_json()).unwrap();
        assert!(matches!(
            decode_gatt_signal(&framed_bad),
            Err(Error::InvalidCanonicalField(_))
        ));
        assert!(decode_gatt_signal(&[0x01]).is_err());
    }

    #[test]
    fn att_mtu23_chunking_and_reassembly_round_trip() {
        let s = sample_signal();
        let framed = encode_gatt_signal_compact(&s).unwrap();
        let chunks = chunk_att_payload(&framed, ATT_DEFAULT_MTU).unwrap();
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| c.len() <= 20));

        let mut reassembler = AttReassembler::new();
        let mut final_payload = None;
        for (i, ch) in chunks.iter().enumerate() {
            match reassembler.push_chunk(ch).unwrap() {
                AttReassemblyState::Incomplete { .. } => assert!(i + 1 < chunks.len()),
                AttReassemblyState::Complete(data) => {
                    assert_eq!(i + 1, chunks.len());
                    final_payload = Some(data);
                }
            }
        }
        let reassembled = final_payload.expect("payload réassemblé");
        assert_eq!(reassembled, framed);
        assert_eq!(decode_gatt_signal(&reassembled).unwrap(), s);
    }

    #[test]
    fn gatt_session_happy_path_and_timeout_fail_safe() {
        let s = sample_signal();
        let adv = BleAdvertisement::from_signal(&s, 0xCAFE_BABE);
        let framed_sig = encode_gatt_signal_compact(&s).unwrap();
        let r = ReceiptV2::new(1, 1, 0, NOW + 1, signal_hash(&s));
        let framed_rcpt = encode_gatt_receipt(&r.to_json()).unwrap();

        let mut cache = ReplayCache::default();
        let mut session = GattSession::new();
        session
            .on_advertisement(adv, NOW, Some(&mut cache))
            .unwrap();
        session.on_connected(NOW + 1);
        session.on_service_discovered(true, NOW + 1);
        assert_eq!(
            session.on_signal_read(&framed_sig, NOW + 2),
            FailSafeAction::HonourSignal
        );
        assert_eq!(
            session.on_receipt_read(&framed_rcpt, NOW + 3),
            FailSafeAction::HonourSignal
        );
        assert!(matches!(
            session.outcome(),
            Some(GattOutcome::Verified {
                receipt: Some(_),
                ..
            })
        ));

        // Même ephemeral_id -> rejeté par ReplayCache
        let mut dup = GattSession::new();
        assert!(matches!(
            dup.on_advertisement(adv, NOW + 4, Some(&mut cache)),
            Err(Error::ReplayDetected(0xCAFE_BABE))
        ));

        // Timeout de connexion (> 3s) -> BlurOnDoubt
        let mut timed_out = GattSession::new();
        timed_out.on_advertisement(adv, NOW, None).unwrap();
        assert_eq!(timed_out.tick(NOW + 4), Some(FailSafeAction::BlurOnDoubt));
        assert!(matches!(
            timed_out.outcome(),
            Some(GattOutcome::TimedOut {
                stage: "connect",
                action: FailSafeAction::BlurOnDoubt
            })
        ));

        // Timeout de lecture (> 2s) -> BlurOnDoubt
        let mut read_to = GattSession::new();
        read_to.on_advertisement(adv, NOW, None).unwrap();
        read_to.on_connected(NOW + 1);
        read_to.on_service_discovered(true, NOW + 1);
        assert_eq!(read_to.tick(NOW + 4), Some(FailSafeAction::BlurOnDoubt));
        assert!(matches!(
            read_to.outcome(),
            Some(GattOutcome::TimedOut {
                stage: "read_signal",
                action: FailSafeAction::BlurOnDoubt
            })
        ));
    }

    #[test]
    fn gatt_uuids_share_service_prefix_and_timeouts() {
        let service_prefix = &crate::ble::PERIMETER_BLE_SERVICE_UUID[..27];
        assert!(PERIMETER_GATT_SIGNAL_CHAR_UUID.starts_with(service_prefix));
        assert!(PERIMETER_GATT_RECEIPT_CHAR_UUID.starts_with(service_prefix));
        assert!(PERIMETER_GATT_SIGNAL_CHAR_UUID.ends_with("0002"));
        assert!(PERIMETER_GATT_RECEIPT_CHAR_UUID.ends_with("0003"));
        assert_eq!(GATT_MAX_PAYLOAD_BYTES, 770);
        assert_eq!(GATT_CONNECT_TIMEOUT_SECS, 3);
        assert_eq!(GATT_READ_TIMEOUT_SECS, 2);
        assert_eq!(GATT_SESSION_TIMEOUT_SECS, 5);
    }
}
