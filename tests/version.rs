//! `kat --version` reports the anchored build version computed by `build.rs`.

use std::fs;
use std::process::Command;

#[test]
fn version_flag_prints_build_version() {
    // kat refuses to start without `$XDG_CONFIG_HOME/kat`, so give it an empty one.
    let xdg = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xdg");
    fs::create_dir_all(xdg.join("kat")).expect("create config dir");
    let out = Command::new(env!("CARGO_BIN_EXE_kat"))
        .arg("--version")
        .env("XDG_CONFIG_HOME", &xdg)
        .output()
        .expect("run kat --version");
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).expect("utf8");
    assert_eq!(stdout.trim(), format!("kat {}", env!("BUILD_VERSION")));
}

#[test]
fn build_version_is_anchored_on_cargo_toml_version() {
    let root = format!("v{}", env!("CARGO_PKG_VERSION"));
    let built = env!("BUILD_VERSION");
    assert!(
        built == root || built.starts_with(&format!("{root}-")),
        "{built} is not anchored on {root}"
    );
}
