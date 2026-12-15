fn main() {
    // Android 15+ devices may use 16 KB memory pages; NDK r27 still links for 4 KB by default.
    println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
}
