//! The domain refuses with typed errors (a `thiserror` enum with `Coded`), so
//! every refusal reaches the front ends with its own code. Convention:
//! crates/factory-core/src/domain/task/errors.rs

use crate::source::{Node, SourceFile, Violation, scan};

pub const RULE: &str = "domain-typed-errors";

const MESSAGE: &str = "Refuse with a variant of the domain's typed error (a `thiserror` enum with `Coded`), not anyhow: an anyhow error reaches the front ends as `internal`. Convention: crates/factory-core/src/domain/task/errors.rs";

/// anyhow's macros that make an error out of a message.
const ANYHOW_MACROS: [&str; 4] = ["anyhow", "bail", "ensure", "format_err"];

pub fn violations(file: &SourceFile) -> Vec<Violation> {
    if !file.path.starts_with("crates/factory-core/src/domain/") {
        return Vec::new();
    }
    scan(file)
        .into_iter()
        .filter(|found| !found.test)
        .filter(|found| matches!(&found.node, Node::Macro(path) if ANYHOW_MACROS.contains(&path[path.len() - 1].as_str()) && (path.len() == 1 || path[0] == "anyhow")))
        .map(|found| Violation { path: file.path.clone(), unit: found.unit, line: found.line, message: MESSAGE.to_string() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOMAIN: &str = "crates/factory-core/src/domain/services/task_approver.rs";

    #[test]
    fn it_should_report_an_anyhow_refusal_in_the_domain() {
        let code = r#"
impl TaskApprover {
    pub fn approve(&self) -> Result<(), TaskError> {
        let number = task.pull_request.ok_or_else(|| anyhow!("task has no pull request"))?;
        anyhow::ensure!(number > 0, "no");
        bail!("never");
    }
}
"#;
        let found: Vec<(String, usize)> = violations(&SourceFile::parse(DOMAIN, false, code))
            .into_iter()
            .map(|v| (v.unit, v.line))
            .collect();
        let unit = "TaskApprover::approve".to_string();
        assert_eq!(found, [(unit.clone(), 4), (unit.clone(), 5), (unit, 6)]);
    }

    #[test]
    fn it_should_let_a_typed_refusal_through() {
        let code = r#"
impl TaskApprover {
    pub fn approve(&self) -> Result<(), TaskError> {
        let number = task.pull_request.ok_or_else(|| TaskError::NoPullRequest(slug.clone()))?;
        Err(TaskError::Infrastructure(anyhow::Error::from(io)))
    }
}
"#;
        assert_eq!(violations(&SourceFile::parse(DOMAIN, false, code)), []);
    }

    #[test]
    fn it_should_leave_tests_and_infrastructure_alone() {
        let code = "fn read() { bail!(\"disk full\") }";
        assert_eq!(violations(&SourceFile::parse(DOMAIN, true, code)), []);
        let infrastructure =
            "crates/factory-core/src/infrastructure/repositories/toml_config_repository.rs";
        assert_eq!(
            violations(&SourceFile::parse(infrastructure, false, code)),
            []
        );
    }
}
