use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use factory_core::api::Api;
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::clock::SystemClock;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, JoinSet};

use crate::SERVER_VARIABLE;
use crate::events::{Event, EventBus};
use crate::factory::Factory;
use crate::http;
use crate::http::hosts::AllowedHosts;
use crate::http::origins::AllowedOrigins;
use crate::listen_addresses::{ListenAddresses, local_url};
use crate::scheduler::Scheduler;
use crate::scheduler::file_claude_usage_repository::FileClaudeUsageRepository;
use crate::scheduler::file_pause_repository::FilePauseRepository;
use crate::scheduler::scheduler_agent_supervisor::SchedulerAgentSupervisor;
use crate::server_config::ServerConfig;

/// How long the runs have to end once the server is told to stop, after
/// the moment (at most 5 seconds) it waits for an agent that was just
/// starting. Agents are asked to end, then made to, well within it; a run
/// that is checking a gate may not be over by then.
const STOP_GRACE: Duration = Duration::from_secs(15);

/// The server while it serves, on its own threads. Dropping it stops it,
/// and its agents with it.
pub struct RunningServer {
    addresses: Vec<SocketAddr>,
    serving: JoinHandle<anyhow::Result<()>>,
    scheduler: Scheduler,
    /// Says when the process was told to end, if the server listens for
    /// that.
    told: Option<oneshot::Receiver<()>>,
    /// Taken when the server stops.
    runtime: Option<Runtime>,
}

impl RunningServer {
    /// The addresses the server answers on.
    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }

    /// The scheduler that starts the server's agents.
    pub fn scheduler(&self) -> &Scheduler {
        &self.scheduler
    }

    /// Blocks until the server fails or, if it was started as a process,
    /// is told to stop (SIGTERM, Ctrl-C, SIGHUP when its terminal goes,
    /// SIGQUIT), also if it was told before this was called. Dropping the
    /// server then stops the agents at work: their tasks stay in their
    /// phase, for a fresh agent when the server is back.
    pub fn wait(mut self) -> anyhow::Result<()> {
        let (serving, told) = (&mut self.serving, self.told.take());
        match &self.runtime {
            Some(runtime) => runtime.block_on(async {
                tokio::select! {
                    ended = serving => ended?,
                    () = told_to_stop(told) => Ok(()),
                }
            }),
            None => Ok(()),
        }
    }
}

/// However the server ends, a panic of whoever holds it included, its
/// agents are stopped first: they lead process groups of their own, so
/// nothing else would stop them, and a server started again would put a
/// second agent on their tasks. What could not be stopped in time is said
/// on the error stream. The server's own threads are left behind: a
/// request that still runs a project's checks does not keep whoever stops
/// the server waiting.
impl Drop for RunningServer {
    fn drop(&mut self) {
        let left = self.scheduler.stop(STOP_GRACE);
        if !left.is_empty() {
            let tasks: Vec<String> = left
                .iter()
                .map(|task| format!("{}/{}", task.project, task.task))
                .collect();
            eprintln!(
                "factory server: stopped while still driving {}: a gate's checks may still be \
                 running for them",
                tasks.join(", ")
            );
        }
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// Binds every address and starts serving on them the API of the factory
/// `factory` builds, with the scheduler that runs its agents. `factory` is
/// given the host of those agents, to build its agent runner on: it sets
/// `FACTORY_SERVER` to the server's own address on this machine for each
/// agent, and stops them when the server stops. Port 0 takes a free port:
/// the server's `addresses` say which.
pub fn start(
    addresses: &ListenAddresses,
    config: &ServerConfig,
    factory: impl FnOnce(&AgentHost) -> Api,
) -> anyhow::Result<RunningServer> {
    launch(addresses, config, factory, false)
}

/// Starts the server as `start` does, for a process that is the server:
/// from before any agent can start, a signal that would end the process
/// (SIGTERM, Ctrl-C, SIGHUP, SIGQUIT) is kept for `wait` instead, which
/// then stops the agents. The signals stay the server's for the life of
/// the process.
pub fn start_as_process(
    addresses: &ListenAddresses,
    config: &ServerConfig,
    factory: impl FnOnce(&AgentHost) -> Api,
) -> anyhow::Result<RunningServer> {
    launch(addresses, config, factory, true)
}

fn launch(
    addresses: &ListenAddresses,
    config: &ServerConfig,
    factory: impl FnOnce(&AgentHost) -> Api,
    stops_when_told: bool,
) -> anyhow::Result<RunningServer> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("could not start the server's runtime")?;
    let told = match stops_when_told {
        true => Some(runtime.block_on(async { listen_for_stop() })?),
        false => None,
    };
    let listeners = runtime.block_on(bind(addresses))?;
    let addresses = listeners
        .iter()
        .map(|listener| listener.local_addr().map_err(anyhow::Error::from))
        .collect::<anyhow::Result<Vec<SocketAddr>>>()?;
    let agents = AgentHost::new(
        local_url(&addresses)
            .map(|url| (SERVER_VARIABLE.to_string(), url))
            .into_iter()
            .collect(),
    );
    let api = factory(&agents);
    let home = api.home();
    std::fs::create_dir_all(&home)
        .with_context(|| format!("could not create {}", home.display()))?;
    let events = EventBus::new();
    let scheduler = Scheduler::new(
        api.clone(),
        events.clone(),
        Arc::new(FilePauseRepository::new(api.home())),
        Arc::new(FileClaudeUsageRepository::new(api.home())),
        agents,
        Arc::new(SystemClock),
        config.max_agents,
    )?;
    let supervisor = Arc::new(SchedulerAgentSupervisor::default());
    supervisor.supervise(scheduler.clone());
    let factory = Factory::new(api.supervised_by(supervisor), events.clone());
    factory.number_tasks();
    factory.backfill_usage();
    let titling = factory.clone();
    std::thread::Builder::new()
        .name("titles".to_string())
        .spawn(move || titling.title_untitled())
        .context("could not start the thread that titles tasks")?;
    let router = http::router(
        factory,
        scheduler.clone(),
        AllowedOrigins::new(&config.allowed_origins),
        AllowedHosts::new(&config.allowed_hosts),
    );
    let serving = runtime.spawn(serve(listeners, router));
    runtime.spawn(wake_on_events(scheduler.clone(), events.subscribe()));
    let interval = Duration::from_secs(config.pass_interval_secs);
    runtime.spawn(schedule(scheduler.clone(), interval));
    Ok(RunningServer {
        addresses,
        serving,
        scheduler,
        told,
        runtime: Some(runtime),
    })
}

async fn bind(addresses: &ListenAddresses) -> anyhow::Result<Vec<TcpListener>> {
    let mut listeners = Vec::new();
    for address in addresses.as_slice() {
        let listener = TcpListener::bind(address)
            .await
            .with_context(|| format!("could not listen on {address}"))?;
        listeners.push(listener);
    }
    Ok(listeners)
}

/// Serves until a listener fails.
async fn serve(listeners: Vec<TcpListener>, router: axum::Router) -> anyhow::Result<()> {
    let mut serving = JoinSet::new();
    for listener in listeners {
        let router = router.clone();
        serving.spawn(async move { axum::serve(listener, router).await });
    }
    match serving.join_next().await {
        Some(ended) => Ok(ended??),
        None => Ok(()),
    }
}

/// Passes over the queue when the server starts, again each time the
/// scheduler is woken, and at the latest `interval` after the last pass:
/// a task freed outside the server (another process let go of it) wakes
/// nothing.
/// A pass that panics is said on the error stream, and the next one is
/// made as if it had not: the scheduler never stops scheduling silently.
async fn schedule(scheduler: Scheduler, interval: Duration) {
    loop {
        let pass = scheduler.clone();
        let pass = move || {
            pass.watch_pull_requests();
            pass.schedule();
        };
        match tokio::task::spawn_blocking(pass).await {
            Ok(()) => {}
            Err(failure) if failure.is_panic() => {
                eprintln!("factory server: a pass of the scheduler failed: {failure}");
            }
            // The server is stopping: there is no pass to make.
            Err(_) => return,
        }
        let _ = tokio::time::timeout(interval, scheduler.woken()).await;
    }
}

/// Wakes the scheduler after every event: whatever changed may have left
/// a task waiting on an agent.
async fn wake_on_events(scheduler: Scheduler, mut events: Receiver<Event>) {
    loop {
        match events.recv().await {
            Ok(_) | Err(RecvError::Lagged(_)) => scheduler.wake(),
            Err(RecvError::Closed) => return,
        }
    }
}

/// Takes over the signals that ask the process to end: SIGTERM, Ctrl-C,
/// SIGHUP (its terminal or its session went) and SIGQUIT. Each would
/// otherwise end the server at once, with its agents left running. The
/// first one is told to whoever holds what this returns.
fn listen_for_stop() -> anyhow::Result<oneshot::Receiver<()>> {
    let kinds = [
        SignalKind::terminate(),
        SignalKind::interrupt(),
        SignalKind::hangup(),
        SignalKind::quit(),
    ];
    let mut asked = JoinSet::new();
    for kind in kinds {
        let mut told = signal(kind).context("could not listen for the signals that stop it")?;
        asked.spawn(async move {
            told.recv().await;
        });
    }
    let (tell, told) = oneshot::channel();
    tokio::spawn(async move {
        asked.join_next().await;
        let _ = tell.send(());
    });
    Ok(told)
}

/// Returns when the process was told to end; never, for a server that
/// does not listen for that.
async fn told_to_stop(told: Option<oneshot::Receiver<()>>) {
    match told {
        Some(told) => {
            let _ = told.await;
        }
        None => std::future::pending().await,
    }
}
