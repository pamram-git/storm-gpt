fn main() {
    // tauri-build compiles icons/icon.ico into the Windows resource but does not watch it:
    // rebuild the resource when an icon changes (the S icon of 01/12/2026 was not picked up).
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    tauri_build::build()
}
