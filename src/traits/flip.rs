//! Utilities to flip booleans

use core::sync::atomic::AtomicBool;

/// Flip the given value
///
/// Usually used to flip a boolean value
pub trait Flip {
    #[must_use]
    /// Returns the flipped value
    fn flipped(&self) -> Self;

    /// Mutates the value to the flipped value
    fn flip(&mut self)
    where
        Self: Sized,
    {
        *self = self.flipped();
    }
}

impl Flip for bool {
    fn flipped(&self) -> Self {
        !self
    }
}

/// Error types for the [`FlipImmut`] trait
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[cfg(feature = "std")]
    #[error("Error with std lock")]
    /// The error returned by the std `try_lock` method
    StdLockError,

    /// The [`parking_lot::Mutex::try_lock`] function returned [`None`]
    #[cfg(feature = "parking_lot")]
    #[error("Error with parking lot lock")]
    LockError,
}

#[allow(clippy::module_name_repetitions)]
/// Immutable version of the [`Flip`] trait, intended for use on static variables
pub trait TryFlipImmut<T: Flip>
where
    Self: Sized,
    Self::Error: core::fmt::Debug,
{
    /// The error type for the immutable flip trait
    type Error;

    /// Attempt to flip the value
    ///
    /// # Errors
    /// - When `parking_lot` feature is enabled, will return an error if [`parking_lot::Mutex::try_lock()`] returns an error
    fn try_flip(&self) -> Result<(), Self::Error>;

    /// Attempt to flip the value, without mutating the value
    ///
    /// # Errors
    /// - When `parking_lot` feature is enabled, will return an error if [`parking_lot::Mutex::try_lock()`] returns an error
    fn try_flipped(&self) -> Result<T, Self::Error>;
}

/// Immutable version of the [`Flip`] trait, intended for use on static variables
///
/// # Examples
///
/// ```
/// use quork::traits::flip::{TryFlipImmut, Flip};
/// use std::sync::atomic::{AtomicBool, Ordering};
///
/// static FOO: AtomicBool = AtomicBool::new(false);
/// assert!(!FOO.load(Ordering::Relaxed));
/// FOO.flip();
/// assert!(FOO.load(Ordering::Relaxed));
/// ```
pub trait FlipImmut<T: Flip>
where
    Self: Sized,
{
    fn flip(&self);

    fn flipped(&self) -> T;
}

#[cfg(feature = "std")]
mod _std {
    use std::sync::Mutex;

    use super::{Error, Flip, FlipImmut, TryFlipImmut};

    impl<T: Flip> TryFlipImmut<T> for Mutex<T> {
        type Error = Error;

        fn try_flip(&self) -> Result<(), Self::Error> {
            self.try_lock().map_err(|_| Error::StdLockError)?.flip();

            Ok(())
        }

        fn try_flipped(&self) -> Result<T, Self::Error> {
            Ok(self.try_lock().map_err(|_| Error::StdLockError)?.flipped())
        }
    }

    #[cfg(feature = "parking_lot")]
    impl<T: Flip> TryFlipImmut<T> for parking_lot::Mutex<T> {
        type Error = Error;

        fn try_flip(&self) -> Result<(), Self::Error> {
            match self.try_lock() {
                Some(mut v) => {
                    v.flip();
                    Ok(())
                }
                None => Err(Error::LockError),
            }
        }

        fn try_flipped(&self) -> Result<T, Self::Error> {
            match self.try_lock() {
                Some(v) => Ok(v.flipped()),
                None => Err(Error::LockError),
            }
        }
    }

    #[cfg(feature = "parking_lot")]
    impl<T: Flip> FlipImmut<T> for parking_lot::Mutex<T> {
        fn flip(&self) {
            self.lock().flip();
        }

        fn flipped(&self) -> T {
            self.lock().flipped()
        }
    }
}

impl FlipImmut<bool> for AtomicBool {
    fn flip(&self) {
        let mut value = self.load(std::sync::atomic::Ordering::Relaxed);
        value.flip();
        self.store(value, std::sync::atomic::Ordering::Relaxed);
    }

    fn flipped(&self) -> bool {
        let value = self.load(std::sync::atomic::Ordering::Relaxed);
        value.flipped()
    }
}

#[cfg(test)]
mod tests {
    use core::sync::atomic::AtomicBool;
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn test_flip_bool() {
        let mut bool = true;

        assert!(bool);

        bool.flip();

        assert!(!bool);

        assert!(bool.flipped());
    }

    static BOOL: Mutex<bool> = Mutex::new(true);

    #[test]
    fn test_flip_mutex() {
        assert!(*BOOL.lock().unwrap());

        BOOL.try_flip().unwrap();

        assert!(!*BOOL.lock().unwrap());

        assert!(BOOL.try_flipped().unwrap());
    }

    #[cfg(feature = "parking_lot")]
    static PARKING_LOT: parking_lot::Mutex<bool> = parking_lot::Mutex::new(true);

    #[cfg(feature = "parking_lot")]
    #[test]
    fn test_flip_parking_mutex() {
        assert!(*PARKING_LOT.lock());

        PARKING_LOT.flip();

        assert!(!*PARKING_LOT.lock());

        assert!(PARKING_LOT.flipped());
    }

    static ATOMIC: AtomicBool = AtomicBool::new(true);

    #[test]
    fn test_flip_atomic() {
        let bool = ATOMIC.load(std::sync::atomic::Ordering::Relaxed);

        assert!(bool);

        ATOMIC.flip();
    }
}
