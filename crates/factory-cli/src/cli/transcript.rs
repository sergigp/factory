use std::collections::HashMap;

use serde_json::Value;

/// The longest a tool call's summary gets.
const SUMMARY_LENGTH: usize = 120;

/// What one line of a session's log says, in one line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranscriptLine {
    Said(String),
    Tool { name: String, summary: String },
    Failed(String),
    Ended(String),
    Raw(String),
}

/// Reads a session's stream-json log a line at a time: the Rust side of
/// the desktop's `agent-transcript.ts`.
#[derive(Default)]
pub struct Transcript {
    /// Tool names by tool_use id, to name a failing result.
    tools: HashMap<String, String>,
}

impl Transcript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(mut self, line: &str) -> (Self, Vec<TranscriptLine>) {
        if line.trim().is_empty() {
            return (self, vec![]);
        }
        let message = match serde_json::from_str::<Value>(line) {
            Ok(message) if message.is_object() => message,
            _ => return (self, vec![TranscriptLine::Raw(line.to_string())]),
        };
        let lines = match message["type"].as_str() {
            Some("assistant") => blocks(&message)
                .iter()
                .filter_map(|block| self.assistant(block))
                .collect(),
            Some("user") => blocks(&message)
                .iter()
                .filter_map(|block| self.result(block))
                .collect(),
            Some("result") => vec![TranscriptLine::Ended(ended(&message))],
            _ => vec![],
        };
        (self, lines)
    }

    fn assistant(&mut self, block: &Value) -> Option<TranscriptLine> {
        match block["type"].as_str() {
            Some("text") => block["text"]
                .as_str()
                .and_then(|text| text.lines().find(|line| !line.trim().is_empty()))
                .map(|line| TranscriptLine::Said(line.trim().to_string())),
            Some("tool_use") => {
                let name = block["name"].as_str().unwrap_or("tool").to_string();
                if let Some(id) = block["id"].as_str() {
                    self.tools.insert(id.to_string(), name.clone());
                }
                Some(TranscriptLine::Tool {
                    summary: summary(&name, &block["input"]),
                    name,
                })
            }
            _ => None,
        }
    }

    fn result(&self, block: &Value) -> Option<TranscriptLine> {
        if block["type"] != "tool_result" || block["is_error"] != true {
            return None;
        }
        let text = match &block["content"] {
            Value::String(text) => text.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        let first = text
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("")
            .trim();
        Some(TranscriptLine::Failed(first.to_string()))
    }
}

fn blocks(message: &Value) -> Vec<Value> {
    message["message"]["content"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// What a tool call works on, in one line.
fn summary(name: &str, input: &Value) -> String {
    let field = match name {
        "Bash" => Some("command"),
        "Read" | "Write" | "Edit" | "MultiEdit" => Some("file_path"),
        "Grep" | "Glob" => Some("pattern"),
        "WebFetch" => Some("url"),
        "Task" | "Agent" => Some("description"),
        _ => None,
    };
    let text = field
        .and_then(|field| input[field].as_str())
        .map_or_else(|| input.to_string(), str::to_string);
    let first = text.lines().next().unwrap_or("");
    if first.chars().count() > SUMMARY_LENGTH {
        let kept: String = first.chars().take(SUMMARY_LENGTH - 1).collect();
        format!("{kept}…")
    } else {
        first.to_string()
    }
}

/// `1m 15s · 52 turns · $1.84`, after `session ended`.
fn ended(message: &Value) -> String {
    let mut parts = vec!["session ended".to_string()];
    if let Some(millis) = message["duration_ms"].as_f64() {
        let seconds = (millis / 1000.0).round() as u64;
        parts.push(format!("{}m {}s", seconds / 60, seconds % 60));
    }
    if let Some(turns) = message["num_turns"].as_u64() {
        parts.push(format!("{turns} turns"));
    }
    if let Some(cost) = message["total_cost_usd"].as_f64() {
        parts.push(format!("${cost:.2}"));
    }
    if message["is_error"] == true {
        parts.push("ended in an error".to_string());
    }
    parts.join(" · ")
}

impl TranscriptLine {
    /// The line as printed, before it is cut to the width.
    pub fn text(&self) -> String {
        match self {
            Self::Said(text) | Self::Raw(text) | Self::Ended(text) => text.clone(),
            Self::Tool { name, summary } => format!("{name}: {summary}"),
            Self::Failed(text) => format!("  failed: {text}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_all(lines: &[&str]) -> Vec<TranscriptLine> {
        let mut transcript = Transcript::new();
        let mut read = vec![];
        for line in lines {
            let (next, mut more) = transcript.read(line);
            transcript = next;
            read.append(&mut more);
        }
        read
    }

    fn tool_use(id: &str, name: &str, input: &str) -> String {
        format!(
            r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"{id}","name":"{name}","input":{input}}}]}}}}"#
        )
    }

    #[test]
    fn it_should_read_the_first_line_of_assistant_text() {
        let read = read_all(&[
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"\nFirst line\nsecond"}]}}"#,
        ]);

        assert_eq!(read, vec![TranscriptLine::Said("First line".to_string())]);
    }

    #[test]
    fn it_should_summarise_each_known_tool() {
        let calls = [
            ("Bash", r#"{"command":"cargo test\nmore"}"#),
            ("Read", r#"{"file_path":"src/a.rs"}"#),
            ("Edit", r#"{"file_path":"src/x.rs"}"#),
            ("Grep", r#"{"pattern":"fn main"}"#),
            ("WebFetch", r#"{"url":"https://x.test"}"#),
            ("Agent", r#"{"description":"look around"}"#),
        ];
        let lines: Vec<String> = calls
            .iter()
            .map(|(name, input)| tool_use("t", name, input))
            .collect();
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

        let read: Vec<String> = read_all(&lines).iter().map(TranscriptLine::text).collect();

        assert_eq!(
            read,
            [
                "Bash: cargo test",
                "Read: src/a.rs",
                "Edit: src/x.rs",
                "Grep: fn main",
                "WebFetch: https://x.test",
                "Agent: look around",
            ]
        );
    }

    #[test]
    fn it_should_cut_a_long_summary_to_120_characters() {
        let fits = "a".repeat(120);
        let long = "b".repeat(130);
        let read = read_all(&[
            &tool_use("t", "Bash", &format!(r#"{{"command":"{fits}"}}"#)),
            &tool_use("t", "Bash", &format!(r#"{{"command":"{long}"}}"#)),
        ]);

        assert_eq!(
            read,
            vec![
                TranscriptLine::Tool {
                    name: "Bash".to_string(),
                    summary: fits.clone()
                },
                TranscriptLine::Tool {
                    name: "Bash".to_string(),
                    summary: format!("{}…", "b".repeat(119))
                },
            ]
        );
    }

    #[test]
    fn it_should_summarise_an_unknown_tool_by_its_input() {
        let read = read_all(&[&tool_use("t", "Fancy", r#"{"a":1}"#)]);

        assert_eq!(
            read,
            vec![TranscriptLine::Tool {
                name: "Fancy".to_string(),
                summary: r#"{"a":1}"#.to_string()
            }]
        );
    }

    #[test]
    fn it_should_print_only_failed_results() {
        let read = read_all(&[
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"fine"}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t","is_error":true,"content":[{"type":"text","text":"error[E0425]: cannot find value\nmore"}]}]}}"#,
        ]);

        assert_eq!(
            read,
            vec![TranscriptLine::Failed(
                "error[E0425]: cannot find value".to_string()
            )]
        );
    }

    #[test]
    fn it_should_summarise_the_session_end() {
        let read = read_all(&[
            r#"{"type":"result","duration_ms":75000,"num_turns":52,"total_cost_usd":1.84}"#,
            r#"{"type":"result","is_error":true}"#,
        ]);

        assert_eq!(
            read,
            vec![
                TranscriptLine::Ended("session ended · 1m 15s · 52 turns · $1.84".to_string()),
                TranscriptLine::Ended("session ended · ended in an error".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_keep_a_line_that_is_not_json() {
        let read = read_all(&["plain text", "null", ""]);

        assert_eq!(
            read,
            vec![
                TranscriptLine::Raw("plain text".to_string()),
                TranscriptLine::Raw("null".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_skip_other_messages() {
        let read = read_all(&[r#"{"type":"system","subtype":"init"}"#]);

        assert_eq!(read, vec![]);
    }
}
