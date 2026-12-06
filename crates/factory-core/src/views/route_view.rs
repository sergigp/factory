use serde::{Deserialize, Serialize};

use crate::domain::task::route::Route;

/// A task's merge route and the reasons it needs a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteView {
    pub kind: String,
    pub reasons: Vec<String>,
    pub set_by_person: bool,
}

impl From<Route> for RouteView {
    fn from(route: Route) -> Self {
        Self {
            kind: route.kind.as_str().to_string(),
            reasons: route.reasons.iter().map(ToString::to_string).collect(),
            set_by_person: route.set_by_person,
        }
    }
}
