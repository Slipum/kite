//! Embeds the Kite icon into the Windows executable.

fn main() {
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../assets/icons/kite.ico");
        resource.compile().expect("cannot embed the Windows icon");
    }
}
