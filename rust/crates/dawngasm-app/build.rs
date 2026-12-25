fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "android" {
        // Align LOAD segments to 16 KB for Android 15/16 devices.
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
        // Statically link the C++ runtime needed by oboe (via rodio/cpal) so
        // libdawngasm_app.so has no unresolved __cxa_*/_Z* symbols at dlopen().
        println!("cargo:rustc-link-lib=static=c++_static");
        println!("cargo:rustc-link-lib=static=c++abi");
    }
}
