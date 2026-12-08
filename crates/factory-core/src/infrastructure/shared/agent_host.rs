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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_start_with_no_environment_and_the_default_grace() {
        let host = AgentHost::default();

        assert_eq!(
            (
                host.environment().to_vec(),
                host.stop_grace(),
                host.is_stopping()
            ),
            (vec![], STOP_GRACE, false)
        );
    }

    #[test]
    fn it_should_keep_the_environment_and_grace_it_was_given() {
        let environment = vec![("FACTORY_PORT".to_string(), "4100".to_string())];

        let host = AgentHost::new(environment.clone()).with_stop_grace(Duration::from_millis(250));

        assert_eq!(
            (host.environment().to_vec(), host.stop_grace()),
            (environment, Duration::from_millis(250))
        );
    }

    #[test]
    fn it_should_stop_every_clone_of_the_host() {
        let host = AgentHost::default();
        let clone = host.clone();

        host.stop();

        assert_eq!((host.is_stopping(), clone.is_stopping()), (true, true));
    }

    #[test]
    fn it_should_stop_only_the_session_it_was_told_to_stop() {
        let host = AgentHost::default();
        let clone = host.clone();
        let stopped = Path::new("/projects/a/logs/fix-login.log");
        let other = Path::new("/projects/b/logs/fix-login.log");

        host.stop_session(stopped);

        assert_eq!(
            (
                host.stops_session(stopped),
                clone.stops_session(stopped),
                host.stops_session(other),
                host.is_stopping()
            ),
            (true, true, false, false)
        );
    }
}
