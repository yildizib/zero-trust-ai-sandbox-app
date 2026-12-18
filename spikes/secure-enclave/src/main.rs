//! Throwaway A20 trial: which Keychain / Secure Enclave operations work under which signature.
//! Synthetic data only. Usage: spike-secure-enclave <case>
use security_framework::access_control::{ProtectionMode, SecAccessControl};
use security_framework::key::{Algorithm, GenerateKeyOptions, KeyType, SecKey, Token};
use security_framework::passwords::{
    PasswordOptions, delete_generic_password, delete_generic_password_options, generic_password,
    get_generic_password, set_generic_password, set_generic_password_options,
};

// Security.framework access-control flag bits.
const USER_PRESENCE: usize = 1 << 0;
const BIOMETRY_CURRENT_SET: usize = 1 << 3;
const PRIVATE_KEY_USAGE: usize = 1 << 30;

fn report<T, E: std::fmt::Display>(case: &str, r: Result<T, E>) {
    match r {
        Ok(_) => println!("{case}: OK"),
        Err(e) => println!("{case}: FAIL {e}"),
    }
}

fn se_key(flags: usize, label: &str, persist: bool, sign: bool) -> Result<(), String> {
    let ac = SecAccessControl::create_with_protection(
        Some(ProtectionMode::AccessibleWhenUnlockedThisDeviceOnly),
        flags,
    )
    .map_err(|e| format!("access control: {e}"))?;
    let mut opts = GenerateKeyOptions::default();
    opts.set_key_type(KeyType::ec())
        .set_size_in_bits(256)
        .set_token(Token::SecureEnclave)
        .set_label(label)
        .set_access_control(ac);
    if persist {
        opts.set_location(security_framework::item::Location::DataProtectionKeychain);
    }
    let key = SecKey::new(&opts).map_err(|e| format!("generate: {e}"))?;
    if !sign {
        println!("  key generated");
        return Ok(());
    }
    let sig = key
        .create_signature(
            Algorithm::ECDSASignatureMessageX962SHA256,
            b"synthetic message",
        )
        .map_err(|e| format!("sign: {e}"))?;
    println!("  signature bytes: {}", sig.len());
    Ok(())
}

fn keychain_item(flags: Option<usize>, service: &str) -> Result<(), String> {
    let mut o = PasswordOptions::new_generic_password(service, "spike");
    o.use_protected_keychain();
    if let Some(f) = flags {
        let ac = SecAccessControl::create_with_protection(
            Some(ProtectionMode::AccessibleWhenUnlockedThisDeviceOnly),
            f,
        )
        .map_err(|e| format!("access control: {e}"))?;
        o.set_access_control(ac);
    }
    set_generic_password_options(b"synthetic-not-a-secret", o)
        .map_err(|e| format!("store: {e}"))?;
    let mut g = PasswordOptions::new_generic_password(service, "spike");
    g.use_protected_keychain();
    let v = generic_password(g).map_err(|e| format!("read: {e}"))?;
    println!("  read {} bytes", v.len());
    let mut d = PasswordOptions::new_generic_password(service, "spike");
    d.use_protected_keychain();
    delete_generic_password_options(d).map_err(|e| format!("delete: {e}"))?;
    Ok(())
}

fn main() {
    let case = std::env::args().nth(1).unwrap_or_default();
    match case.as_str() {
        "se-plain" => report(
            &case,
            se_key(PRIVATE_KEY_USAGE, "zt-spike-se-plain", false, true),
        ),
        "se-persist" => report(
            &case,
            se_key(PRIVATE_KEY_USAGE, "zt-spike-se-persist", true, true),
        ),
        "se-bio-gen" => report(
            &case,
            se_key(
                PRIVATE_KEY_USAGE | BIOMETRY_CURRENT_SET,
                "zt-spike-se-bio",
                false,
                false,
            ),
        ),
        "se-bio" => report(
            &case,
            se_key(
                PRIVATE_KEY_USAGE | BIOMETRY_CURRENT_SET,
                "zt-spike-se-bio",
                false,
                true,
            ),
        ),
        "file-set" => report(
            &case,
            set_generic_password("zt-spike-file", "spike", b"synthetic-not-a-secret"),
        ),
        "file-get" => report(&case, get_generic_password("zt-spike-file", "spike")),
        "file-del" => report(&case, delete_generic_password("zt-spike-file", "spike")),
        "kc-plain" => report(&case, keychain_item(None, "zt-spike-kc-plain")),
        "kc-presence" => report(
            &case,
            keychain_item(Some(USER_PRESENCE), "zt-spike-kc-presence"),
        ),
        "kc-bio" => report(
            &case,
            keychain_item(Some(BIOMETRY_CURRENT_SET), "zt-spike-kc-bio"),
        ),
        _ => println!(
            "cases: file-set file-get file-del se-plain se-persist se-bio-gen se-bio kc-plain kc-presence kc-bio"
        ),
    }
}
