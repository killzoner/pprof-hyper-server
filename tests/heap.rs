#![cfg(all(
    feature = "pprof",
    feature = "jemalloc_profiling",
    not(target_env = "msvc")
))]

mod common;

use anyhow::Result;
use flate2::read::GzDecoder;
use pprof::protos::{Message, Profile};
use pprof_hyper_server::Config;
use std::{hint::black_box, io::Read, net::SocketAddr};

pprof_hyper_server::jemalloc_profiling!();

const MB: usize = 1024 * 1024; // in bytes

/// Returns the sample type and the sum of all samples in MB.
async fn get(addr: SocketAddr, path: &str) -> Result<(String, usize)> {
    let (status, body) = common::get(addr, path).await?;
    assert_eq!(status, 200);
    let mut proto = Vec::new();
    GzDecoder::new(&body[..]).read_to_end(&mut proto)?;

    let profile = Profile::decode(&proto[..])?;
    let sample_type = profile.string_table[profile.sample_type[0].ty as usize].clone();
    let bytes: i64 = profile.sample.iter().map(|s| s.value[0]).sum();
    Ok((sample_type, bytes as usize / MB))
}

#[tokio::test]
async fn heap_is_live() -> Result<()> {
    let addr = common::start(Config::default()).await?;

    let _kept = black_box(vec![1u8; 50 * MB]);
    for _ in 0..500 {
        black_box(vec![1u8; MB]);
    }

    // sampled estimate: 50 MB in use
    let (sample_type, mb) = get(addr, "/debug/pprof/heap").await?;
    assert_eq!(sample_type, "inuse_space");
    assert!((40..100).contains(&mb), "{mb} MB in use");
    Ok(())
}
