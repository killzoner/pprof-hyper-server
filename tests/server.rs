#![cfg(all(feature = "pprof", not(target_env = "msvc")))]

use anyhow::Result;
use async_io::{Async, block_on};
use futures_lite::future;
use http_body_util::Empty;
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use pprof_hyper_server::{Config, serve};
use smol_hyper::rt::FuturesIo;
use std::{
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};
use tokio::{task::yield_now, time::sleep};

/// Starts a server on a free port.
async fn start(config: Config<'static>) -> Result<SocketAddr> {
    let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    tokio::spawn(serve(addr, config));
    yield_now().await; // serve() binds the port
    Ok(addr)
}

/// Returns an error when the server closes the connection with no response.
async fn get(addr: SocketAddr, path: &str) -> Result<StatusCode> {
    let stream = Async::<TcpStream>::connect(addr).await?;
    let (mut sender, connection) = http1::handshake(FuturesIo::new(stream)).await?;
    let request = Request::get(path).body(Empty::<Bytes>::new())?;
    let (response, _) = future::zip(sender.send_request(request), connection).await;
    Ok(response?.status())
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
