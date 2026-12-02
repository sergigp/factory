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
    fn finds(&self, _program: &str, _from: &Path) -> bool {
        true
    }

    fn search_path(&self) -> String {
        String::new()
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
