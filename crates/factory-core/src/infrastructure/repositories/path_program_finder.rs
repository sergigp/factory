use std::path::Path;

pub trait ProgramFinder: Send + Sync {
    /// Whether `program` can be run: a bare name when a file of that name is
    /// in a `PATH` folder; a path with `/` when that file exists, an
    /// absolute one as it is and a relative one from `from`.
    fn finds(&self, program: &str, from: &Path) -> bool;
    /// The `PATH` searched, for messages.
    fn search_path(&self) -> String;
}

/// Looks programs up in this process's `PATH`.
pub struct PathProgramFinder;

impl ProgramFinder for PathProgramFinder {
    fn finds(&self, program: &str, from: &Path) -> bool {
        if program.contains('/') {
            return from.join(program).is_file();
        }
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
    }

    fn search_path(&self) -> String {
        std::env::var_os("PATH")
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

/// A machine where every program is found but the ones it is told are
/// missing.
#[cfg(any(test, feature = "test-support"))]
pub struct FakeProgramFinder {
    missing: std::collections::HashSet<String>,
    path: String,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeProgramFinder {
    pub const PATH: &str = "/usr/bin:/bin";

    /// Every program is found.
    pub fn all() -> Self {
        Self::without(&[])
    }

    /// Every program but `programs` is found.
    pub fn without(programs: &[&str]) -> Self {
        Self {
            missing: programs.iter().map(|program| program.to_string()).collect(),
            path: Self::PATH.to_string(),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ProgramFinder for FakeProgramFinder {
    fn finds(&self, program: &str, _from: &Path) -> bool {
        !self.missing.contains(program)
    }

    fn search_path(&self) -> String {
        self.path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_find_a_program_on_the_path() {
        let anywhere = Path::new("/");

        let found = [
            PathProgramFinder.finds("sh", anywhere),
            PathProgramFinder.finds("no-such-program-xyz", anywhere),
        ];

        assert_eq!(found, [true, false]);
    }

    #[test]
    fn it_should_find_a_relative_script_from_the_repository() {
        let repository = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::write(repository.path().join("check.sh"), "#!/bin/sh\n").unwrap();

        let found = [
            PathProgramFinder.finds("./check.sh", repository.path()),
            PathProgramFinder.finds("./check.sh", elsewhere.path()),
        ];

        assert_eq!(found, [true, false]);
    }

    #[test]
    fn it_should_say_the_path_it_searches() {
        let path = std::env::var("PATH").unwrap();

        assert_eq!(PathProgramFinder.search_path(), path);
    }
}
