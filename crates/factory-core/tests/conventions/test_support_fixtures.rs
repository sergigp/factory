//! Tests take their fixtures from factory-core's `test_support` instead of
//! keeping copies of them. Convention: crates/factory-core/src/test_support.rs

use std::collections::BTreeSet;

use crate::source::{Node, SourceFile, Violation, scan};

pub const RULE: &str = "test-support-fixtures";

pub const TEST_SUPPORT: &str = "crates/factory-core/src/test_support.rs";

/// The functions `test_support` offers, its top-level `pub fn`s, each as its
/// name and signature.
pub fn fixtures(test_support: &SourceFile) -> BTreeSet<(String, String)> {
    let public: BTreeSet<String> = test_support
        .ast
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Fn(function) if matches!(function.vis, syn::Visibility::Public(_)) => {
                Some(function.sig.ident.to_string())
            }
            _ => None,
        })
        .collect();
    scan(test_support)
        .into_iter()
        .filter_map(|found| match found.node {
            Node::Fn { name, signature } if found.unit == "-" && public.contains(&name) => {
                Some((name, signature))
            }
            _ => None,
        })
        .collect()
}

/// A function of the tests with the name and the signature of a fixture of
/// `test_support`: a copy of it.
pub fn violations(file: &SourceFile, fixtures: &BTreeSet<(String, String)>) -> Vec<Violation> {
    if file.path == TEST_SUPPORT {
        return Vec::new();
    }
    scan(file)
        .into_iter()
        .filter(|found| found.test)
        .filter_map(|found| match &found.node {
            Node::Fn { name, signature } if fixtures.contains(&(name.clone(), signature.clone())) => Some(Violation {
                path: file.path.clone(),
                unit: if found.unit == "-" { name.clone() } else { format!("{}::{name}", found.unit) },
                line: found.line,
                message: format!("Use `factory_core::test_support::{name}` instead of a copy of it (add what it lacks there). Convention: {TEST_SUPPORT}"),
            }),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn the_fixtures() -> BTreeSet<(String, String)> {
        let test_support = SourceFile::parse(
            TEST_SUPPORT,
            true,
            "pub fn slug() -> TaskSlug { todo!() }\nfn private() {}\n",
        );
        fixtures(&test_support)
    }

    #[test]
    fn it_should_take_the_public_functions_of_test_support() {
        assert_eq!(
            the_fixtures(),
            BTreeSet::from([("slug".to_string(), "() -> TaskSlug".to_string())])
        );
    }

    #[test]
    fn it_should_report_a_test_that_copies_a_fixture() {
        let code = "#[cfg(test)]\nmod tests {\n    fn slug() -> TaskSlug { TaskSlug::new(\"add-due-dates\").unwrap() }\n}\n";
        let file = SourceFile::parse(
            "crates/factory-core/src/infrastructure/repositories/file_question_repository.rs",
            false,
            code,
        );
        let found: Vec<(String, usize)> = violations(&file, &the_fixtures())
            .into_iter()
            .map(|v| (v.unit, v.line))
            .collect();
        assert_eq!(found, [("tests::slug".to_string(), 3)]);
    }

    #[test]
    fn it_should_let_tests_that_use_the_fixture_or_another_signature_through() {
        let file = SourceFile::parse(
            "crates/factory-core/src/domain/task/task_slug.rs",
            false,
            "#[cfg(test)]\nmod tests {\n    fn other() { let _ = test_support::slug(); }\n    fn slug(name: &str) -> TaskSlug { todo!() }\n}\n",
        );
        assert_eq!(violations(&file, &the_fixtures()), []);
    }
}
