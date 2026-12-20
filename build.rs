fn main() {
    println!("cargo:rerun-if-changed=assets/study-bloom.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/study-bloom.ico")
            .compile()
            .expect("compile Windows icon");
    }
}
