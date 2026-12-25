use std::path::PathBuf;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "android" {
        return;
    }

    // Align LOAD segments to 16 KB for Android 15/16 devices.
    println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");

    // Locate the NDK sysroot lib directory for the target triple so rustc can
    // statically link libc++_static.a and libc++abi.a (required by oboe).
    let target = std::env::var("TARGET").unwrap_or_default();
    if let Some(lib_dir) = find_ndk_sysroot_lib_dir(&target) {
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        println!("cargo:rustc-link-lib=static=c++_static");
        println!("cargo:rustc-link-lib=static=c++abi");
    } else {
        // Fallback: let the NDK clang driver resolve it via link-arg.
        println!("cargo:rustc-link-arg=-lc++_static");
        println!("cargo:rustc-link-arg=-lc++abi");
    }
}

fn find_ndk_sysroot_lib_dir(target: &str) -> Option<PathBuf> {
    // 1. Derive toolchain root directly from CARGO_TARGET_*_LINKER (set by cargo-apk / cargo-ndk).
    let linker_env = format!(
        "CARGO_TARGET_{}_LINKER",
        target.to_ascii_uppercase().replace('-', "_")
    );
    if let Ok(linker) = std::env::var(&linker_env) {
        let linker_path = PathBuf::from(linker);
        // <toolchain>/bin/clang -> <toolchain>/sysroot/usr/lib/<target>
        if let Some(toolchain_dir) = linker_path.parent().and_then(|p| p.parent()) {
            let candidate = toolchain_dir.join("sysroot").join("usr").join("lib").join(target);
            if candidate.join("libc++_static.a").exists() {
                return Some(candidate);
            }
        }
    }

    // 2. Fallback to standard NDK environment variables.
    for var in ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT", "NDK_HOME", "ANDROID_NDK"] {
        if let Ok(ndk_root) = std::env::var(var) {
            let prebuilt = PathBuf::from(ndk_root).join("toolchains").join("llvm").join("prebuilt");
            if let Ok(entries) = std::fs::read_dir(prebuilt) {
                for entry in entries.flatten() {
                    let candidate = entry.path().join("sysroot").join("usr").join("lib").join(target);
                    if candidate.join("libc++_static.a").exists() {
                        return Some(candidate);
                    }
                }
            }
        }
    }

    None
}
