use std::io::IsTerminal;
use std::sync::Arc;

use super::fzf_picker::{FzfPicker, Picker};
use super::style::Style;
use super::terminal_prompt::{Prompt, TerminalPrompt};
use factory_core::infrastructure::shared::clock::{Clock, SystemClock};

/// What human output and interaction need: built once in main.rs.
pub struct Console {
    /// None off a terminal, with --json, or when fzf is not on the PATH.
    pub picker: Option<Box<dyn Picker>>,
    pub prompt: Box<dyn Prompt>,
    pub clock: Arc<dyn Clock>,
    pub style: Style,
}

impl Console {
    /// stdin/stdout terminals, --json, PATH, NO_COLOR, terminal width.
    pub fn of_terminal(json: bool) -> Self {
        let interactive =
            !json && std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        let picker = std::env::var_os("PATH")
            .filter(|_| interactive)
            .and_then(|path| FzfPicker::find(&path))
            .map(|picker| Box::new(picker) as Box<dyn Picker>);
        Self {
            picker,
            prompt: Box::new(TerminalPrompt),
            clock: Arc::new(SystemClock),
            style: if json {
                Style::new(80, false)
            } else {
                Style::of_stdout()
            },
        }
    }
}
