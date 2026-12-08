//! A port, the trait the domain calls an adapter through, is declared in
//! `infrastructure/` next to its adapter. The domain declares only its
//! services' interfaces (`*Api`) and `Coded`. Convention:
//! crates/factory-core/src/infrastructure/repositories/file_task_repository.rs

use crate::source::{Node, SourceFile, Violation, scan};

pub const RULE: &str = "ports-in-infrastructure";

const MESSAGE: &str = "Declare the port in crates/factory-core/src/infrastructure/, next to its adapter (as TaskRepository is), and import it in the domain. The domain's own traits are its services' `*Api` and `Coded`. Convention: crates/factory-core/src/infrastructure/repositories/file_task_repository.rs";

pub fn violations(file: &SourceFile) -> Vec<Violation> {
    if !file.path.starts_with("crates/factory-core/src/domain/") {
        return Vec::new();
    }
    scan(file)
        .into_iter()
        .filter(|found| !found.test)
        .filter_map(|found| match found.node {
            Node::Trait(name) if !name.ends_with("Api") && name != "Coded" => Some(Violation {
                path: file.path.clone(),
                unit: name,
                line: found.line,
                message: MESSAGE.to_string(),
            }),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_report_a_port_declared_in_the_domain() {
        let file = SourceFile::parse(
            "crates/factory-core/src/domain/agent/run_observer.rs",
            false,
            "\npub trait RunObserver {\n    fn started(&self);\n}\n",
        );
        let found: Vec<(String, usize)> = violations(&file)
            .into_iter()
            .map(|v| (v.unit, v.line))
            .collect();
        assert_eq!(found, [("RunObserver".to_string(), 2)]);
    }

    #[test]
    fn it_should_let_services_interfaces_coded_and_infrastructure_ports_through() {
        let domain = "crates/factory-core/src/domain/services/task_finder.rs";
        let code = "pub trait TaskFinderApi: Send + Sync {}\npub trait Coded {}\n#[cfg(test)]\nmod tests {\n    trait Probe {}\n}\n";
        assert_eq!(violations(&SourceFile::parse(domain, false, code)), []);
        let port = "crates/factory-core/src/infrastructure/repositories/file_task_repository.rs";
        assert_eq!(
            violations(&SourceFile::parse(
                port,
                false,
                "pub trait TaskRepository {}"
            )),
            []
        );
    }
}
