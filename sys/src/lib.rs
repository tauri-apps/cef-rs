#![doc = include_str!("../README.md")]

#[allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
mod bindings;
#[cfg(not(runtime_rust_loader))]
pub use bindings::*;

#[cfg(runtime_loaded)]
mod loader;
#[cfg(runtime_loaded)]
pub use loader::*;

#[cfg(target_os = "windows")]
impl Default for HWND {
    fn default() -> Self {
        Self(std::ptr::null_mut())
    }
}

#[cfg(target_os = "windows")]
impl Default for HINSTANCE {
    fn default() -> Self {
        Self(std::ptr::null_mut())
    }
}

use std::{
    env::{
        self,
        consts::{ARCH, OS},
    },
    fs,
    path::PathBuf,
};

pub fn get_cef_dir() -> Option<PathBuf> {
    let cef_path_env = env::var("FLATPAK")
        .map(|_| String::from("/usr/lib"))
        .or_else(|_| env::var("CEF_PATH"));

    match cef_path_env {
        Ok(cef_path) => {
            // Allow overriding the CEF path with environment variables.
            let configured_path = PathBuf::from(cef_path);
            let cef_dir = format!("cef_{OS}_{ARCH}");
            let package_version = env!("CARGO_PKG_VERSION");
            let cef_version = package_version
                .split_once('+')
                .map(|(_, version)| version)
                .unwrap_or(package_version);

            [
                configured_path.join(cef_version).join(&cef_dir),
                configured_path,
            ]
            .into_iter()
            .find_map(|path| fs::exists(&path).ok()?.then(|| path.canonicalize().ok()))
            .flatten()
        }
        Err(_) => {
            let out_dir = PathBuf::from(env!("OUT_DIR"));
            let cef_dir = format!("cef_{OS}_{ARCH}");
            let cef_dir = out_dir.join(&cef_dir).canonicalize().ok()?;
            fs::exists(&cef_dir).ok()?.then_some(cef_dir)
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_cef_dir() {
        let _ = get_cef_dir().expect("CEF not found");
    }

    #[test]
    fn test_init() {
        use std::ptr::*;

        unsafe {
            #[cfg(runtime_loaded)]
            {
                let cef_dir = get_cef_dir().expect("CEF not found");
                load_library(&cef_dir.join(LIBRARY_PATH)).expect("failed to load libcef");
            }

            assert_eq!(cef_initialize(null(), null(), null_mut(), null_mut()), 0);
        };
    }
}
