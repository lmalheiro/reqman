//! Builds the front end, `reqman-ui`, to WebAssembly with its JavaScript
//! bindings, for the program to embed. A plain `cargo build` therefore makes
//! the whole editor, with no other tool installed.

use std::path::PathBuf;
use std::process::Command;

const TARGET: &str = "wasm32-unknown-unknown";

fn main() {
    let out = PathBuf::from(var("OUT_DIR")).join("ui");
    println!("cargo:rerun-if-changed=build.rs");
    for part in ["reqman-ui/src", "reqman-ui/Cargo.toml", "reqman-api", "reqman-layout", "../Cargo.lock"] {
        println!("cargo:rerun-if-changed=../{part}");
    }
    std::fs::create_dir_all(&out).expect("a directory for the front end");

    // Its own target directory: cargo holds the lock of this one. Beside the
    // profile directories, so that `cargo clean` takes it too.
    let target = out.ancestors().nth(5).expect("target/PROFILE/build/CRATE/out/ui").join("ui");
    let (profile, dir) = if var("PROFILE") == "release" { ("ui", "ui") } else { ("dev", "debug") };
    let status = Command::new(var("CARGO"))
        .args(["build", "--package", "reqman-ui", "--lib", "--locked", "--target", TARGET, "--profile", profile])
        .arg("--target-dir")
        .arg(&target)
        // Settings of the build around this one, for another target. The flag
        // has Leptos share code between views, which builds faster.
        .env("CARGO_ENCODED_RUSTFLAGS", "--cfg=erase_components")
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env_remove("CARGO_BUILD_TARGET")
        // Debug information takes more time to carry over than to compile.
        .env("CARGO_PROFILE_DEV_DEBUG", "false")
        .env("CARGO_PROFILE_DEV_STRIP", "debuginfo")
        .status()
        .expect("cargo runs");
    assert!(status.success(), "the front end does not build. If the target is missing: rustup target add {TARGET}");
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(target.join(TARGET).join(dir).join("reqman_ui.wasm"))
        .web(true)
        .expect("modules for the web")
        .typescript(false)
        .remove_name_section(profile == "ui")
        .remove_producers_section(true)
        .generate(&out)
        .expect("the bindings of the front end");
}

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("cargo sets {name}"))
}
