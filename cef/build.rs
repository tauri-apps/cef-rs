fn main() {
    cfg_aliases::cfg_aliases! {
        // libcef is loaded at run time, either by CEF itself (macOS) or by our own loader.
        runtime_loaded: { any(target_os = "macos", feature = "load-library") },
        // libcef is loaded at run time by our own loader, instead of being linked.
        rust_loader: { all(feature = "load-library", not(target_os = "macos")) },
    }
}
