use std::path::Path;

const RELEASE_NOTES: &str = "../release-notes.json";
const NO_RELEASE_NOTES: &str = "{}";

fn main() {
    let dashboard_folder = Path::new("../web/dist");
    std::fs::create_dir_all(dashboard_folder).expect("create the dashboard folder");
    println!("cargo:rerun-if-changed=../web/dist");
    println!("cargo:rerun-if-changed={RELEASE_NOTES}");
    let release_notes =
        std::fs::read_to_string(RELEASE_NOTES).unwrap_or_else(|_| NO_RELEASE_NOTES.to_string());
    let built_in = Path::new(&std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"))
        .join("release-notes.json");
    std::fs::write(built_in, release_notes).expect("keep the release notes for the build");
}
