//! Fails a pull request that completes a sub-task with a criterion that has no tagged test.
//!
//! A sub-task is completed by a change when its file says `status: completed` and the base of
//! the change did not. Each automatic criterion of such a task needs a test whose name carries
//! the criterion ID (`E01-C1` is written `E01_C1` in a Rust name). A criterion marked
//! `[manual]` needs none.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Folder of the plan, relative to the root of the repository.
const EPICS: &str = "docs/plan/epics";

struct Task {
    /// Path relative to the root, with `/`.
    file: String,
    status: String,
    /// IDs of the criteria that need a test.
    automatic: Vec<String>,
}

/// The problems of the change since `base`: one line for each criterion without a test.
/// `test_dirs` are the folders (relative to `root`) that hold the tests.
pub fn problems(root: &Path, base: &str, test_dirs: &[String]) -> Result<Vec<String>, String> {
    let tests = test_names(root, test_dirs)?;
    let mut problems = Vec::new();
    for task in completed_by_change(root, base)? {
        for id in &task.automatic {
            if !tests.iter().any(|name| names_criterion(name, id)) {
                problems.push(format!(
                    "{}: {id} has no test with its ID in the name, but the task is completed",
                    task.file
                ));
            }
        }
    }
    Ok(problems)
}

/// Number of sub-tasks the change completes.
pub fn completed_count(root: &Path, base: &str) -> Result<usize, String> {
    Ok(completed_by_change(root, base)?.len())
}

fn completed_by_change(root: &Path, base: &str) -> Result<Vec<Task>, String> {
    let mut completed = Vec::new();
    for file in task_files(root)? {
        let shown = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let task = parse(
            &shown,
            &fs::read_to_string(&file).map_err(|e| format!("{shown}: {e}"))?,
        );
        if task.status != "completed" {
            continue;
        }
        let before = git_show(root, base, &shown)?.map(|text| parse(&shown, &text));
        if before.is_none_or(|before| before.status != "completed") {
            completed.push(task);
        }
    }
    Ok(completed)
}

/// `docs/plan/epics/*/tasks/*.md`, in a fixed order.
fn task_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let epics = root.join(EPICS);
    let Ok(epics) = fs::read_dir(&epics) else {
        return Ok(files);
    };
    for epic in epics.flatten() {
        let Ok(tasks) = fs::read_dir(epic.path().join("tasks")) else {
            continue;
        };
        files.extend(
            tasks
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|extension| extension == "md")),
        );
    }
    files.sort();
    Ok(files)
}

/// The content of `path` at `base`, or `None` when the file did not exist there.
fn git_show(root: &Path, base: &str, path: &str) -> Result<Option<String>, String> {
    let output = Command::new("git")
        .args(["show", &format!("{base}:{path}")])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot start git: {error}"))?;
    if output.status.success() {
        return Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned()));
    }
    // A missing file is a new task; a missing base is a mistake the caller must see.
    let rev = Command::new("git")
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{base}^{{commit}}"),
        ])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot start git: {error}"))?;
    if rev.status.success() {
        Ok(None)
    } else {
        Err(format!("the base {base} does not exist"))
    }
}

fn parse(file: &str, text: &str) -> Task {
    let mut status = String::new();
    let mut automatic = Vec::new();
    let mut in_front_matter = false;
    let mut seen_front_matter = false;
    for line in text.lines() {
        if line.trim() == "---" {
            in_front_matter = !seen_front_matter;
            seen_front_matter = true;
        } else if in_front_matter {
            if let Some(value) = line.strip_prefix("status:") {
                status = value.trim().to_owned();
            }
        } else if let Some(item) = line.strip_prefix("- ")
            && let Some((id, manual)) = criterion(item)
            && !manual
        {
            automatic.push(id);
        }
    }
    Task {
        file: file.to_owned(),
        status,
        automatic,
    }
}

/// The ID and the `[manual]` mark of a line such as `E01-C1 [manual]: text`.
fn criterion(item: &str) -> Option<(String, bool)> {
    let (head, _) = item.split_once(':')?;
    let (id, mark) = match head.split_once(' ') {
        Some((id, mark)) => (id, mark.trim()),
        None => (head, ""),
    };
    let (epic, number) = id.split_once("-C")?;
    let valid = epic.starts_with('E')
        && epic.len() > 1
        && epic[1..].chars().all(|c| c.is_ascii_digit())
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit());
    valid.then(|| (id.to_owned(), mark == "[manual]"))
}

/// Names of the tests (functions of Rust files, any word of TypeScript files) in `dirs`.
fn test_names(root: &Path, dirs: &[String]) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for dir in dirs {
        collect(&root.join(dir), &mut names)?;
    }
    Ok(names)
}

fn collect(folder: &Path, names: &mut Vec<String>) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" && name != "node_modules" && !name.starts_with('.') {
                collect(&path, names)?;
            }
            continue;
        }
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(extension, "rs" | "ts" | "tsx") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if extension == "rs" {
            names.extend(words_after(&workspace_checks::code_only(&text), "fn"));
        } else {
            names.extend(
                without_comment_lines(&text)
                    .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
                    .map(str::to_owned),
            );
        }
    }
    Ok(())
}

/// The words that follow `keyword` as a whole word.
fn words_after(code: &str, keyword: &str) -> Vec<String> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut found = Vec::new();
    let mut rest = code;
    while let Some(index) = rest.find(keyword) {
        let before = rest[..index].chars().next_back();
        rest = &rest[index + keyword.len()..];
        let name: String = rest
            .trim_start()
            .chars()
            .take_while(|c| is_word(*c))
            .collect();
        if !before.is_some_and(is_word) && rest.starts_with(char::is_whitespace) && !name.is_empty()
        {
            found.push(name);
        }
    }
    found
}

/// The lines of a TypeScript file that are not whole-line comments. Test names are strings
/// there, so strings are kept.
fn without_comment_lines(text: &str) -> String {
    text.lines()
        .filter(|line| {
            let line = line.trim_start();
            !(line.starts_with("//") || line.starts_with("/*") || line.starts_with('*'))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a test name carries the criterion ID: `E01-C1` as `E01_C1` (Rust) or `E01-C1`
/// (TypeScript), not as the start of a longer number such as `E01-C10`.
fn names_criterion(name: &str, id: &str) -> bool {
    [id.replace('-', "_"), id.to_owned()].iter().any(|tag| {
        name.match_indices(tag.as_str()).any(|(start, _)| {
            let before = name[..start].chars().next_back();
            let after = name[start + tag.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(|c| c.is_ascii_digit())
        })
    })
}
