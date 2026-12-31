cfg_if::cfg_if! {
    if #[cfg(windows)] {
        mod win;
        pub use win::*;
    } else if #[cfg(unix)] {
        mod unix;
        pub use unix::*;
    }
}
