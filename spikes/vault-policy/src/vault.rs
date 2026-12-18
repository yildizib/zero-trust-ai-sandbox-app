//! A vault that uses secrets on the caller's behalf and never returns them.

use std::collections::HashMap;
use std::fmt;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop};

type HmacSha256 = Hmac<Sha256>;

/// Length in bytes of a signature produced by [`Vault::sign`].
pub const TAG_LEN: usize = 32;

/// Validated secret name: 1 to 64 characters of `a-z`, `0-9`, `_`, `-`.
///
/// Parse, don't validate: every vault function takes this type, never a raw `&str`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SecretId(String);

impl SecretId {
    /// Parses a name coming from outside the core.
    ///
    /// # Errors
    /// Returns [`VaultError::InvalidId`] when the name is empty, too long or has other characters.
    pub fn parse(raw: &str) -> Result<Self, VaultError> {
        let ok = !raw.is_empty()
            && raw.len() <= 64
            && raw
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
        if ok {
            Ok(Self(raw.to_owned()))
        } else {
            Err(VaultError::InvalidId)
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Secret bytes. Zeroed on drop, redacted `Debug`, no `Clone`, no `Display`, no `Serialize`.
#[derive(Zeroize, ZeroizeOnDrop)]
struct Secret(Vec<u8>);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([REDACTED])")
    }
}

/// Errors never contain secret values or secret lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum VaultError {
    InvalidId,
    EmptySecret,
    AlreadyExists,
    UnknownSecret,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidId => "invalid secret id",
            Self::EmptySecret => "empty secret",
            Self::AlreadyExists => "secret already exists",
            Self::UnknownSecret => "unknown secret",
        })
    }
}

impl std::error::Error for VaultError {}

/// In-memory vault. There is deliberately no `get`, no iteration over values and no `Clone`.
#[derive(Default)]
pub struct Vault {
    secrets: HashMap<SecretId, Secret>,
}

impl fmt::Debug for Vault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Count only: not even the names are printed.
        write!(f, "Vault({} secret(s))", self.secrets.len())
    }
}

impl Vault {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores a secret. The input buffer is zeroed after it has been copied in.
    ///
    /// # Errors
    /// [`VaultError::EmptySecret`] for empty input, [`VaultError::AlreadyExists`] if the id is taken.
    pub fn put(&mut self, id: SecretId, mut bytes: Vec<u8>) -> Result<(), VaultError> {
        if bytes.is_empty() {
            return Err(VaultError::EmptySecret);
        }
        if self.secrets.contains_key(&id) {
            bytes.zeroize();
            return Err(VaultError::AlreadyExists);
        }
        self.secrets.insert(id, Secret(bytes));
        Ok(())
    }

    #[must_use]
    pub fn contains(&self, id: &SecretId) -> bool {
        self.secrets.contains_key(id)
    }

    /// Removes a secret; its bytes are zeroed when dropped.
    pub fn remove(&mut self, id: &SecretId) -> bool {
        self.secrets.remove(id).is_some()
    }

    /// HMAC-SHA256 of `message` under the named secret.
    ///
    /// # Errors
    /// [`VaultError::UnknownSecret`] if the id is not stored (fail closed).
    pub fn sign(&self, id: &SecretId, message: &[u8]) -> Result<[u8; TAG_LEN], VaultError> {
        let secret = self.secrets.get(id).ok_or(VaultError::UnknownSecret)?;
        // HMAC accepts keys of any length, so this cannot fail; map to a vault error anyway.
        let mut mac = HmacSha256::new_from_slice(&secret.0).map_err(|_| VaultError::EmptySecret)?;
        mac.update(message);
        Ok(mac.finalize().into_bytes().into())
    }

    /// Constant-time check of a signature.
    ///
    /// # Errors
    /// [`VaultError::UnknownSecret`] if the id is not stored. A wrong tag is `Ok(false)`.
    pub fn verify(&self, id: &SecretId, message: &[u8], tag: &[u8]) -> Result<bool, VaultError> {
        let expected = self.sign(id, message)?;
        Ok(expected.ct_eq(tag).into())
    }

    /// Replaces every stored secret found in `text` with `[REDACTED:<id>]` (the idea of the
    /// output filter). Exact byte matching only; a real filter also needs encoded and
    /// partial forms, which is out of scope for the spike.
    #[must_use]
    pub fn redact(&self, text: &[u8]) -> Vec<u8> {
        let mut out = text.to_vec();
        // Longest first so a secret that contains another one is masked as a whole.
        let mut entries: Vec<(&SecretId, &Secret)> = self.secrets.iter().collect();
        entries.sort_by(|a, b| {
            b.1.0
                .len()
                .cmp(&a.1.0.len())
                .then_with(|| a.0.0.cmp(&b.0.0))
        });
        for (id, secret) in entries {
            out = replace_all(
                &out,
                &secret.0,
                format!("[REDACTED:{}]", id.as_str()).as_bytes(),
            );
        }
        out
    }
}

fn replace_all(haystack: &[u8], needle: &[u8], with: &[u8]) -> Vec<u8> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return haystack.to_vec();
    }
    let mut out = Vec::with_capacity(haystack.len());
    let mut i = 0;
    while i < haystack.len() {
        if haystack[i..].starts_with(needle) {
            out.extend_from_slice(with);
            i += needle.len();
        } else {
            out.push(haystack[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> SecretId {
        SecretId::parse(s).unwrap()
    }

    fn hex(bytes: &[u8]) -> String {
        use std::fmt::Write;
        bytes.iter().fold(String::new(), |mut acc, b| {
            let _ = write!(acc, "{b:02x}");
            acc
        })
    }

    fn vault_with(name: &str, secret: &str) -> Vault {
        let mut v = Vault::new();
        v.put(id(name), secret.as_bytes().to_vec()).unwrap();
        v
    }

    #[test]
    fn ids_are_validated() {
        for bad in ["", "A", "a b", "a/b", "../x", "ü", &"a".repeat(65)] {
            assert_eq!(SecretId::parse(bad), Err(VaultError::InvalidId), "{bad:?}");
        }
        assert!(SecretId::parse("api-key_1").is_ok());
        assert!(SecretId::parse(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn sign_matches_rfc4231_test_case_2() {
        // RFC 4231 test case 2: key "Jefe", data "what do ya want for nothing?"
        let v = vault_with("jefe", "Jefe");
        let tag = v
            .sign(&id("jefe"), b"what do ya want for nothing?")
            .unwrap();
        let expected = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";
        assert_eq!(hex(&tag), expected);
    }

    #[test]
    fn verify_accepts_good_and_rejects_bad_or_short_tags() {
        let v = vault_with("k", "s3cr3t-value");
        let tag = v.sign(&id("k"), b"msg").unwrap();
        assert_eq!(v.verify(&id("k"), b"msg", &tag), Ok(true));
        assert_eq!(v.verify(&id("k"), b"other", &tag), Ok(false));
        assert_eq!(v.verify(&id("k"), b"msg", &tag[..31]), Ok(false));
        assert_eq!(v.verify(&id("k"), b"msg", &[]), Ok(false));
    }

    #[test]
    fn unknown_secret_fails_closed() {
        let v = Vault::new();
        assert_eq!(v.sign(&id("nope"), b"x"), Err(VaultError::UnknownSecret));
        assert_eq!(
            v.verify(&id("nope"), b"x", &[0; 32]),
            Err(VaultError::UnknownSecret)
        );
    }

    #[test]
    fn unknown_id_never_falls_back_to_another_secret() {
        // Found by mutation testing: with an empty vault this case is invisible.
        let v = vault_with("other", "other-secret");
        assert_eq!(v.sign(&id("missing"), b"x"), Err(VaultError::UnknownSecret));
        assert_eq!(
            v.verify(&id("missing"), b"x", &[0; 32]),
            Err(VaultError::UnknownSecret)
        );
    }

    #[test]
    fn put_rejects_empty_and_duplicates_and_keeps_the_first() {
        let mut v = vault_with("k", "first");
        assert_eq!(
            v.put(id("k"), b"second".to_vec()),
            Err(VaultError::AlreadyExists)
        );
        assert_eq!(v.put(id("e"), Vec::new()), Err(VaultError::EmptySecret));
        let first = v.sign(&id("k"), b"m").unwrap();
        let reference = vault_with("k", "first").sign(&id("k"), b"m").unwrap();
        assert_eq!(first, reference);
    }

    #[test]
    fn debug_and_errors_never_show_secret_or_names() {
        let v = vault_with("my-token", "hunter2-super-secret");
        let shown = format!("{v:?}");
        assert_eq!(shown, "Vault(1 secret(s))");
        assert!(!shown.contains("hunter2") && !shown.contains("my-token"));
        let secret = Secret(b"hunter2".to_vec());
        assert_eq!(format!("{secret:?}"), "Secret([REDACTED])");
        for e in [
            VaultError::InvalidId,
            VaultError::EmptySecret,
            VaultError::AlreadyExists,
            VaultError::UnknownSecret,
        ] {
            assert!(!e.to_string().contains("hunter2"));
        }
    }

    #[test]
    fn remove_deletes_and_signing_then_fails() {
        let mut v = vault_with("k", "abc");
        assert!(v.remove(&id("k")));
        assert!(!v.remove(&id("k")));
        assert!(!v.contains(&id("k")));
        assert_eq!(v.sign(&id("k"), b"x"), Err(VaultError::UnknownSecret));
    }

    #[test]
    fn redact_masks_every_occurrence_and_prefers_longer_secrets() {
        let mut v = Vault::new();
        v.put(id("short"), b"abcd".to_vec()).unwrap();
        v.put(id("long"), b"abcd1234".to_vec()).unwrap();
        let out = v.redact(b"x abcd1234 y abcd z");
        assert_eq!(out, b"x [REDACTED:long] y [REDACTED:short] z");
    }

    #[test]
    fn redact_leaves_clean_text_unchanged_and_handles_edge_sizes() {
        let v = vault_with("k", "secretsecret");
        assert_eq!(v.redact(b"nothing here"), b"nothing here");
        assert_eq!(v.redact(b""), b"");
        assert_eq!(v.redact(b"short"), b"short");
        assert_eq!(v.redact(b"secretsecret"), b"[REDACTED:k]");
    }

    #[test]
    fn redact_is_blind_to_encoded_forms() {
        // Known limit, written down as a test so nobody assumes otherwise:
        // exact matching misses a hex-encoded secret. The real filter must handle encodings.
        let v = vault_with("k", "secretsecret");
        let encoded = hex(b"secretsecret");
        assert_eq!(v.redact(encoded.as_bytes()), encoded.as_bytes());
    }
}
