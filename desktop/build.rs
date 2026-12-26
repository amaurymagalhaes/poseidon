fn main() {
    #[cfg(windows)]
    {
        let ico = std::path::Path::new("../assets/poseidon.ico");
        if ico.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico.to_str().unwrap());
            res.set("ProductName", "Poseidon");
            res.set("FileDescription", "Poseidon · Olympus Remote Worktree Sandbox App");
            if let Err(e) = res.compile() {
                println!("cargo:warning=Could not embed Windows icon resource: {e}");
            }
        }
    }
}
