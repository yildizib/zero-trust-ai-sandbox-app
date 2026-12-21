//! The vault file: one file that holds every secret, opened with a password.
//!
//! ```text
//! header   magic | version | vault ID | Argon2id settings | key slots   (all of it covered by the header tag)
//! tag      HMAC-SHA-256 of the header, with a key taken from the master key
//! manifest sealed list of the record IDs, in order, and a digest of each sealed record
//! records  ID | sealed (name, type, scope, value)
//! ```
//!
//! The master key is random. Each key slot holds it sealed under one way of opening the vault; today
//! the password slot and the recovery slot exist. Changing the password or the recovery key rewrites the header and nothing else.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use types::ProjectId;
use zeroize::Zeroizing;

use crate::codec::{Reader, Writer};
use crate::crypto::{self, KdfParams, Key, NONCE_LEN, SecretBytes, TAG_LEN};
use crate::error::VaultError;
use crate::recovery::RecoveryKey;
use ports_vault::{KeyProtector, ProtectedKey};

const MAGIC: &[u8; 8] = b"ZTVAULT\0";
const VERSION: u16 = 1;
const ID_LEN: usize = 16;
const SALT_LEN: usize = 16;
const PASSWORD_SLOT: u8 = 1;
const RECOVERY_SLOT: u8 = 2;
const PROTECTOR_SLOT: u8 = 3;
const MAX_NAME: usize = 256;
const MAX_SCOPE: usize = 1024;
const MAX_VALUE: usize = 1024 * 1024;

const SLOT_CONTEXT: &[u8] = b"ztvault/slot/v1";
const RECORD_CONTEXT: &[u8] = b"ztvault/record/v1";
const MANIFEST_CONTEXT: &[u8] = b"ztvault/manifest/v1";
const HEADER_PURPOSE: &[u8] = b"ztvault/header-tag/v1";
const BODY_PURPOSE: &[u8] = b"ztvault/body/v1";

/// What a secret is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    SshKey,
    OAuth,
    ApiKey,
    Password,
    SigningKey,
    Decoy,
}

impl SecretKind {
    fn code(self) -> u8 {
        match self {
            Self::SshKey => 1,
            Self::OAuth => 2,
            Self::ApiKey => 3,
            Self::Password => 4,
            Self::SigningKey => 5,
            Self::Decoy => 6,
        }
    }

    fn from_code(code: u8) -> Result<Self, VaultError> {
        Ok(match code {
            1 => Self::SshKey,
            2 => Self::OAuth,
            3 => Self::ApiKey,
            4 => Self::Password,
            5 => Self::SigningKey,
            6 => Self::Decoy,
            _ => return Err(VaultError::Damaged),
        })
    }
}

/// The ID of a secret. It is random and says nothing about the secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SecretId([u8; ID_LEN]);

impl SecretId {
    #[cfg(test)]
    pub(crate) fn from_bytes(bytes: [u8; ID_LEN]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; ID_LEN] {
        &self.0
    }
}

/// What the vault tells about a secret without its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: SecretId,
    pub name: String,
    pub kind: SecretKind,
    pub project: ProjectId,
    pub scope: String,
}

/// One sealed record as it lies in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    id: [u8; ID_LEN],
    sealed: Vec<u8>,
}

impl Record {
    /// What the manifest keeps of the record, so that a changed or moved record is noticed.
    fn digest(&self) -> [u8; 32] {
        crypto::digest(&[&self.id, &self.sealed])
    }
}

/// One way of opening the vault: the master key sealed under a key made from a password.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PasswordSlot {
    salt: [u8; SALT_LEN],
    sealed_master: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RecoverySlot {
    sealed_master: Vec<u8>,
}

/// The slot of a key protector: the master key sealed under a random slot key, and that slot key wrapped by the
/// hardware.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProtectorSlot {
    protector: String,
    wrapped_key: Vec<u8>,
    sealed_master: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Header {
    vault_id: [u8; ID_LEN],
    kdf: KdfParams,
    password_slot: PasswordSlot,
    recovery_slot: Option<RecoverySlot>,
    protector_slot: Option<ProtectorSlot>,
}

impl Header {
    /// The fields every slot is bound to, so that a slot cannot be moved to another vault or setting.
    fn slot_context(&self, slot_type: u8, salt: &[u8]) -> Vec<u8> {
        let mut context = SLOT_CONTEXT.to_vec();
        context.extend_from_slice(MAGIC);
        context.extend_from_slice(&VERSION.to_be_bytes());
        context.extend_from_slice(&self.vault_id);
        context.extend_from_slice(&self.kdf.memory_kib.to_be_bytes());
        context.extend_from_slice(&self.kdf.passes.to_be_bytes());
        context.extend_from_slice(&self.kdf.lanes.to_be_bytes());
        context.push(slot_type);
        context.extend_from_slice(salt);
        context
    }

    fn encode(&self) -> Result<Vec<u8>, VaultError> {
        let mut writer = Writer::default();
        writer
            .fixed(MAGIC)
            .u16(VERSION)
            .fixed(&self.vault_id)
            .u32(self.kdf.memory_kib)
            .u32(self.kdf.passes)
            .u32(self.kdf.lanes)
            .u16(
                1 + u16::from(self.recovery_slot.is_some())
                    + u16::from(self.protector_slot.is_some()),
            ) // number of key slots
            .u8(PASSWORD_SLOT)
            .fixed(&self.password_slot.salt);
        writer.blob(&self.password_slot.sealed_master)?;
        if let Some(slot) = &self.recovery_slot {
            writer.u8(RECOVERY_SLOT);
            writer.blob(&slot.sealed_master)?;
        }
        if let Some(slot) = &self.protector_slot {
            writer.u8(PROTECTOR_SLOT);
            writer.blob(slot.protector.as_bytes())?;
            writer.blob(&slot.wrapped_key)?;
            writer.blob(&slot.sealed_master)?;
        }
        Ok(writer.finish())
    }
}

/// A file split into its parts, before anything is decrypted.
struct Parsed {
    header: Header,
    header_bytes: Vec<u8>,
    header_tag: [u8; TAG_LEN],
    manifest: Vec<u8>,
    records: Vec<Record>,
}

fn parse(bytes: &[u8]) -> Result<Parsed, VaultError> {
    let mut reader = Reader::new(bytes);
    if reader
        .fixed(MAGIC.len())
        .map_err(|_| VaultError::NotAVault)?
        != MAGIC
    {
        return Err(VaultError::NotAVault);
    }
    let version = reader.u16()?;
    if version != VERSION {
        return Err(VaultError::UnsupportedVersion(version));
    }
    let vault_id = reader.array()?;
    let kdf = KdfParams {
        memory_kib: reader.u32()?,
        passes: reader.u32()?,
        lanes: reader.u32()?,
    };
    let slots = reader.u16()?;
    if !(1..=3).contains(&slots) || reader.u8()? != PASSWORD_SLOT {
        return Err(VaultError::Damaged);
    }
    let salt = reader.array()?;
    let sealed_master = reader.blob()?.to_vec();
    // the other slots follow in the order of their types, each at most once
    let mut recovery_slot = None;
    let mut protector_slot = None;
    let mut last_type = PASSWORD_SLOT;
    for _ in 1..slots {
        let slot_type = reader.u8()?;
        if slot_type <= last_type {
            return Err(VaultError::Damaged);
        }
        last_type = slot_type;
        match slot_type {
            RECOVERY_SLOT => {
                recovery_slot = Some(RecoverySlot {
                    sealed_master: reader.blob()?.to_vec(),
                });
            }
            PROTECTOR_SLOT => {
                let protector =
                    String::from_utf8(reader.blob()?.to_vec()).map_err(|_| VaultError::Damaged)?;
                protector_slot = Some(ProtectorSlot {
                    protector,
                    wrapped_key: reader.blob()?.to_vec(),
                    sealed_master: reader.blob()?.to_vec(),
                });
            }
            _ => return Err(VaultError::Damaged),
        }
    }
    let header_bytes = bytes[..reader.position()].to_vec();
    let header_tag = reader.array()?;
    let manifest = reader.blob()?.to_vec();
    let count = reader.u32()?;
    let mut records = Vec::new();
    for _ in 0..count {
        let id = reader.array()?;
        let sealed = reader.blob()?.to_vec();
        records.push(Record { id, sealed });
    }
    if !reader.is_done() {
        return Err(VaultError::Damaged);
    }
    Ok(Parsed {
        header: Header {
            vault_id,
            kdf,
            password_slot: PasswordSlot {
                salt,
                sealed_master,
            },
            recovery_slot,
            protector_slot,
        },
        header_bytes,
        header_tag,
        manifest,
        records,
    })
}

impl std::fmt::Debug for Vault {
    /// Shows a placeholder: no key, name or value is printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vault")
            .field("secrets", &self.records.len())
            .field("keys", &"[redacted]")
            .finish()
    }
}

/// An open vault. The master key stays in memory until the value is dropped.
#[cfg(test)]
pub(crate) struct SlotsForTest {
    pub(crate) password: Vec<u8>,
    pub(crate) recovery: Option<Vec<u8>>,
    pub(crate) protector: bool,
}

/// Whether hardware protects the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HardwareProtection {
    /// No hardware key slot exists. Only the strength of the password protects a stolen data folder.
    None,
    /// A slot of this protector exists.
    Protected(String),
}

impl HardwareProtection {
    /// A line for the user. It claims protection only when a slot of a protector exists.
    pub fn describe(&self) -> String {
        match self {
            Self::None => {
                "Not protected by hardware: the password alone protects the vault.".to_owned()
            }
            Self::Protected(name) => format!("Protected by the hardware key {name}."),
        }
    }
}

/// A vault that is closed. It holds no key and no record, only the place of its file.
pub struct LockedVault {
    path: PathBuf,
}

impl LockedVault {
    #[cfg(test)]
    pub(crate) fn at(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }

    /// Opens the vault again with the password.
    pub fn unlock(self, password: &[u8]) -> Result<Vault, VaultError> {
        Vault::open(&self.path, password)
    }

    /// Opens the vault again with the recovery key.
    pub fn unlock_with_recovery_key(self, key: &RecoveryKey) -> Result<Vault, VaultError> {
        Vault::open_with_recovery_key(&self.path, key)
    }
}

pub struct Vault {
    path: PathBuf,
    header: Header,
    master: Key,
    manifest: Vec<u8>,
    records: Vec<Record>,
}

impl Vault {
    /// Makes a new vault file. It fails if there is already a file.
    pub fn create(path: &Path, password: &[u8]) -> Result<Self, VaultError> {
        Self::create_with(path, password, KdfParams::DEFAULT)
    }

    pub(crate) fn create_with(
        path: &Path,
        password: &[u8],
        kdf: KdfParams,
    ) -> Result<Self, VaultError> {
        if path.exists() {
            return Err(VaultError::AlreadyExists);
        }
        let master = Key::random()?;
        let mut header = Header {
            vault_id: crypto::random()?,
            kdf,
            password_slot: PasswordSlot {
                salt: [0; SALT_LEN],
                sealed_master: Vec::new(),
            },
            recovery_slot: None,
            protector_slot: None,
        };
        header.password_slot = seal_password_slot(&header, &master, password)?;
        let mut vault = Self {
            path: path.to_path_buf(),
            header,
            master,
            manifest: Vec::new(),
            records: Vec::new(),
        };
        vault.reseal_manifest()?;
        vault.save()?;
        Ok(vault)
    }

    /// Locks the vault: the master key and every record are dropped, and wiped, here. What is left knows only
    /// the place of the file.
    pub fn lock(self) -> LockedVault {
        LockedVault { path: self.path }
    }

    /// Opens a vault. Every byte of the file is checked here: the header, the list of records and each record.
    pub fn open(path: &Path, password: &[u8]) -> Result<Self, VaultError> {
        Self::open_with(path, &Unlock::Password(password))
    }

    /// Opens the vault with the recovery key alone, for a forgotten password.
    pub fn open_with_recovery_key(path: &Path, key: &RecoveryKey) -> Result<Self, VaultError> {
        Self::open_with(path, &Unlock::Recovery(key))
    }

    #[cfg(test)]
    pub(crate) fn slots_for_test(&self) -> SlotsForTest {
        SlotsForTest {
            password: [
                self.header.password_slot.salt.as_slice(),
                &self.header.password_slot.sealed_master,
            ]
            .concat(),
            recovery: self
                .header
                .recovery_slot
                .as_ref()
                .map(|slot| slot.sealed_master.clone()),
            protector: self.header.protector_slot.is_some(),
        }
    }

    /// Opens the vault with a key protector alone: the hardware, and the person at it.
    pub fn open_with_protector(
        path: &Path,
        protector: &dyn KeyProtector,
    ) -> Result<Self, VaultError> {
        Self::open_with(path, &Unlock::Protector(protector))
    }

    /// What protects this vault beyond the password and the recovery key. It says `None` unless a protector
    /// slot is really there.
    pub fn hardware_protection(&self) -> HardwareProtection {
        match &self.header.protector_slot {
            Some(slot) => HardwareProtection::Protected(slot.protector.clone()),
            None => HardwareProtection::None,
        }
    }

    /// Adds the protector as the third key slot, replacing an earlier one. The password slot and the recovery
    /// slot are not touched.
    pub fn add_protector(&mut self, protector: &dyn KeyProtector) -> Result<(), VaultError> {
        let slot_key = Key::random()?;
        let wrapped_key = protector
            .wrap(&ProtectedKey::new(*slot_key.as_bytes()))
            .map_err(|_| VaultError::ProtectorRefused)?;
        let context = self
            .header
            .slot_context(PROTECTOR_SLOT, protector.id().as_bytes());
        let sealed_master = crypto::seal(&slot_key, &context, self.master.as_bytes())?;
        let before = self.header.protector_slot.replace(ProtectorSlot {
            protector: protector.id().to_owned(),
            wrapped_key,
            sealed_master,
        });
        if let Err(error) = self.save() {
            self.header.protector_slot = before;
            return Err(error);
        }
        Ok(())
    }

    /// Takes the protector slot away. The password slot and the recovery slot are not touched.
    pub fn remove_protector(&mut self) -> Result<(), VaultError> {
        let before = self.header.protector_slot.take();
        if let Err(error) = self.save() {
            self.header.protector_slot = before;
            return Err(error);
        }
        Ok(())
    }

    fn open_with(path: &Path, unlock: &Unlock<'_>) -> Result<Self, VaultError> {
        let parsed = parse(&fs::read(path)?)?;
        if !parsed.header.kdf.is_sane() {
            return Err(VaultError::Damaged);
        }
        let opened = match unlock {
            Unlock::Password(password) => {
                let slot = &parsed.header.password_slot;
                let wrapping = crypto::password_key(password, &slot.salt, parsed.header.kdf)?;
                let context = parsed.header.slot_context(PASSWORD_SLOT, &slot.salt);
                crypto::open(&wrapping, &context, &slot.sealed_master)
            }
            Unlock::Recovery(key) => {
                let slot = parsed
                    .header
                    .recovery_slot
                    .as_ref()
                    .ok_or(VaultError::CannotUnlock)?;
                let context = parsed.header.slot_context(RECOVERY_SLOT, &[]);
                crypto::open(&key.slot_key(), &context, &slot.sealed_master)
            }
            Unlock::Protector(protector) => {
                let slot = parsed
                    .header
                    .protector_slot
                    .as_ref()
                    .filter(|slot| slot.protector == protector.id())
                    .ok_or(VaultError::CannotUnlock)?;
                let slot_key = protector
                    .unwrap(&slot.wrapped_key)
                    .map_err(|_| VaultError::ProtectorRefused)?;
                let slot_key = key_from(slot_key.as_bytes())?;
                let context = parsed
                    .header
                    .slot_context(PROTECTOR_SLOT, slot.protector.as_bytes());
                crypto::open(&slot_key, &context, &slot.sealed_master)
            }
        };
        let master_bytes = opened.ok_or(VaultError::CannotUnlock)?;
        let master = key_from(&master_bytes)?;
        let tag_key = crypto::subkey(&master, HEADER_PURPOSE);
        if !crypto::tag_matches(&tag_key, &parsed.header_bytes, &parsed.header_tag) {
            return Err(VaultError::Damaged);
        }
        let vault = Self {
            path: path.to_path_buf(),
            header: parsed.header,
            master,
            manifest: parsed.manifest,
            records: parsed.records,
        };
        vault.check_manifest()?;
        Ok(vault)
    }

    /// Seals the master key under a new password. Only the header is rewritten: the records stay as they are.
    /// Whether a recovery key has been set.
    pub fn has_recovery_key(&self) -> bool {
        self.header.recovery_slot.is_some()
    }

    /// Makes a new recovery key and puts it in the recovery slot, replacing the old one, which no longer
    /// opens the vault. Only the header is rewritten. The returned key is shown once and kept nowhere.
    pub fn renew_recovery_key(&mut self) -> Result<RecoveryKey, VaultError> {
        let key = RecoveryKey::random()?;
        let context = self.header.slot_context(RECOVERY_SLOT, &[]);
        let sealed_master = crypto::seal(&key.slot_key(), &context, self.master.as_bytes())?;
        let before = self
            .header
            .recovery_slot
            .replace(RecoverySlot { sealed_master });
        if let Err(error) = self.save() {
            self.header.recovery_slot = before;
            return Err(error);
        }
        Ok(key)
    }

    pub fn change_password(&mut self, new_password: &[u8]) -> Result<(), VaultError> {
        self.header.password_slot = seal_password_slot(&self.header, &self.master, new_password)?;
        self.save()
    }

    /// Adds a secret and returns its ID.
    pub fn add(
        &mut self,
        name: &str,
        kind: SecretKind,
        project: ProjectId,
        scope: &str,
        value: &[u8],
    ) -> Result<SecretId, VaultError> {
        if name.len() > MAX_NAME || scope.len() > MAX_SCOPE || value.len() > MAX_VALUE {
            return Err(VaultError::TooLarge);
        }
        let id = crypto::random()?;
        let mut plain = Writer::default();
        plain.u8(kind.code());
        plain.blob(name.as_bytes())?;
        plain.blob(scope.as_bytes())?;
        plain.u64(project.0);
        plain.blob(value)?;
        let plain = Zeroizing::new(plain.finish());
        let sealed = crypto::seal(
            &self.body_key(),
            &record_context(&self.header.vault_id, &id),
            &plain,
        )?;
        self.records.push(Record { id, sealed });
        self.after_change()?;
        Ok(SecretId(id))
    }

    /// Removes a secret.
    pub fn remove(&mut self, id: SecretId) -> Result<(), VaultError> {
        let before = self.records.len();
        self.records.retain(|record| record.id != id.0);
        if self.records.len() == before {
            return Err(VaultError::NoSuchSecret);
        }
        self.after_change()
    }

    /// Name, type and scope of every secret, in the order they were added.
    pub fn entries(&self) -> Result<Vec<Entry>, VaultError> {
        self.records
            .iter()
            .map(|record| {
                let plain = self.unseal(record)?;
                Ok(Entry {
                    id: SecretId(record.id),
                    name: plain.name,
                    kind: plain.kind,
                    project: plain.project,
                    scope: plain.scope,
                })
            })
            .collect()
    }

    /// The entry and the value of a secret, for the vault's own operations. Nothing outside the crate
    /// can call this, and no public function returns what it returns.
    pub(crate) fn lookup(&self, id: SecretId) -> Result<(Entry, SecretBytes), VaultError> {
        let record = self
            .records
            .iter()
            .find(|record| record.id == id.0)
            .ok_or(VaultError::NoSuchSecret)?;
        let plain = self.unseal(record)?;
        let entry = Entry {
            id,
            name: plain.name,
            kind: plain.kind,
            project: plain.project,
            scope: plain.scope,
        };
        Ok((entry, plain.value))
    }

    #[cfg(test)]
    pub(crate) fn value(&self, id: SecretId) -> Result<SecretBytes, VaultError> {
        Ok(self.lookup(id)?.1)
    }

    fn body_key(&self) -> Key {
        crypto::subkey(&self.master, BODY_PURPOSE)
    }

    fn unseal(&self, record: &Record) -> Result<Plain, VaultError> {
        let context = record_context(&self.header.vault_id, &record.id);
        let plain =
            crypto::open(&self.body_key(), &context, &record.sealed).ok_or(VaultError::Damaged)?;
        let mut reader = Reader::new(&plain);
        let kind = SecretKind::from_code(reader.u8()?)?;
        let name = text(reader.blob()?)?;
        let scope = text(reader.blob()?)?;
        let project = ProjectId(reader.u64()?);
        let value = SecretBytes::new(reader.blob()?.to_vec());
        if !reader.is_done() {
            return Err(VaultError::Damaged);
        }
        Ok(Plain {
            kind,
            name,
            project,
            scope,
            value,
        })
    }

    /// The manifest says which records there are, in which order, and what each looked like when it was written.
    fn manifest_plain(&self) -> Result<Vec<u8>, VaultError> {
        let count = u32::try_from(self.records.len()).map_err(|_| VaultError::TooLarge)?;
        let mut writer = Writer::default();
        writer.u32(count);
        for record in &self.records {
            writer.fixed(&record.id).fixed(&record.digest());
        }
        Ok(writer.finish())
    }

    fn reseal_manifest(&mut self) -> Result<(), VaultError> {
        let plain = self.manifest_plain()?;
        self.manifest = crypto::seal(
            &self.body_key(),
            &manifest_context(&self.header.vault_id),
            &plain,
        )?;
        Ok(())
    }

    fn check_manifest(&self) -> Result<(), VaultError> {
        let context = manifest_context(&self.header.vault_id);
        let listed =
            crypto::open(&self.body_key(), &context, &self.manifest).ok_or(VaultError::Damaged)?;
        if *listed != self.manifest_plain()? {
            return Err(VaultError::Damaged);
        }
        // every record must also open: a changed record that kept its digest cannot exist, but the check is cheap
        for record in &self.records {
            self.unseal(record)?;
        }
        Ok(())
    }

    fn after_change(&mut self) -> Result<(), VaultError> {
        self.reseal_manifest()?;
        self.save()
    }

    fn file_bytes(&self) -> Result<Vec<u8>, VaultError> {
        let header = self.header.encode()?;
        let tag = crypto::tag(&crypto::subkey(&self.master, HEADER_PURPOSE), &header)?;
        let mut writer = Writer::default();
        writer.fixed(&header).fixed(&tag);
        writer.blob(&self.manifest)?;
        writer.u32(u32::try_from(self.records.len()).map_err(|_| VaultError::TooLarge)?);
        for record in &self.records {
            writer.fixed(&record.id);
            writer.blob(&record.sealed)?;
        }
        Ok(writer.finish())
    }

    /// Writes the file to a temporary place first and moves it over the old one, so a crash leaves one whole file.
    fn save(&self) -> Result<(), VaultError> {
        let bytes = self.file_bytes()?;
        let mut temporary = self.path.clone().into_os_string();
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, &self.path)?;
        Ok(())
    }
}

struct Plain {
    kind: SecretKind,
    name: String,
    project: ProjectId,
    scope: String,
    value: SecretBytes,
}

fn text(bytes: &[u8]) -> Result<String, VaultError> {
    String::from_utf8(bytes.to_vec()).map_err(|_| VaultError::Damaged)
}

enum Unlock<'a> {
    Password(&'a [u8]),
    Recovery(&'a RecoveryKey),
    Protector(&'a dyn KeyProtector),
}

fn key_from(bytes: &[u8]) -> Result<Key, VaultError> {
    Key::from_slice(bytes).ok_or(VaultError::Damaged)
}

fn seal_password_slot(
    header: &Header,
    master: &Key,
    password: &[u8],
) -> Result<PasswordSlot, VaultError> {
    let salt: [u8; SALT_LEN] = crypto::random()?;
    let wrapping = crypto::password_key(password, &salt, header.kdf)?;
    let sealed_master = crypto::seal(
        &wrapping,
        &header.slot_context(PASSWORD_SLOT, &salt),
        master.as_bytes(),
    )?;
    Ok(PasswordSlot {
        salt,
        sealed_master,
    })
}

fn record_context(vault_id: &[u8], record_id: &[u8]) -> Vec<u8> {
    [RECORD_CONTEXT, vault_id, record_id].concat()
}

fn manifest_context(vault_id: &[u8]) -> Vec<u8> {
    [MANIFEST_CONTEXT, vault_id].concat()
}

// The length of a nonce is part of the format, so a change of the library cannot silently change the file.
const _: () = assert!(NONCE_LEN == 24);

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
#[allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{
        Header, KdfParams, PasswordSlot, ProjectId, Record, SecretKind, Vault, VaultError, parse,
        seal_password_slot,
    };
    use crate::codec::Writer;
    use crate::crypto::{self, Key};
    use crate::recovery::RecoveryKey;

    /// The cheapest settings Argon2id accepts, so that the tests stay fast.
    const CHEAP: KdfParams = KdfParams {
        memory_kib: 8,
        passes: 1,
        lanes: 1,
    };

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("vault-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("vault.bin")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn vault_with_two(folder: &Folder) -> Vault {
        let mut vault = Vault::create_with(&folder.file(), b"correct horse", CHEAP).unwrap();
        vault
            .add(
                "github-token-marker",
                SecretKind::ApiKey,
                ProjectId(1),
                "scope-marker-one",
                b"value-one",
            )
            .unwrap();
        vault
            .add(
                "second-name-marker",
                SecretKind::Password,
                ProjectId(1),
                "scope-marker-two",
                b"value-two",
            )
            .unwrap();
        vault
    }

    #[test]
    fn E03_C4_the_vault_opens_with_the_right_password() {
        let folder = Folder::new("c4-right");
        let created = vault_with_two(&folder);
        let first = created.entries().unwrap()[0].id;
        drop(created);
        let opened = Vault::open(&folder.file(), b"correct horse").unwrap();
        let entries = opened.entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "github-token-marker");
        assert_eq!(entries[0].kind, SecretKind::ApiKey);
        assert_eq!(entries[0].scope, "scope-marker-one");
        assert_eq!(opened.value(first).unwrap().as_slice(), b"value-one");
    }

    #[test]
    fn E03_C4_the_vault_stays_closed_with_a_wrong_password() {
        let folder = Folder::new("c4-wrong");
        drop(vault_with_two(&folder));
        for wrong in [
            &b"correct hors"[..],
            b"Correct horse",
            b"",
            b"correct horse ",
        ] {
            assert!(matches!(
                Vault::open(&folder.file(), wrong),
                Err(VaultError::CannotUnlock)
            ));
        }
    }

    #[test]
    fn E03_C4_a_new_vault_does_not_replace_an_existing_file() {
        let folder = Folder::new("c4-exists");
        drop(vault_with_two(&folder));
        assert!(matches!(
            Vault::create_with(&folder.file(), b"other", CHEAP),
            Err(VaultError::AlreadyExists)
        ));
        assert!(Vault::open(&folder.file(), b"correct horse").is_ok());
    }

    #[test]
    fn E03_C4_a_file_that_is_not_a_vault_is_refused() {
        let folder = Folder::new("c4-garbage");
        fs::write(folder.file(), b"this is only text").unwrap();
        assert!(matches!(
            Vault::open(&folder.file(), b"x"),
            Err(VaultError::NotAVault)
        ));
    }

    #[test]
    fn E03_C5_any_changed_byte_is_detected_when_the_vault_is_opened() {
        let folder = Folder::new("c5");
        drop(vault_with_two(&folder));
        let original = fs::read(folder.file()).unwrap();
        // the unchanged file opens, so a refusal below is caused by the change
        assert!(Vault::open(&folder.file(), b"correct horse").is_ok());
        for index in 0..original.len() {
            for bit in [0x01u8, 0x80] {
                let mut changed = original.clone();
                changed[index] ^= bit;
                fs::write(folder.file(), &changed).unwrap();
                assert!(
                    Vault::open(&folder.file(), b"correct horse").is_err(),
                    "a change of byte {index} (xor {bit:#x}) was not detected"
                );
            }
        }
    }

    #[test]
    fn E03_C5_a_cut_or_extended_file_is_detected() {
        let folder = Folder::new("c5-length");
        drop(vault_with_two(&folder));
        let original = fs::read(folder.file()).unwrap();
        for length in [original.len() - 1, original.len() / 2, 0] {
            fs::write(folder.file(), &original[..length]).unwrap();
            assert!(Vault::open(&folder.file(), b"correct horse").is_err());
        }
        let mut longer = original;
        longer.push(0);
        fs::write(folder.file(), longer).unwrap();
        assert!(Vault::open(&folder.file(), b"correct horse").is_err());
    }

    /// Writes the file again with the records in another way, keeping the header and the sealed list as they were.
    fn rewrite(folder: &Folder, change: impl FnOnce(&mut Vec<Record>)) {
        let parsed = parse(&fs::read(folder.file()).unwrap()).unwrap();
        let mut records = parsed.records;
        change(&mut records);
        let mut writer = Writer::default();
        writer.fixed(&parsed.header_bytes).fixed(&parsed.header_tag);
        writer.blob(&parsed.manifest).unwrap();
        writer.u32(u32::try_from(records.len()).unwrap());
        for record in &records {
            writer.fixed(&record.id);
            writer.blob(&record.sealed).unwrap();
        }
        fs::write(folder.file(), writer.finish()).unwrap();
    }

    #[test]
    fn E03_C6_swapping_two_records_is_detected() {
        let folder = Folder::new("c6-swap");
        drop(vault_with_two(&folder));
        rewrite(&folder, |records| records.swap(0, 1));
        assert!(matches!(
            Vault::open(&folder.file(), b"correct horse"),
            Err(VaultError::Damaged)
        ));
    }

    #[test]
    fn E03_C6_moving_the_content_of_one_record_into_another_is_detected() {
        let folder = Folder::new("c6-content");
        drop(vault_with_two(&folder));
        rewrite(&folder, |records| {
            let sealed = records[0].sealed.clone();
            records[1].sealed = sealed;
        });
        assert!(matches!(
            Vault::open(&folder.file(), b"correct horse"),
            Err(VaultError::Damaged)
        ));
    }

    #[test]
    fn E03_C6_dropping_a_record_is_detected() {
        let folder = Folder::new("c6-drop");
        drop(vault_with_two(&folder));
        rewrite(&folder, |records| {
            records.pop();
        });
        assert!(matches!(
            Vault::open(&folder.file(), b"correct horse"),
            Err(VaultError::Damaged)
        ));
    }

    #[test]
    fn E03_C6_records_are_not_moved_between_two_vaults() {
        let first = Folder::new("c6-first");
        let second = Folder::new("c6-second");
        drop(vault_with_two(&first));
        drop(vault_with_two(&second));
        let donor = parse(&fs::read(second.file()).unwrap()).unwrap().records;
        rewrite(&first, |records| *records = donor);
        assert!(Vault::open(&first.file(), b"correct horse").is_err());
    }

    #[test]
    fn E03_C7_name_type_scope_and_value_are_not_in_the_file() {
        let folder = Folder::new("c7");
        drop(vault_with_two(&folder));
        let bytes = fs::read(folder.file()).unwrap();
        for marker in [
            &b"github-token-marker"[..],
            b"second-name-marker",
            b"scope-marker-one",
            b"scope-marker-two",
            b"value-one",
            b"value-two",
            b"ApiKey",
            b"Password",
            b"api",
        ] {
            assert!(
                !bytes.windows(marker.len()).any(|window| window == marker),
                "{} is in the file",
                String::from_utf8_lossy(marker)
            );
        }
    }

    #[test]
    fn E03_C7_the_same_secret_looks_different_in_two_vaults() {
        let first = Folder::new("c7-first");
        let second = Folder::new("c7-second");
        drop(vault_with_two(&first));
        drop(vault_with_two(&second));
        let one = parse(&fs::read(first.file()).unwrap()).unwrap().records;
        let two = parse(&fs::read(second.file()).unwrap()).unwrap().records;
        assert_ne!(one[0].sealed, two[0].sealed);
        assert_ne!(one[0].id, two[0].id);
    }

    #[test]
    fn E03_C8_changing_the_password_rewrites_only_the_header() {
        let folder = Folder::new("c8");
        let mut vault = vault_with_two(&folder);
        let before = fs::read(folder.file()).unwrap();
        let before_parsed = parse(&before).unwrap();
        vault.change_password(b"battery staple").unwrap();
        drop(vault);
        let after = fs::read(folder.file()).unwrap();
        let after_parsed = parse(&after).unwrap();
        // the records and the sealed list are byte for byte the same
        assert_eq!(
            &before[before_parsed.header_bytes.len() + 32..],
            &after[after_parsed.header_bytes.len() + 32..]
        );
        assert_eq!(before_parsed.records, after_parsed.records);
        assert_eq!(before_parsed.manifest, after_parsed.manifest);
        // the vault is the same vault, with the same settings, but another password slot
        assert_eq!(before_parsed.header.vault_id, after_parsed.header.vault_id);
        assert_eq!(before_parsed.header.kdf, after_parsed.header.kdf);
        assert_ne!(
            before_parsed.header.password_slot,
            after_parsed.header.password_slot
        );
        assert!(matches!(
            Vault::open(&folder.file(), b"correct horse"),
            Err(VaultError::CannotUnlock)
        ));
        let opened = Vault::open(&folder.file(), b"battery staple").unwrap();
        assert_eq!(opened.entries().unwrap().len(), 2);
    }

    #[test]
    fn E03_C8_the_slot_cannot_be_moved_to_another_setting() {
        let folder = Folder::new("c8-bind");
        drop(vault_with_two(&folder));
        let parsed = parse(&fs::read(folder.file()).unwrap()).unwrap();
        // a slot sealed for other Argon2id settings does not open this vault
        let other = Header {
            kdf: KdfParams { passes: 2, ..CHEAP },
            ..parsed.header.clone()
        };
        let master = Key::random().unwrap();
        let PasswordSlot {
            salt,
            sealed_master,
        } = seal_password_slot(&other, &master, b"correct horse").unwrap();
        let moved = Header {
            password_slot: PasswordSlot {
                salt,
                sealed_master,
            },
            ..parsed.header
        };
        let wrapping =
            crypto::password_key(b"correct horse", &moved.password_slot.salt, moved.kdf).unwrap();
        assert!(
            crypto::open(
                &wrapping,
                &moved.slot_context(super::PASSWORD_SLOT, &moved.password_slot.salt),
                &moved.password_slot.sealed_master
            )
            .is_none()
        );
    }

    fn flip_in_recovery_slot_of(folder: &Folder) -> Vec<u8> {
        fs::read(folder.file()).unwrap()
    }

    #[test]
    fn E03_C9_the_vault_opens_with_the_recovery_key_alone() {
        let folder = Folder::new("c9");
        let mut vault = vault_with_two(&folder);
        assert!(!vault.has_recovery_key());
        let key = vault.renew_recovery_key().unwrap();
        assert!(vault.has_recovery_key());
        drop(vault);
        let opened = Vault::open_with_recovery_key(&folder.file(), &key).unwrap();
        let entries = opened.entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(
            opened.value(entries[1].id).unwrap().as_slice(),
            b"value-two"
        );
        // the key as it was written down, typed back, opens it too
        let typed = RecoveryKey::parse(&key.display().to_lowercase()).unwrap();
        assert!(Vault::open_with_recovery_key(&folder.file(), &typed).is_ok());
        // the password still opens it
        assert!(Vault::open(&folder.file(), b"correct horse").is_ok());
    }

    #[test]
    fn E03_C9_another_valid_key_or_a_vault_without_a_recovery_slot_stays_closed() {
        let folder = Folder::new("c9-other");
        let mut vault = vault_with_two(&folder);
        let other = RecoveryKey::random().unwrap();
        assert!(matches!(
            Vault::open_with_recovery_key(&folder.file(), &other),
            Err(VaultError::CannotUnlock)
        ));
        vault.renew_recovery_key().unwrap();
        drop(vault);
        assert!(matches!(
            Vault::open_with_recovery_key(&folder.file(), &other),
            Err(VaultError::CannotUnlock)
        ));
    }

    #[test]
    fn E03_C9_a_changed_byte_in_the_recovery_slot_is_detected() {
        let folder = Folder::new("c9-flip");
        let mut vault = vault_with_two(&folder);
        let key = vault.renew_recovery_key().unwrap();
        drop(vault);
        let original = flip_in_recovery_slot_of(&folder);
        for index in 0..original.len() {
            let mut changed = original.clone();
            changed[index] ^= 0x01;
            fs::write(folder.file(), &changed).unwrap();
            assert!(
                Vault::open_with_recovery_key(&folder.file(), &key).is_err(),
                "a change of byte {index} was not detected"
            );
        }
    }

    #[test]
    fn E03_C11_after_renewal_the_old_recovery_key_no_longer_opens_the_vault() {
        let folder = Folder::new("c11");
        let mut vault = vault_with_two(&folder);
        let old = vault.renew_recovery_key().unwrap();
        let before = parse(&fs::read(folder.file()).unwrap()).unwrap();
        let new = vault.renew_recovery_key().unwrap();
        drop(vault);
        assert!(matches!(
            Vault::open_with_recovery_key(&folder.file(), &old),
            Err(VaultError::CannotUnlock)
        ));
        let opened = Vault::open_with_recovery_key(&folder.file(), &new).unwrap();
        assert_eq!(opened.entries().unwrap().len(), 2);
        // only the header changed: records and list are the same, and so is the password slot
        let after = parse(&fs::read(folder.file()).unwrap()).unwrap();
        assert_eq!(before.records, after.records);
        assert_eq!(before.manifest, after.manifest);
        assert_eq!(before.header.password_slot, after.header.password_slot);
        assert_ne!(before.header.recovery_slot, after.header.recovery_slot);
        assert!(Vault::open(&folder.file(), b"correct horse").is_ok());
    }

    #[test]
    fn E03_C8_the_password_change_leaves_the_recovery_slot_as_it_was() {
        let folder = Folder::new("c8-recovery");
        let mut vault = vault_with_two(&folder);
        let key = vault.renew_recovery_key().unwrap();
        let before = parse(&fs::read(folder.file()).unwrap()).unwrap();
        vault.change_password(b"battery staple").unwrap();
        drop(vault);
        let after = parse(&fs::read(folder.file()).unwrap()).unwrap();
        assert_eq!(before.header.recovery_slot, after.header.recovery_slot);
        assert_ne!(before.header.password_slot, after.header.password_slot);
        assert_eq!(before.records, after.records);
        assert!(Vault::open_with_recovery_key(&folder.file(), &key).is_ok());
    }

    #[test]
    fn E03_C12_the_recovery_key_is_in_no_error_message_and_not_in_the_file() {
        let folder = Folder::new("c12");
        let mut vault = vault_with_two(&folder);
        let key = vault.renew_recovery_key().unwrap();
        drop(vault);
        let shown = key.display();
        let plain: String = shown.chars().filter(|c| *c != '-').collect();
        // a mistyped key: the error names neither the typed text nor the real key
        let typed = format!("{}A", shown.as_str());
        let error = RecoveryKey::parse(&typed).err().unwrap();
        let other = RecoveryKey::random().unwrap();
        let refused = Vault::open_with_recovery_key(&folder.file(), &other)
            .err()
            .unwrap();
        for error in [&error, &refused] {
            for text in [format!("{error}"), format!("{error:?}")] {
                assert!(!text.contains(&plain[..8]) && !text.contains(&shown[..9]));
                assert!(!text.contains(&typed[..9]));
            }
        }
        // the file holds the key neither as text nor as raw bytes
        let bytes = fs::read(folder.file()).unwrap();
        assert!(
            !bytes
                .windows(8)
                .any(|w| w == plain.as_bytes()[..8].as_ref())
        );
        assert!(!bytes.windows(32).any(|w| w == key.raw().as_slice()));
    }

    #[test]
    fn a_removed_secret_is_gone_after_a_reopen() {
        let folder = Folder::new("remove");
        let mut vault = vault_with_two(&folder);
        let first = vault.entries().unwrap()[0].id;
        vault.remove(first).unwrap();
        assert!(matches!(vault.remove(first), Err(VaultError::NoSuchSecret)));
        drop(vault);
        let opened = Vault::open(&folder.file(), b"correct horse").unwrap();
        let entries = opened.entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "second-name-marker");
    }

    #[test]
    fn a_vault_with_absurd_settings_is_refused_before_any_work() {
        let folder = Folder::new("params");
        drop(vault_with_two(&folder));
        let mut bytes = fs::read(folder.file()).unwrap();
        // memory field starts after magic (8), version (2) and vault ID (16)
        bytes[26..30].copy_from_slice(&u32::MAX.to_be_bytes());
        fs::write(folder.file(), bytes).unwrap();
        assert!(matches!(
            Vault::open(&folder.file(), b"correct horse"),
            Err(VaultError::Damaged)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = Folder::new("mode");
        drop(vault_with_two(&folder));
        let mode = fs::metadata(folder.file()).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
}
