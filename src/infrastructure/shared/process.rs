use std::path::Path;
use std::process::Command;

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
