//! Reading Rust source files without comments and string contents.

use std::fs;
use std::path::{Path, PathBuf};

/// All `.rs` files below `folder`, except the build output.
pub fn rust_files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut open = vec![folder.to_owned()];
    while let Some(next) = open.pop() {
        let entries =
            fs::read_dir(&next).map_err(|error| format!("{}: {error}", next.display()))?;
        for entry in entries {
            let path = entry.map_err(|error| error.to_string())?.path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if path.is_dir() {
                if name != "target" && !name.starts_with('.') {
                    open.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The source without comments, and with every string and character literal replaced by a space.
pub fn code_only(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let at = |index: usize| chars.get(index).copied();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while let Some(c) = at(i) {
        match (c, at(i + 1)) {
            ('/', Some('/')) => {
                while at(i).is_some_and(|c| c != '\n') {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                let mut depth = 0;
                while i < chars.len() {
                    match (at(i), at(i + 1)) {
                        (Some('/'), Some('*')) => (depth, i) = (depth + 1, i + 2),
                        (Some('*'), Some('/')) => (depth, i) = (depth - 1, i + 2),
                        _ => i += 1,
                    }
                    if depth == 0 {
                        break;
                    }
                }
                out.push(' ');
            }
            ('"', _) => {
                i = end_of_string(&chars, i + 1);
                out.push(' ');
            }
            ('r', _) if raw_string_hashes(&chars, i).is_some() => {
                let hashes = raw_string_hashes(&chars, i).unwrap_or_default();
                i = end_of_raw_string(&chars, i + hashes + 2, hashes);
                out.push(' ');
            }
            ('\'', Some('\\')) => {
                i += 3;
                while at(i).is_some_and(|c| c != '\'') {
                    i += 1;
                }
                i += 1;
                out.push(' ');
            }
            ('\'', Some(_)) if at(i + 2) == Some('\'') => {
                i += 3;
                out.push(' ');
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// The names that follow `keyword` in `code`, for example the traits after `pub trait`.
pub fn words_after(code: &str, keyword: &str) -> Vec<String> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut found = Vec::new();
    let mut rest = code;
    while let Some(index) = rest.find(keyword) {
        let preceding = rest[..index].chars().next_back();
        rest = &rest[index + keyword.len()..];
        let name: String = rest
            .trim_start()
            .chars()
            .take_while(|c| is_word(*c))
            .collect();
        let spaced = rest.starts_with(char::is_whitespace);
        if !preceding.is_some_and(is_word) && spaced && !name.is_empty() {
            found.push(name);
        }
    }
    found
}

/// Whether `word` occurs in `text` as a whole word.
pub fn contains_word(text: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + word.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

/// Index after the closing quote of a string that starts at `start` (after the opening quote).
fn end_of_string(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while let Some(&c) = chars.get(i) {
        match c {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    chars.len()
}

/// Number of `#` of a raw string literal (`r"…"`, `r#"…"#`, `br"…"`) that starts with the `r` at `index`.
fn raw_string_hashes(chars: &[char], index: usize) -> Option<usize> {
    let before = index.checked_sub(1).and_then(|before| chars.get(before));
    if before.is_some_and(|c| (c.is_alphanumeric() || *c == '_') && *c != 'b') {
        return None;
    }
    let hashes = chars[index + 1..].iter().take_while(|c| **c == '#').count();
    (chars.get(index + 1 + hashes) == Some(&'"')).then_some(hashes)
}

fn end_of_raw_string(chars: &[char], start: usize, hashes: usize) -> usize {
    let closing: Vec<char> = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    (start..chars.len())
        .find(|&i| chars[i..].starts_with(&closing))
        .map_or(chars.len(), |i| i + closing.len())
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::{code_only, contains_word};

    fn has_unsafe(source: &str) -> bool {
        contains_word(&code_only(source), "unsafe")
    }

    #[test]
    fn E01_C6_unsafe_code_is_found() {
        assert!(has_unsafe("fn f() { unsafe { g() } }"));
        assert!(has_unsafe("unsafe fn f() {}"));
        assert!(has_unsafe("/* a */ unsafe impl Send for T {}"));
        assert!(has_unsafe("let a = 'x'; unsafe { }"));
    }

    #[test]
    fn E01_C6_the_word_in_comments_and_text_is_ignored() {
        assert!(!has_unsafe("// unsafe code is forbidden"));
        assert!(!has_unsafe("/// an `unsafe` word\nfn f() {}"));
        assert!(!has_unsafe(
            "/* outer /* nested unsafe */ unsafe */ fn f() {}"
        ));
        assert!(!has_unsafe("let a = \"unsafe \\\" unsafe\";"));
        assert!(!has_unsafe("let a = r#\"unsafe \" unsafe\"#;"));
        assert!(!has_unsafe("let a = '\"'; let b = \"unsafe\";"));
        assert!(!has_unsafe("let a = '\\''; let unsafe_value = 1;"));
    }

    #[test]
    fn E01_C6_lifetimes_do_not_hide_code() {
        assert!(has_unsafe("fn f<'a>(x: &'a str) { unsafe { } }"));
    }

    #[test]
    fn E01_C5_socket_types_are_found_as_whole_words() {
        let code = code_only("use std::net::TcpStream; // UdpSocket");
        assert!(contains_word(&code, "TcpStream"));
        assert!(!contains_word(&code, "UdpSocket"));
        assert!(!contains_word("MyTcpStreamWrapper", "TcpStream"));
    }
}
