fn main() {
    println!("cargo:rerun-if-changed=assets/BIDE.rc");
    println!("cargo:rerun-if-changed=assets/BIDE.ico");
    // Embed the app icon + version info into the Windows .exe
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let _ = embed_resource::compile("assets/BIDE.rc", embed_resource::NONE);
    }
}
