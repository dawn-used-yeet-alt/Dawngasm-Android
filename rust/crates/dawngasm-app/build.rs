use std::path::PathBuf;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "android" {
        return;
    }

    // Align LOAD segments to 16 KB for Android 15/16 devices.
    println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");

    // Pass the exact path to NDK's libc++_shared.so instead of adding the
    // parent sysroot directory to -L. That parent directory also contains
    // static libc.a, which otherwise overrides API-level libc.so stubs and
    // statically embeds a duplicate bionic + scudo allocator into our .so!
    let target = std::env::var("TARGET").unwrap_or_default();
    if let Some(libcxx) = find_ndk_libcxx_shared(&target) {
        println!("cargo:rustc-link-arg={}", libcxx.display());
    }
}

fn find_ndk_libcxx_shared(target: &str) -> Option<PathBuf> {
    let linker_env = format!(
        "CARGO_TARGET_{}_LINKER",
        target.to_ascii_uppercase().replace('-', "_")
    );
    if let Ok(linker) = std::env::var(&linker_env) {
        let linker_path = PathBuf::from(linker);
        if let Some(toolchain_dir) = linker_path.parent().and_then(|p| p.parent()) {
            let candidate = toolchain_dir
                .join("sysroot")
                .join("usr")
                .join("lib")
                .join(target)
                .join("libc++_shared.so");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    for var in ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT", "NDK_HOME", "ANDROID_NDK"] {
        if let Ok(ndk_root) = std::env::var(var) {
            let prebuilt = PathBuf::from(ndk_root)
                .join("toolchains")
                .join("llvm")
                .join("prebuilt");
            if let Ok(entries) = std::fs::read_dir(prebuilt) {
                for entry in entries.flatten() {
                    let candidate = entry
                        .path()
                        .join("sysroot")
                        .join("usr")
                        .join("lib")
                        .join(target)
                        .join("libc++_shared.so");
                    if candidate.exists() {
                        return Some(candidate);
                    }
                }
            }
        }
    }

    None
}
