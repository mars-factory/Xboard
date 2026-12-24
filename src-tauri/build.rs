fn main() {
    // libssh2-sys 0.3.1 omits Advapi32 when statically linking OpenSSL.
    if std::env::var("TARGET").is_ok_and(|target| target.ends_with("-windows-msvc")) {
        println!("cargo:rustc-link-arg=advapi32.lib");
    }
    tauri_build::build()
}
