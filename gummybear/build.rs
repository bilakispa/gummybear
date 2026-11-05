fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/app.ico");

        let mut res = winresource::WindowsResource::new();

        res.set_icon("assets/app.ico");
        res.set("ProductName", "GummyBear");
        res.set("FileDescription", "A sweet GameBoy emulator");

        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon: {e}");
        }
    }
}
