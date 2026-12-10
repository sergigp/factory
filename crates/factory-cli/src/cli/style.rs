use std::ffi::OsString;
use std::io::IsTerminal;

/// What a piece of human text says about who has to act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Amber: waits for a human.
    NeedsYou,
    /// Green: an agent runs.
    Running,
    /// Red: something failed or is blocked.
    Failure,
}

const RESET: &str = "\x1b[0m";
const FALLBACK_WIDTH: usize = 80;

/// How human text is laid out: the width it fits, and whether it is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    width: usize,
    colour: bool,
}

impl Style {
    pub fn new(width: usize, colour: bool) -> Self {
        Self { width, colour }
    }

    /// The style of what stdout is: its terminal width and `NO_COLOR`.
    pub fn of_stdout() -> Self {
        let columns = terminal_size::terminal_size_of(std::io::stdout())
            .map(|(terminal_size::Width(columns), _)| columns);
        Self::from_terminal(
            std::io::stdout().is_terminal(),
            std::env::var_os("NO_COLOR"),
            columns,
        )
    }

    /// Width `columns` else 80; colour only on a terminal with `NO_COLOR`
    /// unset or empty.
    pub fn from_terminal(
        is_terminal: bool,
        no_color: Option<OsString>,
        columns: Option<u16>,
    ) -> Self {
        let width = columns
            .filter(|columns| *columns > 0)
            .map_or(FALLBACK_WIDTH, usize::from);
        let no_color = no_color.is_some_and(|value| !value.is_empty());
        Self::new(width, is_terminal && !no_color)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn paint(&self, tone: Tone, text: &str) -> String {
        if !self.colour || text.is_empty() {
            return text.to_string();
        }
        let code = match tone {
            Tone::NeedsYou => "33",
            Tone::Running => "32",
            Tone::Failure => "31",
        };
        format!("\x1b[{code}m{text}{RESET}")
    }

    /// `text` cut with `…` to the width left after `used` columns.
    pub fn cut(&self, used: usize, text: &str) -> String {
        let room = self.width.saturating_sub(used).max(1);
        if text.chars().count() <= room {
            return text.to_string();
        }
        let kept: String = text.chars().take(room - 1).collect();
        format!("{}…", kept.trim_end())
    }

    /// `text` wrapped at the width, continuation lines indented by `indent`.
    pub fn wrap(&self, indent: usize, text: &str) -> Vec<String> {
        self.wrap_after("", indent, text)
    }

    /// `text` wrapped at the width after `prefix`, which is kept as it is;
    /// continuation lines are indented by `indent`.
    pub fn wrap_after(&self, prefix: &str, indent: usize, text: &str) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut line = prefix.to_string();
        let mut columns = prefix.chars().count();
        let mut empty = true;
        for word in text.split_whitespace() {
            let length = word.chars().count();
            if !empty && columns + 1 + length > self.width {
                lines.push(std::mem::take(&mut line));
                line = " ".repeat(indent);
                columns = indent;
                empty = true;
            }
            if !empty {
                line.push(' ');
                columns += 1;
            }
            line.push_str(word);
            columns += length;
            empty = false;
        }
        if !empty || !prefix.trim().is_empty() {
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_wrap_with_a_hanging_indent() {
        let style = Style::new(20, false);

        let lines = style.wrap(4, "blocked: one two three four five six");

        assert_eq!(
            lines,
            vec!["blocked: one two", "    three four five", "    six"]
        );
    }

    #[test]
    fn it_should_cut_with_an_ellipsis() {
        let style = Style::new(10, false);

        let cuts = (
            style.cut(0, "short"),
            style.cut(4, "a long title"),
            style.cut(0, "exactly 10"),
        );

        assert_eq!(
            cuts,
            (
                "short".to_string(),
                "a lon…".to_string(),
                "exactly 10".to_string()
            )
        );
    }

    #[test]
    fn it_should_paint_each_tone() {
        let style = Style::new(80, true);

        let painted = (
            style.paint(Tone::NeedsYou, "x"),
            style.paint(Tone::Running, "x"),
            style.paint(Tone::Failure, "x"),
            Style::new(80, false).paint(Tone::Failure, "x"),
        );

        assert_eq!(
            painted,
            (
                "\x1b[33mx\x1b[0m".to_string(),
                "\x1b[32mx\x1b[0m".to_string(),
                "\x1b[31mx\x1b[0m".to_string(),
                "x".to_string()
            )
        );
    }

    #[test]
    fn it_should_colour_only_a_terminal_without_no_color() {
        let styles = [
            Style::from_terminal(true, None, Some(60)),
            Style::from_terminal(true, Some(OsString::new()), Some(60)),
            Style::from_terminal(true, Some(OsString::from("1")), Some(60)),
            Style::from_terminal(false, None, Some(60)),
        ];

        assert_eq!(
            styles,
            [
                Style::new(60, true),
                Style::new(60, true),
                Style::new(60, false),
                Style::new(60, false),
            ]
        );
    }

    #[test]
    fn it_should_fall_back_to_80_columns_if_the_terminal_says_0() {
        assert_eq!(
            Style::from_terminal(false, None, Some(0)),
            Style::new(FALLBACK_WIDTH, false)
        );
    }

    #[test]
    fn it_should_wrap_only_a_word_that_goes_past_the_width() {
        let style = Style::new(10, false);

        let wrapped = (style.wrap(2, "abcd efghi"), style.wrap(2, "abcd efghij"));

        assert_eq!(
            wrapped,
            (
                vec!["abcd efghi".to_string()],
                vec!["abcd".to_string(), "  efghij".to_string()]
            )
        );
    }

    #[test]
    fn it_should_keep_the_prefix_alone_if_there_is_no_text() {
        let style = Style::new(20, false);

        let wrapped = (style.wrap_after("  Q1  ", 6, ""), style.wrap(2, ""));

        assert_eq!(wrapped, (vec!["  Q1  ".to_string()], vec![]));
    }

    #[test]
    fn it_should_fall_back_to_80_columns() {
        assert_eq!(
            Style::from_terminal(false, None, None).width(),
            FALLBACK_WIDTH
        );
    }
}
