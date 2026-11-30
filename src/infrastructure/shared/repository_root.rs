use std::path::{Path, PathBuf};

use anyhow::{Context, bail};

use super::process;

/// Finds the repository's main checkout, also when called from inside one of
/// its worktrees, since that is where agents run.
pub fn find(from: &Path) -> anyhow::Result<PathBuf> {
    let output = process::run(
        "git",
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        from,
    )?;
    if !output.success {
        bail!("not inside a git repository: {}", from.display());
    }

    Path::new(output.stdout.trim())
        .parent()
        .map(Path::to_path_buf)
        .context("could not resolve the repository's main checkout")
}
