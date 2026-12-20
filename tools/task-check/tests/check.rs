//! Acceptance tests of the task check, run against small repositories made for each test.
#![allow(non_snake_case)] // criterion IDs in test names

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use task_check::problems;

/// A git repository with one commit (the base of the pull request) in a temporary folder.
struct Repo(PathBuf);

impl Repo {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("task-check-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        let repo = Self(path);
        repo.git(&["init", "--quiet"]);
        repo
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// The base of the pull request: everything written so far.
    fn commit_base(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "--quiet", "-m", "base"]);
    }

    fn problems(&self) -> Vec<String> {
        problems(&self.0, "HEAD", &["crates".to_owned()]).expect("run the task check")
    }

    fn run_binary(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_task-check"))
            .args(["--base", "HEAD"])
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const TASK: &str = "docs/plan/epics/E01-foundation/tasks/T01-one.md";

fn task(status: &str, criteria: &[&str]) -> String {
    let list: String = criteria.iter().map(|line| format!("- {line}\n")).collect();
    format!(
        "---\nid: T01\nepic: E01\ntitle: One\nstatus: {status}\nissue: 1\nbranch:\npr:\n---\n\
         ## Goal\nx\n\n## Acceptance criteria\n{list}\n## Out of scope\n- nothing (why: test)\n"
    )
}

fn test_file(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("#[test]\nfn {name}() {{}}\n"))
        .collect()
}

fn repo_with(before: &str, criteria: &[&str], tests: &[&str]) -> Repo {
    let repo = Repo::new();
    repo.write(TASK, &task(before, criteria));
    repo.write("crates/a/tests/t.rs", &test_file(tests));
    repo.commit_base();
    repo
}

#[test]
fn E01_C21_completing_a_task_with_an_untested_criterion_fails() {
    let repo = repo_with(
        "in_progress",
        &["E01-C1: first", "E01-C2: second"],
        &["E01_C1_first_is_proven"],
    );
    repo.write(
        TASK,
        &task("completed", &["E01-C1: first", "E01-C2: second"]),
    );

    let problems = repo.problems();

    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(
        problems[0].contains("E01-C2") && problems[0].contains("T01-one.md"),
        "{problems:#?}"
    );
}

#[test]
fn E01_C21_the_binary_exits_with_an_error_and_names_the_criterion() {
    let repo = repo_with("in_progress", &["E01-C2: second"], &[]);
    repo.write(TASK, &task("completed", &["E01-C2: second"]));

    let output = repo.run_binary();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("E01-C2"));
}

#[test]
fn E01_C21_a_manual_criterion_needs_no_test() {
    let repo = repo_with("in_progress", &["E01-C3 [manual]: you look at it"], &[]);
    repo.write(
        TASK,
        &task("completed", &["E01-C3 [manual]: you look at it"]),
    );

    assert_eq!(repo.problems(), Vec::<String>::new());
}

#[test]
fn E01_C21_a_name_in_a_comment_does_not_count() {
    let repo = Repo::new();
    repo.write(TASK, &task("in_progress", &["E01-C4: fourth"]));
    repo.write(
        "crates/a/tests/t.rs",
        "// E01_C4_would_prove_it\n#[test]\nfn other() {}\n",
    );
    repo.commit_base();
    repo.write(TASK, &task("completed", &["E01-C4: fourth"]));

    assert_eq!(repo.problems().len(), 1);
}

#[test]
fn E01_C21_the_test_of_c10_does_not_prove_c1() {
    let repo = repo_with(
        "in_progress",
        &["E01-C1: first"],
        &["E01_C10_other_criterion"],
    );
    repo.write(TASK, &task("completed", &["E01-C1: first"]));

    assert_eq!(repo.problems().len(), 1);
}

#[test]
fn E01_C21_a_task_that_is_new_and_already_completed_is_checked_too() {
    let repo = Repo::new();
    repo.write("README.md", "x\n");
    repo.commit_base();
    repo.write(TASK, &task("completed", &["E01-C5: fifth"]));

    assert_eq!(repo.problems().len(), 1);
}

#[test]
fn E01_C21_every_criterion_with_its_test_passes() {
    let repo = repo_with(
        "in_progress",
        &["E01-C1: first", "E01-C2: second"],
        &["E01_C1_one", "E01_C2"],
    );
    repo.write(
        TASK,
        &task("completed", &["E01-C1: first", "E01-C2: second"]),
    );

    assert_eq!(repo.problems(), Vec::<String>::new());
    assert!(repo.run_binary().status.success());
}

#[test]
fn E01_C22_a_pull_request_that_completes_no_task_passes() {
    let repo = repo_with("in_progress", &["E01-C1: first"], &[]);
    repo.write("docs/notes.md", "something else\n");

    assert_eq!(repo.problems(), Vec::<String>::new());
    assert!(repo.run_binary().status.success());
}

#[test]
fn E01_C22_a_task_that_was_completed_before_is_not_checked_again() {
    let repo = repo_with("completed", &["E01-C1: first"], &[]);
    repo.write(
        TASK,
        &task("completed", &["E01-C1: first", "E01-C9: added later"]),
    );

    assert_eq!(repo.problems(), Vec::<String>::new());
}

#[test]
fn E01_C22_a_task_that_stays_in_progress_passes_with_untested_criteria() {
    let repo = repo_with("created", &["E01-C1: first"], &[]);
    repo.write(TASK, &task("in_progress", &["E01-C1: first"]));

    assert_eq!(repo.problems(), Vec::<String>::new());
}

#[test]
fn E01_C21_a_test_after_a_string_with_a_comment_marker_is_still_found() {
    let repo = Repo::new();
    repo.write(TASK, &task("in_progress", &["E01-C6: sixth"]));
    repo.write(
        "crates/a/tests/t.rs",
        "const GLOB: &str = \"crates/*\";\n#[test]\nfn E01_C6_found() {}\n",
    );
    repo.commit_base();
    repo.write(TASK, &task("completed", &["E01-C6: sixth"]));

    assert_eq!(repo.problems(), Vec::<String>::new());
}
