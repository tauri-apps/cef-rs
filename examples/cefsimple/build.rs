#[cfg(target_os = "windows")]
include!("src/shared/resources.rs");

fn main() {
    cfg_aliases::cfg_aliases! {
        // libcef is loaded at run time, either by CEF itself (macOS) or by our own loader.
        runtime_loaded: { any(target_os = "macos", feature = "runtime-linking") },
    }

    #[cfg(target_os = "windows")]
    winres::WindowsResource::new()
        .set_icon_with_id("resources/win/cefsimple.ico", &IDI_CEFSIMPLE.to_string())
        .set_icon_with_id("resources/win/small.ico", &IDI_SMALL.to_string())
        .compile()
        .unwrap();
}
