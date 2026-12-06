use crate::domain::shared::errors::ValidationError;

/// How the archived list is ordered. Wire names: newest, cost, longest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ArchiveSort {
    #[default]
    Newest,
    Cost,
    Longest,
}

impl ArchiveSort {
    pub const ALL: [ArchiveSort; 3] = [Self::Newest, Self::Cost, Self::Longest];

    /// "unknown sort '<value>'; expected one of: newest, cost, longest".
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|sort| sort.as_str() == value)
            .ok_or_else(|| {
                let expected = Self::ALL.map(Self::as_str).join(", ");
                ValidationError(format!(
                    "unknown sort '{value}'; expected one of: {expected}"
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Newest => "newest",
            Self::Cost => "cost",
            Self::Longest => "longest",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_archive_sort() {
        assert_eq!(
            ["newest", "cost", "longest"].map(ArchiveSort::parse),
            ArchiveSort::ALL.map(Ok)
        );
    }

    #[test]
    fn it_should_fail_if_archive_sort_is_unknown() {
        assert_eq!(
            ArchiveSort::parse("cheapest"),
            Err(ValidationError(
                "unknown sort 'cheapest'; expected one of: newest, cost, longest".to_string()
            ))
        );
    }
}
