//! Proof that `vendor/` holds the published packages of `Cargo.lock` and nothing else.
//!
//! The privacy scan skips `vendor/`, and cargo itself does not notice an additional file there.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const CHECKSUM_FILE: &str = ".cargo-checksum.json";

/// Compares `vendor/` below `root` with `Cargo.lock` and the file list of each package.
/// Returns one line for each difference.
pub fn vendor_problems(root: &Path) -> Result<Vec<String>, String> {
    let vendor = root.join("vendor");
    let packages = locked_packages(&read(&root.join("Cargo.lock"))?);
    let mut problems = Vec::new();
    for entry in entries(&vendor)? {
        if !packages.contains_key(&entry) {
            problems.push(format!("vendor/{entry}: not in Cargo.lock"));
        }
    }
    for (folder, checksum) in &packages {
        if vendor.join(folder).is_dir() {
            check_package(&vendor, folder, checksum, &mut problems)?;
        } else {
            problems.push(format!("vendor/{folder}: missing"));
        }
    }
    Ok(problems)
}

fn check_package(
    vendor: &Path,
    folder: &str,
    checksum: &str,
    problems: &mut Vec<String>,
) -> Result<(), String> {
    let path = vendor.join(folder);
    let list: Value = serde_json::from_str(&read(&path.join(CHECKSUM_FILE))?)
        .map_err(|error| format!("vendor/{folder}/{CHECKSUM_FILE}: {error}"))?;
    if list["package"] != checksum {
        problems.push(format!("vendor/{folder}: checksum differs from Cargo.lock"));
    }
    let listed = list["files"]
        .as_object()
        .ok_or_else(|| format!("vendor/{folder}/{CHECKSUM_FILE}: no file list"))?;

    let mut present = BTreeSet::new();
    collect_files(&path, "", &mut present)?;
    present.remove(CHECKSUM_FILE);
    for file in &present {
        if !listed.contains_key(file) {
            problems.push(format!("vendor/{folder}/{file}: not part of the package"));
        }
    }
    for file in listed.keys().filter(|file| !present.contains(*file)) {
        problems.push(format!("vendor/{folder}/{file}: missing"));
    }
    let known: Vec<&str> = listed
        .keys()
        .filter(|file| present.contains(*file))
        .map(String::as_str)
        .collect();
    for (file, hash) in known.iter().zip(sha256(&path, &known)?) {
        if listed[*file] != hash.as_str() {
            problems.push(format!("vendor/{folder}/{file}: changed"));
        }
    }
    Ok(())
}

/// Folder name in `vendor/` to checksum, for every package that does not belong to the workspace.
fn locked_packages(lock: &str) -> BTreeMap<String, String> {
    let field = |block: &str, name: &str| {
        let start = format!("{name} = \"");
        block
            .lines()
            .find_map(|line| line.strip_prefix(&start)?.strip_suffix('"'))
            .map(str::to_owned)
    };
    lock.split("[[package]]")
        .skip(1)
        .filter(|block| field(block, "source").is_some())
        .filter_map(|block| {
            let folder = format!("{}-{}", field(block, "name")?, field(block, "version")?);
            Some((folder, field(block, "checksum").unwrap_or_default()))
        })
        .collect()
}

/// Adds the paths of all files below `folder`. A symbolic link counts as a file.
fn collect_files(folder: &Path, prefix: &str, found: &mut BTreeSet<String>) -> Result<(), String> {
    for name in entries(folder)? {
        let path = folder.join(&name);
        let kind = fs::symlink_metadata(&path).map_err(|error| describe(&path, &error))?;
        if kind.is_dir() {
            collect_files(&path, &format!("{prefix}{name}/"), found)?;
        } else {
            found.insert(format!("{prefix}{name}"));
        }
    }
    Ok(())
}

/// SHA-256 of each file, in the given order. Uses the system tool, so that no crypto package is needed yet.
fn sha256(folder: &Path, files: &[&str]) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let output = Command::new("shasum")
        .args(["-a", "256", "--"])
        .args(files)
        .current_dir(folder)
        .output()
        .map_err(|error| format!("cannot start shasum: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    // A line starts with a backslash when the file name contains an escaped character.
    let hashes: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim_start_matches('\\').chars().take(64).collect())
        .collect();
    if hashes.len() == files.len() {
        Ok(hashes)
    } else {
        Err("unexpected output of shasum".to_owned())
    }
}

fn entries(folder: &Path) -> Result<Vec<String>, String> {
    fs::read_dir(folder)
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(|error| describe(folder, &error))
        .map(|list| {
            list.iter()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| describe(path, &error))
}

fn describe(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}
