fn main() {
    // アイコンを差し替えてもリソースが作り直されず、古いアイコンのまま exe ができるのを防ぐ
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
