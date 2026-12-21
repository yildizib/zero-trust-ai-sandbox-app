//! The few cryptographic operations the vault needs, on top of the libraries of ADR 0005.

use argon2::{Algorithm, Argon2, ParamsBuilder, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::error::VaultError;

pub(crate) const KEY_LEN: usize = 32;
pub(crate) const NONCE_LEN: usize = 24;
pub(crate) const TAG_LEN: usize = 32;

/// A 256-bit key. It has no `Debug`, `Clone` or `Display` and is wiped when dropped.
pub(crate) struct Key([u8; KEY_LEN]);

impl Key {
    pub(crate) fn random() -> Result<Self, VaultError> {
        Ok(Self(random()?))
    }

    pub(crate) fn from_slice(bytes: &[u8]) -> Option<Self> {
        Some(Self(bytes.try_into().ok()?))
    }

    pub(crate) fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

impl Zeroize for Key {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Key {}

/// The bytes of a stored secret. It has no `Debug`, `Display` or `Clone` and is wiped when dropped.
pub(crate) struct SecretBytes(Zeroizing<Vec<u8>>);

impl SecretBytes {
    pub(crate) fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl ZeroizeOnDrop for SecretBytes {}

/// How hard it is to guess a password: Argon2id memory in KiB, passes and lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub passes: u32,
    pub lanes: u32,
}

impl KdfParams {
    /// What a new vault uses.
    pub const DEFAULT: Self = Self {
        memory_kib: 64 * 1024,
        passes: 3,
        lanes: 4,
    };

    /// Limits for a file we did not write ourselves: no cost so high that opening it hangs the app.
    pub(crate) fn is_sane(self) -> bool {
        (8..=1024 * 1024).contains(&self.memory_kib)
            && (1..=16).contains(&self.passes)
            && (1..=16).contains(&self.lanes)
            && self.memory_kib >= 8 * self.lanes
    }
}

pub(crate) fn random<const N: usize>() -> Result<[u8; N], VaultError> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|_| VaultError::NoRandomness)?;
    Ok(bytes)
}

/// Encrypts and authenticates `plaintext`; `context` is not stored but must be given again to open it.
/// The result is the 24-byte nonce followed by the ciphertext and its tag.
pub(crate) fn seal(key: &Key, context: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, VaultError> {
    let nonce: [u8; NONCE_LEN] = random()?;
    let cipher = XChaCha20Poly1305::new(&key.0.into());
    let sealed = cipher
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: plaintext,
                aad: context,
            },
        )
        .map_err(|_| VaultError::TooLarge)?;
    let mut blob = nonce.to_vec();
    blob.extend_from_slice(&sealed);
    Ok(blob)
}

/// The reverse of `seal`. Any change to the blob or the context gives `None`.
pub(crate) fn open(key: &Key, context: &[u8], blob: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let (nonce, sealed) = blob.split_first_chunk::<NONCE_LEN>()?;
    let cipher = XChaCha20Poly1305::new(&key.0.into());
    cipher
        .decrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: sealed,
                aad: context,
            },
        )
        .ok()
        .map(Zeroizing::new)
}

/// The key a password gives with the salt; slow on purpose.
pub(crate) fn password_key(
    password: &[u8],
    salt: &[u8],
    params: KdfParams,
) -> Result<Key, VaultError> {
    if !params.is_sane() {
        return Err(VaultError::Damaged);
    }
    let mut builder = ParamsBuilder::new();
    builder
        .m_cost(params.memory_kib)
        .t_cost(params.passes)
        .p_cost(params.lanes)
        .output_len(KEY_LEN);
    let built = builder.build().map_err(|_| VaultError::Damaged)?;
    let mut key = Key([0u8; KEY_LEN]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, built)
        .hash_password_into(password, salt, &mut key.0)
        .map_err(|_| VaultError::Damaged)?;
    Ok(key)
}

/// A key for one purpose, taken from the master key.
pub(crate) fn subkey(master: &Key, purpose: &[u8]) -> Key {
    let mut key = Key([0u8; KEY_LEN]);
    // 32 bytes is far below the limit of HKDF-SHA-256, so this cannot fail.
    let _ = Hkdf::<Sha256>::new(None, &master.0).expand(purpose, &mut key.0);
    key
}

pub(crate) fn tag(key: &Key, data: &[u8]) -> Result<[u8; TAG_LEN], VaultError> {
    let mut mac = hmac(key)?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().into())
}

/// Whether `expected` is the tag of `data`; the comparison takes the same time whatever differs.
pub(crate) fn tag_matches(key: &Key, data: &[u8], expected: &[u8]) -> bool {
    hmac(key).is_ok_and(|mut mac| {
        mac.update(data);
        mac.verify_slice(expected).is_ok()
    })
}

fn hmac(key: &Key) -> Result<Hmac<Sha256>, VaultError> {
    Hmac::<Sha256>::new_from_slice(&key.0).map_err(|_| VaultError::Damaged)
}

pub(crate) fn digest(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

/// HMAC-SHA-256 with a secret of any length as the key.
pub(crate) fn hmac_with(secret: &[u8], data: &[u8]) -> Result<[u8; TAG_LEN], VaultError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).map_err(|_| VaultError::Damaged)?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().into())
}

/// An Ed25519 signature of `message` with the 32-byte seed `seed`; `None` when the seed has another length.
pub(crate) fn sign_ed25519(seed: &[u8], message: &[u8]) -> Option<[u8; 64]> {
    use ed25519_dalek::{Signer as _, SigningKey};
    let seed: [u8; 32] = seed.try_into().ok()?;
    let signing = SigningKey::from_bytes(&seed);
    Some(signing.sign(message).to_bytes())
}
