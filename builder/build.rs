fn main() {
    for lib in [
        "libgtk-3.so.0",
        "libpango-1.0.so.0",
        "libgobject-2.0.so.0",
        "libglib-2.0.so.0",
    ] {
        println!("cargo:rustc-link-arg=-l:{lib}");
    }
}
