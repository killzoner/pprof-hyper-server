#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

#[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
mod heap;
#[cfg(feature = "pprof_heap")]
mod jemalloc_profiling;
mod server;

#[doc(hidden)]
#[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
pub use jemalloc_profiling::__private;
#[cfg(feature = "pprof_heap")]
pub use jemalloc_profiling::JemallocConfig;
pub use server::{Config, serve};
