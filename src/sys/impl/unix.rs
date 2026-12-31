#[cfg(feature = "root")]
pub mod root {
    pub use crate::sys::unix::root::is_root;
}
