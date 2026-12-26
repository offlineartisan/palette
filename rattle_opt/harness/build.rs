use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let so_dir = env::var("PALETTE_RATTLE_LIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest_dir.join("../build"));
    let so_dir = so_dir.canonicalize().unwrap_or(so_dir);
    println!("cargo:rustc-link-search=native={}", so_dir.display());
    println!("cargo:rustc-link-lib=dylib=palette_rattle");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", so_dir.display());
    println!("cargo:rerun-if-env-changed=PALETTE_RATTLE_LIB_DIR");
}
