//! That no agent net builds takes a proxy from where it runs: proven in a
//! copy of this test program started with one named, since setting it
//! here would reach every test running beside, and by every agent in
//! net's source beginning at `unproxied`.

use std::path::Path;
use std::process::Command;

use super::unproxied;

/// The test the copy runs, with a proxy named.
const NAMED: &str = "sources::tests::a_proxy_named_is_taken_by_ureq_alone";

/// What begins an agent, or asks without one, at ureq's own default,
/// which takes a proxy from the environment.
const DEFAULTS: [&str; 8] = [
    "config_builder(",
    "Config::builder(",
    "new_with_defaults(",
    "ureq::agent(",
    "ureq::get(",
    "ureq::post(",
    "ureq::put(",
    "ureq::delete(",
];

#[test]
#[ignore = "run by a_proxy_named_where_net_runs_is_taken_by_none_of_its_agents, with one named"]
fn a_proxy_named_is_taken_by_ureq_alone() {
    if std::env::var_os("HTTP_PROXY").is_none() {
        return;
    }
    let default = ureq::Agent::config_builder().build();
    assert!(
        default.proxy().is_some(),
        "ureq's own default took no proxy from HTTP_PROXY, so nothing is proven of net's"
    );
    let config = unproxied().build();
    assert!(
        config.proxy().is_none(),
        "net's agents would go through {:?}",
        config.proxy()
    );
}

#[test]
fn a_proxy_named_where_net_runs_is_taken_by_none_of_its_agents() {
    let program = std::env::current_exe().expect("this test's own program is found");
    let ran = Command::new(program)
        .args([NAMED, "--exact", "--ignored", "--quiet"])
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .output()
        .expect("this test's own program starts again");
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(
        ran.status.success() && said.contains("1 passed"),
        "with a proxy named, the copy didn't pass its one test: {said}{}",
        String::from_utf8_lossy(&ran.stderr)
    );
}

#[test]
fn every_agent_net_builds_begins_unproxied() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut strays = Vec::new();
    look_in(&source, &source, &mut strays);
    assert_eq!(
        strays,
        Vec::<String>::new(),
        "these begin at ureq's own default, which takes a proxy, not at sources::unproxied"
    );
}

/// Each line under `folder` that begins an agent at ureq's default, by
/// its file under `root` and its number, but in this module's own files.
fn look_in(root: &Path, folder: &Path, strays: &mut Vec<String>) {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} can't be listed: {error}", folder.display()));
    for entry in entries {
        let path = entry.expect("a folder's entry is read").path();
        if path.is_dir() {
            look_in(root, &path, strays);
            continue;
        }
        let file = path
            .strip_prefix(root)
            .expect("a file under the source")
            .display()
            .to_string();
        let rust = path.extension().is_some_and(|extension| extension == "rs");
        if !rust || file == "sources/mod.rs" || file == "sources/mod_tests.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{file} can't be read: {error}"));
        for (number, line) in text.lines().enumerate() {
            if DEFAULTS.iter().any(|default| line.contains(default)) {
                strays.push(format!("{file}:{}", number + 1));
            }
        }
    }
}
