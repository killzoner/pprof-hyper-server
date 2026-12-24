/// [jemalloc options](https://jemalloc.net/jemalloc.3.html) set by [`jemalloc_profiling`](crate::jemalloc_profiling).
#[derive(Clone, Debug)]
pub struct JemallocConfig {
    /// Starts sampling at startup. Defaults to true.
    /// If false, both memory endpoints return an error until you activate profiling with `jemalloc_pprof`.
    pub prof_active: bool,
    /// Needed for `/debug/pprof/allocs`. Defaults to true with `pprof_heap_alloc`.
    /// Use a thread pool: each new thread costs memory.
    pub prof_accum: bool,
    /// Takes one sample every 2^n bytes on average. Defaults to 19 (512 KB).
    pub lg_prof_sample: u8,
}

impl JemallocConfig {
    /// Same as `default()`, for use in a constant.
    pub const DEFAULT: Self = Self {
        prof_active: true,
        prof_accum: cfg!(feature = "pprof_heap_alloc"),
        lg_prof_sample: 19,
    };
}

impl Default for JemallocConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Sets jemalloc as the global allocator and enables memory profiling.
/// Call it once, at the root of your app. It does nothing on Windows MSVC, which jemalloc does not support.
///
/// It takes an optional [`JemallocConfig`]:
/// ```
/// use pprof_hyper_server::{JemallocConfig, jemalloc_profiling};
///
/// jemalloc_profiling!(JemallocConfig {
///     lg_prof_sample: 20,
///     ..JemallocConfig::DEFAULT
/// });
/// # fn main() {}
/// ```
#[cfg(not(target_env = "msvc"))]
#[macro_export]
macro_rules! jemalloc_profiling {
    () => {
        $crate::jemalloc_profiling!($crate::JemallocConfig::DEFAULT);
    };
    ($config:expr) => {
        const _: () = {
            #[global_allocator]
            static ALLOC: $crate::__private::Jemalloc = $crate::__private::Jemalloc;

            const CONFIG: $crate::JemallocConfig = $config;

            // jemalloc has a prefix on Apple targets
            #[cfg_attr(target_vendor = "apple", unsafe(export_name = "_rjem_malloc_conf"))]
            #[cfg_attr(not(target_vendor = "apple"), unsafe(export_name = "malloc_conf"))]
            static MALLOC_CONF: &[u8] = $crate::__private::concatcp!(
                "prof:true,prof_active:",
                CONFIG.prof_active,
                ",prof_accum:",
                CONFIG.prof_accum,
                ",lg_prof_sample:",
                CONFIG.lg_prof_sample,
                "\0"
            )
            .as_bytes();
        };
    };
}

/// Does nothing: jemalloc does not support Windows MSVC.
#[cfg(target_env = "msvc")]
#[macro_export]
macro_rules! jemalloc_profiling {
    () => {};
    ($config:expr) => {
        const _: $crate::JemallocConfig = $config;
    };
}

/// Used by [`jemalloc_profiling`](crate::jemalloc_profiling).
#[doc(hidden)]
#[cfg(not(target_env = "msvc"))]
pub mod __private {
    pub use const_format::concatcp;
    pub use tikv_jemallocator::Jemalloc;
}
