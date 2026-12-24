#![cfg(all(feature = "pprof", not(target_env = "msvc")))]

mod common;

use anyhow::Result;
use async_io::{Async, block_on};
use common::start;
use futures_lite::future;
use hyper::StatusCode;
use pprof_hyper_server::{Config, serve};
use std::{
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};
use tokio::time::sleep;

async fn get(addr: SocketAddr, path: &str) -> Result<StatusCode> {
    Ok(common::get(addr, path).await?.0)
}

// one test: the CPU profiler is global to the process
#[tokio::test]
async fn cpu_profile() -> Result<()> {
    let addr = start(Config::default()).await?;
    assert_eq!(get(addr, "/debug/pprof/profile?sampling=0").await?, 400);
    assert_eq!(get(addr, "/debug/pprof/profile?seconds=0").await?, 400);

    let first = tokio::spawn(get(addr, "/debug/pprof/profile?seconds=2"));
    sleep(Duration::from_millis(500)).await;
    assert_eq!(get(addr, "/debug/pprof/profile?seconds=1").await?, 500);
    assert_eq!(first.await??, 200);
    Ok(())
}

#[tokio::test]
async fn errors_have_a_response() -> Result<()> {
    let addr = start(Config::default()).await?;
    assert_eq!(get(addr, "/unknown").await?, 404);
    // this test binary does not activate heap profiling
    assert_eq!(get(addr, "/debug/pprof/heap").await?, 500);
    Ok(())
}

#[tokio::test]
async fn idle_connections() -> Result<()> {
    let config = Config {
        header_read_timeout: Some(Duration::from_millis(500)),
        ..Default::default()
    };
    let addr = start(config).await?;

    // they take the 2 slots until the header timeout closes them
    let _idle = [
        Async::<TcpStream>::connect(addr).await?,
        Async::<TcpStream>::connect(addr).await?,
    ];
    assert!(get(addr, "/unknown").await.is_err());
    sleep(Duration::from_secs(1)).await;
    assert_eq!(get(addr, "/unknown").await?, 404);
    Ok(())
}

#[test]
fn works_without_tokio() -> Result<()> {
    let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    block_on(future::or(serve(addr, Config::default()), async {
        assert_eq!(get(addr, "/unknown").await?, 404);
        Ok(())
    }))
}
