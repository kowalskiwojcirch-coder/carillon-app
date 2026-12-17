fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let sdk = std::path::Path::new("discord_social_sdk");
    let header = sdk.join("include");
    let lib_dir = sdk.join("lib/release");
    let dll_dir = sdk.join("bin/release");
    let header_file = header.join("discordpp.h");
    let import_lib = lib_dir.join("discord_partner_sdk.lib");
    let dll = dll_dir.join("discord_partner_sdk.dll");
    println!("cargo:rerun-if-changed=discord_social_sdk");

    if header_file.exists() && import_lib.exists() && dll.exists() {
        cc::Build::new()
            .cpp(true)
            .std("c++20")
            .include(&header)
            .file("cpp/discord_presence.cpp")
            .compile("carillon_discord_presence");
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        println!("cargo:rustc-link-lib=dylib=discord_partner_sdk");
        println!("cargo:rustc-cfg=carillon_discord_sdk");
        println!("cargo:rustc-check-cfg=cfg(carillon_discord_sdk)");
        let out_dir = std::env::var("OUT_DIR").unwrap();
        std::fs::copy(&dll, std::path::Path::new(&out_dir).join("discord_partner_sdk.dll"))
            .expect("Nie można skopiować discord_partner_sdk.dll");
    } else {
        println!("cargo:warning=Discord Social SDK nie jest zainstalowany. Rich Presence będzie nieaktywne.");
        println!("cargo:rustc-check-cfg=cfg(carillon_discord_sdk)");
    }
    tauri_build::build()
}
