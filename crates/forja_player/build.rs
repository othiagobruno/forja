//! Icone, nome e versao do .exe do Windows (U10): o `forja build windows` faz o recurso com o `zig rc`
//! (forja_cli/src/desktop.rs, windows_icon) e passa o caminho em FORJA_WINDOWS_ICON. Nos outros alvos, nada.
fn main() {
    println!("cargo:rerun-if-env-changed=FORJA_WINDOWS_ICON");
    let Some(icon) = std::env::var_os("FORJA_WINDOWS_ICON").map(std::path::PathBuf::from) else { return };
    println!("cargo:rerun-if-changed={}", icon.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && icon.is_file() {
        println!("cargo:rustc-link-arg-bins={}", icon.display());
    }
}
