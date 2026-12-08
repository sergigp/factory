use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::Context;

pub struct ProcessOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

impl ProcessOutput {
    /// The last lines of what the process printed, for gate details.
    pub fn tail(&self, lines: usize) -> String {
        let combined = format!("{}\n{}", self.stdout.trim(), self.stderr.trim());
        let all: Vec<&str> = combined.trim().lines().collect();
        all[all.len().saturating_sub(lines)..].join("\n")
    }
}

pub fn run(program: &str, args: &[&str], dir: &Path) -> anyhow::Result<ProcessOutput> {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .with_context(|| format!("could not run `{program}` in {}", dir.display()))?;

    Ok(ProcessOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// How often `run_within` looks whether the process ended.
const POLL: Duration = Duration::from_millis(20);

/// Like `run`, but gives up once `timeout` is over: the process is killed
/// and the answer is `None`. Meant for commands that print little, since
/// their output is only read once they end.
#[allow(
    clippy::disallowed_methods,
    reason = "polls a process or a lock, not a test's wait"
)]
pub fn run_within(
    program: &str,
    args: &[&str],
    dir: &Path,
    timeout: Duration,
) -> anyhow::Result<Option<ProcessOutput>> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("could not run `{program}` in {}", dir.display()))?;
    let deadline = Instant::now() + timeout;
    loop {
        if child
            .try_wait()
            .context("could not wait for the process")?
            .is_some()
        {
            return output_of(child).map(Some);
        }
        if Instant::now() >= deadline {
            // Its output is left unread: a child of it may still hold it open.
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(POLL);
    }
}

/// What a process that has ended printed.
fn output_of(child: Child) -> anyhow::Result<ProcessOutput> {
    let output = child
        .wait_with_output()
        .context("could not read what the process printed")?;
    Ok(ProcessOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_run_a_process_and_keep_what_it_printed() {
        let dir = tempfile::tempdir().unwrap();

        let output = run("sh", &["-c", "pwd -P; echo oops >&2"], dir.path()).unwrap();

        assert_eq!(
            printed(&output),
            (
                true,
                format!("{}\n", dir.path().canonicalize().unwrap().display()),
                "oops\n".to_string()
            )
        );
    }

    #[test]
    fn it_should_say_a_process_failed_if_it_exits_with_an_error() {
        let dir = tempfile::tempdir().unwrap();

        let output = run("sh", &["-c", "echo broken; exit 3"], dir.path()).unwrap();

        assert_eq!(
            printed(&output),
            (false, "broken\n".to_string(), String::new())
        );
    }

    #[test]
    fn it_should_fail_to_run_if_the_program_is_missing() {
        let dir = tempfile::tempdir().unwrap();

        let error = run("factory-no-such-program", &[], dir.path())
            .err()
            .unwrap();

        assert_eq!(
            error.to_string(),
            format!(
                "could not run `factory-no-such-program` in {}",
                dir.path().display()
            )
        );
    }

    #[test]
    fn it_should_run_a_process_that_ends_within_the_timeout() {
        let dir = tempfile::tempdir().unwrap();

        let output = run_within(
            "sh",
            &["-c", "echo done; echo warn >&2; exit 1"],
            dir.path(),
            Duration::from_secs(30),
        )
        .unwrap();

        assert_eq!(
            output.as_ref().map(printed),
            Some((false, "done\n".to_string(), "warn\n".to_string()))
        );
    }

    #[test]
    fn it_should_kill_a_process_that_outlives_the_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let started = Instant::now();

        let output = run_within("sleep", &["30"], dir.path(), Duration::from_millis(50)).unwrap();

        assert_eq!(
            (
                output.is_none(),
                started.elapsed() < Duration::from_secs(10)
            ),
            (true, true)
        );
    }

    #[test]
    fn it_should_fail_to_run_within_the_timeout_if_the_program_is_missing() {
        let dir = tempfile::tempdir().unwrap();

        let error = run_within(
            "factory-no-such-program",
            &[],
            dir.path(),
            Duration::from_secs(1),
        )
        .err()
        .unwrap();

        assert_eq!(
            error.to_string(),
            format!(
                "could not run `factory-no-such-program` in {}",
                dir.path().display()
            )
        );
    }

    #[test]
    fn it_should_keep_the_last_lines_of_both_outputs_as_tail() {
        let output = ProcessOutput {
            success: false,
            stdout: "one\ntwo\nthree\n".to_string(),
            stderr: "four\nfive\n".to_string(),
        };

        assert_eq!(output.tail(3), "three\nfour\nfive");
    }

    #[test]
    fn it_should_keep_every_line_as_tail_if_fewer_than_asked() {
        let output = ProcessOutput {
            success: true,
            stdout: "only\n".to_string(),
            stderr: String::new(),
        };

        assert_eq!(output.tail(5), "only");
    }

    fn printed(output: &ProcessOutput) -> (bool, String, String) {
        (output.success, output.stdout.clone(), output.stderr.clone())
    }
}
