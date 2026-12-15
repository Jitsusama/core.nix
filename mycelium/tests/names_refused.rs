//! What `mycelium cells` and `mycelium networks` say where the name
//! asked picks no one thing, each run as its own process against a
//! stand-in node, and the call each refusal names run after it against
//! the same stand-in, to read that it answers.
//!
//! The lead's rule of 11 December 2026: a refusal ends with the call
//! that works from where its asker stands. Council 000025 showed three
//! that named one that didn't: a list that folds past its first rows
//! (so the call says `--all`), a node asked at a socket named in place
//! of its realm's (so the call names that socket), and a name several
//! go by that is itself one of the several (so each word said is one
//! the same judge takes for one alone). So each is asked by the three
//! roads a read takes: the worker socket a session on a room is told,
//! the realm's own socket where its node serves it, and a node's
//! socket named with `--socket`, in a folder whose name a shell must
//! be handed quoted. And `mycelium attach`, typed with a name no cell
//! goes by, ends with the same call.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod called;

/// The realm's two sessions, each titled with the harbour and in both
/// its networks, so `harbour` could be either cell and `ships`, of
/// the title their team and their quest share, either network.
const HERE: &str = concat!(
    r#"{"key":"session:HERE01","id":"01a1d045-d581-7000-8000-00000000aaaa","address":"HERE01","#,
    r#""title":"Mend the harbour wall","state":"busy","machine":"skiff","#,
    r#""groups":["orchestration.harbor","quest.harbor"],"quest":"QEST-20261112-HARBOR","#,
    r#""presence":{"questInfo":{"short":"HARBOR","title":"Harbour Ships"}}}"#
);
const FAR: &str = concat!(
    r#"{"key":"session:FAR001","id":"02f9d045-d582-7000-8000-00000000bbbb","address":"FAR001","#,
    r#""title":"Paint the harbour gate","state":"busy","machine":"tern","#,
    r#""groups":["orchestration.harbor","quest.harbor"],"quest":"QEST-20261112-HARBOR","#,
    r#""presence":{"questInfo":{"short":"HARBOR","title":"Harbour Ships"}}}"#
);
const TEAM: &str = r#"{"key":"team:HARBOR","title":"Harbour Ships","within":null}"#;
const MACHINES: &str = r#"{"name":"skiff","state":"ready"},{"name":"tern","state":"ready"}"#;

/// What the stand-in answers `line`: asked as a worker socket for this
/// machine's cells, that its hold reads the realm; and by the daemon
/// interface, as a node's own socket and a worker's both speak it, its
/// hello, then the realm's team, sessions and machines, and no record
/// of any other kind.
fn answer(line: &str) -> String {
    if line == r#"{"Cells":{}}"# {
        return format!(
            r#"{{"Ok":{{"Cells":{{"realm":"work","sessions":[{HERE}],"machines":[],"whole":true}}}}}}"#
        );
    }
    let id = line
        .split(r#""id":"#)
        .nth(1)
        .and_then(|rest| rest.split([',', '}']).next())
        .unwrap_or("0");
    if line.contains(r#""ask":"hello""#) {
        return format!(
            r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#
        );
    }
    let records = [
        (r#""kind":"team""#, TEAM.to_owned()),
        (r#""kind":"session""#, format!("{HERE},{FAR}")),
        (r#""kind":"machine""#, MACHINES.to_owned()),
    ]
    .into_iter()
    .find_map(|(kind, records)| line.contains(kind).then_some(records))
    .unwrap_or_default();
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// A stand-in node answering at `path` for as long as the test runs,
/// each connection in turn.
fn stood(path: &Path) {
    let listener = UnixListener::bind(path).expect("the stand-in's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                if writeln!(writing, "{}", answer(&line)).is_err() {
                    break;
                }
            }
        }
    });
}

/// The road a read takes to the stand-in.
#[derive(Clone, Copy, Debug)]
enum Road {
    /// As a session on a worker: no node's socket stands, and it is told
    /// its node's worker socket and the realm it is held in.
    Told,
    /// As a person at a machine whose node serves the realm's own
    /// socket, naming none.
    Own,
    /// As a person who names a node's socket in place of the realm's.
    Named,
}

const ROADS: [Road; 3] = [Road::Told, Road::Own, Road::Named];

/// A folder for one test, short enough for a socket two folders down
/// (tests/joined.rs's `short_home` says why), the stand-in answering
/// in it, and its socket: for [`Road::Named`] in a folder whose name
/// holds a space and a quote.
fn harbour(road: Road) -> (tempfile::TempDir, PathBuf) {
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    let dir = tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no folder in {}: {error}", within.display()));
    let socket = match road {
        Road::Told => dir.path().join("worker.sock"),
        Road::Own => {
            let runtime = dir.path().join("mycelium");
            std::fs::create_dir(&runtime).expect("the node's folder in the runtime folder");
            runtime.join("work.sock")
        }
        Road::Named => {
            let quoted = dir.path().join("a quay's");
            std::fs::create_dir(&quoted).expect("a folder a shell must be handed quoted");
            quoted.join("node.sock")
        }
    };
    stood(&socket);
    (dir, socket)
}

/// `mycelium --realm work` and `words`, asking the stand-in at
/// `socket` by `road`, with nothing of the login this test runs in.
fn asking(dir: &Path, socket: &Path, road: Road, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(Stdio::null());
    match road {
        Road::Told => command
            .env("MYCELIUM_REALM", "work")
            .env("MYCELIUM_WORKER_SOCKET", socket),
        Road::Own => command
            .env_remove("MYCELIUM_REALM")
            .env_remove("MYCELIUM_WORKER_SOCKET"),
        Road::Named => command
            .arg("--socket")
            .arg(socket)
            .env_remove("MYCELIUM_REALM")
            .env_remove("MYCELIUM_WORKER_SOCKET"),
    };
    command.args(words);
    command
}

/// What `ran` printed, and what it said beside it.
fn read(ran: &Output) -> (String, String) {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (text(&ran.stdout), text(&ran.stderr))
}

/// The words that ask the stand-in again by `road`, as a refusal says
/// them: the realm, and the socket where one was named, in the quotes
/// a shell reads its folder's space and quote back by.
fn again(socket: &Path, road: Road) -> String {
    match road {
        Road::Told | Road::Own => "mycelium --realm work".to_owned(),
        Road::Named => {
            let quoted = socket.display().to_string().replace('\'', r"'\''");
            format!("mycelium --realm work --socket '{quoted}'")
        }
    }
}

#[test]
fn a_name_nothing_goes_by_names_the_call_that_lists_every_one_and_it_does() {
    for road in ROADS {
        let (dir, socket) = harbour(road);
        for (kind, one, listed) in [
            ("cells", "cell", ["HERE01", "FAR001"]),
            // A list drawn for a person says a network by the names
            // they type for it: an orchestration's title and a
            // project's short name.
            ("networks", "network", ["Harbour Ships", "harbor"]),
        ] {
            let mut asked = asking(dir.path(), &socket, road, &[kind, "NOPE"]);
            let ran = asked.output().expect("mycelium runs");
            let (printed, said) = read(&ran);
            assert_eq!(ran.status.code(), Some(1), "{road:?} {kind}: {said}");
            assert_eq!(
                said,
                format!(
                    "mycelium: no {one} is named NOPE; `{} {kind} --all` lists each {one} this \
                     command reads, by its name\n",
                    again(&socket, road)
                ),
                "{road:?} {kind}: what it says, whole"
            );
            assert!(
                printed.is_empty(),
                "{road:?} {kind} prints nothing: {printed}"
            );

            let ran = called::called(&said, &asked);
            let (printed, said) = read(&ran);
            assert!(
                ran.status.success() && listed.iter().all(|name| printed.contains(name)),
                "{road:?} {kind}: the call it names lists each by its name: {printed} {said}"
            );
        }
    }
}

#[test]
fn a_name_several_go_by_names_the_word_that_asks_for_each_and_each_does() {
    for road in ROADS {
        let (dir, socket) = harbour(road);
        for (kind, name, each) in [
            ("cells", "harbour", ["HERE01", "FAR001"]),
            (
                "networks",
                "ships",
                ["orchestration.harbor", "quest.harbor"],
            ),
        ] {
            let ran = asking(dir.path(), &socket, road, &[kind, name])
                .output()
                .expect("mycelium runs");
            let (_, said) = read(&ran);
            assert_eq!(ran.status.code(), Some(1), "{road:?} {kind}: {said}");
            let [one, other] = each;
            assert_eq!(
                said,
                format!(
                    "mycelium: {name} could be {one} or {other}; ask again by {one} or {other}, \
                     whole\n"
                ),
                "{road:?} {kind}: what it says, whole"
            );

            // It names no call in backticks: the ask is the one just
            // made, by the word it says. So that is what is run, as
            // it was asked and then for its lines, which say the one
            // it found by its whole name.
            for word in each {
                let ran = asking(dir.path(), &socket, road, &[kind, word])
                    .output()
                    .expect("mycelium runs");
                let (printed, said) = read(&ran);
                assert!(
                    ran.status.success() && !printed.is_empty() && said.is_empty(),
                    "{road:?} {kind}: asked again by {word}, it is answered: {printed} {said}"
                );
                let ran = asking(dir.path(), &socket, road, &[kind, word, "-o", "json"])
                    .output()
                    .expect("mycelium runs");
                let (printed, said) = read(&ran);
                assert!(
                    ran.status.success() && printed.contains(&format!(r#""name":"{word}""#)),
                    "{road:?} {kind}: asked again by {word}, it is the one found: {printed} {said}"
                );
            }
        }
    }
}

// KP0L6A, 11 December 2026: what his typed `mycelium attach NAME`
// says at his own machine for a name no cell goes by, whole. It is
// no hold's id and no cell's name, and the call it ends with lists
// the cells a name could have been.
#[test]
fn attach_typed_with_a_name_no_cell_goes_by_ends_with_the_call_that_lists_them() {
    let (dir, socket) = harbour(Road::Own);
    let mut asked = asking(dir.path(), &socket, Road::Own, &["attach", "NOPE"]);
    let ran = asked.output().expect("mycelium runs");
    let (printed, said) = read(&ran);
    assert_eq!(ran.status.code(), Some(1), "nothing is joined: {said}");
    assert_eq!(
        said,
        "mycelium: nothing is held as NOPE; `mycelium holds` lists what is, and no cell is \
         named NOPE; `mycelium --realm work cells --all` lists each cell this command reads, by \
         its name\n",
        "what it says, whole"
    );
    assert!(
        printed.is_empty(),
        "and it prints no words to run: {printed}"
    );

    let ran = called::called(&said, &asked);
    let (printed, said) = read(&ran);
    assert!(
        ran.status.success()
            && ["HERE01", "FAR001"]
                .iter()
                .all(|name| printed.contains(name)),
        "the call it ends with lists each cell by its name: {printed} {said}"
    );
}
