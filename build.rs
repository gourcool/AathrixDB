use std::path::Path;

fn main() {
    println!("cargo:rerun-if-env-changed=OPENSSL_LIB_DIR");
    if std::env::var_os("CARGO_FEATURE_MEDIA").is_none() {
        return;
    }
    if let Some(path) = std::env::var_os("OPENSSL_LIB_DIR") {
        println!(
            "cargo:rustc-link-search=native={}",
            Path::new(&path).display()
        );
    } else if std::env::var("CARGO_CFG_TARGET_OS").map_or(false, |v| v == "macos") {
        for path in [
            "/opt/homebrew/opt/openssl@3/lib",
            "/usr/local/opt/openssl@3/lib"
        ] {
            if Path::new(path).is_dir() {
                println!("cargo:rustc-link-search=native={}", path);
                break;
            }
        }
    }
}