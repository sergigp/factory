use std::time::Duration;

const MODEL: &str = "sonnet";
const TIMEOUT: Duration = Duration::from_secs(120);

/// An agent the factory asks for itself: a prompt in, text out, no tools.
pub trait AppAgent: Send + Sync {
    /// Fails if the agent could not be started, exited with an error (its
    /// last lines in the message) or ran past its time.
    fn ask(&self, prompt: &str) -> anyhow::Result<String>;
}

/// `<command> --print <prompt> --output-format text --model sonnet
/// --permission-mode dontAsk`, run in the temp dir, killed after the timeout.
pub struct ClaudeAppAgent {
    command: String,
    timeout: Duration,
}

impl ClaudeAppAgent {
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            timeout: TIMEOUT,
        }
    }

    pub fn with_timeout(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }
}

impl AppAgent for ClaudeAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String> {
        Ok(String::new())
    }
}

/// An agent held in memory: it answers every prompt the same way, and
/// remembers what it was asked.
#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryAppAgent {
    answer: Result<String, String>,
    prompts: std::sync::Mutex<Vec<String>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryAppAgent {
    pub fn answering(answer: &str) -> Self {
        Self {
            answer: Ok(answer.to_string()),
            prompts: std::sync::Mutex::new(vec![]),
        }
    }

    pub fn failing(problem: &str) -> Self {
        Self {
            answer: Err(problem.to_string()),
            prompts: std::sync::Mutex::new(vec![]),
        }
    }

    /// The prompts it was asked, in order.
    pub fn prompts(&self) -> Vec<String> {
        self.prompts.lock().unwrap().clone()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl AppAgent for InMemoryAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        self.answer
            .clone()
            .map_err(|problem| anyhow::anyhow!(problem))
    }
}
