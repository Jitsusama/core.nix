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
/// brought in, called or handed on as a function: anywhere but
/// `unproxied`, each is a stray.
const BEGINNINGS: [&str; 10] = [
    "config_builder",
    "Config::builder",
    "new_with_config",
    "new_with_defaults",
    "with_parts",
    "with_default_agent",
    "try_from_env",
    "Config::default",
    "Proxy::",
    ".proxy(",
];

/// What asks an agent's settings for its proxy, which names none.
const GETTER: &str = ".proxy()";

/// The crate's own name, which may be followed only by a path into it,
/// in code, a string or a trailing comment alike.
const CRATE: &str = "ureq";

/// The ureq net's lock holds, whose constructors and root names
/// BEGINNINGS and UNSAFE were read against.
const READ: &str = "3.5.2";

/// HTTP clients beside ureq, which may take a proxy of their own and
/// which the scan knows nothing of.
const CLIENTS: [&str; 7] = [
    "attohttpc",
    "curl",
    "hyper",
    "isahc",
    "minreq",
    "reqwest",
    "surf",
];

/// What a path into ureq begins with.
const UREQ: &str = "ureq::";

/// What of ureq's own capitalised names begins an agent or names a proxy.
const UNSAFE: [&str; 4] = ["Agent::", "Config", "Proxy", "RequestExt"];

/// The lines `sources/mod.rs` holds of ureq: unproxied's beginning and
/// its two imports, and nothing else, as the scan leaves that file be.
const OWN: [&str; 3] = [
    "use ureq::config::ConfigBuilder;",
    "use ureq::typestate::AgentScope;",
    "ureq::Agent::config_builder().proxy(None)",
];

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
    for wanted in ["daemon.rs", "television/open.rs"] {
        assert!(
            files.iter().any(|(file, _)| file == wanted),
            "the walk didn't reach {wanted}"
        );
    }
    let (_, text) = files
        .iter()
        .find(|(file, _)| file == "sources/mod.rs")
        .expect("the walk reaches sources/mod.rs");
    let want: Vec<String> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| OWN.contains(&line.trim()))
        .map(|(number, _)| format!("sources/mod.rs:{}", number + 1))
        .collect();
    assert_eq!(
        want.len(),
        OWN.len(),
        "sources/mod.rs no longer holds unproxied's beginning and its two imports as OWN says"
    );
    assert_eq!(
        strays_of(&|file| file == "sources/mod.rs"),
        want,
        "sources/mod.rs should hold, of ureq, unproxied's beginning and its two imports alone"
    );
    let strays = strays_of(&|file| file != "sources/mod.rs" && file != "sources/mod_tests.rs");
    assert_eq!(
        strays,
        Vec::<String>::new(),
        "these begin an agent, name a proxy, or name ureq otherwise than each by its own path \
         to a type at its root, an error or http, never in a group: begin each agent at \
         sources::unproxied and turn it with .into(), name each of ureq's types by its own \
         path from the root, and bring one ureq keeps only in a module in through \
         sources/mod.rs and OWN; where the line isn't ureq's, spell it so it holds none of \
         BEGINNINGS, and the word ureq only in a comment on a line of its own"
    );
}

#[test]
fn net_names_ureq_in_its_manifest_by_its_own_name_alone() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest)
        .unwrap_or_else(|error| panic!("{} can't be read: {error}", manifest.display()));
    let named: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#') && line.contains(CRATE))
        .collect();
    let own = |line: &str| line.starts_with("ureq = ") && !line.contains("package");
    assert!(
        matches!(named.as_slice(), [line] if own(line)),
        "net's manifest should take ureq once, keyed by its own name and renamed by no package, \
         as the scan knows it by that word alone: {named:?}"
    );
}

#[test]
fn net_alone_takes_ureq_as_read_and_no_other_client() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
    let text = std::fs::read_to_string(&lock)
        .unwrap_or_else(|error| panic!("{} can't be read: {error}", lock.display()));
    let packages = packages(&text);
    let takers: Vec<&str> = packages
        .iter()
        .filter(|package| package.takes.contains(&CRATE))
        .map(|package| package.name)
        .collect();
    assert_eq!(
        takers,
        ["net"],
        "only net may take ureq, as a crate beside it could build an agent the scan never reads"
    );
    let versions: Vec<&str> = packages
        .iter()
        .filter(|package| package.name == CRATE)
        .map(|package| package.version)
        .collect();
    assert_eq!(
        versions,
        [READ],
        "ureq moved: read its constructors and root names against BEGINNINGS and UNSAFE, \
         then move READ"
    );
    let clients: Vec<&str> = packages
        .iter()
        .map(|package| package.name)
        .filter(|name| CLIENTS.contains(name))
        .collect();
    assert_eq!(
        clients,
        Vec::<&str>::new(),
        "net's lock holds an HTTP client beside ureq, which the scan knows nothing of"
    );
}

/// One package of a Cargo lock.
struct Package<'lock> {
    name: &'lock str,
    version: &'lock str,
    /// The names of the packages it takes.
    takes: Vec<&'lock str>,
}

/// Each package of a Cargo lock's `text`.
fn packages(text: &str) -> Vec<Package<'_>> {
    text.split("[[package]]")
        .skip(1)
        .map(|block| Package {
            name: value(block, "name"),
            version: value(block, "version"),
            takes: block
                .lines()
                .skip_while(|line| !line.starts_with("dependencies"))
                .skip(1)
                .take_while(|line| line.starts_with(' '))
                .filter_map(|line| line.trim().trim_matches(['"', ',']).split(' ').next())
                .collect(),
        })
        .collect()
}

/// What `key` is set to in a lock's `block`, unquoted, or nothing.
fn value<'lock>(block: &'lock str, key: &str) -> &'lock str {
    block
        .lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix(" = "))
        .unwrap_or_default()
        .trim_matches('"')
}

#[test]
fn the_scan_finds_each_way_to_ureqs_default_and_nothing_else() {
    for (line, stray) in [
        ("let agent = ureq::agent();", true),
        ("ureq::head(&url).call()", true),
        ("ureq::run(request)", true),
        ("use ureq::{agent, get};", true),
        ("use ureq::{Agent, Error};", true),
        ("use ureq::{", true),
        ("use ureq::{Error, http::{Request, Response}, post};", true),
        ("let agent: Agent = Config::builder().build().into();", true),
        ("let sent = body; // ureq would send it twice", true),
        ("format!(\"ureq said {error}\")", true),
        ("use ureq::httpx;", true),
        ("Agent::with_parts(Default::default(), connector)", true),
        ("use ureq::config::Config as Settings;", true),
        ("let agent: Agent = Config::default().into();", true),
        ("Agent::new_with_config(settings)", true),
        ("Agent::config_builder().build()", true),
        ("LazyLock::new(Agent::new_with_defaults)", true),
        ("request.with_default_agent().run()", true),
        ("let proxy = try_from_env();", true),
        ("let theirs = Proxy::new(address);", true),
        ("    .proxy(Some(theirs))", true),
        ("let agent = ureq::Agent::from(config);", true),
        ("use ureq::Config;", true),
        ("use ureq::Proxy;", true),
        ("use ureq::RequestExt;", true),
        ("use ureq as web;", true),
        ("extern crate ureq;", true),
        ("use ureq::http;", false),
        ("let ureqs = 2;", false),
        ("fn what_ureq_said_is_kept() {}", false),
        ("assert!(agent.config().proxy().is_none());", false),
        ("my_config_builder(settings)", false),
        ("self.new_with_defaults_kept()", false),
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

/// Whether `line` begins an agent or names a proxy, names the crate but
/// by a path into it, or names from ureq anything but a type at its
/// root, an error or `http`.
fn stray(line: &str) -> bool {
    BEGINNINGS.iter().any(|beginning| begins(line, beginning))
        || line
            .match_indices(CRATE)
            .any(|(at, _)| alone(line, at, CRATE) && !line[at..].starts_with(UREQ))
        || line
            .match_indices(UREQ)
            .any(|(at, _)| !named_safely(&line[at + UREQ.len()..]))
}

/// Whether `beginning` is in `line` as a name of its own, not run on
/// into a longer name as `ServerConfig` or `my_config_builder` are, and
/// not the getter that names no proxy.
fn begins(line: &str, beginning: &str) -> bool {
    line.match_indices(beginning)
        .any(|(at, _)| alone(line, at, beginning) && !line[at..].starts_with(GETTER))
}

/// Whether `word`, found at `at` in `line`, stands alone at each end that
/// is a letter, with no letter, digit or underscore run on there.
fn alone(line: &str, at: usize, word: &str) -> bool {
    let joins = |next: char| next.is_alphanumeric() || next == '_';
    let before = word.starts_with(joins) && line[..at].ends_with(joins);
    let after = word.ends_with(joins) && line[at + word.len()..].starts_with(joins);
    !before && !after
}

/// Whether `rest`, what follows `ureq::`, is a type at ureq's root, an
/// error or `http`. A group is never, as a line can't show it whole;
/// one under `http` is let be, as that module is the http crate's and
/// reaches no agent.
fn named_safely(rest: &str) -> bool {
    (rest.starts_with("http") && alone(rest, 0, "http"))
        || (rest.starts_with(|first: char| first.is_ascii_uppercase())
            && !UNSAFE.iter().any(|name| rest.starts_with(name)))
}
