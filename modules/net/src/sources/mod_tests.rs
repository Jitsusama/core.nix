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

/// Where that release comes from: crates.io, not a path or a fork.
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// That release's checksum, as crates.io gives it.
const SUM: &str = "3ac5cecf619ca81f66a96482db09687c9f7465af65f4300a8c30cca05bd5a59d";

/// What that release takes with net's features, so a feature that brings
/// a dependency, and with it names of its own, is seen.
const TAKES: [&str; 5] = [
    "base64",
    "log",
    "percent-encoding",
    "ureq-proto",
    "utf8-zero",
];

/// HTTP clients beside ureq, which may take a proxy of their own and
/// which the scan knows nothing of.
const CLIENTS: [&str; 8] = [
    "attohttpc",
    "curl",
    "curl-sys",
    "hyper",
    "isahc",
    "minreq",
    "reqwest",
    "surf",
];

/// What a path into ureq begins with.
const UREQ: &str = "ureq::";

/// The name a module's file is set by, whose string may be only a `.rs`
/// file beside the one naming it, which the scan reads too.
const PATH: &str = "path";

/// The macro that reads Rust from a file of any name.
const INCLUDE: &str = "include";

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
        "these begin an agent, name a proxy, bring in Rust from a file the scan doesn't read, \
         or name ureq otherwise than each by its own path to a type at its root, an error or \
         http, never in a group at its root: begin each agent at sources::unproxied and turn \
         it with .into(), name each of ureq's types by its own path from the root, bring one \
         ureq keeps only in a module in through sources/mod.rs and OWN, and keep Rust in .rs \
         files beside the ones naming them, by no include!; where the line isn't ureq's, spell \
         it so it holds none of BEGINNINGS, the word ureq only in a comment on a line of its \
         own, and no string set to a name path but a .rs file's"
    );
}

#[test]
fn net_takes_ureq_in_its_manifest_by_name_whole_and_unfeatured() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest)
        .unwrap_or_else(|error| panic!("{} can't be read: {error}", manifest.display()));
    assert_eq!(
        unlike(&text),
        Vec::<&str>::new(),
        "net's manifest breaks the holds these name, in {:#?}",
        text.lines()
            .filter(|line| {
                line.contains(CRATE)
                    || line.contains('\\')
                    || line.contains("'''")
                    || line.contains("\"\"\"")
            })
            .collect::<Vec<_>>()
    );
}

/// The one line net's manifest may take ureq on, but for its version.
const LINE: &str = "ureq = { version = \"3\", default-features = false }";

#[test]
fn the_manifest_test_refuses_each_way_to_feature_ureq() {
    for text in [
        LINE.replace(" }", ", features = [\"socks-proxy\"] }"),
        LINE.replace(", default-features = false", ""),
        LINE.replace(
            ", default-features = false",
            ", features = [\"socks-proxy\"]",
        ),
        LINE.replace("false", "true"),
        LINE.replace("default-features", "default_features"),
        LINE.replace(" }", ",\n  features = [\"_test\"] }"),
        LINE.replace(" }", ", x = [ # }\n], features = [\"socks-proxy\"] }"),
        LINE.replace(" }", ", # }\nfeatures = [\"socks-proxy\"] }"),
        LINE.replace("version = \"3\"", "workspace = true"),
        LINE.replace(
            ", default-features = false }",
            " } # default-features = false }",
        ),
        LINE.replace(
            "\"3\"",
            "\"3\", features = [\"socks-proxy\"], version = \"3\"",
        ),
        format!("{LINE} # the modem's pages"),
        LINE.replace('"', "'")
            .replace("'3'", "'3', features = ['socks-proxy']"),
    ] {
        assert_eq!(
            unlike(&text),
            [FEATURED],
            "this manifest was read wrongly:\n{text}"
        );
    }
}

#[test]
fn the_manifest_test_refuses_each_other_manifest_it_should_and_nothing_else() {
    let line = LINE;
    for (text, broken) in [
        (line.to_owned(), vec![]),
        (format!("  {line}"), vec![]),
        (format!("# the modem's pages\n{line}"), vec![]),
        (format!("# as C:\\ never does\n{line}"), vec![ESCAPED]),
        (format!("# ureq answers each box\n{line}"), vec![RENAMED]),
        (
            format!(
                "target = {{ 'cfg(all())' = {{ x = \"\"\"\n#\"\"\", dependencies = {{ ureq = \
                 {{ version = \"3\", features = [\"socks-proxy\"] }} }} }} }}\n{line}"
            ),
            vec![RENAMED, STRUNG],
        ),
        (
            "[target.'cfg(all())']\ndependencies = { plist = { version = '1', note = '''\n\
             ureq = { version = \"''' }, ureq = { version = '3', features = ['socks-proxy'], \
             note = '''\", default-features = false }\n''' } }"
                .to_owned(),
            vec![STRUNG],
        ),
        (line.replace("\"3\"", "\"3.6\""), vec![]),
        (
            line.replace("ureq = {", "web = { package = \"ureq\","),
            vec![RENAMED],
        ),
        (
            line.replace("version", "package = \"other\", version"),
            vec![RENAMED],
        ),
        (
            "[dependencies.ureq]\nversion = \"3\"".to_owned(),
            vec![RENAMED],
        ),
        (format!("{line}\n{line}"), vec![RENAMED]),
        (
            format!("{line}\n[features]\nsocks = [\"ureq/socks-proxy\"]"),
            vec![RENAMED],
        ),
        (
            line.replace("ureq = {", "web = { package = \"\\u0075req\","),
            vec![RENAMED, ESCAPED],
        ),
        (String::new(), vec![RENAMED]),
    ] {
        assert_eq!(
            unlike(&text),
            broken,
            "this manifest was read wrongly:\n{text}"
        );
    }
}

/// A manifest taking ureq otherwise than once, by its own name.
const RENAMED: &str = "net's manifest should name ureq on one line alone, comments included, \
                       keyed by its own name and renamed by no package, as the scan knows it \
                       by that word alone";

/// A manifest taking ureq otherwise than on LINE.
const FEATURED: &str = "net's manifest should take ureq on LINE, its version alone changed and \
                        nothing after it, as a feature such as socks-proxy brings no \
                        dependency the lock test would see, and LINE's shape alone shows \
                        none is turned on however the table is spelled";

/// A manifest with an escape.
const ESCAPED: &str = "net's manifest holds an escape, comments included, which could spell \
                       ureq's name past this test";

/// A manifest with a multi-line string.
const STRUNG: &str = "net's manifest holds a multi-line string, in which a line this test \
                      reads as one thing cargo reads as another";

/// The holds a manifest's `text` breaks, each by its message: it names
/// ureq once, by that name, on LINE but for its version, and holds no
/// escape and no multi-line string, so each line is what it looks.
/// Comments are read too, as a line led by `#` may close a string.
fn unlike(text: &str) -> Vec<&'static str> {
    let (head, tail) = LINE.split_once("\"3\"").expect("LINE quotes its version");
    let mut broken = Vec::new();
    match naming(text).as_slice() {
        [line] if line.starts_with("ureq = ") && !line.contains("package") => {
            let version = line.strip_prefix(head).and_then(|rest| {
                rest.strip_prefix('"')?
                    .strip_suffix(tail)?
                    .strip_suffix('"')
            });
            if version.is_none_or(|found| found.contains('"')) {
                broken.push(FEATURED);
            }
        }
        _ => broken.push(RENAMED),
    }
    if text.contains('\\') {
        broken.push(ESCAPED);
    }
    if text.contains("'''") || text.contains("\"\"\"") {
        broken.push(STRUNG);
    }
    broken
}

/// The lines of a manifest's `text` that name ureq, trimmed.
fn naming(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.contains(CRATE))
        .collect()
}

#[test]
fn net_alone_takes_ureq_as_read_and_no_other_client() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
    let text = std::fs::read_to_string(&lock)
        .unwrap_or_else(|error| panic!("{} can't be read: {error}", lock.display()));
    let packages = packages(&text);
    let read: Vec<&Package> = packages
        .iter()
        .filter(|package| {
            [CRATE, "net", ""].contains(&package.name)
                || package.version.is_empty()
                || package.takes.contains(&CRATE)
                || CLIENTS.contains(&package.name)
        })
        .collect();
    assert_eq!(
        breaks(&text),
        Vec::<&str>::new(),
        "net's lock breaks the holds these name, read as {read:#?}"
    );
}

#[test]
fn the_lock_test_refuses_each_lock_it_should_and_nothing_else() {
    let crates_io = format!("source = \"{REGISTRY}\"\nchecksum = \"{SUM}\"\n");
    let read = ureq_block(READ, &crates_io, "");
    let kit = "dependencies = [\n \"ureq 2.12.1\",\n]\n";
    let older = ureq_block("2.12.1", &crates_io, "");
    let client = "[[package]]\nname = \"curl-sys\"\nversion = \"0.4.80\"\n";
    let elsewhere = crates_io.replace(REGISTRY, "registry+https://example.invalid/index");
    let forged = crates_io.replace(SUM, &"0".repeat(64));
    let flat = format!(
        "[[package]]\nname = \"net\"\nversion = \"0.1.0\"\n\
         dependencies = [\"ureq\"]\n\n{read}"
    );
    let left_pad = format!("{read}[[package]]\nname = \"left-pad\"\nversion = \"8.0.0\"\n");
    for (text, broken) in [
        (lock("", &read), vec![]),
        (lock(kit, &format!("{read}{older}")), vec![TAKEN, MOVED]),
        (
            lock("dependencies = [\n \"ureq\",\n]\n", &read),
            vec![TAKEN],
        ),
        (lock("", &ureq_block(READ, "", "")), vec![MOVED]),
        (lock("", &ureq_block(READ, &elsewhere, "")), vec![MOVED]),
        (lock("", &ureq_block(READ, &forged, "")), vec![MOVED]),
        (flat, vec![UNREAD, TAKEN]),
        (lock("", &left_pad), vec![]),
        (
            lock("", &left_pad.replace("name = \"l", "name=\"l")),
            vec![UNREAD],
        ),
        (
            lock("", &left_pad.replace("version = \"8", "version=\"8")),
            vec![UNREAD],
        ),
        (lock("", &ureq_block("3.5.3", &crates_io, "")), vec![MOVED]),
        (
            lock("", &ureq_block(READ, &crates_io, " \"rustls\",\n")),
            vec![MOVED],
        ),
        (lock("", &format!("{read}{client}")), vec![CLIENT]),
        (String::new(), vec![UNREAD, TAKEN, MOVED]),
    ] {
        assert_eq!(breaks(&text), broken, "this lock was read wrongly:\n{text}");
    }
}

/// A lock of net taking terminal-kit and ureq, terminal-kit taking what
/// `kit` says, and the `ureqs` blocks.
fn lock(kit: &str, ureqs: &str) -> String {
    format!(
        "version = 4\n\n[[package]]\nname = \"net\"\nversion = \"0.1.0\"\ndependencies = [\n \
         \"terminal-kit\",\n \"ureq {READ}\",\n]\n\n[[package]]\nname = \"terminal-kit\"\n\
         version = \"0.1.0\"\n{kit}\n{ureqs}"
    )
}

/// A lock's block for ureq at `version`, from where `from` says, taking
/// TAKES and what `more` adds.
fn ureq_block(version: &str, from: &str, more: &str) -> String {
    format!(
        "[[package]]\nname = \"ureq\"\nversion = \"{version}\"\n{from}dependencies = [\n \
         \"base64\",\n \"log\",\n \"percent-encoding\",\n \"ureq-proto\",\n \"utf8-zero\",\n\
         {more}]\n\n"
    )
}

/// A lock read as holding no net that takes anything, or a package
/// with no name or version.
const UNREAD: &str = "net's lock was read as holding no net taking anything, or a package with \
                      no name or version, which cargo writes neither of: if its layout moved, \
                      mend packages";

/// A crate beside net taking ureq, or none.
const TAKEN: &str = "only net may take ureq, as a crate beside it could build an agent the \
                     scan never reads: the packages read, printed with this, say which does, \
                     or that none was read as taking it";

/// A ureq other than the one read.
const MOVED: &str = "ureq is not READ's release from crates.io with SUM and TAKES: where \
                     that's meant, read its constructors and root names against BEGINNINGS \
                     and UNSAFE, then move READ, SUM and TAKES; where its source or features \
                     moved, put net's manifest line back; where its release moved, cargo \
                     update -p ureq --precise with READ's value puts it back";

/// An HTTP client the list names.
const CLIENT: &str = "net's lock holds an HTTP client CLIENTS names, which the scan knows \
                      nothing of: the packages read, printed with this, name it; take it out, \
                      or prove its agents take no proxy and say so here";

/// The holds a Cargo lock's `text` breaks, each by its message: net
/// alone takes ureq, ureq is the one read, and no client listed is in it.
fn breaks(text: &str) -> Vec<&'static str> {
    let packages = packages(text);
    let mut broken = Vec::new();
    let unread = |package: &Package| package.name.is_empty() || package.version.is_empty();
    if !packages
        .iter()
        .any(|package| package.name == "net" && !package.takes.is_empty())
        || packages.iter().any(unread)
    {
        broken.push(UNREAD);
    }
    let takers: Vec<&str> = packages
        .iter()
        .filter(|package| package.takes.contains(&CRATE))
        .map(|package| package.name)
        .collect();
    if takers != ["net"] {
        broken.push(TAKEN);
    }
    let ureqs: Vec<&Package> = packages
        .iter()
        .filter(|package| package.name == CRATE)
        .collect();
    let as_read = |ureq: &Package| {
        ureq.version == READ
            && ureq.source == REGISTRY
            && ureq.checksum == SUM
            && ureq.takes == TAKES
    };
    if !matches!(ureqs.as_slice(), [ureq] if as_read(ureq)) {
        broken.push(MOVED);
    }
    if packages
        .iter()
        .any(|package| CLIENTS.contains(&package.name))
    {
        broken.push(CLIENT);
    }
    broken
}

/// One package of a Cargo lock.
#[derive(Debug)]
struct Package<'lock> {
    name: &'lock str,
    version: &'lock str,
    source: &'lock str,
    checksum: &'lock str,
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
            source: value(block, "source"),
            checksum: value(block, "checksum"),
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
        ("include!(\"modem.inc\");", true),
        ("include! { \"modem.inc\" }", true),
        ("#[path = \"modem.inc\"] mod modem;", true),
        ("#[path = \"../outside.rs\"] mod outside;", true),
        ("#[cfg_attr(unix, path = \"modem.inc\")] mod modem;", true),
        ("#[path=\"modem.inc\"] mod modem;", true),
        ("#[cfg_attr(all(), path = r\"modem.inc\")] mod modem;", true),
        ("#[cfg_attr(unix, path=\"modem.inc\")] mod modem;", true),
        ("#[path = \"..\\x2f..\\x2fsrc\\x2flib.rs\"] mod web;", true),
        ("use std::include as bring;", true),
        ("include !(\"modem.inc\");", true),
        ("let path = \"/pairings\";", true),
        ("let path = dir.join(\"net\");", false),
        ("if path == \"/logon.cgi\" {", false),
        (
            "const BLESS: &str = \"cargo test -- --include-ignored\";",
            false,
        ),
        ("#[path = \"open_tests.rs\"]", false),
        ("const APPS: &str = include_str!(\"apps.txt\");", false),
        ("use ureq::http;", false),
        ("use ureq::http::{Request, Response};", false),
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

/// Whether `line` begins an agent or names a proxy, reads Rust from a
/// file the scan doesn't, names the crate but by a path into it, or
/// names from ureq anything but a type at its root, an error or `http`.
fn stray(line: &str) -> bool {
    BEGINNINGS.iter().any(|beginning| begins(line, beginning))
        || brings_in(line)
        || line
            .match_indices(CRATE)
            .any(|(at, _)| alone(line, at, CRATE) && !line[at..].starts_with(UREQ))
        || line
            .match_indices(UREQ)
            .any(|(at, _)| !named_safely(&line[at + UREQ.len()..]))
}

/// Whether `line` reads Rust from a file the scan doesn't: by include!,
/// however named or bracketed, or by a path set to a string but a bare
/// `.rs` file's name.
fn brings_in(line: &str) -> bool {
    let used = line.trim_start().starts_with("use ");
    let included = line.match_indices(INCLUDE).any(|(at, _)| {
        let after = line[at + INCLUDE.len()..].trim_start();
        alone(line, at, INCLUDE) && (used || after.starts_with('!'))
    });
    let pathed = line.match_indices(PATH).any(|(at, _)| {
        let after = line[at + PATH.len()..].trim_start();
        alone(line, at, PATH)
            && after
                .strip_prefix('=')
                .is_some_and(|value| outside(value.trim_start()))
    });
    included || pathed
}

/// Whether `value`, what a path is set to, is a string naming a file but
/// a bare `.rs` one beside the file naming it.
fn outside(value: &str) -> bool {
    let Some(quoted) = value.strip_prefix('"') else {
        return value
            .strip_prefix('r')
            .is_some_and(|raw| raw.trim_start_matches('#').starts_with('"'));
    };
    let file = quoted.split_once('"').map_or(quoted, |(named, _)| named);
    file.contains(['/', '\\'])
        || Path::new(file)
            .extension()
            .is_none_or(|extension| extension != "rs")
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
