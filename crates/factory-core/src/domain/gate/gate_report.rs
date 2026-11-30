use super::gate_check::GateCheck;

/// Everything the factory checked before letting a task leave its phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateReport {
    pub checks: Vec<GateCheck>,
}

impl GateReport {
    pub fn new(checks: Vec<GateCheck>) -> Self {
        Self { checks }
    }

    /// The report for a move that has no gate.
    pub fn not_required() -> Self {
        Self { checks: vec![] }
    }

    pub fn passed(&self) -> bool {
        self.checks.iter().all(|check| check.passed)
    }

    /// The names of the failed checks, for the task history.
    pub fn failures(&self) -> String {
        self.checks
            .iter()
            .filter(|check| !check.passed)
            .map(|check| check.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}
