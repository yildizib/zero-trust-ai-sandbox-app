//! Which licenses a dependency may have.

/// Licenses that allow use in closed-source distribution without further duties on the app's own code.
/// `MPL-2.0` is here by the user's decision (2026-12-20): its duty covers only changes to the files of the package
/// itself, and Tauri's dependencies (`cssparser`, `selectors`, ...) have it.
pub const ALLOWED: &[&str] = &[
    "0BSD",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "CC0-1.0",
    "ISC",
    "MIT",
    "MPL-2.0",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "Unlicense",
    "Zlib",
];

/// Whether an SPDX expression can be satisfied with allowed licenses only.
/// `A OR B` needs one of them, `A AND B` needs both; an expression that cannot be read is not allowed.
pub fn is_allowed(expression: &str) -> bool {
    let text = expression
        .replace('/', " OR ")
        .replace('(', " ( ")
        .replace(')', " ) ");
    let mut parser = Parser {
        tokens: text.split_whitespace().collect(),
        at: 0,
        result: false,
    };
    parser.expression().is_some() && parser.at == parser.tokens.len() && parser.result
}

struct Parser<'a> {
    tokens: Vec<&'a str>,
    at: usize,
    result: bool,
}

impl Parser<'_> {
    fn expression(&mut self) -> Option<()> {
        self.term()?;
        while self.tokens.get(self.at) == Some(&"OR") {
            self.at += 1;
            let left = self.result;
            self.term()?;
            self.result |= left;
        }
        Some(())
    }

    fn term(&mut self) -> Option<()> {
        self.factor()?;
        while self.tokens.get(self.at) == Some(&"AND") {
            self.at += 1;
            let left = self.result;
            self.factor()?;
            self.result &= left;
        }
        Some(())
    }

    fn factor(&mut self) -> Option<()> {
        let token = *self.tokens.get(self.at)?;
        self.at += 1;
        if token == "(" {
            self.expression()?;
            if self.tokens.get(self.at) != Some(&")") {
                return None;
            }
            self.at += 1;
            return Some(());
        }
        if matches!(token, ")" | "OR" | "AND" | "WITH") {
            return None;
        }
        let id = token.trim_end_matches('+');
        if self.tokens.get(self.at) == Some(&"WITH") {
            self.tokens.get(self.at + 1)?;
            self.at += 2;
        }
        self.result = ALLOWED
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(id));
        Some(())
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::is_allowed;

    #[test]
    fn E01_C7_allowed_licenses_pass() {
        for expression in [
            "MIT",
            "MIT OR Apache-2.0",
            "MIT/Apache-2.0",
            "(MIT OR Apache-2.0) AND Unicode-3.0",
            "Apache-2.0 WITH LLVM-exception",
            "MPL-2.0",
            "MIT OR MPL-2.0",
            "MIT OR GPL-3.0-only",
            "GPL-3.0-only OR (MIT AND ISC)",
        ] {
            assert!(is_allowed(expression), "{expression}");
        }
    }

    #[test]
    fn E01_C7_other_licenses_are_rejected() {
        for expression in [
            "GPL-3.0-only",
            "AGPL-3.0-or-later",
            "LGPL-2.1",
            "EPL-2.0",
            "MPL-2.0 AND GPL-3.0-only",
            "GPL-3.0-only AND MIT",
            "MIT AND (GPL-3.0-only OR LGPL-3.0)",
            "SomethingNew-1.0",
        ] {
            assert!(!is_allowed(expression), "{expression}");
        }
    }

    #[test]
    fn E01_C7_an_unreadable_expression_is_rejected() {
        for expression in [
            "", "MIT OR", "OR MIT", "(MIT", "MIT)", "MIT MIT", "MIT WITH", "AND",
        ] {
            assert!(!is_allowed(expression), "{expression:?}");
        }
    }
}
