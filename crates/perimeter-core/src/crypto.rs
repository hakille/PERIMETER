//! Primitives cryptographiques de `perimeter-core`.
//!
//! - SHA-256 en streaming ([`Sha256`] + [`sha256`]), zéro dépendance.
//! - HMAC-SHA-256 ([`hmac_sha256`]), conforme RFC 4231.
//! - HKDF-SHA-256 ([`hkdf_extract`], [`hkdf_expand`], [`hkdf_sha256`]), conforme RFC 5869.
//! - Comparaison en temps constant ([`ct_eq`]) utilisant `core::hint::black_box`.
//! - Encodage / décodage hexadécimal strict ([`hex_encode`], [`hex_decode`]).
//! - Types Ed25519 ([`Ed25519PublicKey`], [`Ed25519Signature`], [`Ed25519SecretKey`] non-`Copy`
//!   à zéroïsation sur `Drop` et `Debug` masqué) et vérification stricte (`verify_strict`)
//!   derrière le feature flag `ed25519`.
//! - Rotation de clés ([`KeyRotation`]) et trousseau signé ([`KeyRing`], [`KeyHandoff`]).

use crate::error::{Error, Result};
use std::fmt;

/// Durée de vie maximale de la clé **maîtresse d'appareil** (30 jours,
/// `../../docs/specs/SPEC-V2.md` §4.3). Durcissement 2026-12-14 : cette clé
/// ne quitte jamais l'appareil et n'est **jamais présentée** aux capteurs —
/// ce qui est présenté est une clé de fenêtre éphémère
/// ([`WINDOW_KEY_LIFETIME_SECS`]), détruite à la rotation. Présenter une
/// clé stable 30 jours lisible sans authentification en ferait un
/// identifiant traçable ; c'est interdit par la spec.
pub const ED25519_KEY_LIFETIME_SECS: u64 = 30 * 24 * 3600;
/// Période de grâce de l'ancienne clé maîtresse après rotation (7 jours,
/// vérification locale seulement ; jamais présentée).
pub const ED25519_KEY_GRACE_SECS: u64 = 7 * 24 * 3600;
/// Durée de vie maximale de la clé de fenêtre **présentée** aux capteurs :
/// 15 minutes, alignée sur la rotation des identifiants
/// ([`crate::signal::IDENTIFIER_ROTATION_SECS`]).
pub const WINDOW_KEY_LIFETIME_SECS: u64 = 15 * 60;

/// Indique si la cryptographie Ed25519 réelle est compilée dans cette build.
pub const fn ed25519_available() -> bool {
    cfg!(feature = "ed25519")
}

/// Efface un tampon mémoire en Rust pur sûr (`unsafe_code = "forbid"`),
/// empêchant l'optimiseur de supprimer l'écriture via `core::hint::black_box`.
pub(crate) fn zeroize_bytes(buf: &mut [u8]) {
    buf.fill(0);
    core::hint::black_box(buf);
}

/// Comparaison en temps constant de deux tranches d'octets.
/// Retourne `false` immédiatement si les longueurs diffèrent (les longueurs
/// de MAC/hash sont publiques), puis parcourt tous les octets sans court-circuit.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= core::hint::black_box(x ^ y);
    }
    core::hint::black_box(diff) == 0
}

// ---------------------------------------------------------------------------
// SHA-256 (FIPS 180-4, streaming, zéro dépendance)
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

const H256_INIT: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// Hachage SHA-256 incrémental (streaming) avec zéroïsation du tampon interne sur `Drop`.
#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_len: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        zeroize_bytes(&mut self.buffer);
        self.state.fill(0);
        core::hint::black_box(&self.state);
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: H256_INIT,
            buffer: [0u8; 64],
            buffer_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buffer_len > 0 {
            let take = (64 - self.buffer_len).min(data.len());
            self.buffer[self.buffer_len..self.buffer_len + take].copy_from_slice(&data[..take]);
            self.buffer_len += take;
            data = &data[take..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                Self::compress(&mut self.state, &block);
                self.buffer_len = 0;
            }
        }
        while data.len() >= 64 {
            let block: &[u8; 64] = data[..64].try_into().expect("bloc de 64 octets");
            Self::compress(&mut self.state, block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffer_len = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 56 {
            self.buffer[self.buffer_len..64].fill(0);
            let block = self.buffer;
            Self::compress(&mut self.state, &block);
            self.buffer_len = 0;
        }
        self.buffer[self.buffer_len..56].fill(0);
        self.buffer[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buffer;
        Self::compress(&mut self.state, &block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(h: &mut [u32; 8], chunk: &[u8; 64]) {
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
}

/// SHA-256 d'un message. Vecteur : `sha256(b"")` =
/// `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
pub fn sha256(message: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(message);
    hasher.finalize()
}

/// HMAC-SHA-256 (RFC 2104 / RFC 4231), sans allocation sur le tas.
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
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(message);
    let mut inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_hash);
    let mac = outer.finalize();

    zeroize_bytes(&mut k);
    zeroize_bytes(&mut ipad);
    zeroize_bytes(&mut opad);
    zeroize_bytes(&mut inner_hash);
    mac
}

/// HKDF-Extract (RFC 5869 §2.2) basé sur HMAC-SHA-256.
pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    if salt.is_empty() {
        let zeros = [0u8; 32];
        hmac_sha256(&zeros, ikm)
    } else {
        hmac_sha256(salt, ikm)
    }
}

/// HKDF-Expand (RFC 5869 §2.3) basé sur HMAC-SHA-256.
pub fn hkdf_expand(prk: &[u8; 32], info: &[u8], okm: &mut [u8]) -> Result<()> {
    const MAX_OKM_LEN: usize = 255 * 32;
    if okm.len() > MAX_OKM_LEN {
        return Err(Error::PayloadTooLarge {
            actual: okm.len(),
            max: MAX_OKM_LEN,
        });
    }
    if okm.is_empty() {
        return Ok(());
    }
    let mut prev = [0u8; 32];
    let mut has_prev = false;
    let mut offset = 0usize;
    let mut counter: u8 = 1;
    let mut block_input = Vec::with_capacity(32 + info.len() + 1);
    while offset < okm.len() {
        block_input.clear();
        if has_prev {
            block_input.extend_from_slice(&prev);
        }
        block_input.extend_from_slice(info);
        block_input.push(counter);
        prev = hmac_sha256(prk, &block_input);
        has_prev = true;
        let take = (okm.len() - offset).min(32);
        okm[offset..offset + take].copy_from_slice(&prev[..take]);
        offset += take;
        counter = counter.wrapping_add(1);
    }
    zeroize_bytes(&mut prev);
    zeroize_bytes(&mut block_input);
    Ok(())
}

/// HKDF-SHA-256 complet (Extract + Expand, RFC 5869).
pub fn hkdf_sha256(salt: &[u8], ikm: &[u8], info: &[u8], okm: &mut [u8]) -> Result<()> {
    let mut prk = hkdf_extract(salt, ikm);
    let res = hkdf_expand(&prk, info, okm);
    zeroize_bytes(&mut prk);
    res
}

// ---------------------------------------------------------------------------
// Hexadécimal strict
// ---------------------------------------------------------------------------

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

/// Encode des octets en hexadécimal minuscule.
pub fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX_LOWER[(b >> 4) as usize] as char);
        out.push(HEX_LOWER[(b & 0x0F) as usize] as char);
    }
    out
}

/// Décode strictement une chaîne hexadécimale (accepte minuscules et majuscules,
/// rejette tout caractère hors `[0-9a-fA-F]`, y compris les espaces, ainsi que
/// les longueurs impaires).
pub fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    let bytes = hex.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i])?;
        let lo = hex_nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Some(out)
}

#[inline]
fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Types et opérations Ed25519
// ---------------------------------------------------------------------------

/// Clé publique Ed25519 : 32 octets, format réel et validé.
/// Ne contient aucune identité : une clé tournante (`../../docs/specs/SPEC-V2.md` §4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ed25519PublicKey(pub [u8; 32]);

impl Ed25519PublicKey {
    pub fn from_hex(hex: &str) -> Result<Self> {
        let bytes = hex_decode(hex)
            .ok_or_else(|| Error::InvalidKey("public_key Ed25519 : hex invalide".to_string()))?;
        if bytes.len() != 32 {
            return Err(Error::InvalidKey(format!(
                "public_key Ed25519 : 32 octets attendus, {} reçus",
                bytes.len()
            )));
        }
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        Ok(Ed25519PublicKey(out))
    }

    pub fn to_hex(&self) -> String {
        hex_encode(&self.0)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Signature Ed25519 : 64 octets, format réel et validé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ed25519Signature(pub [u8; 64]);

impl Ed25519Signature {
    pub fn from_hex(hex: &str) -> Result<Self> {
        let bytes = hex_decode(hex)
            .ok_or_else(|| Error::InvalidFlag("signature Ed25519 : hex invalide".to_string()))?;
        if bytes.len() != 64 {
            return Err(Error::InvalidFlag(format!(
                "signature Ed25519 : 64 octets attendus, {} reçus",
                bytes.len()
            )));
        }
        let mut out = [0u8; 64];
        out.copy_from_slice(&bytes);
        Ok(Ed25519Signature(out))
    }

    pub fn to_hex(&self) -> String {
        hex_encode(&self.0)
    }

    pub fn as_bytes(&self) -> &[u8; 64] {
        &self.0
    }
}

/// Clé secrète Ed25519 : 32 octets (graine).
///
/// Durcissement v0.6 :
/// - Non-`Copy` pour éviter les copies implicites de matériel secret.
/// - `Debug` masqué (`Ed25519SecretKey([REDACTED])`) pour éviter toute fuite dans les logs.
/// - Effacement mémoire (`Drop`) par écrasement sûr + `core::hint::black_box`.
/// - Comparaison `PartialEq` en temps constant.
#[derive(Clone)]
pub struct Ed25519SecretKey {
    bytes: [u8; 32],
}

impl fmt::Debug for Ed25519SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ed25519SecretKey([REDACTED])")
    }
}

impl PartialEq for Ed25519SecretKey {
    fn eq(&self, other: &Self) -> bool {
        ct_eq(&self.bytes, &other.bytes)
    }
}

impl Eq for Ed25519SecretKey {}

impl Drop for Ed25519SecretKey {
    fn drop(&mut self) {
        zeroize_bytes(&mut self.bytes);
    }
}

impl Ed25519SecretKey {
    /// Construit la clé secrète depuis 32 octets (graine).
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Construit la clé secrète depuis 64 caractères hexadécimaux stricts.
    pub fn from_hex(hex: &str) -> Result<Self> {
        let mut decoded = hex_decode(hex)
            .ok_or_else(|| Error::InvalidKey("clé secrète Ed25519 : hex invalide".to_string()))?;
        if decoded.len() != 32 {
            let len = decoded.len();
            zeroize_bytes(&mut decoded);
            return Err(Error::InvalidKey(format!(
                "clé secrète Ed25519 : 32 octets attendus, {len} reçus"
            )));
        }
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&decoded);
        zeroize_bytes(&mut decoded);
        Ok(Self { bytes })
    }

    /// Accès en lecture seule aux 32 octets de la graine.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Copie explicite des 32 octets de la graine (compatibilité v0.5).
    pub fn to_bytes(&self) -> [u8; 32] {
        self.bytes
    }

    /// Clé publique dérivée de cette clé secrète.
    /// Sans le feature `ed25519`, refuse explicitement.
    pub fn public_key(&self) -> Result<Ed25519PublicKey> {
        #[cfg(feature = "ed25519")]
        {
            let signing = ed25519_dalek::SigningKey::from_bytes(&self.bytes);
            Ok(Ed25519PublicKey(signing.verifying_key().to_bytes()))
        }
        #[cfg(not(feature = "ed25519"))]
        {
            Err(Error::Ed25519NotAvailable)
        }
    }
}

/// Signe un message arbitraire en Ed25519 (`ed25519-dalek` 2.x avec `--features ed25519`).
pub fn sign_ed25519_bytes(message: &[u8], secret: &Ed25519SecretKey) -> Result<Ed25519Signature> {
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::Signer;
        let signing = ed25519_dalek::SigningKey::from_bytes(secret.as_bytes());
        Ok(Ed25519Signature(signing.sign(message).to_bytes()))
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (message, secret);
        Err(Error::Ed25519NotAvailable)
    }
}

/// Vérifie une signature Ed25519 de manière **stricte** (`verify_strict`) pour rejeter
/// les signatures malléables et les points d'ordre faible.
pub fn verify_ed25519_bytes(
    message: &[u8],
    public_key: &Ed25519PublicKey,
    signature: &Ed25519Signature,
) -> Result<bool> {
    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::{Signature, VerifyingKey};
        let verifying = VerifyingKey::from_bytes(&public_key.0)
            .map_err(|_| Error::InvalidKey("public_key Ed25519 invalide".to_string()))?;
        let sig = Signature::from_bytes(&signature.0);
        Ok(verifying.verify_strict(message, &sig).is_ok())
    }
    #[cfg(not(feature = "ed25519"))]
    {
        let _ = (message, public_key, signature);
        Err(Error::Ed25519NotAvailable)
    }
}

// ---------------------------------------------------------------------------
// Rotation de clés & KeyRing avec passation signée (SPEC-V2 §4.3)
// ---------------------------------------------------------------------------

/// Rotation des clés Ed25519 (`../../docs/specs/SPEC-V2.md` §4.3) : une clé vit
/// 30 jours maximum ; l'ancienne est conservée 7 jours pour vérification seulement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRotation {
    /// Horodatage Unix (secondes) de création de la clé courante.
    pub created_at: u64,
}

impl KeyRotation {
    pub fn new(created_at: u64) -> Self {
        KeyRotation { created_at }
    }

    /// `true` si la clé doit être tournée (30 jours écoulés depuis `created_at`).
    pub fn needs_rotation(&self, now_unix: u64) -> bool {
        now_unix >= self.created_at && (now_unix - self.created_at) >= ED25519_KEY_LIFETIME_SECS
    }

    /// `true` si l'ancienne clé peut encore servir à vérifier (fenêtre `[rotated_at, rotated_at + 7j]`).
    /// Retourne `false` si `now_unix < rotated_at` ou après 7 jours.
    pub fn old_key_still_verifiable(&self, rotated_at: u64, now_unix: u64) -> bool {
        now_unix >= rotated_at && (now_unix - rotated_at) <= ED25519_KEY_GRACE_SECS
    }
}

/// Preuve de continuité signée lors d'une rotation de clé Ed25519 :
/// l'ancienne clé signe `PERIMETER-2-ROTATE|<new_pubkey_hex>|<rotated_at>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyHandoff {
    pub old_public_key: Ed25519PublicKey,
    pub new_public_key: Ed25519PublicKey,
    pub rotated_at: u64,
    pub signature: Ed25519Signature,
}

impl KeyHandoff {
    /// Chaîne canonique de passation de clé signée par l'ancienne clé.
    pub fn canonical_string(new_public_key: &Ed25519PublicKey, rotated_at: u64) -> String {
        format!(
            "PERIMETER-2-ROTATE|{}|{rotated_at}",
            new_public_key.to_hex()
        )
    }

    /// Crée un certificat de passation signé par `old_secret`.
    pub fn create_signed(
        old_secret: &Ed25519SecretKey,
        new_public_key: Ed25519PublicKey,
        rotated_at: u64,
    ) -> Result<Self> {
        let old_public_key = old_secret.public_key()?;
        let msg = Self::canonical_string(&new_public_key, rotated_at);
        let signature = sign_ed25519_bytes(msg.as_bytes(), old_secret)?;
        Ok(Self {
            old_public_key,
            new_public_key,
            rotated_at,
            signature,
        })
    }

    /// Vérifie la signature Ed25519 stricte de la passation avec `old_public_key`.
    pub fn verify(&self) -> Result<bool> {
        let msg = Self::canonical_string(&self.new_public_key, self.rotated_at);
        verify_ed25519_bytes(msg.as_bytes(), &self.old_public_key, &self.signature)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreviousKey {
    public_key: Ed25519PublicKey,
    rotated_at: u64,
    handoff: Option<KeyHandoff>,
}

/// Trousseau de clés publiques Ed25519 (au plus 2 clés actives : courante + précédente
/// pendant 7 jours de grâce après rotation, conformément à `SPEC-V2.md` §4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRing {
    current: Ed25519PublicKey,
    created_at: u64,
    previous: Option<PreviousKey>,
}

impl KeyRing {
    pub fn new(initial_public_key: Ed25519PublicKey, created_at: u64) -> Self {
        Self {
            current: initial_public_key,
            created_at,
            previous: None,
        }
    }

    pub fn current_key(&self) -> &Ed25519PublicKey {
        &self.current
    }

    pub fn created_at(&self) -> u64 {
        self.created_at
    }

    pub fn needs_rotation(&self, now_unix: u64) -> bool {
        KeyRotation::new(self.created_at).needs_rotation(now_unix)
    }

    /// Effectue une rotation vers `new_public_key` à `rotated_at`.
    /// Si une preuve de passation [`KeyHandoff`] est fournie, elle est vérifiée
    /// cryptographiquement (liaison ancienne clé -> nouvelle clé).
    pub fn rotate(
        &mut self,
        new_public_key: Ed25519PublicKey,
        rotated_at: u64,
        handoff: Option<KeyHandoff>,
    ) -> Result<()> {
        if rotated_at < self.created_at {
            return Err(Error::TimestampOutOfRange(rotated_at));
        }
        if new_public_key == self.current {
            return Err(Error::InvalidKey(
                "la nouvelle clé doit différer de la clé courante".to_string(),
            ));
        }
        if let Some(ref h) = handoff {
            if h.old_public_key != self.current
                || h.new_public_key != new_public_key
                || h.rotated_at != rotated_at
            {
                return Err(Error::BadSignature);
            }
            if !h.verify()? {
                return Err(Error::BadSignature);
            }
        }
        let old = self.current;
        self.previous = Some(PreviousKey {
            public_key: old,
            rotated_at,
            handoff,
        });
        self.current = new_public_key;
        self.created_at = rotated_at;
        Ok(())
    }

    /// Tourne la clé et produit automatiquement la passation signée [`KeyHandoff`].
    pub fn rotate_with_secret(
        &mut self,
        old_secret: &Ed25519SecretKey,
        new_public_key: Ed25519PublicKey,
        rotated_at: u64,
    ) -> Result<KeyHandoff> {
        let old_pk = old_secret.public_key()?;
        if old_pk != self.current {
            return Err(Error::InvalidKey(
                "old_secret ne correspond pas à la clé courante du trousseau".to_string(),
            ));
        }
        let handoff = KeyHandoff::create_signed(old_secret, new_public_key, rotated_at)?;
        self.rotate(new_public_key, rotated_at, Some(handoff.clone()))?;
        Ok(handoff)
    }

    /// Retourne les clés acceptées pour vérification à `now_unix` (1 ou 2 clés).
    pub fn active_keys(&self, now_unix: u64) -> Vec<Ed25519PublicKey> {
        let mut keys = Vec::with_capacity(2);
        if now_unix >= self.created_at {
            keys.push(self.current);
        }
        if let Some(ref prev) = self.previous {
            let rot = KeyRotation::new(self.created_at);
            if rot.old_key_still_verifiable(prev.rotated_at, now_unix) {
                keys.push(prev.public_key);
            }
        }
        keys
    }

    /// `true` si `key` est acceptée pour vérification à `now_unix`.
    pub fn is_key_accepted(&self, key: &Ed25519PublicKey, now_unix: u64) -> bool {
        self.active_keys(now_unix).contains(key)
    }

    /// Efface l'ancienne clé une fois la période de grâce de 7 jours écoulée.
    pub fn prune_expired(&mut self, now_unix: u64) {
        if let Some(ref prev) = self.previous {
            let rot = KeyRotation::new(self.created_at);
            if now_unix > prev.rotated_at
                && !rot.old_key_still_verifiable(prev.rotated_at, now_unix)
            {
                self.previous = None;
            }
        }
    }

    pub fn previous_handoff(&self) -> Option<&KeyHandoff> {
        self.previous.as_ref().and_then(|p| p.handoff.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_empty_and_abc_and_streaming() {
        assert_eq!(
            hex_encode(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex_encode(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Streaming chunked equals one-shot on > 64 bytes
        let payload = b"The quick brown fox jumps over the lazy dog. PERIMETER-2 streaming SHA-256 verification!";
        let mut h = Sha256::new();
        for chunk in payload.chunks(7) {
            h.update(chunk);
        }
        assert_eq!(h.finalize(), sha256(payload));
    }

    #[test]
    fn hmac_sha256_matches_rfc4231_vectors() {
        // RFC 4231 Test Case 1
        let mac1 = hmac_sha256(&[0x0bu8; 20], b"Hi There");
        assert_eq!(
            hex_encode(&mac1),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        // RFC 4231 Test Case 2
        let mac2 = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex_encode(&mac2),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn hkdf_sha256_matches_rfc5869_case1() {
        let ikm = hex_decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap();
        let salt = hex_decode("000102030405060708090a0b0c").unwrap();
        let info = hex_decode("f0f1f2f3f4f5f6f7f8f9").unwrap();
        let mut okm = [0u8; 42];
        hkdf_sha256(&salt, &ikm, &info, &mut okm).unwrap();
        assert_eq!(
            hex_encode(&okm),
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        );
    }

    #[test]
    fn secret_key_debug_is_redacted_and_from_hex_validates() {
        let sk = Ed25519SecretKey::from_bytes([0x42; 32]);
        assert_eq!(format!("{sk:?}"), "Ed25519SecretKey([REDACTED])");
        let sk2 = Ed25519SecretKey::from_hex(&"42".repeat(32)).unwrap();
        assert_eq!(sk, sk2);
        assert!(Ed25519SecretKey::from_hex("42 ").is_err());
        assert!(Ed25519SecretKey::from_hex(&"42".repeat(31)).is_err());
    }

    #[test]
    fn key_rotation_rejects_time_before_rotated_at() {
        let now = 1_798_761_600;
        let k = KeyRotation::new(now);
        assert!(!k.needs_rotation(now + 29 * 24 * 3600));
        assert!(k.needs_rotation(now + 30 * 24 * 3600));
        assert!(k.old_key_still_verifiable(now, now));
        assert!(k.old_key_still_verifiable(now, now + 7 * 24 * 3600));
        assert!(!k.old_key_still_verifiable(now, now + 7 * 24 * 3600 + 1));
        // Bug fix: now < rotated_at must be false!
        assert!(!k.old_key_still_verifiable(now + 100, now));
    }

    #[test]
    fn hex_decode_is_strict() {
        assert_eq!(hex_decode("0aFF"), Some(vec![0x0a, 0xff]));
        assert_eq!(hex_decode(" 0a"), None);
        assert_eq!(hex_decode("0a "), None);
        assert_eq!(hex_decode("0"), None);
        assert_eq!(hex_decode("zz"), None);
    }

    #[test]
    fn ed25519_format_validation_accepts_good_lengths_and_rejects_bad() {
        let key = Ed25519PublicKey::from_hex(&"aa".repeat(32)).expect("clé 32 octets");
        assert_eq!(key.to_hex(), "aa".repeat(32));
        assert!(Ed25519PublicKey::from_hex(&"aa".repeat(31)).is_err());
        assert!(Ed25519PublicKey::from_hex("zz").is_err());
        let sig = Ed25519Signature::from_hex(&"bb".repeat(64)).expect("sig 64 octets");
        assert_eq!(sig.to_hex(), "bb".repeat(64));
        assert!(Ed25519Signature::from_hex(&"bb".repeat(63)).is_err());
    }
}
