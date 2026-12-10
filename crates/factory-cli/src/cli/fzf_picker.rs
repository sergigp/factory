use std::ffi::OsStr;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// One line of a pick: what is returned, and what is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub key: String,
    pub label: String,
}

/// Lets a human pick one of some choices.
pub trait Picker {
    /// The key of the choice picked; None when the human cancelled (Esc).
    fn pick(&self, header: &str, choices: &[Choice]) -> anyhow::Result<Option<String>>;
}

/// Picks with the `fzf` program: it is given `<key>\t<label>` lines and
/// shows only the label.
pub struct FzfPicker {
    program: PathBuf,
}

impl FzfPicker {
    pub fn new(program: PathBuf) -> Self {
        Self { program }
    }

    /// `fzf` in one of the directories of `path`, a PATH value.
    pub fn find(path: &OsStr) -> Option<Self> {
        std::env::split_paths(path)
            .map(|directory| directory.join("fzf"))
            .find(|program| program.is_file())
            .map(Self::new)
    }
}

impl Picker for FzfPicker {
    fn pick(&self, header: &str, choices: &[Choice]) -> anyhow::Result<Option<String>> {
        let mut command = Command::new(&self.program);
        command
            .args(["--delimiter", "\t", "--with-nth", "2..", "--no-sort"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if !header.is_empty() {
            command.args(["--header", header]);
        }
        let mut child = command.spawn()?;
        let input: String = choices
            .iter()
            .map(|choice| format!("{}\t{}\n", choice.key, choice.label.replace('\n', " ")))
            .collect();
        if let Some(mut stdin) = child.stdin.take() {
            // fzf may quit before it has read everything.
            let _ = stdin.write_all(input.as_bytes());
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            return Ok(None);
        }
        let picked = String::from_utf8_lossy(&output.stdout);
        Ok(picked
            .lines()
            .next()
            .and_then(|line| line.split('\t').next())
            .map(str::to_string)
            .filter(|key| !key.is_empty()))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_should_find_fzf_on_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let program = fake_fzf(dir.path(), "exit 0");
        let path = std::env::join_paths([Path::new("/nonexistent"), dir.path()]).unwrap();

        let found = FzfPicker::find(&path);

        assert_eq!(found.map(|picker| picker.program), Some(program));
    }

    #[test]
    fn it_should_find_nothing_if_fzf_is_missing() {
        let dir = tempfile::tempdir().unwrap();

        let found = FzfPicker::find(dir.path().as_os_str());

        assert!(found.is_none());
    }

    #[test]
    fn it_should_return_the_key_of_the_line_picked() {
        let dir = tempfile::tempdir().unwrap();
        let seen = dir.path().join("seen");
        let program = fake_fzf(
            dir.path(),
            &format!(
                "echo \"$@\" > {}\ncat > {0}.in\nsed -n 2p {0}.in",
                seen.display()
            ),
        );

        let picked = FzfPicker::new(program).pick("Q1: why?", &choices());

        assert_eq!(
            (
                picked.unwrap(),
                std::fs::read_to_string(&seen).unwrap(),
                std::fs::read_to_string(dir.path().join("seen.in")).unwrap()
            ),
            (
                Some("two".to_string()),
                "--delimiter \t --with-nth 2.. --no-sort --header Q1: why?\n".to_string(),
                "one\tfirst\ntwo\tsecond\n".to_string()
            )
        );
    }

    #[test]
    fn it_should_return_none_if_fzf_is_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let program = fake_fzf(dir.path(), "cat > /dev/null\nexit 130");

        let picked = FzfPicker::new(program).pick("", &choices());

        assert_eq!(picked.unwrap(), None);
    }

    /// A directory with an `fzf` in it that runs `script`, to put on a PATH.
    /// `fzf` links to a checked-in program that runs the `fzf.sh` next to
    /// it: executing a file just written fails with "Text file busy" when
    /// another test thread forks while it is still open for writing.
    pub fn fake_fzf(directory: &Path, script: &str) -> PathBuf {
        std::fs::write(directory.join("fzf.sh"), format!("{script}\n")).unwrap();
        let program = directory.join("fzf");
        std::os::unix::fs::symlink(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fakes/fzf"),
            &program,
        )
        .unwrap();
        program
    }

    fn choices() -> Vec<Choice> {
        vec![
            Choice {
                key: "one".to_string(),
                label: "first".to_string(),
            },
            Choice {
                key: "two".to_string(),
                label: "second".to_string(),
            },
        ]
    }
}
