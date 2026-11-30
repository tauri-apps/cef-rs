#[cfg(target_os = "macos")]
use crate::{load_library, unload_library};

pub struct LibraryLoader {
    path: std::path::PathBuf,
}

impl LibraryLoader {
    #[cfg(target_os = "macos")]
    const FRAMEWORK_PATH: &str =
        "Chromium Embedded Framework.framework/Chromium Embedded Framework";

    #[cfg(target_os = "macos")]
    pub fn new(path: &std::path::Path, helper: bool) -> Self {
        let resolver = if helper { "../../.." } else { "../Frameworks" };
        let path = path
            // path is the current_exe path, read the parent to support symlinks
            .parent()
            .unwrap()
            .join(resolver)
            .join(Self::FRAMEWORK_PATH)
            .canonicalize()
            .unwrap();

        Self { path }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn new(path: &std::path::Path, _helper: bool) -> Self {
        let path = path
            // path is the current_exe path, the library is next to it
            .parent()
            .unwrap()
            .join(crate::sys::LIBRARY_NAME);

        Self { path }
    }

    /// Use the library at `path`, wherever it is. On macOS this is the binary inside the
    /// framework, on Linux `libcef.so` and on Windows `libcef.dll`.
    pub fn from_library_path(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }

    // See [cef_load_library] for more documentation.
    pub fn load(&self) -> bool {
        Self::load_library(&self.path)
    }

    #[cfg(target_os = "macos")]
    fn load_library(name: &std::path::Path) -> bool {
        use std::os::unix::ffi::OsStrExt;
        let Ok(name) = std::ffi::CString::new(name.as_os_str().as_bytes()) else {
            return false;
        };
        unsafe { load_library(Some(&*name.as_ptr().cast())) == 1 }
    }

    #[cfg(not(target_os = "macos"))]
    fn load_library(name: &std::path::Path) -> bool {
        match unsafe { crate::sys::load_library(name) } {
            Ok(()) => true,
            Err(err) => {
                eprintln!("{err}");
                false
            }
        }
    }
}

impl Drop for LibraryLoader {
    fn drop(&mut self) {
        // The library stays loaded on Linux and Windows.
        #[cfg(target_os = "macos")]
        if unload_library() != 1 {
            eprintln!("cannot unload framework {}", self.path.display());
        }
    }
}
