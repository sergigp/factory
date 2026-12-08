/// How many archived tasks matching the search ended each way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArchiveCounts {
    pub all: usize,
    pub merged: usize,
    pub closed: usize,
    pub cancelled: usize,
}
