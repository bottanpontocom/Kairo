use std::path::PathBuf;

fn main() {
    let assets = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets");
    for (variable, name) in [
        ("KAIRO_MONO_FONT", "JetBrainsMono.ttf"),
        ("KAIRO_HEADING_FONT", "IBMPlexSans.ttf"),
    ] {
        let path = assets.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        println!("cargo:rustc-env={variable}={}", path.display());
    }
}
