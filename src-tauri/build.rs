fn main() {
    // Embed app.manifest so the *release* exe requires administrator (UAC prompt on launch).
    // Dev builds must NOT carry it: `cargo run` cannot elevate itself from a normal shell
    // and fails with "os error 740: requested operation requires elevation".
    let attrs = if std::env::var("PROFILE").as_deref() == Ok("release") {
        tauri_build::Attributes::new().windows_attributes(
            tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest")),
        )
    } else {
        tauri_build::Attributes::new()
    };

    tauri_build::try_build(attrs).expect("failed to run tauri-build");
}
