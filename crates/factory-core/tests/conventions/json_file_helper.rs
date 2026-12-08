//! A repository that keeps a value as one JSON file reads and writes it with
//! `json_file`, which writes atomically. Convention:
//! crates/factory-core/src/infrastructure/repositories/file_task_repository.rs

use crate::source::{Node, SourceFile, Violation, scan};

pub const RULE: &str = "json-file-helper";

const MESSAGE: &str = "Read and write the file with `factory_core::infrastructure::shared::json_file::{read, write_atomically}`, not serde_json by hand. Convention: crates/factory-core/src/infrastructure/repositories/file_task_repository.rs";

/// serde_json's functions that turn a whole value into text, or back.
const BY_HAND: [&str; 10] = [
    "from_str",
    "from_slice",
    "from_reader",
    "to_string",
    "to_string_pretty",
    "to_vec",
    "to_vec_pretty",
    "to_writer",
    "to_writer_pretty",
    "*",
];

/// The file repositories, but the task log's, which appends JSON lines.
fn in_scope(file: &SourceFile) -> bool {
    let name = file.path.rsplit('/').next().unwrap_or_default();
    name.starts_with("file_")
        && name.ends_with("_repository.rs")
        && name != "file_task_log_repository.rs"
}

pub fn violations(file: &SourceFile) -> Vec<Violation> {
    if !in_scope(file) {
        return Vec::new();
    }
    scan(file)
        .into_iter()
        .filter(|found| !found.test)
        .filter(|found| matches!(&found.node, Node::Path(path) if path.len() >= 2 && path[path.len() - 2] == "serde_json" && BY_HAND.contains(&path[path.len() - 1].as_str())))
        .map(|found| Violation { path: file.path.clone(), unit: found.unit, line: found.line, message: MESSAGE.to_string() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BY_HAND_CODE: &str = r#"
use serde_json::from_str;
impl PauseRepository for FilePauseRepository {
    fn save(&self, pauses: &Pauses) -> anyhow::Result<()> {
        let text = serde_json::to_string_pretty(pauses)?;
        Ok(())
    }
}
"#;

    #[test]
    fn it_should_report_serde_json_by_hand_in_a_file_repository() {
        let file = SourceFile::parse(
            "crates/factory-server/src/scheduler/file_pause_repository.rs",
            false,
            BY_HAND_CODE,
        );
        let found: Vec<(String, usize)> = violations(&file)
            .into_iter()
            .map(|v| (v.unit, v.line))
            .collect();
        assert_eq!(
            found,
            [
                ("-".to_string(), 2),
                ("FilePauseRepository::save".to_string(), 5)
            ]
        );
    }

    #[test]
    fn it_should_let_json_file_through() {
        let code = r#"
impl PauseRepository for FilePauseRepository {
    fn save(&self, pauses: &Pauses) -> anyhow::Result<()> {
        json_file::write_atomically(&self.file(), pauses, "the pauses")
    }
}
"#;
        let file = SourceFile::parse(
            "crates/factory-server/src/scheduler/file_pause_repository.rs",
            false,
            code,
        );
        assert_eq!(violations(&file), []);
    }

    #[test]
    fn it_should_leave_tests_other_files_and_the_task_log_alone() {
        let in_tests = format!("#[cfg(test)]\nmod tests {{\n{BY_HAND_CODE}\n}}");
        for (path, code) in [
            (
                "crates/factory-server/src/scheduler/file_pause_repository.rs",
                in_tests.as_str(),
            ),
            ("crates/factory-server/src/http/views.rs", BY_HAND_CODE),
            (
                "crates/factory-core/src/infrastructure/repositories/file_task_log_repository.rs",
                BY_HAND_CODE,
            ),
        ] {
            assert_eq!(
                violations(&SourceFile::parse(path, false, code)),
                [],
                "{path}"
            );
        }
    }
}
