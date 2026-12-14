use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::finding::finding::Finding;
use crate::domain::task::task_slug::TaskSlug;

const NEEDS_DECISION: &str = "needs-decision";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingView {
    pub id: String,
    pub severity: String,
    pub category: String,
    pub location: String,
    pub summary: String,
    pub status: String,
    pub risk: Option<String>,
    pub recommendation: Option<String>,
}

/// A task's findings, the worst first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingListView {
    pub slug: String,
    /// How many findings still stop verification from ending.
    pub open: usize,
    pub findings: Vec<FindingView>,
    /// Whether to print the report that goes in the pull request.
    #[serde(skip)]
    pub markdown: bool,
}

impl From<Finding> for FindingView {
    fn from(finding: Finding) -> Self {
        Self {
            id: finding.id.to_string(),
            severity: finding.severity.to_string(),
            category: finding.category.to_string(),
            location: finding.location,
            summary: finding.summary,
            status: finding.status.to_string(),
            risk: finding.risk,
            recommendation: finding.recommendation.map(|decision| decision.to_string()),
        }
    }
}

impl FindingListView {
    pub fn new(slug: &TaskSlug, mut findings: Vec<Finding>) -> Self {
        findings.sort_by_key(|finding| (finding.severity, finding.id));
        Self {
            slug: slug.to_string(),
            open: findings.iter().filter(|finding| finding.is_open()).count(),
            findings: findings.into_iter().map(FindingView::from).collect(),
            markdown: false,
        }
    }

    pub fn as_markdown(self) -> Self {
        Self {
            markdown: true,
            ..self
        }
    }

    fn count(&self) -> String {
        match (self.findings.len(), self.open) {
            (0, _) => "no findings".to_string(),
            (1, 0) => "1 finding, none open".to_string(),
            (1, _) => "1 finding, open".to_string(),
            (total, 0) => format!("{total} findings, none open"),
            (total, open) => format!("{total} findings, {open} open"),
        }
    }

    fn awaiting_decision(&self) -> Vec<&FindingView> {
        self.findings
            .iter()
            .filter(|finding| finding.status == NEEDS_DECISION)
            .collect()
    }

    fn fmt_plain(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}  {}", self.slug, self.count())?;
        self.findings.iter().try_for_each(|finding| {
            writeln!(
                f,
                "  {:<4} {:<9} {:<12} {:<15} {}",
                finding.id, finding.severity, finding.category, finding.status, finding.location
            )?;
            writeln!(f, "       {}", finding.summary)?;
            match (&finding.risk, &finding.recommendation) {
                (Some(risk), Some(recommendation)) if finding.status == NEEDS_DECISION => {
                    writeln!(f, "       risk: {risk}; recommended: {recommendation}")
                }
                _ => Ok(()),
            }
        })?;
        let awaiting = self.awaiting_decision();
        if awaiting.is_empty() {
            return Ok(());
        }
        let decisions: Vec<String> = awaiting
            .iter()
            .map(|finding| format!("{}=<fix|leave|plan|amend>", finding.id))
            .collect();
        writeln!(
            f,
            "  decide:  factory answer {} {}",
            self.slug,
            decisions.join(" ")
        )
    }

    fn fmt_markdown(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## Verification\n")?;
        writeln!(f, "{}.", capitalised(&self.count()))?;
        if self.findings.is_empty() {
            return Ok(());
        }
        writeln!(f, "\n| | Severity | Category | Where | Finding | Status |")?;
        writeln!(f, "|---|---|---|---|---|---|")?;
        self.findings.iter().try_for_each(|finding| {
            writeln!(
                f,
                "| {} | {} | {} | `{}` | {} | {} |",
                finding.id,
                finding.severity,
                finding.category,
                finding.location,
                cell(&finding.summary),
                finding.status
            )
        })
    }
}

impl fmt::Display for FindingView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "recorded {} ({}): {}",
            self.id, self.status, self.summary
        )
    }
}

impl fmt::Display for FindingListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.markdown {
            self.fmt_markdown(f)
        } else {
            self.fmt_plain(f)
        }
    }
}

fn capitalised(text: &str) -> String {
    let mut characters = text.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

/// Keeps a summary inside its table cell.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::finding::finding_status::FindingStatus;
    use crate::test_support::{finding, slug};

    #[test]
    fn it_should_say_which_finding_was_recorded() {
        let view = FindingView::from(finding("F1", FindingStatus::NeedsDecision));

        assert_eq!(
            view.to_string(),
            "recorded F1 (needs-decision): done flag not persisted on error\n"
        );
    }

    #[test]
    fn it_should_count_one_finding_in_the_singular() {
        let printed = [FindingStatus::Fixed, FindingStatus::ToFix]
            .map(|status| FindingListView::new(&slug(), vec![finding("F1", status)]).to_string());

        assert_eq!(
            printed,
            [
                "add-due-dates  1 finding, none open\n\
                 \x20 F1   high      correctness  fixed           src/todo.rs:42\n\
                 \x20      done flag not persisted on error\n",
                "add-due-dates  1 finding, open\n\
                 \x20 F1   high      correctness  to-fix          src/todo.rs:42\n\
                 \x20      done flag not persisted on error\n",
            ]
            .map(String::from)
        );
    }
}
