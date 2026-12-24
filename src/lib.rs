#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

#[cfg(all(
    any(feature = "pprof_heap_alloc", feature = "pprof_heap_inuse"),
    not(target_env = "msvc")
))]
mod heap;
#[cfg(feature = "jemalloc_profiling")]
mod jemalloc_profiling;
mod server;

// avoids cargo unused warning, enables jemalloc profiling
#[cfg(all(feature = "_pprof_heap", not(target_env = "msvc")))]
use tikv_jemallocator as _;

/// Used by [`jemalloc_profiling`].
#[doc(hidden)]
#[cfg(all(feature = "jemalloc_profiling", not(target_env = "msvc")))]
pub mod __private {
    pub use const_format::concatcp;
    pub use tikv_jemallocator::Jemalloc;
}

#[cfg(feature = "jemalloc_profiling")]
pub use jemalloc_profiling::JemallocConfig;
pub use server::{Config, serve};
