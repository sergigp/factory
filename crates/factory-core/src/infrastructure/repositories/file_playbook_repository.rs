use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow};

use crate::domain::playbook::playbook::Playbook;
use crate::domain::playbook::playbook_name::PlaybookName;
use crate::domain::task::phase::Phase;

const FENCE: &str = "---";

pub trait PlaybookRepository: Send + Sync {
    fn find(&self, name: &PlaybookName) -> anyhow::Result<Option<Playbook>>;
}

/// Reads playbooks from one directory, `<name>.md` or `<set>/<name>.md`
/// each, and nothing next to them. A playbook starts
/// with a frontmatter of `key: value` lines between two `---` lines, which
/// must say the `phase` it is written for.
pub struct FilePlaybookRepository {
    dir: PathBuf,
}

impl FilePlaybookRepository {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Writes a playbook as a user would, to seed a test.
    #[cfg(any(test, feature = "test-support"))]
    pub fn write(&self, playbook: &Playbook) {
        let folder = playbook.path.parent().unwrap_or(&self.dir);
        fs::create_dir_all(folder).expect("create playbook folder");
        let content = format!(
            "---\nname: {}\nphase: {}\ndescription: {}\n---\n\n# {}\n",
            playbook.name, playbook.phase, playbook.description, playbook.name
        );
        fs::write(&playbook.path, content).expect("write playbook");
    }
}

impl PlaybookRepository for FilePlaybookRepository {
    fn find(&self, name: &PlaybookName) -> anyhow::Result<Option<Playbook>> {
        let path = self.dir.join(format!("{name}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        parse(name, &path, &content)
            .map(Some)
            .with_context(|| format!("could not read the playbook at {}", path.display()))
    }
}

fn parse(name: &PlaybookName, path: &Path, content: &str) -> anyhow::Result<Playbook> {
    let frontmatter = frontmatter(content)?;
    let phase =
        field(&frontmatter, "phase").ok_or_else(|| anyhow!("its frontmatter has no `phase`"))?;
    Ok(Playbook {
        name: name.clone(),
        phase: Phase::parse(phase).ok_or_else(|| anyhow!("unknown phase '{phase}'"))?,
        description: field(&frontmatter, "description")
            .unwrap_or_default()
            .to_string(),
        path: path.to_path_buf(),
    })
}

/// The `key: value` pairs between the opening and the closing `---`.
fn frontmatter(content: &str) -> anyhow::Result<Vec<(&str, &str)>> {
    let mut lines = content.lines();
    if lines.next().map(str::trim_end) != Some(FENCE) {
        return Err(anyhow!("it does not start with a frontmatter"));
    }
    let body: Vec<&str> = lines
        .by_ref()
        .take_while(|line| line.trim_end() != FENCE)
        .collect();
    if content
        .lines()
        .filter(|line| line.trim_end() == FENCE)
        .count()
        < 2
    {
        return Err(anyhow!("its frontmatter is not closed"));
    }
    Ok(body
        .into_iter()
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim(), unquoted(value.trim())))
        .collect())
}

fn field<'a>(frontmatter: &[(&'a str, &'a str)], key: &str) -> Option<&'a str> {
    frontmatter
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_find_a_playbook_by_its_name() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let path = written(
            &dir,
            "rust-audit",
            "---\nname: rust-audit\nphase: verification\ndescription: \"Audits a Rust change: design, tests.\"\n---\n\n# rust-audit\n\n---\n",
        );

        assert_eq!(
            repository.find(&name("rust-audit")).unwrap(),
            Some(Playbook {
                name: name("rust-audit"),
                phase: Phase::Verification,
                description: "Audits a Rust change: design, tests.".to_string(),
                path,
            })
        );
    }

    #[test]
    fn it_should_find_a_playbook_without_a_description() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let path = written(&dir, "rust-build", "---\nphase: building\n---\n");

        assert_eq!(
            repository.find(&name("rust-build")).unwrap(),
            Some(Playbook {
                name: name("rust-build"),
                phase: Phase::Building,
                description: String::new(),
                path,
            })
        );
    }

    #[test]
    fn it_should_find_what_was_written() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let playbook = Playbook {
            name: name("pr-with-evidence"),
            phase: Phase::Publishing,
            description: "Opens the pull request.".to_string(),
            path: dir.playbooks_dir().join("pr-with-evidence.md"),
        };

        repository.write(&playbook);

        assert_eq!(
            repository.find(&name("pr-with-evidence")).unwrap(),
            Some(playbook)
        );
    }

    #[test]
    fn it_should_find_a_playbook_in_a_set_folder() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let path = written(&dir, "typescript/build", "---\nphase: building\n---\n");

        assert_eq!(
            repository.find(&name("typescript/build")).unwrap(),
            Some(Playbook {
                name: name("typescript/build"),
                phase: Phase::Building,
                description: String::new(),
                path,
            })
        );
    }

    #[test]
    fn it_should_find_what_was_written_in_a_set() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let playbook = Playbook {
            name: name("shared/publish"),
            phase: Phase::Publishing,
            description: "Opens the pull request.".to_string(),
            path: dir.playbooks_dir().join("shared").join("publish.md"),
        };

        repository.write(&playbook);

        assert_eq!(
            repository.find(&name("shared/publish")).unwrap(),
            Some(playbook)
        );
    }

    #[test]
    fn it_should_find_a_playbook_through_symlinked_directories() {
        let dir = TestFactoryDir::new();
        let library = tempfile::tempdir().unwrap();
        let typescript = tempfile::tempdir().unwrap();
        fs::write(
            typescript.path().join("build.md"),
            "---\nphase: building\n---\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(typescript.path(), library.path().join("typescript")).unwrap();
        std::os::unix::fs::symlink(library.path(), dir.playbooks_dir()).unwrap();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());

        assert_eq!(
            repository.find(&name("typescript/build")).unwrap(),
            Some(Playbook {
                name: name("typescript/build"),
                phase: Phase::Building,
                description: String::new(),
                path: dir.playbooks_dir().join("typescript").join("build.md"),
            })
        );
    }

    #[test]
    fn it_should_not_read_files_next_to_a_playbook() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let path = written(&dir, "typescript/build", "---\nphase: building\n---\n");
        written(
            &dir,
            "typescript/references/conventions",
            "# no frontmatter\n",
        );
        written(
            &dir,
            "typescript/references/unreadable",
            "---\nphase: building\n---\n",
        );
        let unreadable = dir
            .playbooks_dir()
            .join("typescript/references/unreadable.md");
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();

        assert_eq!(
            repository.find(&name("typescript/build")).unwrap(),
            Some(Playbook {
                name: name("typescript/build"),
                phase: Phase::Building,
                description: String::new(),
                path,
            })
        );
    }

    #[test]
    fn it_should_find_nothing_if_the_file_is_missing() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());

        assert_eq!(repository.find(&name("rust-audit")).unwrap(), None);
    }

    #[test]
    fn it_should_fail_if_the_frontmatter_is_unusable() {
        let dir = TestFactoryDir::new();
        let repository = FilePlaybookRepository::new(dir.playbooks_dir());
        let contents = [
            "# rust-audit\n",
            "---\nphase: verification\n",
            "---\ndescription: no phase\n---\n",
            "---\nphase: auditing\n---\n",
        ];

        let errors: Vec<String> = contents
            .into_iter()
            .map(|content| {
                written(&dir, "rust-audit", content);
                format!("{:#}", repository.find(&name("rust-audit")).unwrap_err())
            })
            .collect();

        let path = dir.playbooks_dir().join("rust-audit.md");
        let expected: Vec<String> = [
            "it does not start with a frontmatter",
            "its frontmatter is not closed",
            "its frontmatter has no `phase`",
            "unknown phase 'auditing'",
        ]
        .into_iter()
        .map(|reason| {
            format!(
                "could not read the playbook at {}: {reason}",
                path.display()
            )
        })
        .collect();
        assert_eq!(errors, expected);
    }

    fn name(value: &str) -> PlaybookName {
        PlaybookName::new(value).unwrap()
    }

    fn written(dir: &TestFactoryDir, name: &str, content: &str) -> PathBuf {
        let path = dir.playbooks_dir().join(format!("{name}.md"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }
}
