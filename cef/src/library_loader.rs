use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use crate::{load_library, unload_library};

#[cfg(not(target_os = "macos"))]
pub use crate::sys::LoadError;

/// Why [`LibraryLoader::load`] failed.
#[cfg(target_os = "macos")]
#[derive(Debug)]
pub enum LoadError {
    /// There is no usable framework binary at `path`.
    NotFound {
        /// Where the framework binary was expected.
        path: PathBuf,

        /// The reason the system gave.
        source: std::io::Error,
    },

    /// `cef_load_library` could not load the framework binary at `path`.
    Framework {
        /// The framework binary.
        path: PathBuf,
    },
}

#[cfg(target_os = "macos")]
impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { path, source } => {
                write!(f, "cannot find framework {}: {source}", path.display())
            }
            Self::Framework { path } => write!(f, "cannot load framework {}", path.display()),
        }
    }
}

#[cfg(target_os = "macos")]
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotFound { source, .. } => Some(source),
            Self::Framework { .. } => None,
        }
    }
}

/// Loads the CEF library at run time.
pub struct LibraryLoader {
    path: PathBuf,
}

impl LibraryLoader {
    #[cfg(target_os = "macos")]
    const FRAMEWORK_PATH: &str =
        "Chromium Embedded Framework.framework/Chromium Embedded Framework";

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
            .join(Self::FRAMEWORK_PATH);

        Self { path }
    }

    /// Use the library that is next to the executable at `path`.
    ///
    /// `path` is the path of the current executable.
    #[cfg(not(target_os = "macos"))]
    pub fn new(path: &Path, _helper: bool) -> Self {
        Self {
            path: path.with_file_name(crate::sys::LIBRARY_NAME),
        }
    }

    /// Use the library at `path`, wherever it is. On macOS this is the binary inside the
    /// framework, on Linux `libcef.so` and on Windows `libcef.dll`.
    pub fn from_library_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Loads the library.
    ///
    /// Call this in every process, before any other function of CEF.
    /// On Linux and Windows it does nothing if the library is already loaded.
    #[cfg(target_os = "macos")]
    pub fn load(&self) -> Result<(), LoadError> {
        use std::os::unix::ffi::OsStrExt as _;

        let not_found = |source| LoadError::NotFound {
            path: self.path.clone(),
            source,
        };
        // Also resolves symlinks.
        let path = self.path.canonicalize().map_err(not_found)?;
        let name = std::ffi::CString::new(path.as_os_str().as_bytes())
            .map_err(|err| not_found(err.into()))?;

        if unsafe { load_library(Some(&*name.as_ptr().cast())) } == 1 {
            Ok(())
        } else {
            Err(LoadError::Framework { path })
        }
    }

    /// Loads the library.
    ///
    /// Call this in every process, before any other function of CEF.
    /// On Linux and Windows it does nothing if the library is already loaded.
    #[cfg(not(target_os = "macos"))]
    pub fn load(&self) -> Result<(), LoadError> {
        unsafe { crate::sys::load_library(&self.path) }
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
