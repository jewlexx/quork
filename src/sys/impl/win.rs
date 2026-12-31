#[cfg(feature = "root")]
pub mod root {
    //! Windows root impl
    pub use crate::sys::win::root::is_elevated as is_root;
}
