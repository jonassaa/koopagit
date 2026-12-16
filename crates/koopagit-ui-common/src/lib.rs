//! The Slint files every KoopaGit dialog shares, generated from `ui/lib.slint`:
//! the theme, the window frame, the keys, the shared widgets, and every global
//! and struct that more than one dialog uses. The other UI crates import them
//! from `"@koopagit_ui_common"`, so each global and struct is one Rust type,
//! defined here. `koopagit-dialogs` re-exports everything here.

slint::include_modules!();
