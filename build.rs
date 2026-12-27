fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new("assets/icon.ico").exists() {
            res.set_icon("assets/icon.ico");
        }
        res.set("ProductName", "Quickey");
        res.set("FileDescription", "Quickey Global Hotkey Manager");
        res.set("CompanyName", "Aakarsh Goyal");
        res.set("LegalCopyright", "© 2026 Aakarsh Goyal");
        let _ = res.compile();
    }
}
