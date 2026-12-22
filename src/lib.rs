#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

use anyhow::Result;
use async_executor::Executor;
use async_io::{Async, Timer};
use http_body_util::Full;
use hyper::{
    Method, Request, Response, StatusCode, Uri,
    body::{Bytes, Incoming},
    service::service_fn,
};
use smol_hyper::rt::{FuturesIo, SmolTimer};
use std::{
    borrow::Cow,
    collections::HashMap,
    convert::Infallible,
    net::{SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    time::Duration,
};

// avoids cargo unused warning, enables jemalloc profiling
#[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
use tikv_jemallocator as _;

const MAX_CONNECTIONS: usize = 2; // 1 cpu + 1 mem
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

/// Config allows customizing global pprof config.
#[derive(Default, Clone, Debug)]
#[allow(dead_code)]
pub struct Config<'a> {
    /// Defaults to pprof_cpu::PPROF_BLOCKLIST.
    pub pprof_blocklist: Option<&'a [&'a str]>,
    /// Defaults to pprof_cpu::PPROF_DEFAULT_SECONDS.
    pub pprof_default_seconds: Option<i32>,
    /// Defaults to pprof_cpu::PPROF_DEFAULT_SAMPLING.
    pub pprof_default_sampling: Option<i32>,
    /// Defaults to HEADER_READ_TIMEOUT.
    pub header_read_timeout: Option<Duration>,
}

#[cfg(all(feature = "pprof_cpu", not(target_env = "msvc")))]
mod pprof_cpu {
    pub const PPROF_BLOCKLIST: &[&str; 4] = &["libc", "libgcc", "pthread", "vdso"];
    pub const PPROF_DEFAULT_SECONDS: i32 = 30; // same as golang pprof
    pub const PPROF_DEFAULT_SAMPLING: i32 = 99;
}

struct Task<'a> {
    client: Async<TcpStream>,
    #[allow(dead_code)]
    config: Arc<Config<'a>>,
    _slot: Arc<()>,
}

impl Task<'_> {
    /// Handle a new client.
    async fn handle_client(self) {
        hyper::server::conn::http1::Builder::new()
            .timer(SmolTimer::new())
            .header_read_timeout(
                self.config
                    .header_read_timeout
                    .unwrap_or(HEADER_READ_TIMEOUT),
            )
            .keep_alive(false) // an idle client must not hold a slot
            .serve_connection(
                FuturesIo::new(&self.client),
                service_fn(|req| self.serve(req)),
            )
            .await
            .unwrap_or_default(); // ignore early connection close errors
    }

    async fn serve(&self, req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
        let response = match (req.method(), req.uri().path()) {
            (&Method::GET, "/debug/pprof/allocs" | "/debug/pprof/heap") => {
                self.memory_profile().await
            }
            (&Method::GET, "/debug/pprof/profile") => self.cpu_profile(req).await,
            _ => not_found(),
        };

        Ok(response
            .unwrap_or_else(|err| text(StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}"))))
    }
}

impl Task<'_> {
    #[cfg(all(feature = "pprof_cpu", not(target_env = "msvc")))]
    async fn cpu_profile(&self, req: Request<Incoming>) -> Result<Response<Full<Bytes>>> {
        use crate::pprof_cpu::*;
        use flate2::write::GzEncoder;
        use pprof::{ProfilerGuardBuilder, protos::Message};
        use std::io::Write;

        let params = get_params(req.uri());

        let profile_seconds = parse_i32_params(
            &params,
            "seconds",
            self.config
                .pprof_default_seconds
                .unwrap_or(PPROF_DEFAULT_SECONDS),
        );
        let profile_sampling = parse_i32_params(
            &params,
            "sampling",
            self.config
                .pprof_default_sampling
                .unwrap_or(PPROF_DEFAULT_SAMPLING),
        );

        // a sampling of 0 panics in pprof and breaks CPU profiles until restart
        if profile_seconds < 1 || profile_sampling < 1 {
            return Ok(text(
                StatusCode::BAD_REQUEST,
                "seconds and sampling must be at least 1",
            ));
        }

        let blocklist = self.config.pprof_blocklist.unwrap_or(PPROF_BLOCKLIST);
        let guard = ProfilerGuardBuilder::default()
            .frequency(profile_sampling)
            .blocklist(blocklist)
            .build()?;

        Timer::after(Duration::from_secs(profile_seconds.try_into()?)).await;

        let profile = guard.report().build()?.pprof()?;

        let mut content = Vec::new();
        profile.encode(&mut content)?;

        let mut gz = GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&content)?;
        let compressed = gz.finish()?;

        Ok(Response::new(Full::new(Bytes::from(compressed))))
    }

    #[cfg(any(not(feature = "pprof_cpu"), target_env = "msvc"))]
    async fn cpu_profile(&self, _: Request<Incoming>) -> Result<Response<Full<Bytes>>> {
        not_found()
    }

    #[cfg(all(feature = "pprof_heap", not(target_env = "msvc")))]
    async fn memory_profile(&self) -> Result<Response<Full<Bytes>>> {
        let prof_ctl = jemalloc_pprof::PROF_CTL.as_ref();

        match prof_ctl {
            None => Err(anyhow::anyhow!("heap profiling not activated")),
            Some(prof_ctl) => {
                let mut prof_ctl = prof_ctl.try_lock()?;

                if !prof_ctl.activated() {
                    return Err(anyhow::anyhow!("heap profiling not activated"));
                }

                let pprof = prof_ctl.dump_pprof()?;

                Ok(Response::new(Full::new(Bytes::from(pprof))))
            }
        }
    }

    #[cfg(any(not(feature = "pprof_heap"), target_env = "msvc"))]
    async fn memory_profile(&self) -> Result<Response<Full<Bytes>>> {
        not_found()
    }
}

#[allow(dead_code)]
fn get_params<'a>(uri: &'a Uri) -> HashMap<Cow<'a, str>, Cow<'a, str>> {
    let params: HashMap<Cow<'_, str>, Cow<'_, str>> = uri
        .query()
        .map(|v| form_urlencoded::parse(v.as_bytes()).collect())
        .unwrap_or_default();

    params
}

#[allow(dead_code)]
fn parse_i32_params<'a>(
    params: &'a HashMap<Cow<'a, str>, Cow<'a, str>>,
    name: &str,
    default: i32,
) -> i32 {
    params
        .get(name)
        .and_then(|e| e.parse::<i32>().ok())
        .unwrap_or(default)
}

fn not_found() -> Result<Response<Full<Bytes>>> {
    Ok(text(StatusCode::NOT_FOUND, "Not Found"))
}

fn text(status: StatusCode, body: impl Into<Bytes>) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::new(body.into()));
    *response.status_mut() = status;
    response
}

/// Listens for incoming connections and serves them under pprof HTTP API.
pub async fn serve<'a>(bind_address: SocketAddr, config: Config<'a>) -> Result<()> {
    let listener = Async::<TcpListener>::bind(bind_address)?;
    let config = Arc::new(config);
    // one clone per open connection, dropped even on panic
    let slots = Arc::new(());
    let ex = Executor::new();

    ex.run(async {
        // we don't need a multi threaded server to serve pprof server, but don't want it to be a source of DOS.
        loop {
            let client = match listener.accept().await {
                Ok((client, _)) => client,
                Err(err) => {
                    log::warn!("accept failed: {err}");
                    // accept fails again at once when the process has no file descriptor left
                    Timer::after(ACCEPT_RETRY_DELAY).await;
                    continue;
                }
            };

            if Arc::strong_count(&slots) > MAX_CONNECTIONS {
                log::warn!("connection dropped: {MAX_CONNECTIONS} already open");
                continue;
            }

            let task = Task {
                client,
                config: config.clone(),
                _slot: slots.clone(),
            };
            ex.spawn(task.handle_client()).detach();
        }
    })
    .await
}
