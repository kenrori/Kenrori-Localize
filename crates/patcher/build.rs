fn main() {
    #[cfg(windows)]
    tauri_winres::WindowsResource::new()
        .set("ProductName", "Kenrori Localize Patcher")
        .set("FileDescription", "Kenrori Localize Patcher")
        .compile()
        .expect("Windows metadata");
}
