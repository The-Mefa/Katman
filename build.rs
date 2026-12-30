fn main() {
    println!("cargo:rerun-if-changed=kaynak/katman.res");
    let kok = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg-bins={kok}\\kaynak\\katman.res"); // simge ve manifest
    // Kabuk ve COM kütüphaneleri yalnızca ilk çağrıda yüklenir; panel onlara hiç dokunmaz.
    for d in ["shell32", "ole32", "shlwapi", "comdlg32", "gdiplus"] {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{d}.dll");
    }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
}
