fn main() {
    let style = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", style).unwrap();
    // the resource compiler is only on Windows
    if cfg!(windows) {
        winresource::WindowsResource::new()
            .set_icon("../app/icon/bayon.ico")
            .set("ProductName", "Bayon")
            .set("FileDescription", "Bayon")
            .set("CompanyName", "Bayon")
            .set("LegalCopyright", "GPL-3.0-or-later")
            .compile()
            .unwrap();
    }
}
