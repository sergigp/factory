use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// How long an agent that was told to stop has to end by itself.
const STOP_GRACE: Duration = Duration::from_secs(5);

/// Whoever starts the agents on this machine: what it adds to the
/// environment of each one, and its word that it is stopping, which stops
/// every agent at work, or its word to stop one session alone.
#[derive(Debug, Clone)]
pub struct AgentHost {
    environment: Vec<(String, String)>,
    stop_grace: Duration,
    stopping: Arc<AtomicBool>,
    /// The logs of the sessions told to stop, each alone.
    stopped_sessions: Arc<Mutex<HashSet<PathBuf>>>,
}

impl AgentHost {
    pub fn new(environment: Vec<(String, String)>) -> Self {
        Self {
            environment,
            stop_grace: STOP_GRACE,
            stopping: Arc::default(),
            stopped_sessions: Arc::default(),
        }
    }

    /// Gives a stopped agent, and whatever it started, this long to end
    /// before they are killed.
    pub fn with_stop_grace(self, stop_grace: Duration) -> Self {
        Self { stop_grace, ..self }
    }

    /// The variables every agent is started with, beyond the host's own.
    pub fn environment(&self) -> &[(String, String)] {
        &self.environment
    }

    pub fn stop_grace(&self) -> Duration {
        self.stop_grace
    }

    /// Stops every agent at work, and lets no other start. There is no
    /// way back: a host stops once, when its process ends.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
    }

    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }

    /// Stops the session that logs to `log`, and no other; one not started
    /// yet never starts. A session is named by its log: a task's slug may
    /// repeat across projects, its session's log does not.
    pub fn stop_session(&self, log: &Path) {
        self.sessions().insert(log.to_path_buf());
    }

    pub fn stops_session(&self, log: &Path) -> bool {
        self.sessions().contains(log)
    }

    fn sessions(&self) -> MutexGuard<'_, HashSet<PathBuf>> {
        self.stopped_sessions
            .lock()
            .unwrap_or_else(|held| held.into_inner())
    }
}

impl Default for AgentHost {
    fn default() -> Self {
        Self::new(vec![])
    }
}
