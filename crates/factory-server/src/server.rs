use std::net::SocketAddr;

use anyhow::Context;
use factory_core::api::Api;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tokio::task::{JoinHandle, JoinSet};

use crate::events::EventBus;
use crate::factory::Factory;
use crate::http;
use crate::listen_addresses::ListenAddresses;

/// The server, bound to its addresses and not serving yet.
struct Server {
    listeners: Vec<TcpListener>,
    router: axum::Router,
}

impl Server {
    /// Binds every address. Port 0 takes a free port: `addresses` says
    /// which.
    async fn bind(api: Api, addresses: &ListenAddresses) -> anyhow::Result<Self> {
        let mut listeners = Vec::new();
        for address in addresses.as_slice() {
            let listener = TcpListener::bind(address)
                .await
                .with_context(|| format!("could not listen on {address}"))?;
            listeners.push(listener);
        }
        let factory = Factory::new(api, EventBus::new());
        Ok(Self {
            listeners,
            router: http::router(factory),
        })
    }

    /// The addresses the server is bound to.
    fn addresses(&self) -> anyhow::Result<Vec<SocketAddr>> {
        self.listeners
            .iter()
            .map(|listener| listener.local_addr().map_err(anyhow::Error::from))
            .collect()
    }

    /// Serves until a listener fails.
    async fn run(self) -> anyhow::Result<()> {
        let mut serving = JoinSet::new();
        for listener in self.listeners {
            let router = self.router.clone();
            serving.spawn(async move { axum::serve(listener, router).await });
        }
        match serving.join_next().await {
            Some(ended) => Ok(ended??),
            None => Ok(()),
        }
    }
}

/// The server while it serves, on its own threads. Dropping it stops it.
pub struct RunningServer {
    addresses: Vec<SocketAddr>,
    serving: JoinHandle<anyhow::Result<()>>,
    runtime: Runtime,
}

impl RunningServer {
    /// The addresses the server answers on.
    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }

    /// Blocks until the server fails.
    pub fn wait(self) -> anyhow::Result<()> {
        self.runtime.block_on(self.serving)?
    }
}

/// Binds every address and starts serving the API of `api` on them.
pub fn start(api: Api, addresses: &ListenAddresses) -> anyhow::Result<RunningServer> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("could not start the server's runtime")?;
    let server = runtime.block_on(Server::bind(api, addresses))?;
    let addresses = server.addresses()?;
    let serving = runtime.spawn(server.run());
    Ok(RunningServer {
        addresses,
        serving,
        runtime,
    })
}
