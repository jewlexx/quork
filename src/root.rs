//! Checks if the current process has root privileges.

use crate::sys::Error;

#[allow(clippy::module_name_repetitions, clippy::double_must_use)]
#[must_use]
/// Checks if the process has root privileges
///
/// # Errors
/// - On Windows, may return an error if the process elevation cannot be checked
/// - On Unix-like, no errors will ever be returned
pub fn is_root() -> Result<bool, Error> {
    Ok(crate::sys::root::is_root()?)
}

// TODO: Platform agnostic Uid struct?

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_root() {
        // You probably shouldn't be running cargo commands as root
        // Just checks if the command runs, and is consistent across the inspiration for the implementation
        assert_eq!(is_root().unwrap(), is_root::is_root());
    }
}
