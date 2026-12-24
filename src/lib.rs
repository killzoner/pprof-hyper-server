#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

#[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
mod heap;
mod server;

// avoids cargo unused warning, enables jemalloc profiling
#[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
use tikv_jemallocator as _;

pub use server::{Config, serve};
