use chrono::{DateTime, Utc};

use crate::domain::shared::errors::ValidationError;

pub const DEFAULT_ACTIVITY_LIMIT: usize = 50;
pub const MAX_ACTIVITY_LIMIT: usize = 200;

/// Which entries of the activity to answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityPage {
    before: Option<DateTime<Utc>>,
    limit: usize,
}

impl ActivityPage {
    /// "limit must be between 1 and 200, not <n>";
    /// "before must be an RFC 3339 time, not '<value>'".
    pub fn new(before: Option<&str>, limit: Option<u32>) -> Result<Self, ValidationError> {
        let limit = match limit {
            None => DEFAULT_ACTIVITY_LIMIT,
            Some(n) if (1..=MAX_ACTIVITY_LIMIT as u32).contains(&n) => n as usize,
            Some(n) => {
                return Err(ValidationError(format!(
                    "limit must be between 1 and {MAX_ACTIVITY_LIMIT}, not {n}"
                )));
            }
        };
        let before = before
            .map(|value| {
                DateTime::parse_from_rfc3339(value)
                    .map(|time| time.with_timezone(&Utc))
                    .map_err(|_| {
                        ValidationError(format!("before must be an RFC 3339 time, not '{value}'"))
                    })
            })
            .transpose()?;
        Ok(Self { before, limit })
    }

    pub fn before(&self) -> Option<DateTime<Utc>> {
        self.before
    }

    pub fn limit(&self) -> usize {
        self.limit
    }
}

impl Default for ActivityPage {
    fn default() -> Self {
        Self {
            before: None,
            limit: DEFAULT_ACTIVITY_LIMIT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_take_a_page_with_a_limit_from_1_to_200() {
        let limits =
            [Some(1), Some(200), None].map(|limit| ActivityPage::new(None, limit).unwrap().limit());

        assert_eq!(limits, [1, 200, 50]);
    }

    #[test]
    fn it_should_reject_a_limit_outside_1_to_200() {
        let errors = [0, 201].map(|limit| ActivityPage::new(None, Some(limit)).unwrap_err().0);

        assert_eq!(
            errors,
            [
                "limit must be between 1 and 200, not 0",
                "limit must be between 1 and 200, not 201"
            ]
        );
    }

    #[test]
    fn it_should_reject_a_before_that_is_not_rfc_3339() {
        let results = ["2026-01-01", "yesterday", "2026-01-01T00:00:00Z"]
            .map(|value| ActivityPage::new(Some(value), None).map_err(|error| error.0));

        assert_eq!(
            results.map(|result| result.map(|page| page.before().is_some())),
            [
                Err("before must be an RFC 3339 time, not '2026-01-01'".to_string()),
                Err("before must be an RFC 3339 time, not 'yesterday'".to_string()),
                Ok(true)
            ]
        );
    }
}
