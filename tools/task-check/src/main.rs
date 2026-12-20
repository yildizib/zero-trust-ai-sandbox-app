//! `task-check [--base <ref>]`: checks the change since `<ref>` (default `origin/develop`).

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut base = "origin/develop".to_owned();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match (argument.as_str(), arguments.next()) {
            ("--base", Some(value)) => base = value,
            _ => {
                eprintln!("usage: task-check [--base <ref>]");
                return ExitCode::from(2);
            }
        }
    }
    let root = Path::new(".");
    let result = task_check::problems(root, &base, &test_dirs(root))
        .and_then(|problems| Ok((problems, task_check::completed_count(root, &base)?)));
    match result {
        Ok((problems, _)) if !problems.is_empty() => {
            for problem in problems {
                println!("{problem}");
            }
            ExitCode::FAILURE
        }
        Ok((_, completed)) => {
            println!("task check: ok, {completed} sub-task(s) completed by this change");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("task check: {error}");
            ExitCode::from(2)
        }
    }
}

/// `TEST_DIRS` of `.devflow/qa.conf`, or the folders of the workspace.
fn test_dirs(root: &Path) -> Vec<String> {
    let conf = std::fs::read_to_string(root.join(".devflow/qa.conf")).unwrap_or_default();
    conf.lines()
        .find_map(|line| line.strip_prefix("TEST_DIRS="))
        .map(|value| {
            value
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"')
                .to_owned()
        })
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "crates tools".to_owned())
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}
