fn main() {
    // The icons are STORM's (app/src-tauri/icons): rebuild the Windows resource when they change.
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.png");
    tauri_build::build()
}
