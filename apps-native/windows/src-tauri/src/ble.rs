//! PERIMETER-2 — diffusion BLE sur Windows (SPEC-V2.md §2).
//!
//! État : **câblage, non testé sur un vrai PC Windows.**
//! Ce module ne touche pas (encore) à la radio : il expose le
//! format exact (UUID de service provisoire, charge utile de
//! 10 octets) et un statut honnête. La vraie diffusion utilisera
//! l'API Windows `BluetoothLEAdvertisementPublisher`
//! (`Windows::Devices::Bluetooth::Advertisement`, crate `windows`,
//! à ajouter en v0.2.1) — pas de dépendance ajoutée en v0.2 pour
//! ne pas alourdir le scaffold Tauri avant le test sur PC réel.
//!
//! UUID de service PROVISOIRE (SPEC-V2.md §2.1) : non attribué
//! par le Bluetooth SIG, à valider avant standardisation.
//! Aucune donnée personnelle n'est émise : 10 octets (version,
//! 4 bits de drapeaux, expiration, identifiant éphémère tournant
//! toutes les 15 minutes) — jamais de nom, de photo, ni d'adresse
//! MAC statique.

/// UUID de service PERIMETER-2 (provisoire).
pub const SERVICE_UUID: &str = "50455249-4D45-5445-5200-000000000001";
/// Version de l'annonce (octet 0). Toute autre valeur = ignorée.
pub const ADVERTISEMENT_VERSION: u8 = 0x02;
/// Taille exacte de la charge utile (SPEC-V2.md §2.2).
pub const PAYLOAD_LENGTH: usize = 10;

/// Construit la charge utile de 10 octets, ordre fixe :
/// `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
/// `flags` : bit 0 = no-face, bit 1 = no-voice, bit 2 = no-identify,
/// bit 3 = no-retain. Identique à `BleAdvertisement::encode` dans
/// `perimeter-core` — les deux doivent rester synchronisés
/// (voir le test Rust `ble_encode_decode_round_trip`).
pub fn payload(
    no_face: bool,
    no_voice: bool,
    no_identify: bool,
    no_retain: bool,
    expires_at: u32,
    ephemeral_id: u32,
) -> [u8; PAYLOAD_LENGTH] {
    let mut out = [0u8; PAYLOAD_LENGTH];
    out[0] = ADVERTISEMENT_VERSION;
    out[1] = (no_face as u8)
        | ((no_voice as u8) << 1)
        | ((no_identify as u8) << 2)
        | ((no_retain as u8) << 3);
    out[2..6].copy_from_slice(&expires_at.to_le_bytes());
    out[6..10].copy_from_slice(&ephemeral_id.to_le_bytes());
    out
}

/// Statut honnête de la diffusion BLE sur ce PC.
/// TODO (PC Windows réel requis) : remplacer par le vrai
/// `BluetoothLEAdvertisementPublisher` (crate `windows`), mesurer
/// la portée à 2–3 mètres, vérifier la rotation de l'`ephemeral_id`
/// (15 min), ajouter la lecture GATT du signal complet signé
/// (SPEC-V2 §2.5), et oublier chaque identifiant éphémère en fin
/// de session (jamais journalisé).
pub fn ble_status() -> String {
    "BLE non branché (v0.2) : format prêt (UUID provisoire \
     50455249-4D45-5445-5200-000000000001, charge utile 10 octets), \
     diffusion réelle à brancher avec BluetoothLEAdvertisementPublisher \
     sur un PC Windows réel."
        .to_string()
}
