//! Acceptance tests of the local grants of the Claude guard (`.devflow/scripts/hooks/claude-guard.py`,
//! `grants.py`, docs/devflow-local-patches.md). The guard runs in a throw-away repository with a copy of the
//! kit scripts, its own `.claude/settings.json` and a fake `gh`.
#![cfg(unix)]
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::TempFolder;
use serde_json::json;
use workspace_checks::workspace_root;

/// Every ask rule `grants.py` manages, and the grant that removes it.
const RULES: &[(&str, &[&str])] = &[
    ("issue-open", &["Bash(gh issue create:*)"]),
    ("pr-open", &["Bash(gh pr create:*)"]),
    ("pr-merge", &["Bash(gh pr merge:*)"]),
    ("issue-close", &["Bash(gh issue close:*)"]),
    ("push", &["Bash(git push:*)"]),
    ("pr-close", &["Bash(gh pr close:*)"]),
    ("pr-edit", &["Bash(gh pr edit:*)", "Bash(gh pr comment:*)"]),
    (
        "issue-edit",
        &["Bash(gh issue edit:*)", "Bash(gh issue comment:*)"],
    ),
];

#[derive(Debug, PartialEq)]
enum Outcome {
    Pass,
    Ask,
    Block,
}

struct Sandbox {
    _temp: TempFolder,
    repo: PathBuf,
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .expect("start git");
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

impl Sandbox {
    /// `granted` are the grants given: their ask rules are missing from the settings.
    fn new(granted: &[&str], branch: &str) -> Self {
        let temp = TempFolder::new("workspace-checks-guard");
        let repo = temp.0.join("repo");
        copy_dir(
            &workspace_root().join(".devflow/scripts"),
            &repo.join(".devflow/scripts"),
        );
        fs::create_dir_all(repo.join(".claude")).unwrap();
        let ask: Vec<&str> = RULES
            .iter()
            .filter(|(name, _)| !granted.contains(name))
            .flat_map(|(_, rules)| rules.iter().copied())
            .collect();
        fs::write(
            repo.join(".claude/settings.json"),
            json!({"permissions": {"ask": ask}}).to_string(),
        )
        .unwrap();
        let bin = temp.0.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("gh"), "#!/bin/sh\ncat \"$FAKE_GH_JSON\"\n").unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(bin.join("gh"))
            .status()
            .unwrap();
        git(&repo, &["init", "-q", "-b", branch]);
        Self { _temp: temp, repo }
    }

    fn on_branch(&self, branch: &str) {
        git(
            &self.repo,
            &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")],
        );
    }

    fn guard_with(&self, command: &str, session: &str, event: &str, response: &str) -> Outcome {
        let bin = self.repo.parent().unwrap().join("bin");
        let json_file = self.repo.parent().unwrap().join("gh.json");
        if !json_file.exists() {
            fs::write(
                &json_file,
                r#"{"state":"OPEN","baseRefName":"develop","mergedAt":null}"#,
            )
            .unwrap();
        }
        let mut child = Command::new("python3")
            .arg(self.repo.join(".devflow/scripts/hooks/claude-guard.py"))
            .current_dir(&self.repo)
            .env(
                "PATH",
                format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
            )
            .env("FAKE_GH_JSON", &json_file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the guard");
        let input = json!({
            "hook_event_name": event,
            "session_id": session,
            "cwd": self.repo,
            "tool_input": {"command": command},
            "tool_response": {"stdout": response},
        });
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.to_string().as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        match output.status.code() {
            Some(2) => Outcome::Block,
            Some(0) if stdout.contains("\"permissionDecision\": \"ask\"") => Outcome::Ask,
            Some(0) => Outcome::Pass,
            other => panic!("the guard ended with {other:?}: {output:?}"),
        }
    }

    fn guard(&self, command: &str) -> Outcome {
        self.guard_with(command, "s1", "PreToolUse", "")
    }

    /// The session `session` opened `url` with `command` (what the PostToolUse hook records).
    fn opened(&self, session: &str, command: &str, url: &str) {
        self.guard_with(command, session, "PostToolUse", &format!("{url}\n"));
    }

    fn merged_pr(&self) {
        fs::write(
            self.repo.parent().unwrap().join("gh.json"),
            r#"{"state":"MERGED","baseRefName":"develop","mergedAt":"2026-12-20T00:00:00Z"}"#,
        )
        .unwrap();
    }
}

const URL: &str = "https://github.com/someone/project";

#[test]
fn E01_C34_push_with_the_grant_passes_for_one_feature_branch() {
    let sandbox = Sandbox::new(&["push"], "feature/5/work");
    for command in [
        "git push",
        "git push origin",
        "git push origin HEAD",
        "git push -u origin feature/5/work",
        "git push --set-upstream origin feature/5/work",
        "git push -q origin feature/9/other",
    ] {
        assert_eq!(sandbox.guard(command), Outcome::Pass, "{command}");
    }
}

#[test]
fn E01_C34_push_without_the_grant_asks() {
    let sandbox = Sandbox::new(&[], "feature/5/work");
    assert_eq!(
        sandbox.guard("git push -u origin feature/5/work"),
        Outcome::Ask
    );
}

#[test]
fn E01_C34_push_keeps_the_old_answer_for_every_other_form_even_with_the_grant() {
    let sandbox = Sandbox::new(&["push"], "feature/5/work");
    for (command, expected) in [
        ("git push --force origin feature/5/work", Outcome::Block),
        (
            "git push --force-with-lease origin feature/5/work",
            Outcome::Block,
        ),
        ("git push -f origin feature/5/work", Outcome::Block),
        ("git push origin +feature/5/work", Outcome::Block),
        ("git push --mirror origin", Outcome::Block),
        ("git push --all origin", Outcome::Block),
        ("git push --delete origin feature/5/work", Outcome::Ask),
        ("git push origin :feature/5/work", Outcome::Ask),
        ("git push --tags origin", Outcome::Ask),
        ("git push origin v1.0.0", Outcome::Ask),
        ("git push origin refs/tags/v1.0.0", Outcome::Ask),
        ("git push --follow-tags origin feature/5/work", Outcome::Ask),
        ("git push origin feature/5/a feature/5/b", Outcome::Ask),
        ("git push upstream feature/5/work", Outcome::Ask),
        ("git push origin feature/5/work:other", Outcome::Ask),
        ("git push origin topic", Outcome::Ask),
        (
            "git -c push.default=current push origin feature/5/work",
            Outcome::Pass,
        ),
    ] {
        assert_eq!(sandbox.guard(command), expected, "{command}");
    }
}

#[test]
fn E01_C34_push_to_a_protected_branch_is_blocked_with_every_grant() {
    let all: Vec<&str> = RULES.iter().map(|(name, _)| *name).collect();
    let sandbox = Sandbox::new(&all, "feature/5/work");
    for target in [
        "main",
        "develop",
        "gh-pages",
        "refs/heads/gh-pages",
        "HEAD:develop",
    ] {
        let command = format!("git push origin {target}");
        assert_eq!(sandbox.guard(&command), Outcome::Block, "{command}");
    }
    for branch in ["main", "develop", "gh-pages"] {
        sandbox.on_branch(branch);
        for command in [
            "git push",
            "git push origin HEAD",
            "git push -u origin HEAD",
        ] {
            assert_eq!(
                sandbox.guard(command),
                Outcome::Block,
                "{command} on {branch}"
            );
        }
    }
}

#[test]
fn E01_C35_pr_close_passes_only_for_an_open_pr_into_develop_of_this_session() {
    let sandbox = Sandbox::new(&["pr-close"], "feature/5/work");
    sandbox.opened(
        "s1",
        "gh pr create --base develop",
        &format!("{URL}/pull/7"),
    );

    assert_eq!(sandbox.guard("gh pr close 7"), Outcome::Pass);
    assert_eq!(
        sandbox.guard("gh pr close 7 --comment 'superseded'"),
        Outcome::Pass
    );
    assert_eq!(
        sandbox.guard("gh pr close 8"),
        Outcome::Ask,
        "not opened by the session"
    );
    assert_eq!(sandbox.guard("gh pr close"), Outcome::Ask, "no number");
    assert_eq!(sandbox.guard("gh pr close 7 --delete-branch"), Outcome::Ask);
    assert_eq!(sandbox.guard("gh pr close 7 -R other/repo"), Outcome::Ask);
    assert_eq!(
        sandbox.guard_with("gh pr close 7", "s2", "PreToolUse", ""),
        Outcome::Ask,
        "another session"
    );
    sandbox.merged_pr();
    assert_eq!(
        sandbox.guard("gh pr close 7"),
        Outcome::Ask,
        "already merged"
    );
}

#[test]
fn E01_C35_a_pr_closed_by_a_session_that_did_not_open_it_asks_even_with_all_grants() {
    let all: Vec<&str> = RULES.iter().map(|(name, _)| *name).collect();
    let sandbox = Sandbox::new(&all, "feature/5/work");
    assert_eq!(sandbox.guard("gh pr close 3"), Outcome::Ask);
}

#[test]
fn E01_C36_pr_edit_and_comment_pass_only_for_title_body_and_comments_of_this_session() {
    let sandbox = Sandbox::new(&["pr-edit"], "feature/5/work");
    sandbox.opened(
        "s1",
        "gh pr create --base develop",
        &format!("{URL}/pull/7"),
    );

    for command in [
        "gh pr edit 7 --title 'New title'",
        "gh pr edit 7 --body-file notes.md",
        "gh pr edit 7 -t x -b y",
        "gh pr comment 7 --body 'checks are green'",
        "gh pr comment 7 -F reply.md",
    ] {
        assert_eq!(sandbox.guard(command), Outcome::Pass, "{command}");
    }
    for command in [
        "gh pr edit 7 --base main",
        "gh pr edit 7 -B main",
        "gh pr edit 7 --add-reviewer someone",
        "gh pr edit 7 --add-label bug",
        "gh pr edit 8 --title x",
        "gh pr edit --title x",
        "gh pr comment 7 --edit-last",
        "gh pr comment 7 --delete-last",
        "gh pr comment 8 --body x",
    ] {
        assert_eq!(sandbox.guard(command), Outcome::Ask, "{command}");
    }
    assert_eq!(
        sandbox.guard_with("gh pr edit 7 --title x", "s2", "PreToolUse", ""),
        Outcome::Ask
    );
}

#[test]
fn E01_C37_issue_edit_and_comment_pass_only_for_title_body_and_comments_of_this_session() {
    let sandbox = Sandbox::new(&["issue-edit"], "feature/5/work");
    sandbox.opened(
        "s1",
        "gh issue create --title x",
        &format!("{URL}/issues/12"),
    );

    for command in [
        "gh issue edit 12 --title 'Clearer title'",
        "gh issue edit 12 --body-file issue.md",
        "gh issue comment 12 --body 'done in the PR'",
    ] {
        assert_eq!(sandbox.guard(command), Outcome::Pass, "{command}");
    }
    for command in [
        "gh issue edit 12 --add-assignee someone",
        "gh issue edit 12 --milestone v1",
        "gh issue edit 73 --body x",
        "gh issue comment 73 --body x",
        "gh issue comment 12 --edit-last",
        "gh issue edit 12 --title x -R other/repo",
    ] {
        assert_eq!(sandbox.guard(command), Outcome::Ask, "{command}");
    }
    assert_eq!(
        sandbox.guard_with("gh issue edit 12 --title x", "s2", "PreToolUse", ""),
        Outcome::Ask
    );
    // A PR number is not an issue number.
    sandbox.opened(
        "s1",
        "gh pr create --base develop",
        &format!("{URL}/pull/20"),
    );
    assert_eq!(sandbox.guard("gh issue edit 20 --title x"), Outcome::Ask);
}

#[test]
fn E01_C38_commits_on_protected_branches_are_blocked_by_the_guard() {
    let all: Vec<&str> = RULES.iter().map(|(name, _)| *name).collect();
    let sandbox = Sandbox::new(&all, "feature/5/work");
    for branch in ["main", "develop", "gh-pages"] {
        sandbox.on_branch(branch);
        git(
            &sandbox.repo,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.test",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "first",
            ],
        );
        for command in [
            "git commit -m x",
            "git merge feature/5/work",
            "git cherry-pick abc",
        ] {
            assert_eq!(
                sandbox.guard(command),
                Outcome::Block,
                "{command} on {branch}"
            );
        }
        git(
            &sandbox.repo,
            &["update-ref", "-d", &format!("refs/heads/{branch}")],
        );
    }
}

#[test]
fn E01_C38_git_hooks_block_commits_and_pushes_to_protected_branches() {
    let sandbox = Sandbox::new(&[], "feature/5/work");
    let hooks = sandbox.repo.join(".devflow/scripts/hooks");
    let status = |hook: &str, stdin: &str| {
        let mut child = Command::new("bash")
            .arg(hooks.join(hook))
            .current_dir(&sandbox.repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait().unwrap().code()
    };
    git(
        &sandbox.repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.test",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "first",
        ],
    );
    for branch in ["main", "develop", "gh-pages"] {
        git(&sandbox.repo, &["branch", "-f", branch, "feature/5/work"]);
        sandbox.on_branch(branch);
        assert_eq!(status("pre-commit", ""), Some(1), "pre-commit on {branch}");
        assert_eq!(
            status("prepare-commit-msg", ""),
            Some(1),
            "prepare-commit-msg on {branch}"
        );
        let line = format!("refs/heads/work abc refs/heads/{branch} def\n");
        assert_eq!(status("pre-push", &line), Some(1), "pre-push to {branch}");
    }
    sandbox.on_branch("feature/5/work");
    assert_eq!(
        status(
            "pre-push",
            "refs/heads/work abc refs/heads/feature/5/work def\n"
        ),
        Some(0)
    );
    assert_eq!(status("prepare-commit-msg", ""), Some(0));
}

#[test]
fn E01_C38_the_rules_that_stay_closed_are_still_closed() {
    let all: Vec<&str> = RULES.iter().map(|(name, _)| *name).collect();
    let sandbox = Sandbox::new(&all, "feature/5/work");
    // The merge of a PR that changes the agent's own rules is never the agent's (checked in the guard source).
    let guard =
        fs::read_to_string(sandbox.repo.join(".devflow/scripts/hooks/claude-guard.py")).unwrap();
    assert!(guard.contains("it changes the agent's own rules"));
    assert!(guard.contains(r"\.github/|\.devflow/"));
    // Tags and releases: no grant manages them. (`.claude/` is not in the repository, so its file is not read.)
    let grants = Command::new("python3")
        .arg(sandbox.repo.join(".devflow/scripts/grants.py"))
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&grants.stdout);
    let names: Vec<&str> = listed
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(
        !names
            .iter()
            .any(|n| n.contains("tag") || n.contains("release")),
        "{names:?}"
    );
    assert_eq!(sandbox.guard("gh release create v1.0.0"), Outcome::Ask);
    assert_eq!(
        sandbox.guard("python3 .devflow/scripts/grants.py grant push"),
        Outcome::Block
    );
}

#[test]
fn E01_C39_grants_lists_the_new_permissions_and_still_needs_a_terminal() {
    let sandbox = Sandbox::new(&["push", "pr-edit"], "feature/5/work");
    let grants = sandbox.repo.join(".devflow/scripts/grants.py");
    let show = Command::new("python3").arg(&grants).output().unwrap();
    let text = String::from_utf8_lossy(&show.stdout);
    let line = |name: &str| {
        text.lines()
            .find(|l| l.starts_with(name))
            .unwrap_or_else(|| panic!("{name} missing:\n{text}"))
            .to_owned()
    };

    assert!(
        line("push").contains(" granted ") && line("push").contains("main, develop or gh-pages")
    );
    assert!(line("pr-edit").contains(" granted ") && line("pr-edit").contains("never its base"));
    assert!(
        line("pr-close").contains("not granted") && line("pr-close").contains("open, unmerged PR")
    );
    assert!(line("issue-edit").contains("not granted") && line("issue-edit").contains("opened"));

    let grant = Command::new("python3")
        .args([
            grants.to_str().unwrap(),
            "grant",
            "push",
            "pr-close",
            "pr-edit",
            "issue-edit",
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!grant.status.success());
    assert!(String::from_utf8_lossy(&grant.stderr).contains("only the user changes permissions"));
}
