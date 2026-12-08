use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// Whether a pull request merges alone or waits for a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RouteKind {
    Auto,
    Human,
}

impl RouteKind {
    pub const ALL: [RouteKind; 2] = [RouteKind::Auto, RouteKind::Human];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown route '{value}'; expected one of: {}",
                    Self::ALL.map(RouteKind::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RouteKind::Auto => "auto",
            RouteKind::Human => "human",
        }
    }

    /// The pull request label a reviewer sees.
    pub fn label(self) -> &'static str {
        match self {
            RouteKind::Auto => "route:auto",
            RouteKind::Human => "route:human",
        }
    }

    /// The route that is not this one.
    pub fn other(self) -> Self {
        match self {
            RouteKind::Auto => RouteKind::Human,
            RouteKind::Human => RouteKind::Auto,
        }
    }
}

impl fmt::Display for RouteKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_route() {
        let parsed: Vec<Result<RouteKind, ValidationError>> = ["auto", "human"]
            .into_iter()
            .map(RouteKind::parse)
            .collect();

        assert_eq!(parsed, vec![Ok(RouteKind::Auto), Ok(RouteKind::Human)]);
    }

    #[test]
    fn it_should_fail_if_route_is_unknown() {
        let values = [
            "",
            "Auto",
            "HUMAN",
            " auto",
            "human ",
            "manual",
            "route:auto",
        ];
        let rejected: Vec<Result<RouteKind, ValidationError>> =
            values.into_iter().map(RouteKind::parse).collect();

        assert_eq!(
            rejected,
            values
                .into_iter()
                .map(|value| Err(ValidationError(format!(
                    "unknown route '{value}'; expected one of: auto, human"
                ))))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn it_should_give_the_other_route() {
        assert_eq!(
            RouteKind::ALL.map(RouteKind::other),
            [RouteKind::Human, RouteKind::Auto]
        );
    }
}
