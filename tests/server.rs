#![cfg(all(feature = "pprof", not(target_env = "msvc")))]

use anyhow::Result;
use async_io::Async;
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
    tokio::spawn(connection);

    let request = Request::get(path).body(Empty::<Bytes>::new())?;
    Ok(sender.send_request(request).await?.status())
}

#[tokio::test]
async fn idle_connections() -> Result<()> {
    let addr = start(Config::default()).await?;

    // they take the 2 slots
    let idle = [
        Async::<TcpStream>::connect(addr).await?,
        Async::<TcpStream>::connect(addr).await?,
    ];
    assert!(get(addr, "/unknown").await.is_err());
    drop(idle);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(get(addr, "/unknown").await?, 404);
    Ok(())
}
