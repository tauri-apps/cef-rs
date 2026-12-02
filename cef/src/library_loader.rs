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
    /// On macOS this is the binary inside the framework, on Linux `libcef.so`, and on Windows
    /// `libcef.dll`.
    pub fn from_library_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Loads the library.
    ///
    /// Call this in every process, before any other function of CEF.
    /// It does nothing if the library is already loaded.
    ///
    /// The library stays loaded when the `LibraryLoader` is dropped. Call [`Self::unload`] to
    /// unload it.
    pub fn load(&self) -> Result<(), LoadError> {
        unsafe { crate::sys::load_library(&self.path) }
    }

    /// Unloads the library, on the platforms that can do that.
    ///
    /// Only macOS can unload libcef, see `cef_dll_sys::unload_library`. On Linux and Windows
    /// this does nothing, and the library stays loaded until the process ends.
    ///
    /// Returns `false` if CEF could not unload the library.
    ///
    /// # Safety
    /// No function of CEF may be called after this, until [`Self::load`] loads it again.
    pub unsafe fn unload(&self) -> bool {
        #[cfg(target_os = "macos")]
        let unloaded = unsafe { crate::sys::unload_library() };

        #[cfg(not(target_os = "macos"))]
        let unloaded = true;

        unloaded
    }
}
