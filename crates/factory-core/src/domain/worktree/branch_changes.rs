/// What the commits of a branch change against its base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchChanges {
    pub files: u32,
    pub insertions: u32,
    pub deletions: u32,
}
