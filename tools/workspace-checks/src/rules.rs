//! The dependency rules of the design (2.10, rules 1, 2, 3, 4 and 8) as checks on a workspace.
//!
//! Each check returns one line for each violation; an empty list means the rule holds.

use std::fs;
use std::path::Path;

use crate::graph::{DependencyKind, Graph, Package, SHELL_CRATE};
use crate::{license, source};

/// The only crate that may use the network.
pub const PROXY_CRATE: &str = "proxy";
/// The only crate that wires the modules together.
pub const WIRING_CRATE: &str = "app";

/// Crates that open network connections.
const NETWORK_CRATES: &[&str] = &[
    "async-std",
    "attohttpc",
    "curl",
    "h2",
    "hyper",
    "hyper-util",
    "isahc",
    "minreq",
    "quinn",
    "reqwest",
    "smol",
    "socket2",
    "surf",
    "tokio-tungstenite",
    "tungstenite",
    "ureq",
];
/// Types that open a socket, whichever library they come from.
const SOCKET_TYPES: &[&str] = &["TcpListener", "TcpStream", "UdpSocket"];

#[derive(PartialEq)]
enum Kind {
    /// `types` and the `ports` crates: depend on nothing but each other.
    Contract,
    /// `app`: wires the modules.
    Wiring,
    /// `app-tauri`: the desktop shell.
    Shell,
    /// Everything else in the workspace except the tools.
    Module,
    /// Helpers of the build, not part of the app.
    Tool,
}

fn kind(graph: &Graph, package: &Package) -> Kind {
    let name = package.name.as_str();
    if package.folder.starts_with(graph.root.join("tools")) {
        Kind::Tool
    } else if name == "types" || name == "ports" || name.starts_with("ports-") {
        Kind::Contract
    } else if name == WIRING_CRATE {
        Kind::Wiring
    } else if name == SHELL_CRATE {
        Kind::Shell
    } else {
        Kind::Module
    }
}

fn is_platform(package: &Package) -> bool {
    package.name == "platform" || package.name.starts_with("platform-")
}

/// Rule 1: a module knows its neighbours only through `types` and `ports`; only `app` connects the modules.
pub fn module_borders(graph: &Graph) -> Vec<String> {
    let mut problems = Vec::new();
    for package in graph.members() {
        let own = kind(graph, package);
        for dependency in &package.declared {
            let Some(target) = graph
                .members()
                .find(|member| member.name == dependency.name)
            else {
                continue;
            };
            let other = kind(graph, target);
            let reason = match own {
                Kind::Tool => continue,
                Kind::Contract if other != Kind::Contract => {
                    "types and ports depend only on each other"
                }
                Kind::Module if other != Kind::Contract => {
                    "a module depends only on types and ports; only app connects the modules"
                }
                Kind::Shell if other != Kind::Contract && target.name != WIRING_CRATE => {
                    "the shell depends only on app, types and ports"
                }
                Kind::Wiring if matches!(other, Kind::Shell | Kind::Tool) => {
                    "app does not depend on the shell or a tool"
                }
                _ => continue,
            };
            problems.push(format!("{} -> {}: {reason}", package.name, target.name));
        }
    }
    problems
}

/// Rule 2: only `proxy` may use the network.
pub fn network_use(graph: &Graph) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for package in graph.members() {
        if package.name == PROXY_CRATE || kind(graph, package) == Kind::Tool {
            continue;
        }
        for dependency in &package.declared {
            let opens_sockets = dependency.name == "tokio"
                && dependency
                    .features
                    .iter()
                    .any(|feature| feature == "net" || feature == "full");
            if NETWORK_CRATES.contains(&dependency.name.as_str()) || opens_sockets {
                problems.push(format!(
                    "{}: uses the network library {}; only {PROXY_CRATE} may",
                    package.name, dependency.name
                ));
            }
        }
        for (file, code) in code_of(graph, package)? {
            for socket in SOCKET_TYPES
                .iter()
                .filter(|socket| source::contains_word(&code, socket))
            {
                problems.push(format!(
                    "{file}: uses {socket}; only {PROXY_CRATE} may open connections"
                ));
            }
        }
    }
    Ok(problems)
}

/// Rule 8: no `unsafe` code outside the platform crates, and the compiler is told to refuse it.
pub fn unsafe_use(graph: &Graph) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let workspace = read(&graph.root.join("Cargo.toml"))?;
    if !has_setting(
        &workspace,
        "[workspace.lints.rust]",
        "unsafe_code=\"forbid\"",
    ) {
        problems.push("Cargo.toml: [workspace.lints.rust] does not forbid unsafe_code".to_owned());
    }
    for package in graph.members() {
        if is_platform(package) || kind(graph, package) == Kind::Tool {
            continue;
        }
        let manifest = read(&package.folder.join("Cargo.toml"))?;
        if !has_setting(&manifest, "[lints]", "workspace=true") {
            problems.push(format!(
                "{}: Cargo.toml does not inherit the workspace lints",
                package.name
            ));
        }
        for (file, code) in code_of(graph, package)? {
            if source::contains_word(&code, "unsafe") {
                problems.push(format!(
                    "{file}: contains unsafe code; only platform crates may"
                ));
            }
        }
    }
    Ok(problems)
}

/// Rule 4 of K100: every third-party package has a license from the allowed list.
pub fn licenses(graph: &Graph) -> Vec<String> {
    let mut problems = Vec::new();
    for package in graph.packages.values().filter(|package| !package.member) {
        match package.license.as_deref() {
            None => problems.push(format!("{}: no license in its manifest", package.name)),
            Some(expression) if !license::is_allowed(expression) => {
                problems.push(format!(
                    "{}: license {expression} is not on the allowed list",
                    package.name
                ));
            }
            Some(_) => {}
        }
    }
    problems
}

/// Name of the feature that switches on the fakes of a ports crate.
const FAKES_FEATURE: &str = "fakes";

fn is_ports(package: &Package) -> bool {
    package.name == "ports" || package.name.starts_with("ports-")
}

/// Rule 3, first half: every port (a public trait of a ports crate) has a fake, a struct named
/// `Fake` and the name of the trait.
pub fn ports_have_fakes(graph: &Graph) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for package in graph.members().filter(|package| is_ports(package)) {
        let mut code = String::new();
        for (_, file) in code_of(graph, package)? {
            code.push_str(&file);
            code.push('\n');
        }
        for port in source::words_after(&code, "pub trait") {
            let fake = format!("Fake{port}");
            if !source::words_after(&code, "struct").contains(&fake) {
                problems.push(format!(
                    "{}: the port {port} has no fake {fake}",
                    package.name
                ));
            }
        }
    }
    Ok(problems)
}

/// Rule 3, second half: fakes reach tests only. No package other than a test build may switch on
/// the `fakes` feature, and no ports crate switches it on by default. The ports crates refuse to
/// compile a release build with the feature, see `compile_error!` in each of them.
pub fn fakes_stay_in_tests(graph: &Graph) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for package in graph.members() {
        if kind(graph, package) == Kind::Tool {
            continue;
        }
        for dependency in &package.declared {
            if dependency.kind != DependencyKind::Dev
                && dependency
                    .features
                    .iter()
                    .any(|feature| feature == FAKES_FEATURE)
            {
                problems.push(format!(
                    "{} -> {}: switches on {FAKES_FEATURE} outside dev-dependencies",
                    package.name, dependency.name
                ));
            }
        }
        if is_ports(package) {
            let manifest = read(&package.folder.join("Cargo.toml"))?;
            if default_features(&manifest).contains(FAKES_FEATURE) {
                problems.push(format!(
                    "{}: {FAKES_FEATURE} is in the default features",
                    package.name
                ));
            }
        }
    }
    Ok(problems)
}

/// The text of the `default` line of the `[features]` section.
fn default_features(manifest: &str) -> String {
    let mut inside = false;
    for line in manifest.lines().map(|line| line.trim()) {
        if line.starts_with('[') {
            inside = line == "[features]";
        } else if inside && line.replace(' ', "").starts_with("default=") {
            return line.to_owned();
        }
    }
    String::new()
}

/// Runs the checks on the workspace at `root`.
pub fn check_workspace(root: &Path, locked: bool) -> Result<Vec<String>, String> {
    let graph = Graph::load(root, locked)?;
    let mut problems = module_borders(&graph);
    problems.extend(network_use(&graph)?);
    problems.extend(unsafe_use(&graph)?);
    problems.extend(licenses(&graph));
    problems.extend(ports_have_fakes(&graph)?);
    problems.extend(fakes_stay_in_tests(&graph)?);
    Ok(problems)
}

/// File (relative to the workspace) and code without comments, for each source file of the package.
fn code_of(graph: &Graph, package: &Package) -> Result<Vec<(String, String)>, String> {
    source::rust_files(&package.folder)?
        .into_iter()
        .map(|path| {
            let shown = path
                .strip_prefix(&graph.root)
                .unwrap_or(&path)
                .display()
                .to_string();
            Ok((shown, source::code_only(&read(&path)?)))
        })
        .collect()
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Whether `section` of a manifest contains the line `setting`, ignoring blanks.
fn has_setting(manifest: &str, section: &str, setting: &str) -> bool {
    let mut inside = false;
    for line in manifest.lines().map(|line| line.replace(' ', "")) {
        if line.starts_with('[') {
            inside = line == section.replace(' ', "");
        } else if inside && line == setting {
            return true;
        }
    }
    false
}
