fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");

    #[cfg(target_os = "windows")]
    winresource::WindowsResource::new()
        .set_icon("assets/app-icon.ico")
        .set("ProductName", "划词翻译")
        .set("FileDescription", "划词翻译")
        .set("OriginalFilename", "rt.exe")
        .compile()
        .expect("failed to embed Windows executable resources");
}
