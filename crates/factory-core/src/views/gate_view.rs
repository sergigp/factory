use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::gate::gate_check::GateCheck;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::task::Task;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateCheckView {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateView {
    pub slug: String,
    pub phase: String,
    pub passed: bool,
    pub checks: Vec<GateCheckView>,
}

impl From<GateCheck> for GateCheckView {
    fn from(check: GateCheck) -> Self {
        Self {
            name: check.name,
            passed: check.passed,
            detail: check.detail,
        }
    }
}

impl GateView {
    pub fn new(task: &Task, gate: GateReport) -> Self {
        Self {
            slug: task.slug.to_string(),
            phase: task.phase.to_string(),
            passed: gate.passed(),
            checks: gate.checks.into_iter().map(GateCheckView::from).collect(),
        }
    }
}

impl fmt::Display for GateCheckView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.passed { "pass" } else { "FAIL" };
        writeln!(f, "  {mark}  {}", self.name)?;
        if !self.passed {
            self.detail
                .lines()
                .try_for_each(|line| writeln!(f, "        {line}"))?;
        }
        Ok(())
    }
}

impl fmt::Display for GateView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verdict = match (self.checks.is_empty(), self.passed) {
            (true, _) => "has no gate",
            (false, true) => "gate passes",
            (false, false) => "gate fails",
        };
        writeln!(f, "{}  [{}]  {verdict}", self.slug, self.phase)?;
        self.checks.iter().try_for_each(|check| check.fmt(f))
    }
}
