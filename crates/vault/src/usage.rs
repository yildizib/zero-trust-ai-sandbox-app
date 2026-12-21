//! Using a secret without handing it out: other modules say what to do, and get only the result.

use ports_trust::{AuditEntry, AuditLog, AuditPhase};
use types::{ProjectId, SessionId};

use crate::crypto;
use crate::error::VaultError;
use crate::vault::{Entry, SecretId, SecretKind, Vault};

const MAX_PURPOSE: usize = 256;

/// What to do with a secret. There is no operation that returns the secret itself.
#[derive(Debug, Clone, Copy)]
pub enum Operation<'a> {
    /// Signs the message with an Ed25519 signing key.
    Sign { message: &'a [u8] },
    /// HMAC-SHA-256 of the message, with an API key or a password as the key.
    Mac { message: &'a [u8] },
}

impl Operation<'_> {
    fn label(&self) -> &'static str {
        match self {
            Self::Sign { .. } => "sign",
            Self::Mac { .. } => "mac",
        }
    }
}

/// What an operation gives back: derived data, never the secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Signature([u8; 64]),
    Mac([u8; 32]),
}

/// Who wants to use which secret, where and why.
#[derive(Debug, Clone, Copy)]
pub struct UseRequest<'a> {
    pub secret: SecretId,
    /// The project of the session that asks.
    pub project: ProjectId,
    /// The domain the result is meant for.
    pub domain: &'a str,
    /// A short reason, written to the audit log with the secret's name.
    pub purpose: &'a str,
    pub session: Option<SessionId>,
}

impl Vault {
    /// Runs `operation` with a secret and returns the result. The secret must be of the asking project and
    /// bound to the asking domain. The intent is written to `audit` before anything happens, and if that
    /// fails nothing is done; the outcome is written after. An entry holds the secret's name, the operation,
    /// the purpose and the outcome, never the value.
    pub fn use_secret(
        &self,
        audit: &dyn AuditLog,
        request: &UseRequest<'_>,
        operation: &Operation<'_>,
    ) -> Result<Output, VaultError> {
        if request.purpose.len() > MAX_PURPOSE {
            return Err(VaultError::TooLarge);
        }
        let (entry, value) = self.lookup(request.secret)?;
        let write = |phase: AuditPhase, outcome: &str| {
            let summary = format!(
                "vault.use name={} op={} purpose={} {outcome}",
                entry.name,
                operation.label(),
                request.purpose
            );
            audit
                .record(&AuditEntry {
                    session: request.session,
                    phase,
                    summary,
                })
                .map_err(|_| VaultError::AuditUnavailable)
        };
        write(AuditPhase::Intent, "requested")?;
        let outcome =
            check(&entry, request).and_then(|()| run(&entry, value.as_slice(), operation));
        match &outcome {
            Ok(_) => write(AuditPhase::Result, "done")?,
            Err(error) => write(AuditPhase::Result, &format!("refused: {error}"))?,
        }
        outcome
    }
}

fn check(entry: &Entry, request: &UseRequest<'_>) -> Result<(), VaultError> {
    if entry.project != request.project {
        return Err(VaultError::WrongProject);
    }
    if !domain_matches(&entry.scope, request.domain) {
        return Err(VaultError::WrongDomain);
    }
    Ok(())
}

/// `scope` is a domain such as `api.example.com`, or `*.example.com` for its subdomains (not the domain
/// itself). Case does not matter. A part of a name never matches: `evilexample.com` is not `example.com`.
fn domain_matches(scope: &str, domain: &str) -> bool {
    let scope = scope.to_ascii_lowercase();
    let domain = domain.to_ascii_lowercase();
    if scope.is_empty() || domain.is_empty() {
        return false;
    }
    match scope.strip_prefix("*.") {
        Some(rest) => domain
            .strip_suffix(rest)
            .is_some_and(|front| front.len() > 1 && front.ends_with('.')),
        None => scope == domain,
    }
}

fn run(entry: &Entry, value: &[u8], operation: &Operation<'_>) -> Result<Output, VaultError> {
    match (operation, entry.kind) {
        (Operation::Sign { message }, SecretKind::SigningKey) => {
            crypto::sign_ed25519(value, message)
                .map(Output::Signature)
                .ok_or(VaultError::WrongKind)
        }
        (Operation::Mac { message }, SecretKind::ApiKey | SecretKind::Password) => {
            crypto::hmac_with(value, message).map(Output::Mac)
        }
        _ => Err(VaultError::WrongKind),
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
#[allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use ed25519_dalek::{Signature, SigningKey, Verifier as _, VerifyingKey};
    use hex_literal::hex;
    use ports_trust::fakes::FakeAuditLog;
    use ports_trust::{AuditEntry, AuditPhase};
    use types::{ProjectId, SessionId};

    use super::{Operation, Output, UseRequest, domain_matches};
    use crate::crypto::KdfParams;
    use crate::error::VaultError;
    use crate::vault::{SecretId, SecretKind, Vault};

    const CHEAP: KdfParams = KdfParams {
        memory_kib: 8,
        passes: 1,
        lanes: 1,
    };
    const SEED: [u8; 32] = hex!("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    const API_VALUE: &[u8] = b"sk-live-distinctive-api-value-123";

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("vault-use-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Setup {
        _folder: Folder,
        vault: Vault,
        api: SecretId,
        signing: SecretId,
    }

    fn setup(name: &str) -> Setup {
        let folder = Folder::new(name);
        let mut vault = Vault::create_with(&folder.0.join("v.bin"), b"pw", CHEAP).unwrap();
        let api = vault
            .add(
                "github-api",
                SecretKind::ApiKey,
                ProjectId(1),
                "api.github.com",
                API_VALUE,
            )
            .unwrap();
        let signing = vault
            .add(
                "release-signing",
                SecretKind::SigningKey,
                ProjectId(1),
                "*.example.com",
                &SEED,
            )
            .unwrap();
        Setup {
            _folder: folder,
            vault,
            api,
            signing,
        }
    }

    fn request<'a>(secret: SecretId, project: u64, domain: &'a str) -> UseRequest<'a> {
        UseRequest {
            secret,
            project: ProjectId(project),
            domain,
            purpose: "test purpose",
            session: Some(SessionId(7)),
        }
    }

    /// The signatures of the public functions of the vault crate, without its test code.
    fn public_signatures() -> Vec<String> {
        let mut found = Vec::new();
        for source in [
            include_str!("vault.rs"),
            include_str!("usage.rs"),
            include_str!("recovery.rs"),
            include_str!("lib.rs"),
        ] {
            let source = source
                .split("\n#[cfg(test)]\n#[allow(non_snake_case)]")
                .next()
                .unwrap();
            let mut rest = source;
            while let Some(start) = rest.find("pub fn ") {
                let tail = &rest[start..];
                let end = tail.find(['{', ';']).unwrap_or(tail.len());
                found.push(tail[..end].split_whitespace().collect::<Vec<_>>().join(" "));
                rest = &tail[end..];
            }
        }
        found
    }

    #[test]
    fn E03_C13_no_public_function_returns_a_stored_secret() {
        let signatures = public_signatures();
        assert!(
            signatures.len() >= 8,
            "the scan found too few functions: {signatures:?}"
        );
        assert!(signatures.iter().any(|s| s.contains("fn use_secret")));
        for signature in &signatures {
            // the recovery key is shown once on purpose; it is not a stored secret
            let returns = signature
                .split("->")
                .nth(1)
                .unwrap_or("")
                .replace("RecoveryKey", "");
            if signature.contains("fn display") {
                continue;
            }
            for forbidden in ["Zeroizing", "Vec<u8>", "Key", "SecretValue"] {
                assert!(
                    !returns.contains(forbidden),
                    "{signature} returns something that can hold a secret"
                );
            }
        }
    }

    #[test]
    fn E03_C13_what_an_operation_returns_is_derived_data() {
        let setup = setup("c13");
        let audit = FakeAuditLog::new();
        let Output::Mac(mac) = setup
            .vault
            .use_secret(
                &audit,
                &request(setup.api, 1, "api.github.com"),
                &Operation::Mac { message: b"hello" },
            )
            .unwrap()
        else {
            panic!("a mac was expected");
        };
        assert!(!mac.windows(8).any(|w| API_VALUE.windows(8).any(|v| v == w)));
        // the Debug form of every output and request holds no secret either
        let text = format!("{mac:?}");
        assert!(!text.contains("distinctive"));
    }

    #[test]
    fn the_mac_is_the_published_hmac_sha256() {
        let folder = Folder::new("mac");
        let mut vault = Vault::create_with(&folder.0.join("v.bin"), b"pw", CHEAP).unwrap();
        let id = vault
            .add("jefe", SecretKind::ApiKey, ProjectId(1), "x.test", b"Jefe")
            .unwrap();
        let output = vault
            .use_secret(
                &FakeAuditLog::new(),
                &request(id, 1, "x.test"),
                &Operation::Mac {
                    message: b"what do ya want for nothing?",
                },
            )
            .unwrap();
        assert_eq!(
            output,
            Output::Mac(hex!(
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
            ))
        );
    }

    #[test]
    fn the_signature_verifies_with_the_public_key() {
        let setup = setup("sign");
        let output = setup
            .vault
            .use_secret(
                &FakeAuditLog::new(),
                &request(setup.signing, 1, "files.example.com"),
                &Operation::Sign {
                    message: b"release 1.0",
                },
            )
            .unwrap();
        let Output::Signature(bytes) = output else {
            panic!("a signature was expected");
        };
        let public: VerifyingKey = SigningKey::from_bytes(&SEED).verifying_key();
        public
            .verify(b"release 1.0", &Signature::from_bytes(&bytes))
            .unwrap();
        assert!(
            public
                .verify(b"release 1.1", &Signature::from_bytes(&bytes))
                .is_err()
        );
    }

    #[test]
    fn an_operation_that_does_not_fit_the_kind_is_refused() {
        let setup = setup("kind");
        let audit = FakeAuditLog::new();
        for (id, domain, operation) in [
            (
                setup.api,
                "api.github.com",
                Operation::Sign { message: b"m" },
            ),
            (
                setup.signing,
                "a.example.com",
                Operation::Mac { message: b"m" },
            ),
        ] {
            assert!(matches!(
                setup
                    .vault
                    .use_secret(&audit, &request(id, 1, domain), &operation),
                Err(VaultError::WrongKind)
            ));
        }
    }

    #[test]
    fn E03_C14_a_secret_bound_to_one_domain_is_refused_for_another() {
        let setup = setup("c14");
        let audit = FakeAuditLog::new();
        let mac = Operation::Mac { message: b"m" };
        assert!(
            setup
                .vault
                .use_secret(&audit, &request(setup.api, 1, "api.github.com"), &mac)
                .is_ok()
        );
        assert!(
            setup
                .vault
                .use_secret(&audit, &request(setup.api, 1, "API.GitHub.com"), &mac)
                .is_ok()
        );
        for domain in [
            "evil.com",
            "github.com",
            "api.github.com.evil.com",
            "evilapi.github.com",
            "",
            "xapi.github.com",
        ] {
            assert!(
                matches!(
                    setup
                        .vault
                        .use_secret(&audit, &request(setup.api, 1, domain), &mac),
                    Err(VaultError::WrongDomain)
                ),
                "{domain} was not refused"
            );
        }
    }

    #[test]
    fn E03_C14_a_wildcard_scope_covers_subdomains_only() {
        assert!(domain_matches("*.example.com", "a.example.com"));
        assert!(domain_matches("*.example.com", "a.b.example.com"));
        assert!(!domain_matches("*.example.com", "example.com"));
        assert!(!domain_matches("*.example.com", "evilexample.com"));
        assert!(!domain_matches("*.example.com", ".example.com"));
        assert!(!domain_matches("*.example.com", "example.com.evil.com"));
        assert!(!domain_matches("", ""));
    }

    #[test]
    fn E03_C15_a_secret_of_one_project_is_refused_for_another() {
        let setup = setup("c15");
        let audit = FakeAuditLog::new();
        let mac = Operation::Mac { message: b"m" };
        assert!(matches!(
            setup
                .vault
                .use_secret(&audit, &request(setup.api, 2, "api.github.com"), &mac),
            Err(VaultError::WrongProject)
        ));
        assert!(
            setup
                .vault
                .use_secret(&audit, &request(setup.api, 1, "api.github.com"), &mac)
                .is_ok()
        );
    }

    fn summaries(audit: &FakeAuditLog) -> Vec<AuditEntry> {
        audit.entries()
    }

    #[test]
    fn E03_C16_every_use_is_reported_with_the_name_and_the_purpose_but_not_the_value() {
        let setup = setup("c16");
        let audit = FakeAuditLog::new();
        let mac = Operation::Mac { message: b"m" };
        setup
            .vault
            .use_secret(&audit, &request(setup.api, 1, "api.github.com"), &mac)
            .unwrap();
        let _ = setup
            .vault
            .use_secret(&audit, &request(setup.api, 2, "api.github.com"), &mac);
        let _ = setup
            .vault
            .use_secret(&audit, &request(setup.api, 1, "evil.com"), &mac);
        let entries = summaries(&audit);
        // intent first, then the outcome, for each of the three attempts
        assert_eq!(entries.len(), 6);
        for pair in entries.chunks(2) {
            assert_eq!(pair[0].phase, AuditPhase::Intent);
            assert_eq!(pair[1].phase, AuditPhase::Result);
        }
        for entry in &entries {
            assert!(entry.summary.contains("github-api"));
            assert!(entry.summary.contains("test purpose"));
            assert!(entry.summary.contains("op=mac"));
            assert_eq!(entry.session, Some(SessionId(7)));
            assert!(!entry.summary.contains("distinctive"));
            assert!(!entry.summary.contains("sk-live"));
        }
        assert!(entries[1].summary.ends_with("done"));
        assert!(entries[3].summary.contains("refused"));
        assert!(entries[5].summary.contains("refused"));
    }

    #[test]
    fn E03_C16_when_the_audit_log_cannot_be_written_the_secret_is_not_used() {
        let setup = setup("c16-down");
        let audit = FakeAuditLog::unwritable();
        let result = setup.vault.use_secret(
            &audit,
            &request(setup.api, 1, "api.github.com"),
            &Operation::Mac { message: b"m" },
        );
        assert!(matches!(result, Err(VaultError::AuditUnavailable)));
    }

    #[test]
    fn a_secret_that_does_not_exist_or_a_too_long_purpose_is_refused() {
        let setup = setup("missing");
        let audit = FakeAuditLog::new();
        let mac = Operation::Mac { message: b"m" };
        let other = SecretId::from_bytes([9; 16]);
        assert!(matches!(
            setup
                .vault
                .use_secret(&audit, &request(other, 1, "x"), &mac),
            Err(VaultError::NoSuchSecret)
        ));
        let long = "p".repeat(300);
        let mut asked = request(setup.api, 1, "api.github.com");
        asked.purpose = &long;
        assert!(matches!(
            setup.vault.use_secret(&audit, &asked, &mac),
            Err(VaultError::TooLarge)
        ));
        assert!(audit.entries().is_empty());
    }
}
