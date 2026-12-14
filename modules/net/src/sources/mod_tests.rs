//! That no agent net builds takes a proxy from where it runs: proven of
//! `unproxied` in a copy of this test program started with one named,
//! since setting it here would reach every test running beside, and of
//! the rest of net's source by a scan that lets it name from ureq only
//! types, errors and `http`, so each agent begins at `unproxied`.

use std::path::Path;
use std::process::Command;

use super::unproxied;

/// The test the copy runs, with a proxy named.
const NAMED: &str = "sources::tests::a_proxy_named_is_taken_by_ureq_alone";

/// Set by the parent alone, so the copy knows itself without reading the
/// variable under test, which a shell may hold empty.
const COPY: &str = "NET_TESTS_PROXY_NAMED";

/// What the copy is started without: every other variable ureq reads a
/// proxy from, and the exceptions to one.
const UNSET: [&str; 7] = [
    "ALL_PROXY",
    "all_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "http_proxy",
    "NO_PROXY",
    "no_proxy",
];

/// What begins an agent or names a proxy, however ureq's names were
/// brought in: anywhere but `unproxied`, each is a stray.
const BEGINNINGS: [&str; 7] = [
    "config_builder(",
    "new_with_config(",
    "new_with_defaults(",
    "Config::default(",
    "try_from_env(",
    "Proxy::",
    ".proxy(",
];

/// What a path into ureq begins with.
const UREQ: &str = "ureq::";

/// What of ureq's own capitalised names begins an agent or names a proxy.
const UNSAFE: [&str; 3] = ["Agent::", "Config", "Proxy"];

#[test]
#[ignore = "run by a_proxy_named_where_net_runs_is_taken_by_ureq_and_not_by_unproxied"]
fn a_proxy_named_is_taken_by_ureq_alone() {
    if std::env::var_os(COPY).is_none() {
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
fn a_proxy_named_where_net_runs_is_taken_by_ureq_and_not_by_unproxied() {
    let program = std::env::current_exe().expect("this test's own program is found");
    let mut copy = Command::new(program);
    copy.args([NAMED, "--exact", "--ignored", "--quiet"])
        .env(COPY, "1")
        .env("HTTP_PROXY", "http://127.0.0.1:9");
    for name in UNSET {
        copy.env_remove(name);
    }
    let ran = copy.output().expect("this test's own program starts again");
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
    let mut files = Vec::new();
    look_in(&source, &source, &mut files);
    let strays_of = |wanted: &dyn Fn(&str) -> bool| -> Vec<String> {
        files
            .iter()
            .filter(|(file, _)| wanted(file.as_str()))
            .flat_map(|(file, text)| strays_in(file, text))
            .collect()
    };
    let own = strays_of(&|file| file == "sources/mod.rs");
    assert_eq!(
        own.len(),
        3,
        "the scan didn't find unproxied's beginning and its two imports in its file: {own:?}"
    );
    let strays = strays_of(&|file| file != "sources/mod.rs" && file != "sources/mod_tests.rs");
    assert_eq!(
        strays,
        Vec::<String>::new(),
        "these begin an agent, name a proxy or name from ureq other than a type, an error or \
         http: begin each agent at sources::unproxied, or, where the line isn't ureq's, spell it \
         so it begins with none of BEGINNINGS"
    );
}

#[test]
fn the_scan_finds_each_way_to_ureqs_default_and_nothing_else() {
    for (line, stray) in [
        ("let agent = ureq::agent();", true),
        ("ureq::head(&url).call()", true),
        ("ureq::run(request)", true),
        ("use ureq::{agent, get};", true),
        ("use ureq::config::Config as Settings;", true),
        ("let agent: Agent = Config::default().into();", true),
        ("Agent::new_with_config(settings)", true),
        ("unproxied().proxy(ureq::Proxy::try_from_env())", true),
        ("ureq::Agent::new_with_defaults()", true),
        ("rustls::ClientConfig::builder()", false),
        ("let server = ServerConfig::default();", false),
        ("// never ureq::get(url), which takes a proxy", false),
        ("Err(ureq::Error::StatusCode(404))", false),
        ("Some(ureq::Timeout::Connect)", false),
        ("use ureq::Agent;", false),
        ("ureq::http::Response::builder()", false),
    ] {
        assert_eq!(
            strays_in("a.rs", line).is_empty(),
            !stray,
            "{line:?} was read as {} to ureq's default",
            if stray { "no way" } else { "a way" }
        );
    }
}

/// Each `.rs` file under `folder`, by its path under `root`, with its text.
fn look_in(root: &Path, folder: &Path, files: &mut Vec<(String, String)>) {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} can't be listed: {error}", folder.display()));
    for entry in entries {
        let path = entry.expect("a folder's entry is read").path();
        if path.is_dir() {
            look_in(root, &path, files);
            continue;
        }
        let rust = path.extension().is_some_and(|extension| extension == "rs");
        if !rust || !path.is_file() {
            continue;
        }
        let file = path
            .strip_prefix(root)
            .expect("a file under the source")
            .display()
            .to_string();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{file} can't be read: {error}"));
        files.push((file, text));
    }
}

/// The lines of `text` but comments that are strays, by `file` and number.
fn strays_in(file: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//") && stray(line))
        .map(|(number, _)| format!("{file}:{}", number + 1))
        .collect()
}

/// Whether `line` begins an agent or names a proxy, or names from ureq
/// anything but a type, an error or `http`.
fn stray(line: &str) -> bool {
    BEGINNINGS.iter().any(|beginning| begins(line, beginning))
        || line
            .match_indices(UREQ)
            .any(|(at, _)| !named_safely(&line[at + UREQ.len()..]))
}

/// Whether `beginning` is in `line` as a name of its own: one starting
/// with a letter not run on from a longer name, as `ClientConfig` is.
fn begins(line: &str, beginning: &str) -> bool {
    let named = beginning.starts_with(char::is_alphanumeric);
    line.match_indices(beginning).any(|(at, _)| {
        let run_on = line[..at].ends_with(|before: char| before.is_alphanumeric() || before == '_');
        !(named && run_on)
    })
}

/// Whether `rest`, what follows `ureq::`, is a type, an error or `http`.
fn named_safely(rest: &str) -> bool {
    rest.starts_with("http::")
        || (rest.starts_with(|first: char| first.is_ascii_uppercase())
            && !UNSAFE.iter().any(|name| rest.starts_with(name)))
}
