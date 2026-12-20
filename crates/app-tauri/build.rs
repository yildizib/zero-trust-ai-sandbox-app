//! Generates the permissions of the allowed commands and checks the Tauri configuration.

include!("src/allow_list.rs");

fn main() {
    // `cargo build` of a fresh checkout has no built interface yet: a placeholder keeps the build working.
    let dist = std::path::Path::new("../../ui/dist");
    if !dist.join("index.html").exists() {
        std::fs::create_dir_all(dist).expect("create ui/dist");
        std::fs::write(
            dist.join("index.html"),
            "<!doctype html><title>zero-trust-ai-sandbox</title><p>The interface is not built yet (pnpm build).</p>\n",
        )
        .expect("write the placeholder page");
    }
    println!("cargo:rerun-if-changed=src/allow_list.rs");
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build the Tauri application");
}
