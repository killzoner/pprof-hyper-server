/// [jemalloc options](https://jemalloc.net/jemalloc.3.html) set by [`jemalloc_profiling`](crate::jemalloc_profiling).
#[derive(Clone, Debug)]
pub struct JemallocConfig {
    /// Starts sampling at startup. Defaults to true.
    /// If false, the memory endpoints return an error until you activate profiling with `jemalloc_pprof`.
    pub prof_active: bool,
    /// Needed for `/debug/pprof/allocs`. Defaults to true with `pprof_heap_alloc`.
    /// Use a thread pool: each new thread costs memory.
    pub prof_accum: bool,
    /// Takes one sample every 2^n bytes on average. Defaults to 19 (512 KB).
    pub lg_prof_sample: u8,
}

impl JemallocConfig {
    /// Default options.
    pub const DEFAULT: Self = Self {
        prof_active: true,
        prof_accum: cfg!(feature = "pprof_heap_alloc"),
        lg_prof_sample: 19,
    };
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
#[macro_export]
macro_rules! jemalloc_profiling {
    () => {
        $crate::jemalloc_profiling!($crate::JemallocConfig::DEFAULT);
    };
    ($config:expr) => {
        #[cfg(target_env = "msvc")]
        const _: $crate::JemallocConfig = $config;

        #[cfg(not(target_env = "msvc"))]
        const _: () = {
            #[global_allocator]
            static ALLOC: $crate::__private::Jemalloc = $crate::__private::Jemalloc;

            const CONFIG: $crate::JemallocConfig = $config;

            const MALLOC_CONF: &[u8] = $crate::__private::concatcp!(
                "prof:true,prof_active:",
                CONFIG.prof_active,
                ",prof_accum:",
                CONFIG.prof_accum,
                ",lg_prof_sample:",
                CONFIG.lg_prof_sample,
                "\0"
            )
            .as_bytes();

            // jemalloc reads one of these names, depending on the target
            #[unsafe(export_name = "malloc_conf")]
            static UNPREFIXED: &[u8] = MALLOC_CONF;
            #[unsafe(export_name = "_rjem_malloc_conf")]
            static PREFIXED: &[u8] = MALLOC_CONF;
        };
    };
}
