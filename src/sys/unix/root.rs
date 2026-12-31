//! Checks if process has root privileges

use core::convert::Infallible;

#[allow(clippy::module_name_repetitions)]
#[must_use]
/// Checks if the process is running as root
///
/// # Errors
/// - Infallible
pub fn is_root() -> Result<bool, Infallible> {
    Ok(nix::unistd::Uid::effective().is_root())
}
