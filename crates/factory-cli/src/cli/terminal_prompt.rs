use std::io::{BufRead, Write};

/// Asks a human for a line of text.
pub trait Prompt {
    /// The line typed after `question` (written on stderr); None when input
    /// ends.
    fn ask(&self, question: &str) -> anyhow::Result<Option<String>>;
}

/// Reads the line from stdin, with the question on stderr.
pub struct TerminalPrompt;

impl Prompt for TerminalPrompt {
    fn ask(&self, question: &str) -> anyhow::Result<Option<String>> {
        let mut stderr = std::io::stderr();
        write!(stderr, "{question}")?;
        stderr.flush()?;
        let mut line = String::new();
        let read = std::io::stdin().lock().read_line(&mut line)?;
        Ok((read > 0).then(|| line.trim_end_matches(['\r', '\n']).to_string()))
    }
}

/// Answers from a list of lines, and says when they run out.
#[cfg(test)]
pub struct ScriptedPrompt {
    lines: std::sync::Mutex<std::collections::VecDeque<String>>,
}

#[cfg(test)]
impl ScriptedPrompt {
    pub fn typing(lines: &[&str]) -> Self {
        Self {
            lines: std::sync::Mutex::new(lines.iter().map(|line| line.to_string()).collect()),
        }
    }
}

#[cfg(test)]
impl Prompt for ScriptedPrompt {
    fn ask(&self, _question: &str) -> anyhow::Result<Option<String>> {
        Ok(self.lines.lock().unwrap().pop_front())
    }
}
