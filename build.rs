fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "DictaOrb")
            .set(
                "FileDescription",
                "Offline desktop voice-to-text orb powered by local Whisper",
            )
            .set("LegalCopyright", "Copyright (c) 2026 Didar-Bahaden");
        res.compile()
            .expect("Failed to compile Windows icon and version resources");
    }
}
