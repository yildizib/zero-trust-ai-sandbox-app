//! A pure, fail-closed policy decision function.

use std::collections::HashMap;
use std::fmt;

/// Risk class of a plugin command: R0 read, R1 local write, R2 external write, R3 irreversible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RiskClass {
    R0,
    R1,
    R2,
    R3,
}

impl RiskClass {
    /// # Errors
    /// [`PolicyError::UnknownRisk`] for anything but `R0`..`R3`.
    pub fn parse(raw: &str) -> Result<Self, PolicyError> {
        match raw {
            "R0" => Ok(Self::R0),
            "R1" => Ok(Self::R1),
            "R2" => Ok(Self::R2),
            "R3" => Ok(Self::R3),
            _ => Err(PolicyError::UnknownRisk),
        }
    }
}

/// Outcome of a policy evaluation, ordered from most permissive to strictest.
/// The derived `Ord` is the strictness order; combining two decisions takes the maximum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Decision {
    Allow,
    /// Run after the cancellable outbox delay.
    Outbox,
    Ask,
    /// Ask with strong approval (for example a biometric prompt).
    StrongAsk,
    Deny,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolicyError {
    InvalidToolName,
    UnknownRisk,
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidToolName => "invalid tool name",
            Self::UnknownRisk => "unknown risk class",
        })
    }
}

impl std::error::Error for PolicyError {}

/// Validated `plugin.command` name: 1 to 64 characters, starts with `a-z`, then `a-z`, `0-9`, `_`, `.`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToolName(String);

impl ToolName {
    /// # Errors
    /// [`PolicyError::InvalidToolName`] when the name does not match the rule above.
    pub fn parse(raw: &str) -> Result<Self, PolicyError> {
        let mut bytes = raw.bytes();
        let ok = raw.len() <= 64
            && bytes.next().is_some_and(|b| b.is_ascii_lowercase())
            && bytes
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.');
        if ok {
            Ok(Self(raw.to_owned()))
        } else {
            Err(PolicyError::InvalidToolName)
        }
    }
}

/// The decision the risk class and session state force, whatever the grant says.
/// R3 is never automatic, R2 never runs without the outbox, and a tainted session
/// (external content entered it) has to ask before writing outside.
#[must_use]
pub fn risk_floor(risk: RiskClass, session_tainted: bool) -> Decision {
    match (risk, session_tainted) {
        (RiskClass::R0 | RiskClass::R1, _) => Decision::Allow,
        (RiskClass::R2, false) => Decision::Outbox,
        (RiskClass::R2, true) => Decision::Ask,
        (RiskClass::R3, _) => Decision::StrongAsk,
    }
}

/// Per-project grants: for each tool, the most permissive decision the user has granted.
/// A tool without a grant is denied (default deny).
#[derive(Debug, Default)]
pub struct Policy {
    grants: HashMap<ToolName, Decision>,
}

impl Policy {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets or replaces the grant for a tool.
    pub fn grant(&mut self, tool: ToolName, ceiling: Decision) {
        self.grants.insert(tool, ceiling);
    }

    /// Evaluates a validated request. The result is never more permissive than the grant
    /// and never more permissive than the risk floor.
    #[must_use]
    pub fn evaluate(&self, tool: &ToolName, risk: RiskClass, session_tainted: bool) -> Decision {
        match self.grants.get(tool) {
            None => Decision::Deny,
            Some(&grant) => grant.max(risk_floor(risk, session_tainted)),
        }
    }

    /// Evaluates raw strings from outside the core. Anything unparsable is denied.
    #[must_use]
    pub fn evaluate_raw(&self, tool: &str, risk: &str, session_tainted: bool) -> Decision {
        match (ToolName::parse(tool), RiskClass::parse(risk)) {
            (Ok(tool), Ok(risk)) => self.evaluate(&tool, risk, session_tainted),
            _ => Decision::Deny,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RISKS: [RiskClass; 4] = [RiskClass::R0, RiskClass::R1, RiskClass::R2, RiskClass::R3];
    const DECISIONS: [Decision; 5] = [
        Decision::Allow,
        Decision::Outbox,
        Decision::Ask,
        Decision::StrongAsk,
        Decision::Deny,
    ];

    fn tool(s: &str) -> ToolName {
        ToolName::parse(s).unwrap()
    }

    #[test]
    fn tool_names_are_validated() {
        for bad in [
            "",
            "Files.read",
            "1files",
            ".x",
            "a-b",
            "a b",
            "../etc",
            "ü",
            &"a".repeat(65),
        ] {
            assert_eq!(
                ToolName::parse(bad),
                Err(PolicyError::InvalidToolName),
                "{bad:?}"
            );
        }
        assert!(ToolName::parse("files.read_text").is_ok());
        assert!(ToolName::parse(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn risk_classes_parse_exactly() {
        // Found by mutation testing: a wrong mapping of "R3" survived without this test.
        for (raw, risk) in [
            ("R0", RiskClass::R0),
            ("R1", RiskClass::R1),
            ("R2", RiskClass::R2),
            ("R3", RiskClass::R3),
        ] {
            assert_eq!(RiskClass::parse(raw), Ok(risk));
        }
        assert_eq!(RiskClass::parse("R4"), Err(PolicyError::UnknownRisk));
    }

    #[test]
    fn decisions_are_ordered_by_strictness() {
        assert!(Decision::Allow < Decision::Outbox);
        assert!(Decision::Outbox < Decision::Ask);
        assert!(Decision::Ask < Decision::StrongAsk);
        assert!(Decision::StrongAsk < Decision::Deny);
    }

    #[test]
    fn tool_without_grant_is_denied_for_every_input() {
        let p = Policy::new();
        for risk in RISKS {
            for tainted in [false, true] {
                assert_eq!(
                    p.evaluate(&tool("files.read"), risk, tainted),
                    Decision::Deny
                );
            }
        }
    }

    #[test]
    fn exhaustive_invariants_over_all_grants_risks_and_taint() {
        for grant in DECISIONS {
            let mut p = Policy::new();
            p.grant(tool("x.run"), grant);
            for risk in RISKS {
                for tainted in [false, true] {
                    let d = p.evaluate(&tool("x.run"), risk, tainted);
                    // never more permissive than the grant or the floor
                    assert!(
                        d >= grant && d >= risk_floor(risk, tainted),
                        "{grant:?} {risk:?} {tainted}"
                    );
                    // R3 is never automatic: no Allow, no Outbox
                    if risk == RiskClass::R3 {
                        assert!(d >= Decision::StrongAsk, "R3 must need strong approval");
                    }
                    // R2 never runs without at least the outbox
                    if risk == RiskClass::R2 {
                        assert!(d >= Decision::Outbox);
                    }
                    // a Deny grant cannot be loosened by anything
                    if grant == Decision::Deny {
                        assert_eq!(d, Decision::Deny);
                    }
                    // taint never loosens a decision
                    assert!(d >= p.evaluate(&tool("x.run"), risk, false));
                }
            }
        }
    }

    #[test]
    fn higher_risk_never_loosens_a_decision() {
        for grant in DECISIONS {
            let mut p = Policy::new();
            p.grant(tool("x.run"), grant);
            for tainted in [false, true] {
                let ds: Vec<Decision> = RISKS
                    .iter()
                    .map(|&r| p.evaluate(&tool("x.run"), r, tainted))
                    .collect();
                assert!(
                    ds.windows(2).all(|w| w[0] <= w[1]),
                    "{grant:?} {tainted}: {ds:?}"
                );
            }
        }
    }

    #[test]
    fn typical_cases() {
        let mut p = Policy::new();
        p.grant(tool("files.read"), Decision::Allow);
        p.grant(tool("mail.send"), Decision::Allow);
        assert_eq!(
            p.evaluate(&tool("files.read"), RiskClass::R0, true),
            Decision::Allow
        );
        assert_eq!(
            p.evaluate(&tool("mail.send"), RiskClass::R2, false),
            Decision::Outbox
        );
        assert_eq!(
            p.evaluate(&tool("mail.send"), RiskClass::R2, true),
            Decision::Ask
        );
        assert_eq!(
            p.evaluate(&tool("mail.send"), RiskClass::R3, false),
            Decision::StrongAsk
        );
    }

    #[test]
    fn unparsable_input_is_denied() {
        let mut p = Policy::new();
        p.grant(tool("files.read"), Decision::Allow);
        assert_eq!(p.evaluate_raw("files.read", "R0", false), Decision::Allow);
        for (t, r) in [
            ("files.read", "R4"),
            ("files.read", ""),
            ("files.read", "r0"),
            ("files.read", "R0 "),
            ("Files.read", "R0"),
            ("", "R0"),
            ("files.read\0", "R0"),
            ("files.read\n", "R0"),
        ] {
            assert_eq!(p.evaluate_raw(t, r, false), Decision::Deny, "{t:?} {r:?}");
        }
    }

    #[test]
    fn grant_can_be_tightened_later() {
        let mut p = Policy::new();
        p.grant(tool("a.b"), Decision::Allow);
        p.grant(tool("a.b"), Decision::Deny);
        assert_eq!(
            p.evaluate(&tool("a.b"), RiskClass::R0, false),
            Decision::Deny
        );
    }
}
