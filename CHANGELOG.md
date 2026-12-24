# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
### Added
- Features `pprof_heap_inuse` and `pprof_heap_alloc`, both enabled by `pprof_heap`
- Macro `jemalloc_profiling!()`: sets jemalloc as the global allocator, with the profiling options from `JemallocConfig`
- Module `heap`: `dump_inuse()` and `dump_alloc()` return a heap profile without the HTTP server

### Changed
- **Breaking**: `/debug/pprof/allocs` returns all allocations since the start, like Go pprof. It needs `prof_accum:true` in `malloc_conf`

### Fixed
- Heap profile panics with `prof_accum:true`

## [0.2.4] - 2026-12-22
### Added
- Log a warning when a connection is dropped or an accept fails

### Changed
- Bump jemalloc_pprof and tikv-jemallocator (bundled jemalloc is now 5.4.0)
- Serve at most 2 connections at a time, without keep-alive

### Fixed
- `sampling=0` panics
- Close connections that send no request within 10 seconds (`Config::header_read_timeout`)
- Wait 100 ms before the next accept when an accept fails (it looped without a pause)
- Return an HTTP error instead of closing the connection when a profile fails

## [0.2.3] - 2026-06-29
### Changed
- Bump jemalloc_pprof and tikv-jemallocator

## [0.2.2] - 2026-02-13
### Fixed
- Fix doc_auto_cfg -> doc_cfg (feature merge in rust 1.92)

## [0.2.1] - 2026-02-11
### Changed
- Add `heap_profile_diff` example
- CPU profile endpoint now returns gzip protobuf like memory profile endpoint

## [0.2.0] - 2025-09-05
### Changed
- Use async executor to allow for long running CPU profile and allocs to run concurrently (works with pyroscope for example)

## [0.1.4] - 2025-08-20
### Fixed
- Don't wait for the heap lock if already taken

## [0.1.3] - 2025-08-18
### Fixed
- Remove deadcode warning when all features are disabled

## [0.1.2] - 2025-08-16
### Fixed
- Remove unecessary async-trait usage/dependency

## [0.1.1] - 2025-08-14
### Fixed
- Avoid drop for heap profiling example
- Reduce necessary dependencies

## [0.1.0] - 2025-08-11
### Added
- Initial version
