//! Acceptance tests of the dependency rules, run against small workspaces made for each test.
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::fs;
use std::process::Command;

use common::TempFolder;
use workspace_checks::check_workspace;

/// A workspace in `<temp>/workspace` and third-party stand-ins in `<temp>/stubs`: a path dependency
/// inside the workspace folder would become a member.
struct Fixture {
    temp: TempFolder,
    inherit_lints: bool,
}

impl Fixture {
    fn with_unsafe_forbidden(forbidden: bool) -> Self {
        let temp = TempFolder::new("rules");
        fs::create_dir_all(temp.0.join("workspace")).unwrap();
        let lints = if forbidden {
            "\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n"
        } else {
            ""
        };
        let manifest = format!(
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n\n\
             [workspace.package]\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n{lints}"
        );
        fs::write(temp.0.join("workspace/Cargo.toml"), manifest).unwrap();
        Self {
            temp,
            inherit_lints: forbidden,
        }
    }

    fn root(&self) -> std::path::PathBuf {
        self.temp.0.join("workspace")
    }

    /// Modules of the design: contracts, three modules, one platform crate and the wiring crate.
    fn baseline(self) -> Self {
        self.krate("types", &[], "");
        self.krate("ports", &["types"], "");
        for module in ["vault", "policy", PROXY, "platform-macos"] {
            self.krate(module, &["types", "ports"], "");
        }
        self.krate(
            "app",
            &["types", "ports", "vault", "policy", PROXY, "platform-macos"],
            "",
        );
        self
    }

    /// A third-party package that is not part of the workspace.
    fn stub(&self, name: &str, license: Option<&str>) {
        let folder = self.temp.0.join("stubs").join(name);
        fs::create_dir_all(folder.join("src")).unwrap();
        let license =
            license.map_or_else(String::new, |license| format!("license = \"{license}\"\n"));
        let manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n{license}\n[features]\nnet = []\n"
        );
        fs::write(folder.join("Cargo.toml"), manifest).unwrap();
        fs::write(folder.join("src/lib.rs"), "").unwrap();
    }

    /// A crate of the workspace. A dependency is a crate or stub name, with features as in `tokio[net]`.
    fn krate(&self, name: &str, dependencies: &[&str], code: &str) {
        self.krate_with(
            name,
            dependencies,
            code,
            self.inherit_lints && !name.starts_with("platform"),
        );
    }

    fn krate_with(&self, name: &str, dependencies: &[&str], code: &str, inherit_lints: bool) {
        let folder = self.root().join("crates").join(name);
        fs::create_dir_all(folder.join("src")).unwrap();
        let mut manifest = format!(
            "[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n\
             publish.workspace = true\n"
        );
        if inherit_lints {
            manifest.push_str("\n[lints]\nworkspace = true\n");
        }
        manifest.push_str("\n[dependencies]\n");
        for dependency in dependencies {
            let (dependency, features) =
                dependency
                    .split_once('[')
                    .map_or((*dependency, String::new()), |(name, rest)| {
                        (
                            name,
                            format!(", features = [\"{}\"]", rest.trim_end_matches(']')),
                        )
                    });
            let path = if self.root().join("crates").join(dependency).is_dir() {
                format!("../{dependency}")
            } else {
                format!("../../../stubs/{dependency}")
            };
            manifest.push_str(&format!(
                "{dependency} = {{ path = \"{path}\"{features} }}\n"
            ));
        }
        fs::write(folder.join("Cargo.toml"), manifest).unwrap();
        fs::write(folder.join("src/lib.rs"), code).unwrap();
    }

    fn problems(&self) -> Vec<String> {
        check_workspace(&self.root(), false).expect("check the workspace")
    }

    fn compiles(&self) -> bool {
        Command::new(env!("CARGO"))
            .args(["check", "--workspace", "--offline", "--quiet"])
            .current_dir(self.root())
            .env("CARGO_TARGET_DIR", self.temp.0.join("target"))
            .output()
            .expect("start cargo")
            .status
            .success()
    }
}

const PROXY: &str = "proxy";

fn new() -> Fixture {
    Fixture::with_unsafe_forbidden(true).baseline()
}

fn add_to_manifest(fixture: &Fixture, krate: &str, text: &str) {
    let manifest = fixture.root().join("crates").join(krate).join("Cargo.toml");
    let mut content = fs::read_to_string(&manifest).unwrap();
    content.push_str(text);
    fs::write(&manifest, content).unwrap();
}

fn mentions(problems: &[String], parts: &[&str]) -> bool {
    problems
        .iter()
        .any(|line| parts.iter().all(|part| line.contains(part)))
}

#[test]
fn E01_C4_app_may_connect_every_module() {
    assert_eq!(new().problems(), Vec::<String>::new());
}

#[test]
fn E01_C4_a_module_cannot_depend_on_the_concrete_crate_of_another() {
    let fixture = new();
    fixture.krate("vault", &["types", "ports", "policy"], "");
    let problems = fixture.problems();
    assert!(mentions(&problems, &["vault -> policy"]), "{problems:#?}");
    assert_eq!(problems.len(), 1);
}

#[test]
fn E01_C4_a_contract_crate_cannot_depend_on_a_module() {
    let fixture = new();
    fixture.krate("filter", &[], "");
    fixture.krate("ports", &["types", "filter"], "");
    assert!(mentions(&fixture.problems(), &["ports -> filter"]));
}

#[test]
fn E01_C4_the_shell_may_use_app_but_no_module() {
    let fixture = new();
    fixture.krate("app-tauri", &["types", "app"], "");
    assert_eq!(fixture.problems(), Vec::<String>::new());
    fixture.krate("app-tauri", &["types", "app", "vault"], "");
    assert!(mentions(&fixture.problems(), &["app-tauri -> vault"]));
}

#[test]
fn E01_C5_a_network_library_outside_proxy_is_rejected() {
    let fixture = new();
    fixture.stub("reqwest", Some("MIT"));
    fixture.krate(PROXY, &["types", "ports", "reqwest"], "");
    assert_eq!(fixture.problems(), Vec::<String>::new(), "proxy may use it");
    fixture.krate("vault", &["types", "ports", "reqwest"], "");
    assert!(mentions(&fixture.problems(), &["vault", "reqwest"]));
}

#[test]
fn E01_C5_the_net_feature_of_tokio_counts_as_a_network_library() {
    let fixture = new();
    fixture.stub("tokio", Some("MIT"));
    fixture.krate("vault", &["types", "ports", "tokio"], "");
    assert_eq!(
        fixture.problems(),
        Vec::<String>::new(),
        "without the feature it is no network library"
    );
    fixture.krate("vault", &["types", "ports", "tokio[net]"], "");
    assert!(mentions(&fixture.problems(), &["vault", "tokio"]));
}

#[test]
fn E01_C5_opening_a_socket_outside_proxy_is_rejected() {
    let fixture = new();
    fixture.krate("vault", &["types", "ports"], "use std::net::TcpStream;");
    assert!(mentions(&fixture.problems(), &["vault", "TcpStream"]));
    fixture.krate(
        "vault",
        &["types", "ports"],
        "// a TcpStream would be wrong here\n",
    );
    assert_eq!(fixture.problems(), Vec::<String>::new());
    fixture.krate(PROXY, &["types", "ports"], "use std::net::TcpStream;");
    assert_eq!(
        fixture.problems(),
        Vec::<String>::new(),
        "proxy may open sockets"
    );
}

#[test]
fn E01_C6_unsafe_code_outside_platform_crates_is_rejected() {
    let fixture = new();
    fixture.krate("vault", &["types", "ports"], "pub fn f() { unsafe { } }");
    assert!(mentions(&fixture.problems(), &["vault", "unsafe"]));
    assert!(!fixture.compiles(), "the compiler refuses it too");
}

#[test]
fn E01_C6_platform_crates_may_use_unsafe_code() {
    let fixture = new();
    fixture.krate(
        "platform-macos",
        &["types", "ports"],
        "pub fn f() { unsafe { } }",
    );
    assert_eq!(fixture.problems(), Vec::<String>::new());
    assert!(fixture.compiles());
}

#[test]
fn E01_C6_a_crate_that_does_not_inherit_the_lints_is_rejected() {
    let fixture = new();
    fixture.krate_with("vault", &["types", "ports"], "", false);
    assert!(mentions(&fixture.problems(), &["vault", "lints"]));
}

#[test]
fn E01_C6_a_workspace_that_does_not_forbid_unsafe_code_is_rejected() {
    let fixture = Fixture::with_unsafe_forbidden(false).baseline();
    assert!(mentions(&fixture.problems(), &["unsafe_code"]));
}

#[test]
fn E01_C7_a_license_outside_the_list_is_rejected() {
    let fixture = new();
    fixture.stub("copyleft", Some("GPL-3.0-only"));
    fixture.stub("either", Some("MIT OR GPL-3.0-only"));
    fixture.stub("both", Some("GPL-3.0-only AND MIT"));
    fixture.stub("unlicensed", None);
    fixture.krate(
        "vault",
        &["types", "ports", "copyleft", "either", "both", "unlicensed"],
        "",
    );
    let problems = fixture.problems();
    assert!(
        mentions(&problems, &["copyleft", "GPL-3.0-only"]),
        "{problems:#?}"
    );
    assert!(mentions(&problems, &["both"]));
    assert!(mentions(&problems, &["unlicensed", "no license"]));
    assert!(
        !mentions(&problems, &["either"]),
        "one allowed alternative is enough"
    );
}

#[test]
fn E01_C14_a_ports_crate_cannot_depend_on_a_module_crate() {
    let fixture = new();
    fixture.krate("ports-trust", &["types"], "");
    assert_eq!(fixture.problems(), Vec::<String>::new());
    fixture.krate("ports-trust", &["types", "vault"], "");
    assert!(mentions(&fixture.problems(), &["ports-trust -> vault"]));
}

#[test]
fn E01_C14_a_module_may_use_the_ports_of_any_group() {
    let fixture = new();
    fixture.krate("ports-trust", &["types"], "");
    fixture.krate("ports-data", &["types"], "");
    fixture.krate("vault", &["types", "ports-trust", "ports-data"], "");
    assert_eq!(fixture.problems(), Vec::<String>::new());
}

#[test]
fn E01_C15_a_port_without_a_fake_is_rejected() {
    let fixture = new();
    fixture.krate(
        "ports-trust",
        &["types"],
        "pub trait Matcher {}\npub trait Audit {}\npub struct FakeMatcher;\n",
    );
    let problems = fixture.problems();
    assert!(
        mentions(&problems, &["ports-trust", "Audit", "FakeAudit"]),
        "{problems:#?}"
    );
    assert_eq!(problems.len(), 1, "Matcher has its fake: {problems:#?}");
}

#[test]
fn E01_C15_a_port_with_a_fake_passes() {
    let fixture = new();
    fixture.krate(
        "ports-trust",
        &["types"],
        "pub trait Matcher {}\npub struct FakeMatcher;\n",
    );
    assert_eq!(fixture.problems(), Vec::<String>::new());
}

#[test]
fn E01_C15_a_trait_in_a_comment_needs_no_fake() {
    let fixture = new();
    fixture.krate("ports-trust", &["types"], "// pub trait Ghost {}\n");
    assert_eq!(fixture.problems(), Vec::<String>::new());
}

#[test]
fn E01_C16_enabling_fakes_outside_dev_dependencies_is_rejected() {
    let fixture = new();
    fixture.krate(
        "ports-trust",
        &["types"],
        "pub trait Matcher {}\npub struct FakeMatcher;\n",
    );
    add_to_manifest(&fixture, "ports-trust", "\n[features]\nfakes = []\n");
    fixture.krate("vault", &["types", "ports-trust[fakes]"], "");
    assert!(mentions(
        &fixture.problems(),
        &["vault", "ports-trust", "fakes"]
    ));
}

#[test]
fn E01_C16_enabling_fakes_in_dev_dependencies_is_allowed() {
    let fixture = new();
    fixture.krate(
        "ports-trust",
        &["types"],
        "pub trait Matcher {}\npub struct FakeMatcher;\n",
    );
    add_to_manifest(&fixture, "ports-trust", "\n[features]\nfakes = []\n");
    fixture.krate("vault", &["types", "ports-trust"], "");
    add_to_manifest(
        &fixture,
        "vault",
        "\n[dev-dependencies]\nports-trust = { path = \"../ports-trust\", features = [\"fakes\"] }\n",
    );
    assert_eq!(fixture.problems(), Vec::<String>::new());
}

#[test]
fn E01_C16_fakes_in_the_default_features_of_a_ports_crate_are_rejected() {
    let fixture = new();
    fixture.krate("ports-trust", &["types"], "");
    add_to_manifest(
        &fixture,
        "ports-trust",
        "\n[features]\nfakes = []\ndefault = [\"fakes\"]\n",
    );
    assert!(mentions(
        &fixture.problems(),
        &["ports-trust", "default", "fakes"]
    ));
}
