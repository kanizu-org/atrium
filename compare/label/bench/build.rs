//! Links Blood's library, and puts Kanizu's own source file where `src/kanizu.rs` includes it.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let build = PathBuf::from(env::var("LABEL_BUILD_DIR").expect("run this through run.sh"));
    println!("cargo:rerun-if-env-changed=LABEL_BUILD_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        build.join("libatrium_label.so").display()
    );
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=dylib=atrium_label");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build.display());

    let kanizu = build.join("kanizu_polylabel.rs");
    println!("cargo:rerun-if-changed={}", kanizu.display());
    // `include!` can't take a file's own `//!` lines. Nothing else changes.
    let text = fs::read_to_string(&kanizu)
        .expect("Kanizu's polylabel.rs")
        .replace("//!", "//");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("polylabel.rs"),
        text,
    )
    .unwrap();
}
