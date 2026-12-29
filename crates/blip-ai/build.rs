//! Compiles a release of blip-ai (C) into the crate, with gcc or clang; for the web, clang.

use std::{env, path::PathBuf, process::Command};

/// The release of [blip-ai](https://github.com/jacobandresen/blip-ai) the games think with.
const VERSION: &str = "v1.1.0";

fn main() {
    println!("cargo:rerun-if-env-changed=BLIP_AI");
    let src = env::var_os("BLIP_AI").map_or_else(fetched, PathBuf::from).join("src");
    println!("cargo:rerun-if-changed={}", src.display());
    let mut c = cc::Build::new();
    if env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32") { c.compiler("clang"); }
    let files = src.read_dir().expect("blip-ai's src/").map(|file| file.expect("a file").path());
    c.std("c99").files(files.filter(|file| file.extension().is_some_and(|kind| kind == "c")));
    c.compile("blip_ai");
}

/// The release, fetched with git into the build folder the first time.
fn fetched() -> PathBuf {
    let dir = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets it")).join(VERSION);
    let there = dir.is_dir() || Command::new("git")
        .args(["-c", "advice.detachedHead=false", "clone", "--quiet", "--depth", "1", "--branch", VERSION, "https://github.com/jacobandresen/blip-ai"])
        .arg(&dir).status().is_ok_and(|s| s.success());
    assert!(there, "cannot fetch blip-ai {VERSION}: set BLIP_AI to the absolute path of a checkout of it");
    dir
}
