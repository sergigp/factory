use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::gate::gate_check::GateCheck;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::task::Task;
use crate::domain::task_log::task_log_entry::LoggedCheck;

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

impl From<LoggedCheck> for GateCheckView {
    fn from(check: LoggedCheck) -> Self {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_a_passing_gate_without_the_details_of_its_checks() {
        let view = GateView {
            passed: true,
            checks: vec![
                check("questions answered", true, "no questions"),
                check("build", true, "cargo build"),
            ],
            ..gate()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]  gate passes\n\
             \x20 pass  questions answered\n\
             \x20 pass  build\n"
        );
    }

    #[test]
    fn it_should_show_every_line_of_what_a_failing_check_printed() {
        let view = GateView {
            passed: false,
            checks: vec![
                check("build", true, "cargo build"),
                check(
                    "test",
                    false,
                    "`cargo test` failed:\nthread panicked\n1 failed",
                ),
                check("lint", false, "`cargo clippy` failed, printing nothing"),
            ],
            ..gate()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]  gate fails\n\
             \x20 pass  build\n\
             \x20 FAIL  test\n\
             \x20       `cargo test` failed:\n\
             \x20       thread panicked\n\
             \x20       1 failed\n\
             \x20 FAIL  lint\n\
             \x20       `cargo clippy` failed, printing nothing\n"
        );
    }

    #[test]
    fn it_should_say_a_phase_has_no_gate() {
        let views = [true, false].map(|passed| {
            GateView {
                slug: "add-due-dates".to_string(),
                phase: "backlog".to_string(),
                passed,
                checks: vec![],
            }
            .to_string()
        });

        assert_eq!(
            views,
            [
                "add-due-dates  [backlog]  has no gate\n",
                "add-due-dates  [backlog]  has no gate\n"
            ]
            .map(String::from)
        );
    }

    fn gate() -> GateView {
        GateView {
            slug: "add-due-dates".to_string(),
            phase: "building".to_string(),
            passed: true,
            checks: vec![],
        }
    }

    fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
        GateCheckView {
            name: name.to_string(),
            passed,
            detail: detail.to_string(),
        }
    }
}
