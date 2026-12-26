//! Links Blood's library from the folder `run.sh` builds it into.

use std::env;
use std::path::PathBuf;

fn main() {
    let build = PathBuf::from(env::var("DISTANCE_BUILD_DIR").expect("run this through run.sh"));
    println!("cargo:rerun-if-env-changed=DISTANCE_BUILD_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        build.join("libatrium_distance.so").display()
    );
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=dylib=atrium_distance");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build.display());
}
