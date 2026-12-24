[![continuous-integration](https://github.com/killzoner/pprof-hyper-server/actions/workflows/continuous-integration.yml/badge.svg)](https://github.com/killzoner/pprof-hyper-server/actions/workflows/continuous-integration.yml)

# pprof-hyper-server

> **A minimal pprof server implementation using `hyper` without runtime dependency**

## About

Easily CPU/memory profile your Rust application with pprof.

For more details, see:

- [examples](https://github.com/killzoner/pprof-hyper-server/tree/master/examples)

You most likely need a linux-ish machine for it to work (current msvc is not supported for both cpu and memory profiling).

### Cargo features

* `pprof_cpu` enables HTTP endpoint for CPU profiling.
* `pprof_heap_inuse` enables `/debug/pprof/heap` (memory in use).
* `pprof_heap_alloc` enables `/debug/pprof/allocs` (all allocations).
* `pprof_heap` enables `pprof_heap_inuse` and `pprof_heap_alloc`.
* `pprof` enables `pprof_cpu` and `pprof_heap`.
* `jemalloc_profiling` enables a macro to set up jemalloc for heap profiling.

See [`override_allocator_on_supported_platforms`](https://github.com/tikv/jemallocator/blob/0.8.0/jemalloc-sys/README.md#cargo-features) to use jemalloc in C code.

## Basic API usage with pprof client

Install [pprof](https://github.com/google/pprof) client or use the one from Golang toolchain.

With Golang toolchain:

```bash
go tool pprof --http=: http://localhost:6060/debug/pprof/profile # CPU profiling
go tool pprof --http=: http://localhost:6060/debug/pprof/heap # memory in use
go tool pprof --http=: http://localhost:6060/debug/pprof/allocs # all allocations
```

## Related projects

- Project <https://github.com/tikv/pprof-rs> used internally for CPU profiling.
- Project <https://github.com/polarsignals/rust-jemalloc-pprof> used internally for memory profiling using Jemalloc allocator.
