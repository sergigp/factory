//! Reads the text files the factory shows but does not own: a task's plan
//! in its worktree and the logs of its agents.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::Context;

/// A file as text, with its path relative to where the reading started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFile {
    pub path: String,
    pub content: String,
}

/// Every file under `path`, by its path relative to it, in order. A `path`
/// that is a file is that one file, by its name; one that does not exist
/// has no files. Links are not followed, so nothing outside `path` is read.
pub fn read_under(path: &Path) -> anyhow::Result<Vec<TextFile>> {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Ok(vec![]);
    };
    if metadata.is_file() {
        let name = path.file_name().map(PathBuf::from).unwrap_or_default();
        return Ok(vec![read_as(path, &name)?]);
    }
    if !metadata.is_dir() {
        return Ok(vec![]);
    }
    files_under(path)?
        .into_iter()
        .map(|file| {
            let relative = file.strip_prefix(path).unwrap_or(&file).to_path_buf();
            read_as(&file, &relative)
        })
        .collect()
}

/// Every file under `path`, as `read_under` reads them, but only if `path`
/// is inside `boundary` once every link on the way is followed. A path
/// that leads outside it, through `..` or a link, has no files: nothing
/// outside `boundary` is ever read.
pub fn read_within(boundary: &Path, path: &Path) -> anyhow::Result<Vec<TextFile>> {
    let (Ok(boundary), Ok(resolved)) = (boundary.canonicalize(), path.canonicalize()) else {
        return Ok(vec![]);
    };
    if !resolved.starts_with(&boundary) {
        return Ok(vec![]);
    }
    read_under(&resolved)
}

/// The names and sizes in bytes of the files directly in `dir`, by name. A
/// folder that does not exist has none.
pub fn list(dir: &Path) -> anyhow::Result<Vec<(String, u64)>> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(vec![]);
    };
    let mut files = entries
        .map(|entry| {
            let entry = entry.with_context(|| format!("could not read {}", dir.display()))?;
            let metadata = entry
                .metadata()
                .with_context(|| format!("could not read {}", entry.path().display()))?;
            Ok(metadata.is_file().then(|| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    metadata.len(),
                )
            }))
        })
        .filter_map(Result::transpose)
        .collect::<anyhow::Result<Vec<(String, u64)>>>()?;
    files.sort();
    Ok(files)
}

/// The file as text. Bytes that are not text are replaced, not refused.
pub fn read(path: &Path) -> anyhow::Result<String> {
    let bytes = fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// At most the last `bytes` of the file, as text. Bytes that are not text,
/// such as a character cut at the start, are replaced, not refused.
pub fn tail(path: &Path, bytes: u64) -> anyhow::Result<String> {
    let context = || format!("could not read {}", path.display());
    let mut file = fs::File::open(path).with_context(context)?;
    let length = file.metadata().with_context(context)?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(bytes)))
        .with_context(context)?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).with_context(context)?;
    Ok(String::from_utf8_lossy(&tail).into_owned())
}

fn read_as(file: &Path, shown: &Path) -> anyhow::Result<TextFile> {
    Ok(TextFile {
        path: shown.display().to_string(),
        content: read(file)?,
    })
}

fn files_under(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(dir)
        .with_context(|| format!("could not read {}", dir.display()))?
        .map(|entry| Ok(entry?.path()))
        .collect::<std::io::Result<Vec<PathBuf>>>()
        .with_context(|| format!("could not read {}", dir.display()))?;
    entries.sort();
    entries
        .into_iter()
        .map(|entry| {
            let kind = fs::symlink_metadata(&entry)
                .with_context(|| format!("could not read {}", entry.display()))?;
            if kind.is_dir() {
                files_under(&entry)
            } else if kind.is_file() {
                Ok(vec![entry])
            } else {
                Ok(vec![])
            }
        })
        .collect::<anyhow::Result<Vec<Vec<PathBuf>>>>()
        .map(|files| files.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_read_every_file_under_a_folder_in_order() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("specs/due")).unwrap();
        fs::write(dir.path().join("proposal.md"), "why\n").unwrap();
        fs::write(dir.path().join("specs/due/spec.md"), "what\n").unwrap();

        let files = read_under(dir.path()).unwrap();

        assert_eq!(
            files,
            vec![
                file("proposal.md", "why\n"),
                file("specs/due/spec.md", "what\n")
            ]
        );
    }

    #[test]
    fn it_should_read_a_single_file_by_its_name() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("plan.md"), "the plan\n").unwrap();

        let files = read_under(&dir.path().join("plan.md")).unwrap();

        assert_eq!(files, vec![file("plan.md", "the plan\n")]);
    }

    #[test]
    fn it_should_read_nothing_if_the_path_is_missing() {
        let dir = tempfile::tempdir().unwrap();

        let files = read_under(&dir.path().join("missing")).unwrap();

        assert_eq!(files, vec![]);
    }

    #[cfg(unix)]
    #[test]
    fn it_should_skip_links() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret"), "secret\n").unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret"), dir.path().join("link")).unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("folder")).unwrap();

        let files = read_under(dir.path()).unwrap();

        assert_eq!(files, vec![]);
    }

    #[cfg(unix)]
    #[test]
    fn it_should_read_nothing_through_a_link_that_leaves_the_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::create_dir_all(outside.path().join("changes")).unwrap();
        fs::write(outside.path().join("changes/secret"), "secret\n").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("openspec")).unwrap();

        let files = read_within(dir.path(), &dir.path().join("openspec/changes")).unwrap();

        assert_eq!(files, vec![]);
    }

    #[test]
    fn it_should_read_nothing_above_the_boundary() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("worktree")).unwrap();
        fs::write(dir.path().join("secret"), "secret\n").unwrap();

        let files = read_within(
            &dir.path().join("worktree"),
            &dir.path().join("worktree/.."),
        )
        .unwrap();

        assert_eq!(files, vec![]);
    }

    #[test]
    fn it_should_read_the_files_inside_the_boundary() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("plan")).unwrap();
        fs::write(dir.path().join("plan/proposal.md"), "why\n").unwrap();

        let files = read_within(dir.path(), &dir.path().join("plan")).unwrap();

        assert_eq!(files, vec![file("proposal.md", "why\n")]);
    }

    #[test]
    fn it_should_list_the_files_of_a_folder_by_name() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("folder")).unwrap();
        fs::write(dir.path().join("b.jsonl"), "12").unwrap();
        fs::write(dir.path().join("a.jsonl"), "1").unwrap();

        let files = list(dir.path()).unwrap();

        assert_eq!(
            files,
            vec![("a.jsonl".to_string(), 1), ("b.jsonl".to_string(), 2)]
        );
    }

    #[test]
    fn it_should_read_a_short_file_whole_as_its_tail() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("session.jsonl"), "one\ntwo\n").unwrap();

        let text = tail(&dir.path().join("session.jsonl"), 1024).unwrap();

        assert_eq!(text, "one\ntwo\n");
    }

    #[test]
    fn it_should_read_only_the_last_bytes_of_a_long_file() {
        let dir = tempfile::tempdir().unwrap();
        let line = format!("{}\n", "x".repeat(1023));
        let content = format!("MARKER\n{}last\n", line.repeat(300));
        fs::write(dir.path().join("session.jsonl"), &content).unwrap();

        let text = tail(&dir.path().join("session.jsonl"), 256 * 1024).unwrap();

        assert_eq!(
            (
                text.len(),
                text.contains("MARKER"),
                text.ends_with("\nlast\n")
            ),
            (256 * 1024, false, true)
        );
    }

    #[test]
    fn it_should_fail_to_read_the_tail_of_a_missing_file() {
        let dir = tempfile::tempdir().unwrap();

        let text = tail(&dir.path().join("missing.jsonl"), 1024);

        assert_eq!(
            text.map_err(|error| error.to_string()),
            Err(format!(
                "could not read {}",
                dir.path().join("missing.jsonl").display()
            ))
        );
    }

    fn file(path: &str, content: &str) -> TextFile {
        TextFile {
            path: path.to_string(),
            content: content.to_string(),
        }
    }
}
