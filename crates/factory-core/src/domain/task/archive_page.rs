use super::archive_sort::ArchiveSort;
use super::ending::Ending;
use crate::domain::shared::errors::ValidationError;

pub const DEFAULT_ARCHIVE_LIMIT: usize = 50;
pub const MAX_ARCHIVE_LIMIT: usize = 200;

/// Which archived tasks to answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivePage {
    search: Option<String>,
    ending: Option<Ending>,
    sort: ArchiveSort,
    offset: usize,
    limit: usize,
}

impl ArchivePage {
    /// Search trimmed and lowercased, blank = none; "limit must be between
    /// 1 and 200, not <n>"; an unknown outcome fails as `Ending::parse`;
    /// `sort` None = Newest, an unknown one fails as `ArchiveSort::parse`.
    pub fn new(
        search: Option<&str>,
        outcome: Option<&str>,
        sort: Option<&str>,
        offset: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Self, ValidationError> {
        let limit = match limit {
            None => DEFAULT_ARCHIVE_LIMIT,
            Some(n) if (1..=MAX_ARCHIVE_LIMIT as u32).contains(&n) => n as usize,
            Some(n) => {
                return Err(ValidationError(format!(
                    "limit must be between 1 and {MAX_ARCHIVE_LIMIT}, not {n}"
                )));
            }
        };
        let ending = outcome.map(Ending::parse).transpose()?;
        let sort = sort
            .map(ArchiveSort::parse)
            .transpose()?
            .unwrap_or_default();
        let search = search
            .map(|search| search.trim().to_lowercase())
            .filter(|search| !search.is_empty());
        Ok(Self {
            search,
            ending,
            sort,
            offset: offset.unwrap_or(0) as usize,
            limit,
        })
    }

    pub fn search(&self) -> Option<&str> {
        self.search.as_deref()
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    pub fn sort(&self) -> ArchiveSort {
        self.sort
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn limit(&self) -> usize {
        self.limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_take_an_archive_page_with_a_limit_from_1_to_200() {
        let limits = [Some(1), Some(200), None].map(|limit| {
            ArchivePage::new(None, None, None, None, limit)
                .unwrap()
                .limit()
        });

        assert_eq!(limits, [1, 200, 50]);
    }

    #[test]
    fn it_should_reject_an_archive_limit_outside_1_to_200() {
        let errors: Vec<ValidationError> = [0, 201]
            .map(|limit| ArchivePage::new(None, None, None, None, Some(limit)).unwrap_err())
            .to_vec();

        assert_eq!(
            errors,
            vec![
                ValidationError("limit must be between 1 and 200, not 0".to_string()),
                ValidationError("limit must be between 1 and 200, not 201".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_ignore_a_blank_search() {
        let searches = [Some("  "), Some(" DUE "), None]
            .map(|search| ArchivePage::new(search, None, None, None, None).unwrap());

        assert_eq!(
            searches.map(|page| page.search().map(str::to_string)),
            [None, Some("due".to_string()), None]
        );
    }
}
