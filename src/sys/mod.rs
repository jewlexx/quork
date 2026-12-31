//! OS specific implementations

#[cfg(windows)]
pub mod win;

#[cfg(unix)]
pub mod unix;

mod r#impl;

pub use r#impl::*;

#[derive(Debug, thiserror::Error)]
/// Errors when checking if process is root
pub enum Error {
    #[cfg(windows)]
    #[error("Windows related error: {0}")]
    /// The Windows Process elevation cannot be checked
    WindowsError(#[from] super::sys::win::Error),
}

// Just a little hack for the infallible unix implementations
impl From<!> for Error {
    fn from(value: !) -> Self {
        value as Self
    }
}
