//! Acceptance test of the generated TypeScript types: they are made from the Rust types, are committed in
//! `ui/src/generated/`, and the build fails when the two differ.
#![allow(non_snake_case)] // criterion IDs in test names

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use app_tauri::messages::{GENERATED_DIR, export_types};

fn read_folder(folder: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        files.insert(name, fs::read_to_string(entry.path()).unwrap());
    }
    files
}

fn committed_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(GENERATED_DIR)
}

/// The types as the Rust code describes them now.
fn generated() -> BTreeMap<String, String> {
    let folder = std::env::temp_dir().join(format!("app-tauri-bindings-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    export_types(&folder).expect("generate the TypeScript types");
    let files = read_folder(&folder);
    let _ = fs::remove_dir_all(&folder);
    files
}

/// What differs: one line for each file that is missing, extra or changed.
fn differences(
    committed: &BTreeMap<String, String>,
    generated: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut found = Vec::new();
    for (name, text) in generated {
        match committed.get(name) {
            None => found.push(format!("{name}: missing in ui/src/generated")),
            Some(old) if old != text => found.push(format!("{name}: differs from the Rust type")),
            Some(_) => {}
        }
    }
    for name in committed
        .keys()
        .filter(|name| !generated.contains_key(*name))
    {
        found.push(format!("{name}: has no Rust type any more"));
    }
    found
}

#[test]
fn E01_C27_the_committed_typescript_types_equal_the_generated_ones() {
    let generated = generated();
    if std::env::var_os("UPDATE_BINDINGS").is_some() {
        // `UPDATE_BINDINGS=1 cargo test -p app-tauri --test bindings` rewrites the folder after a change of a Rust type.
        let folder = committed_folder();
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        for (name, text) in &generated {
            fs::write(folder.join(name), text).unwrap();
        }
    }
    let committed = read_folder(&committed_folder());
    assert_eq!(
        differences(&committed, &generated),
        Vec::<String>::new(),
        "run: UPDATE_BINDINGS=1 cargo test -p app-tauri --test bindings"
    );
}

#[test]
fn E01_C27_a_changed_missing_or_extra_file_is_found() {
    let generated = BTreeMap::from([
        ("A.ts".to_owned(), "a".to_owned()),
        ("B.ts".to_owned(), "b".to_owned()),
    ]);
    let committed = BTreeMap::from([
        ("A.ts".to_owned(), "changed by hand".to_owned()),
        ("C.ts".to_owned(), "c".to_owned()),
    ]);

    assert_eq!(
        differences(&committed, &generated),
        vec![
            "A.ts: differs from the Rust type",
            "B.ts: missing in ui/src/generated",
            "C.ts: has no Rust type any more",
        ]
    );
    assert_eq!(differences(&generated, &generated), Vec::<String>::new());
}
