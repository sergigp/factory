use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// How long an agent that was told to stop has to end by itself.
const STOP_GRACE: Duration = Duration::from_secs(5);

/// Whoever starts the agents on this machine: what it adds to the
/// environment of each one, and its word that it is stopping, which stops
/// every agent at work.
#[derive(Debug, Clone)]
pub struct AgentHost {
    environment: Vec<(String, String)>,
    stop_grace: Duration,
    stopping: Arc<AtomicBool>,
}

impl AgentHost {
    pub fn new(environment: Vec<(String, String)>) -> Self {
        Self {
            environment,
            stop_grace: STOP_GRACE,
            stopping: Arc::default(),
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
}

impl Default for AgentHost {
    fn default() -> Self {
        Self::new(vec![])
    }
}
