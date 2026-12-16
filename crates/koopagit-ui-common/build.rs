fn main() {
    // Native-feeling widget style per OS (see docs/divergences.md).
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let style = if target_os == "macos" {
        "cupertino"
    } else {
        "fluent"
    };
    // The library name must equal the `links` key in Cargo.toml and the
    // "@koopagit_ui_common" import in the other UI crates.
    let config = slint_build::CompilerConfiguration::new()
        .with_style(style.into())
        .with_debug_info(std::env::var_os("CARGO_FEATURE_DEBUG_INFO").is_some())
        .as_library("koopagit_ui_common");
    slint_build::compile_with_config("ui/lib.slint", config).expect("compile Slint UI");
}
