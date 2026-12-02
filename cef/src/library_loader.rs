use std::path::{Path, PathBuf};

pub use crate::sys::LoadError;

/// Loads the CEF library at run time.
pub struct LibraryLoader {
    path: PathBuf,
}

impl LibraryLoader {
    /// Use the framework of the app bundle that the executable at `path` is in.
    ///
    /// `path` is the path of the current executable. `helper` says if it is a helper app,
    /// which is in a bundle of its own inside the `Frameworks` folder of the main app.
    #[cfg(target_os = "macos")]
    pub fn new(path: &Path, helper: bool) -> Self {
        let resolver = if helper { "../../.." } else { "../Frameworks" };
        let path = path
            // Replaces the name of the executable, so `resolver` starts in its folder.
            .with_file_name(resolver)
            .join(crate::sys::LIBRARY_PATH);

        Self { path }
    }

    /// Use the library that is next to the executable at `path`.
    ///
    /// `path` is the path of the current executable.
    #[cfg(not(target_os = "macos"))]
    pub fn new(path: &Path, _helper: bool) -> Self {
        Self {
            path: path.with_file_name(crate::sys::LIBRARY_PATH),
        }
    }

    /// Use the library at `path`, wherever it is.
    ///
    /// On macOS this is the binary inside the framework, on Linux `libcef.so` and on Windows
    /// `libcef.dll`.
    pub fn from_library_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Loads the library.
    ///
    /// Call this in every process, before any other function of CEF.
    /// It does nothing if the library is already loaded.
    pub fn load(&self) -> Result<(), LoadError> {
        unsafe { crate::sys::load_library(&self.path) }
    }
}

impl Drop for LibraryLoader {
    fn drop(&mut self) {
        // Only macOS can unload libcef: there CEF's own loader does the loading, and it can
        // also unload. On Linux and Windows, our loader keeps the function addresses in a
        // `OnceLock`, which every CEF call reads without a lock. It can't be cleared, so libcef
        // stays loaded until the process ends.
        #[cfg(target_os = "macos")]
        if !unsafe { crate::sys::unload_library() } {
            eprintln!("cannot unload framework {}", self.path.display());
        }
    }
}
