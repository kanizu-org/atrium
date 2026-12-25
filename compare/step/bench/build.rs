//! Links Blood's library.

use std::env;
use std::path::PathBuf;

fn main() {
    let build = PathBuf::from(env::var("STEP_BUILD_DIR").expect("run this through run.sh"));
    println!("cargo:rerun-if-env-changed=STEP_BUILD_DIR");
    println!("cargo:rerun-if-changed={}", build.join("libatrium_step.so").display());
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=dylib=atrium_step");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build.display());
}
