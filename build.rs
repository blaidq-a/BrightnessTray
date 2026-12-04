fn main() {
    println!("cargo:rerun-if-env-changed=BT_UI");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    let ui = std::env::var_os("BT_UI").unwrap_or_else(|| "ui/app.slint".into());
    slint_build::compile_with_config(
        ui,
        slint_build::CompilerConfiguration::new().with_style("fluent".into()),
    )
    .expect("compile Slint UI");

    let rc = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.rc");
    let icon = std::path::Path::new("icons/icon.ico")
        .canonicalize()
        .unwrap();
    let path = icon.display().to_string();
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    std::fs::write(&rc, format!("1 ICON \"{}\"\n", path.replace('\\', "/"))).unwrap();
    embed_resource::compile(rc, embed_resource::NONE)
        .manifest_optional()
        .expect("embed application icon");
}
