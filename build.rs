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
    let icon = assets.join("kairo-icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winres::WindowsResource::new()
            .set_icon(icon.to_str().expect("icon path is not valid UTF-8"))
            .compile()
            .expect("failed to embed Windows application icon");
    }
}
