fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new("assets/icon.ico").exists() {
            res.set_icon("assets/icon.ico");
        }
        res.set("ProductName", "Quickey");
        res.set("FileDescription", "Quickey Global Hotkey Manager");
        let _ = res.compile();
    }
}
