//! Checks on the structure of the workspace. Not part of the app.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

mod vendored;

pub use vendored::vendor_problems;

/// The only crate that may depend on Tauri.
pub const SHELL_CRATE: &str = "app-tauri";

/// Root folder of the workspace.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Package graph of a workspace, as resolved by cargo for all targets and features.
#[derive(Debug, Default)]
pub struct Graph {
    /// Package ID to package name.
    pub names: BTreeMap<String, String>,
    /// IDs of the packages that belong to the workspace.
    pub members: BTreeSet<String>,
    /// Package ID to the IDs of its direct dependencies (normal, build and dev).
    pub dependencies: BTreeMap<String, Vec<String>>,
}

impl Graph {
    /// Asks cargo for the graph of the workspace at `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version=1", "--all-features"])
            .args(["--locked", "--offline"])
            .current_dir(root)
            .output()
            .map_err(|error| format!("cannot start cargo: {error}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        let metadata = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
        Self::from_metadata(&metadata).ok_or_else(|| "unexpected cargo metadata".to_owned())
    }

    fn from_metadata(metadata: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().map(str::to_owned);
        let mut graph = Self::default();
        for package in metadata["packages"].as_array()? {
            graph
                .names
                .insert(text(&package["id"])?, text(&package["name"])?);
        }
        for member in metadata["workspace_members"].as_array()? {
            graph.members.insert(text(member)?);
        }
        for node in metadata["resolve"]["nodes"].as_array()? {
            let dependencies = node["dependencies"].as_array()?.iter().map(text);
            graph
                .dependencies
                .insert(text(&node["id"])?, dependencies.collect::<Option<_>>()?);
        }
        Some(graph)
    }

    /// Names of the workspace packages.
    pub fn member_names(&self) -> Vec<&str> {
        self.members.iter().map(|id| self.name(id)).collect()
    }

    /// Workspace packages other than the shell that reach Tauri, directly or through another package.
    pub fn tauri_outside_shell(&self) -> Vec<&str> {
        self.members
            .iter()
            .filter(|id| self.name(id) != SHELL_CRATE)
            .filter(|id| self.reaches(id, is_tauri))
            .map(|id| self.name(id))
            .collect()
    }

    fn name(&self, id: &str) -> &str {
        &self.names[id]
    }

    fn reaches(&self, start: &str, matches: fn(&str) -> bool) -> bool {
        let mut seen = BTreeSet::new();
        let mut open = vec![start];
        while let Some(id) = open.pop() {
            for next in self.dependencies.get(id).into_iter().flatten() {
                if matches(self.name(next)) {
                    return true;
                }
                if seen.insert(next) {
                    open.push(next);
                }
            }
        }
        false
    }
}

fn is_tauri(name: &str) -> bool {
    name == "tauri" || name.starts_with("tauri-")
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::*;

    fn graph(members: &[&str], edges: &[(&str, &str)]) -> Graph {
        let mut graph = Graph::default();
        for name in members {
            graph.members.insert((*name).to_owned());
        }
        for name in members.iter().chain(edges.iter().flat_map(|(a, b)| [a, b])) {
            graph.names.insert((*name).to_owned(), (*name).to_owned());
        }
        for (from, to) in edges {
            let dependencies = graph.dependencies.entry((*from).to_owned()).or_default();
            dependencies.push((*to).to_owned());
        }
        graph
    }

    #[test]
    fn E01_C3_tauri_is_found_behind_another_package() {
        let graph = graph(
            &["vault", "policy"],
            &[("vault", "helper"), ("helper", "tauri-utils")],
        );
        assert_eq!(graph.tauri_outside_shell(), ["vault"]);
    }

    #[test]
    fn E01_C3_a_core_crate_cannot_use_the_shell() {
        let graph = graph(
            &["app", "app-tauri"],
            &[("app", "app-tauri"), ("app-tauri", "tauri")],
        );
        assert_eq!(graph.tauri_outside_shell(), ["app"]);
    }

    #[test]
    fn E01_C3_the_shell_may_use_tauri() {
        let graph = graph(
            &["app", "app-tauri"],
            &[("app-tauri", "app"), ("app-tauri", "tauri")],
        );
        assert!(graph.tauri_outside_shell().is_empty());
    }
}
