//! Links Blood's library and prepares Kanizu's fetched `network/route.rs` for `include!`.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let build = PathBuf::from(env::var("ROUTE_BUILD_DIR").expect("run this through run.sh"));
    println!("cargo:rerun-if-env-changed=ROUTE_BUILD_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        build.join("libatrium_route.so").display()
    );
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=dylib=atrium_route");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build.display());

    let kanizu = build.join("kanizu_route.rs");
    println!("cargo:rerun-if-changed={}", kanizu.display());
    // `include!` can't take a file's own `//!` lines. Nothing else changes.
    let text = fs::read_to_string(&kanizu)
        .expect("Kanizu's network/route.rs")
        .replace("//!", "//");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("route.rs"),
        text,
    )
    .unwrap();
}
