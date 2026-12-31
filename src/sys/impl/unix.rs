#[cfg(feature = "root")]
pub mod root {
    //! Unix root impl
    pub use crate::sys::unix::root::is_root;
}
