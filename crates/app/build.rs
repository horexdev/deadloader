fn main() {
    // deadloader is run from anywhere, the Downloads folder included. Windows looks for the DLLs an exe imports in
    // the exe's own folder first, so a file there named like a system DLL would run inside deadloader before its
    // first line. This flag makes the loader take the exe's imports from System32 only.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
        // secur32.dll hands its calls on to sspicli.dll, and Windows looks for that one in the exe's folder even
        // with the flag above. Loaded on first use instead, it comes after `dll::only_from_system32` in `main`,
        // which covers what it pulls in.
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:secur32.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    tauri_build::build()
}
