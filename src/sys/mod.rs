//! OS specific implementations

#[cfg(windows)]
pub mod win;

#[cfg(unix)]
pub mod unix;

mod r#impl;

use core::convert::Infallible;

pub use r#impl::*;

#[derive(Debug, thiserror::Error)]
/// System implementation error
pub enum Error {
    #[cfg(windows)]
    #[error("Windows related error: {0}")]
    /// Windows related error
    WindowsError(#[from] super::sys::win::Error),
}

impl From<Infallible> for Error {
    fn from(_: Infallible) -> Self {
        unreachable!()
    }
}
