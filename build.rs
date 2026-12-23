
fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = winres::WindowsResource::new();

        resource.set_icon("assets/regix.ico");
        resource.set("ProductName", "RegiX");
        resource.set("FileDescription", "RegiX Registry Editor");
        resource.set("ProductVersion", "0.1.0");
        resource.set("FileVersion", "0.1.0");

        if let Err(error) = resource.compile() {
            panic!("Failed to compile Windows resources: {error}");
        }
    }
}
