use anyhow::Result;
use async_io::Async;
use futures_lite::future;
use http_body_util::{BodyExt, Empty};
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use pprof_hyper_server::{Config, serve};
use smol_hyper::rt::FuturesIo;
use std::net::{SocketAddr, TcpListener, TcpStream};
use tokio::task::yield_now;

/// Starts a server on a free port.
pub async fn start(config: Config<'static>) -> Result<SocketAddr> {
    let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    tokio::spawn(serve(addr, config));
    yield_now().await; // serve() binds the port
    Ok(addr)
}

/// Returns an error when the server closes the connection with no response.
pub async fn get(addr: SocketAddr, path: &str) -> Result<(StatusCode, Bytes)> {
    let stream = Async::<TcpStream>::connect(addr).await?;
    let (mut sender, connection) = http1::handshake(FuturesIo::new(stream)).await?;
    let request = Request::get(path).body(Empty::<Bytes>::new())?;
    let response = async {
        let response = sender.send_request(request).await?;
        Ok((
            response.status(),
            response.into_body().collect().await?.to_bytes(),
        ))
    };
    future::zip(response, connection).await.0
}
