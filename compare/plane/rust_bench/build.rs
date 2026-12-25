use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let build_dir = env::var("ATRIUM_PLANE_BUILD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest_dir.join("../build"));

    let abs_build_dir = build_dir
        .canonicalize()
        .unwrap_or_else(|_| build_dir.clone());

    println!("cargo:rustc-link-search=native={}", abs_build_dir.display());
    println!("cargo:rustc-link-lib=dylib=atrium_plane");
    println!(
        "cargo:rustc-link-arg=-Wl,-rpath,{}",
        abs_build_dir.display()
    );
    println!("cargo:rerun-if-env-changed=ATRIUM_PLANE_BUILD_DIR");
    println!(
        "cargo:rerun-if-changed={}",
        abs_build_dir.join("libatrium_plane.so").display()
    );
}
