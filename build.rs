fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_DERIVE").is_some() {
        let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        if let Err(error) = slate_ui_sxml::compile(
            "examples/retained_counter/bound_counter.sxml",
            out_dir.join("retained_counter.rs"),
        ) {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
