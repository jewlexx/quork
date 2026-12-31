#[cfg(feature = "root")]
pub mod root {
    pub use crate::sys::win::root::is_elevated as is_root;
}
