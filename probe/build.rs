//! Compiles the patched grammar next to the published crate. Both define the
//! same C symbols, so the patched copy's symbols get a new prefix.

use std::{env, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=PATCHED_GRAMMAR");
    let src = PathBuf::from(env::var("PATCHED_GRAMMAR").expect("set PATCHED_GRAMMAR to the patched tree-sitter-rust checkout")).join("src");
    println!("cargo::rerun-if-changed={}", src.display());
    let mut build = cc::Build::new();
    build.std("c11").warnings(false).include(&src);
    build.define("tree_sitter_rust", "patched_rust");
    for call in ["create", "destroy", "serialize", "deserialize", "scan"] {
        build.define(
            &format!("tree_sitter_rust_external_scanner_{call}"),
            format!("patched_rust_scanner_{call}").as_str(),
        );
    }
    build.file(src.join("parser.c")).file(src.join("scanner.c")).compile("patched_rust");
}
