//! OS specific implementations

#[cfg(windows)]
pub mod win;

#[cfg(unix)]
pub mod unix;

mod r#impl;

pub use r#impl::*;

#[derive(Debug, thiserror::Error)]
/// System implementation error
pub enum Error {
    #[cfg(windows)]
    #[error("Windows related error: {0}")]
    /// Windows related error
    WindowsError(#[from] super::sys::win::Error),
}

// Just a little hack for the infallible unix implementations
impl From<!> for Error {
    fn from(value: !) -> Self {
        value as Self
    }
}
