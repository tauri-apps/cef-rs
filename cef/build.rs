fn main() {
    cfg_aliases::cfg_aliases! {
        // libcef is loaded at run time, either by CEF itself (macOS) or by our own loader.
        runtime_loaded: { any(target_os = "macos", feature = "runtime-linking") },
        // libcef is loaded at run time by our own loader, instead of being linked.
        rust_loader: { all(feature = "runtime-linking", not(target_os = "macos")) },
    }
}
