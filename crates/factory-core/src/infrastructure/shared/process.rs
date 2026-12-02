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
