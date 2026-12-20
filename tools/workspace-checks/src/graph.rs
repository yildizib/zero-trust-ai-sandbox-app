//! The package graph of a workspace, as cargo resolves it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The only crate that may depend on Tauri.
pub const SHELL_CRATE: &str = "app-tauri";

/// Where a dependency is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DependencyKind {
    /// Part of the normal build.
    #[default]
    Normal,
    /// Only for tests, examples and benchmarks.
    Dev,
    /// Only for the build script.
    Build,
}

/// A dependency as written in the manifest of a package.
#[derive(Debug, Clone, Default)]
pub struct Declared {
    pub name: String,
    pub features: Vec<String>,
    pub kind: DependencyKind,
}

#[derive(Debug, Clone, Default)]
pub struct Package {
    pub name: String,
    /// SPDX expression from the manifest, if there is one.
    pub license: Option<String>,
    /// Folder of the manifest.
    pub folder: PathBuf,
    /// Belongs to the workspace, as opposed to being third-party code.
    pub member: bool,
    pub declared: Vec<Declared>,
}

/// All packages of a workspace and what depends on what.
#[derive(Debug, Default)]
pub struct Graph {
    pub root: PathBuf,
    /// Package ID to package.
    pub packages: BTreeMap<String, Package>,
    /// Package ID to the IDs of its direct dependencies (normal, build and dev).
    pub dependencies: BTreeMap<String, Vec<String>>,
}

impl Graph {
    /// Asks cargo for the graph of the workspace at `root`, for all targets and features.
    /// With `locked` cargo refuses to change `Cargo.lock`.
    pub fn load(root: &Path, locked: bool) -> Result<Self, String> {
        let mut command = Command::new(env!("CARGO"));
        command.args([
            "metadata",
            "--format-version=1",
            "--all-features",
            "--offline",
        ]);
        if locked {
            command.arg("--locked");
        }
        let output = command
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
        let members: BTreeSet<String> = metadata["workspace_members"]
            .as_array()?
            .iter()
            .map(text)
            .collect::<Option<_>>()?;
        let mut graph = Self {
            root: PathBuf::from(metadata["workspace_root"].as_str()?),
            ..Self::default()
        };
        for package in metadata["packages"].as_array()? {
            let id = text(&package["id"])?;
            let declared = package["dependencies"]
                .as_array()?
                .iter()
                .map(|dependency| {
                    Some(Declared {
                        name: text(&dependency["name"])?,
                        features: dependency["features"]
                            .as_array()?
                            .iter()
                            .filter_map(text)
                            .collect(),
                        kind: match dependency["kind"].as_str() {
                            Some("dev") => DependencyKind::Dev,
                            Some("build") => DependencyKind::Build,
                            _ => DependencyKind::Normal,
                        },
                    })
                });
            let package = Package {
                name: text(&package["name"])?,
                license: text(&package["license"]),
                folder: Path::new(package["manifest_path"].as_str()?)
                    .parent()?
                    .to_owned(),
                member: members.contains(&id),
                declared: declared.collect::<Option<_>>()?,
            };
            graph.packages.insert(id, package);
        }
        for node in metadata["resolve"]["nodes"].as_array()? {
            let dependencies = node["dependencies"].as_array()?.iter().map(text);
            graph
                .dependencies
                .insert(text(&node["id"])?, dependencies.collect::<Option<_>>()?);
        }
        Some(graph)
    }

    /// The packages that belong to the workspace.
    pub fn members(&self) -> impl Iterator<Item = &Package> {
        self.packages.values().filter(|package| package.member)
    }

    /// Names of the workspace packages.
    pub fn member_names(&self) -> Vec<&str> {
        self.members()
            .map(|package| package.name.as_str())
            .collect()
    }

    /// Workspace packages other than the shell that reach Tauri, directly or through another package.
    pub fn tauri_outside_shell(&self) -> Vec<&str> {
        self.packages
            .iter()
            .filter(|(_, package)| package.member && package.name != SHELL_CRATE)
            .filter(|(id, _)| self.reaches(id, is_tauri))
            .map(|(_, package)| package.name.as_str())
            .collect()
    }

    fn reaches(&self, start: &str, matches: fn(&str) -> bool) -> bool {
        let mut seen = BTreeSet::new();
        let mut open = vec![start];
        while let Some(id) = open.pop() {
            for next in self.dependencies.get(id).into_iter().flatten() {
                if self
                    .packages
                    .get(next)
                    .is_some_and(|package| matches(&package.name))
                {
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
        let names = members.iter().chain(edges.iter().flat_map(|(a, b)| [a, b]));
        for name in names {
            let member = members.contains(name);
            let package = Package {
                name: (*name).to_owned(),
                member,
                ..Package::default()
            };
            graph.packages.insert((*name).to_owned(), package);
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
