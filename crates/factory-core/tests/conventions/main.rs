//! The workspace's conventions that clippy cannot express, as rules over the
//! parsed sources. Each rule has its own module, its own rule tests (a
//! violation it catches, code it lets through) and its own baseline in
//! `baselines/<rule>.txt`: the code that already broke the rule the day it
//! arrived. The baseline only shrinks: a unit of it that follows the rule now
//! fails the check until it is removed.

mod domain_typed_errors;
mod json_file_helper;
mod ports_in_infrastructure;
mod source;
mod test_support_fixtures;

#[test]
fn it_should_follow_domain_typed_errors() {
    let violations = source::workspace()
        .iter()
        .flat_map(domain_typed_errors::violations)
        .collect();
    source::assert_follows(domain_typed_errors::RULE, violations);
}

#[test]
fn it_should_follow_test_support_fixtures() {
    let files = source::workspace();
    let test_support = files
        .iter()
        .find(|file| file.path == test_support_fixtures::TEST_SUPPORT)
        .unwrap();
    let fixtures = test_support_fixtures::fixtures(test_support);
    let violations = files
        .iter()
        .flat_map(|file| test_support_fixtures::violations(file, &fixtures))
        .collect();
    source::assert_follows(test_support_fixtures::RULE, violations);
}

#[test]
fn it_should_follow_ports_in_infrastructure() {
    let violations = source::workspace()
        .iter()
        .flat_map(ports_in_infrastructure::violations)
        .collect();
    source::assert_follows(ports_in_infrastructure::RULE, violations);
}

#[test]
fn it_should_follow_json_file_helper() {
    let violations = source::workspace()
        .iter()
        .flat_map(json_file_helper::violations)
        .collect();
    source::assert_follows(json_file_helper::RULE, violations);
}

#[test]
fn it_should_walk_every_crate_and_know_its_test_files() {
    let files = source::workspace();
    let find = |path: &str| {
        files
            .iter()
            .find(|file| file.path == path)
            .unwrap_or_else(|| panic!("{path} not walked"))
    };
    assert!(!find("crates/factory-core/src/domain/task/task.rs").test);
    assert!(find("crates/factory-core/src/test_support.rs").test);
    assert!(find("crates/factory-server/src/http/tests.rs").test);
    assert!(find("crates/factory-cli/tests/exit_codes.rs").test);
}

#[test]
fn it_should_tell_test_only_cfgs() {
    let file = source::SourceFile::parse(
        "x.rs",
        false,
        r#"
        #[cfg(test)] mod a {}
        #[cfg(any(test, feature = "test-support"))] mod b {}
        #[cfg(all(test, feature = "web-ui"))] mod c {}
        #[cfg(not(test))] mod d {}
        #[cfg(feature = "web-ui")] mod e {}
        "#,
    );
    let test_only: Vec<bool> = file
        .ast
        .items
        .iter()
        .map(|item| match item {
            syn::Item::Mod(module) => source::is_test_only(&module.attrs),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(test_only, [true, true, true, false, false]);
}

fn violation(path: &str, unit: &str) -> source::Violation {
    source::Violation {
        path: path.into(),
        unit: unit.into(),
        line: 3,
        message: "do it the other way".into(),
    }
}

#[test]
fn it_should_report_a_violation_outside_the_baseline() {
    let problems = source::problems(
        "b.txt",
        "# only shrinks\na.rs Old::run\n",
        &[violation("a.rs", "Old::run"), violation("b.rs", "New::run")],
    );
    assert_eq!(problems, ["b.rs:3 (New::run): do it the other way"]);
}

#[test]
fn it_should_report_a_unit_of_the_baseline_that_follows_the_rule_now() {
    let problems = source::problems("b.txt", "a.rs Old::run\n", &[]);
    assert_eq!(
        problems,
        ["a.rs Old::run follows the rule now: remove it from b.txt"]
    );
}

#[test]
fn it_should_name_units_by_impl_and_function() {
    let file = source::SourceFile::parse("x.rs", false, "impl<T> Foo<T> {\n fn run() {} }");
    let syn::Item::Impl(item) = &file.ast.items[0] else {
        unreachable!()
    };
    let mut units = source::Units::default();
    assert_eq!(units.current(), "-");
    units.push(source::impl_name(item));
    units.push("run".into());
    assert_eq!(units.current(), "Foo::run");
    units.pop();
    assert_eq!(units.current(), "Foo");
    assert_eq!(source::line(item.impl_token.span), 1);
}

#[test]
fn it_should_pass_a_rule_with_no_violation_and_no_baseline() {
    source::assert_follows("no-such-rule", Vec::new());
}

#[test]
fn it_should_scan_paths_macros_functions_and_traits_with_their_unit_and_test_flag() {
    let file = source::SourceFile::parse(
        "x.rs",
        false,
        r#"
use serde_json::{from_str, to_string as text};
trait Port {}
fn find(id: &str) -> Task {
    todo!()
}
impl Repo {
    fn find(&self) { let _ = format!("{}", serde_json::to_vec(&1)); }
}
#[cfg(test)]
mod tests {
    fn slug() {}
}
"#,
    );
    let found: Vec<String> = source::scan(&file)
        .iter()
        .filter(|found| !matches!(&found.node, source::Node::Path(path) if path.len() == 1))
        .map(|found| {
            let node = match &found.node {
                source::Node::Path(path) => format!("path {}", path.join("::")),
                source::Node::Macro(path) => format!("macro {}", path.join("::")),
                source::Node::Fn { name, signature } => format!("fn {name}{signature}"),
                source::Node::Trait(name) => format!("trait {name}"),
            };
            format!("{node} {} {} {}", found.unit, found.line, found.test)
        })
        .collect();
    assert_eq!(
        found,
        [
            "path serde_json::from_str - 2 false",
            "path serde_json::to_string - 2 false",
            "trait Port - 3 false",
            "fn find(& str) -> Task - 4 false",
            "macro todo find 5 false",
            "macro format Repo::find 8 false",
            "path serde_json::to_vec Repo::find 8 false",
            "fn slug() tests 12 true",
        ]
    );
}
