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
}

impl fmt::Display for RouteKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
