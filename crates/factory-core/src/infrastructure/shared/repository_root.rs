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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_find_the_main_checkout_from_anywhere_inside_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = repository(dir.path());
        let nested = root.join("src/cli");
        std::fs::create_dir_all(&nested).unwrap();

        let found = [root.clone(), nested].map(|from| find(&from).unwrap());

        assert_eq!(found, [root.clone(), root]);
    }

    #[test]
    fn it_should_find_the_main_checkout_from_one_of_its_worktrees() {
        let dir = tempfile::tempdir().unwrap();
        let root = repository(dir.path());
        let worktree = dir.path().canonicalize().unwrap().join("add-due-dates");
        git(
            &root,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "add-due-dates",
                worktree.to_str().unwrap(),
            ],
        );

        assert_eq!(find(&worktree).unwrap(), root);
    }

    #[test]
    fn it_should_fail_outside_a_repository() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(
            find(dir.path()).map_err(|error| error.to_string()),
            Err(format!(
                "not inside a git repository: {}",
                dir.path().display()
            ))
        );
    }

    /// A repository with one commit in `dir/repository`.
    fn repository(dir: &Path) -> PathBuf {
        let root = dir.canonicalize().unwrap().join("repository");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "--quiet", "--initial-branch=main"]);
        git(
            &root,
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.test",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "start",
            ],
        );
        root
    }

    fn git(dir: &Path, args: &[&str]) {
        assert!(process::run("git", args, dir).unwrap().success);
    }
}
