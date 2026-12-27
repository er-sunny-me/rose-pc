fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/rose.ico");
        res.set("ProductName", "Rose");
        res.set("FileDescription", "Rose AI — Personal PC Agent");
        res.set("CompanyName", "Rose PC");
        res.set("OriginalFilename", "Rose.exe");
        res.compile().expect("failed to embed Windows icon resource");
    }
}
