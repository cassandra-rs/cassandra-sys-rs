use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CASSANDRA_SYS_LIB_PATH");

    // User-supplied directories go first so they take precedence over the defaults below.
    if let Ok(datastax_dir) = env::var("CASSANDRA_SYS_LIB_PATH") {
        for p in datastax_dir.split(';').filter(|p| !p.is_empty()) {
            println!("cargo:rustc-link-search={}", p);
        }
    }

    // `#[cfg(...)]` in a build script describes the host, not the target being
    // built, so inspect the target via Cargo's environment instead.
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    println!("cargo:rustc-link-lib=dylib=cassandra");
    println!("cargo:rustc-link-lib=dylib=crypto");
    println!("cargo:rustc-link-lib=dylib=ssl");
    if target_os == "macos" {
        println!("cargo:rustc-link-lib=dylib=c++");
    } else {
        println!("cargo:rustc-link-lib=dylib=stdc++");
    }
    println!("cargo:rustc-link-lib=dylib=uv");

    if target_os == "linux" {
        // Debian/Ubuntu multiarch directories for the target architecture.
        println!("cargo:rustc-link-search=/usr/lib/{}-linux-gnu", target_arch);
        println!(
            "cargo:rustc-link-search=/usr/local/lib/{}-linux-gnu",
            target_arch
        );
    }
    println!("cargo:rustc-link-search=/usr/local/lib64");
    println!("cargo:rustc-link-search=/usr/local/lib");
    println!("cargo:rustc-link-search=/usr/lib64/");
    println!("cargo:rustc-link-search=/usr/lib/");
    if target_os == "macos" {
        // Homebrew OpenSSL on Intel and Apple silicon respectively.
        println!("cargo:rustc-link-search=/usr/local/opt/openssl/lib");
        println!("cargo:rustc-link-search=/opt/homebrew/opt/openssl/lib");
    }
}
