fn main() {
    slint_build::compile("ui/main.slint").expect("Failed to compile Slint UI");

    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/bornoboard.ico");
            res.set("ProductName", "BornoBoard");
            res.set("FileDescription", "BornoBoard Floating Bangla Keyboard");
            res.compile().expect("Failed to embed Windows icon resource");
        }
    }
}
