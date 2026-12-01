//! Runs the real binary from a directory that is no repository. It lives in
//! its own test binary because finding the repository spawns `git`, and a
//! spawn in the unit tests' process would briefly hold their lock files.

use std::path::Path;
use std::process::Command;

#[test]
fn it_should_fail_outside_a_repository_without_a_project() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    let output = factory(home.path(), outside.path(), &["list", "--json"]);

    assert_eq!(
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (
            false,
            refusal(
                &format!(
                    "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
                    outside.path().canonicalize().unwrap().display()
                ),
                "not-in-repository"
            )
        )
    );
}

#[test]
fn it_should_print_only_the_message_of_a_refusal_without_json() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    let output = factory(home.path(), outside.path(), &["list"]);

    assert_eq!(
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap()
        ),
        (
            Some(1),
            String::new(),
            format!(
                "error: not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository\n",
                outside.path().canonicalize().unwrap().display()
            )
        )
    );
}

#[test]
fn it_should_report_an_infrastructure_failure_as_internal() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::write(&home, "not a directory").unwrap();

    let output = factory(&home, dir.path(), &["projects", "--json"]);

    assert_eq!(
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (
            Some(1),
            refusal(
                &format!(
                    "could not read {}: Not a directory (os error 20)",
                    home.display()
                ),
                "internal"
            )
        )
    );
}

#[test]
fn it_should_list_the_projects_outside_a_repository() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    let output = factory(home.path(), outside.path(), &["projects", "--json"]);

    assert_eq!(
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (true, "[]\n".to_string())
    );
}

fn factory(home: &Path, cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_factory"))
        .args(args)
        .current_dir(cwd)
        .env("FACTORY_HOME", home)
        .output()
        .unwrap()
}

/// A refusal as `--json` prints it, keys in that order.
fn refusal(message: &str, code: &str) -> String {
    format!(
        "{{\"error\":{},\"code\":\"{code}\"}}\n",
        serde_json::Value::from(message)
    )
}
