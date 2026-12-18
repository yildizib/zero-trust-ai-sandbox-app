//! A miniature of the pipeline: policy first, then the vault, then the output filter.

use vault_policy_spike::policy::{Decision, Policy, RiskClass, ToolName};
use vault_policy_spike::vault::{SecretId, Vault};

#[test]
fn secret_is_used_but_never_leaves_the_vault() {
    let mut vault = Vault::new();
    let key = SecretId::parse("service-key").unwrap();
    vault
        .put(key.clone(), b"super-secret-key-material".to_vec())
        .unwrap();

    let mut policy = Policy::new();
    let tool = ToolName::parse("http.request").unwrap();
    policy.grant(tool.clone(), Decision::Allow);

    // step 4: policy
    assert_eq!(
        policy.evaluate(&tool, RiskClass::R0, false),
        Decision::Allow
    );

    // step 5: the vault signs on behalf of the caller
    let tag = vault.sign(&key, b"GET /status").unwrap();
    assert!(vault.verify(&key, b"GET /status", &tag).unwrap());

    // step 7: a plugin output that echoes the secret is masked before it reaches the model
    let plugin_output = b"debug: using key super-secret-key-material for request";
    let filtered = vault.redact(plugin_output);
    assert!(!String::from_utf8_lossy(&filtered).contains("super-secret-key-material"));
    assert!(String::from_utf8_lossy(&filtered).contains("[REDACTED:service-key]"));
}

#[test]
fn denied_call_never_reaches_the_vault() {
    let policy = Policy::new();
    // no grant: the caller must stop at the policy decision
    assert_eq!(
        policy.evaluate_raw("http.request", "R0", false),
        Decision::Deny
    );
}
