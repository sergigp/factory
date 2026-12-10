//! Runs the real binary from a directory that is no repository, against a
//! real `factory serve` on a free port. It lives in its own test binary
//! because it spawns processes, and a spawn in the unit tests' process
//! would briefly hold their lock files.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};

#[test]
fn it_should_fail_outside_a_repository_without_a_project() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    let server = serve(home.path());

    let output = factory(&server.address, outside.path(), &["list", "--json"]);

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

    let server = serve(home.path());

    let output = factory(&server.address, outside.path(), &["list"]);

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
    let server = serve(&home);
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::write(&home, "not a directory").unwrap();

    let output = factory(&server.address, dir.path(), &["projects", "--json"]);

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

    let server = serve(home.path());

    let output = factory(&server.address, outside.path(), &["projects", "--json"]);

    assert_eq!(
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (true, "[]\n".to_string())
    );
}

#[test]
fn it_should_fail_to_list_with_all_outside_a_repository() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    let server = serve(home.path());

    let output = factory(&server.address, outside.path(), &["list", "--all"]);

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
fn it_should_fail_if_no_server_answers() {
    let outside = tempfile::tempdir().unwrap();
    let nobody = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();

    let output = factory(&nobody, outside.path(), &["projects", "--json"]);

    assert_eq!(
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (
            Some(1),
            refusal(
                &format!(
                    "no factory server answers at http://{nobody} (from FACTORY_SERVER); start \
                     one there with `factory serve`, or name another with \
                     FACTORY_SERVER=<address> or `server = \"<address>\"` in {}",
                    outside.path().join(".config/factory/client.toml").display()
                ),
                "server-unreachable"
            )
        )
    );
}

#[test]
fn it_should_fail_to_serve_on_every_interface() {
    let home = tempfile::tempdir().unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_factory"))
        .args(["serve", "--listen", "0.0.0.0:0"])
        .env("FACTORY_HOME", home.path())
        .output()
        .unwrap();

    assert_eq!(
        (
            output.status.code(),
            String::from_utf8(output.stderr).unwrap()
        ),
        (
            Some(1),
            "error: refusing to listen on every interface (0.0.0.0:0): listen on the machine's \
             tailnet address instead (--listen <tailnet address>:0), or pass \
             --allow-all-interfaces\n"
                .to_string()
        )
    );
}

#[test]
fn it_should_serve_on_every_interface_if_allowed() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = serve_on(
        home.path(),
        &["--listen", "0.0.0.0:0", "--allow-all-interfaces"],
    );
    let port = server.address.rsplit(':').next().unwrap();

    let output = factory(
        &format!("127.0.0.1:{port}"),
        outside.path(),
        &["projects", "--json"],
    );

    assert_eq!(
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap()
        ),
        (true, "[]\n".to_string())
    );
}

/// `factory serve` over the factory whose home is `home`, until the test
/// ends.
struct Served {
    process: Child,
    address: String,
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn serve(home: &Path) -> Served {
    serve_on(home, &["--listen", "127.0.0.1:0"])
}

/// Starts the server and waits until it says where it listens.
fn serve_on(home: &Path, listen: &[&str]) -> Served {
    let mut process = Command::new(env!("CARGO_BIN_EXE_factory"))
        .arg("serve")
        .args(listen)
        .env("FACTORY_HOME", home)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    BufReader::new(process.stdout.take().unwrap())
        .read_line(&mut said)
        .unwrap();
    let address = said
        .trim()
        .strip_prefix("factory server listening on http://")
        .unwrap()
        .to_string();
    Served { process, address }
}

/// Runs the command line in `cwd`, as a client of the server at `server`.
/// Its home is `cwd`, so no configuration of this machine is read.
fn factory(server: &str, cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_factory"))
        .args(args)
        .current_dir(cwd)
        .env("FACTORY_SERVER", server)
        .env("HOME", cwd)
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
