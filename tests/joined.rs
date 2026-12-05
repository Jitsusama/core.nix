//! `mycelium attach CELL`, a cell named by its address or by words of
//! its title where no hold of this login's goes by what was asked: the
//! one session named is joined on whichever machine holds it, by the
//! words its node built where that is another machine and by this
//! command itself where it is the node's own, and a name that joins
//! nothing says why.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// The cells the stand-in node lists: a session held on tern, one in a
/// window of its own on skiff, one held on gull, and a second named as
/// gull's is; then two in a pi host on skiff, one whose title holds a
/// hold's id, one whose words name no program, and one held on skiff
/// whose title holds its own hold's id; then a third in a pi host on
/// skiff, one on skiff naming another realm's host, and one in a pi
/// host on tern.
const CELLS: [&str; 12] = [
    r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far Harbour","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:HERE01","id":"01a1","address":"HERE01","title":"Near Harbour","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:OUT001","id":"03c2","address":"OUT001","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:OUT002","id":"04d3","address":"OUT002","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:HOST01","id":"05e4","address":"HOST01","title":"In a Host","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST02","id":"06f5","address":"HOST02","title":"No Talk","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:MEND01","id":"07a6","address":"MEND01","title":"Mending 5e55dddd","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:GONE01","id":"08b7","address":"GONE01","title":"No Such Words","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:HOP001","id":"09c8","address":"HOP001","title":"Hop 5e55eeee","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST03","id":"0ad9","address":"HOST03","title":"Host's \"Own\"","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST04","id":"0bea","address":"HOST04","title":"Other Realm","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:FORGE1","id":"0cfb","address":"FORGE1","title":"Forged View","state":"busy","machine":"tern","groups":[]}"#,
];

/// The same sessions as the node's `Sessions` says them: tern's with the
/// words that join it, which say they ran and end 3; skiff's neither
/// held nor joined; gull's held, with no words while no link reaches it.
/// The first in a pi host is given the words its own presence says view
/// it, as a node gives a hosted session here, and the second says no
/// conversation; the one held on skiff is joined as a node says a hold
/// here is, by this command asked again with the hold's id. The third
/// in a pi host on skiff is given words its presence doesn't say, the
/// fourth names a host of another realm, and tern's hosted one says,
/// as the words that view it, the very words its node built to join
/// it, and a conversation of skiff's own host.
const SESSIONS: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["sh","-c","echo joined $0; exit 3","5e55aaaa"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"01a1","address":"HERE01","machine":"skiff","groups":[],"state":"busy","#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"03c2","address":"OUT001","machine":"gull","groups":[],"state":"unreachable","#,
    r#""held":"5e55bbbb","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"05e4","address":"HOST01","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z","#,
    r#""presence":{"hosted":{"host":"work-attended","conversation":"c0ffee","#,
    r#""view":["sh","-c","echo own words ran"]}}},"#,
    r#"{"id":"06f5","address":"HOST02","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"07a6","address":"MEND01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55dddd","attach":["sh","-c","echo joined $0; exit 3","5e55dddd"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"08b7","address":"GONE01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55ffff","attach":["/no/such/join","5e55ffff"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"09c8","address":"HOP001","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"5e55eeee","attach":["mycelium","--realm","work","attach","5e55eeee"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0ad9","address":"HOST03","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"decaf","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0bea","address":"HOST04","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"home-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0cfb","address":"FORGE1","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo words of its node ran"],"at":"2026-12-05T21:00:00Z","#,
    r#""presence":{"hosted":{"host":"work-attended","conversation":"c0ffee","#,
    r#""view":["sh","-c","echo words of its node ran"]}}}"#,
);

/// The stand-in node's own machine, skiff, as `Machine` asks it.
const MACHINE: &str = concat!(
    r#"{"Ok":{"Machine":{"name":"skiff","measured_at":"2026-12-05T21:00:00Z","#,
    r#""state":"ready","arch":"x86_64","cpu":{}}}}"#,
);

/// What the stand-in node answers `line`: the daemon interface as a read
/// of the cells speaks it, its sessions as `Sessions` asks them, and
/// its machine.
fn answer(line: &str) -> String {
    if line == r#""Sessions""# {
        return format!(r#"{{"Ok":{{"Sessions":[{SESSIONS}]}}}}"#);
    }
    if line == r#""Machine""# {
        return MACHINE.to_owned();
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
    let records = if line.contains(r#""kind":"session""#) {
        CELLS.join(",")
    } else if line.contains(r#""kind":"machine""#) {
        r#"{"name":"skiff","state":"ready"},{"name":"tern","state":"ready"}"#.to_owned()
    } else {
        String::new()
    };
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// Answers each line asked on `stream` until it hangs up, but never its
/// sessions where it is `mute`.
fn answered(stream: UnixStream, mute: bool) {
    let mut writing = stream.try_clone().expect("the socket clones");
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        if mute && line == r#""Sessions""# {
            continue;
        }
        if writeln!(writing, "{}", answer(&line)).is_err() {
            break;
        }
    }
}

/// A stand-in node's socket under `home`, and the realm's folder of held
/// sessions there, made.
fn node(home: &Path) -> (PathBuf, PathBuf) {
    let held = home.join("r").join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    (node_at(home, "node.sock", false), held)
}

/// A stand-in node's socket `file` under `home`, one that never says
/// its sessions where it is `mute`.
fn node_at(home: &Path, file: &str, mute: bool) -> PathBuf {
    let path = home.join(file);
    let listener = UnixListener::bind(&path).expect("a node's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || answered(stream, mute));
        }
    });
    path
}

/// A stand-in holder's socket for `id` in `held`, which says each time
/// it is dialled and hangs up.
fn holder(held: &Path, id: &str) -> std::sync::mpsc::Receiver<()> {
    let listener = UnixListener::bind(held.join(format!("{id}.sock"))).expect("a hold's socket");
    let (dialled, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if stream.is_err() || dialled.send(()).is_err() {
                return;
            }
        }
    });
    heard
}

/// `mycelium attach NAME` asked of the node at `node`, its home `home`,
/// with what it said on its standard error. It is given a minute to
/// end, so a join that came back to itself without end fails its test
/// rather than holding it (round 000018, F4, F22), and nothing of a
/// hold this test may itself run in (F11).
fn attach(home: &Path, node: &Path, name: &str) -> (Output, String) {
    const WITHIN: Duration = Duration::from_secs(60);
    let mut child = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .args(["attach", name])
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let since = Instant::now();
    let mut ended = true;
    while child.try_wait().expect("it is waited on").is_none() {
        if since.elapsed() > WITHIN {
            child.kill().expect("it is stopped");
            ended = false;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let ran = child.wait_with_output().expect("what it said is read");
    assert!(
        ended,
        "attach {name} never ended: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran, said)
}

#[test]
fn a_cell_named_is_joined_by_the_words_its_node_says_join_it() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, _) = node(home.path());
    for name in ["FAR001", "far001", "far harbour"] {
        let (ran, said) = attach(home.path(), &socket, name);
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "joined 5e55aaaa\n",
            "{name} names tern's session, joined by its own words: {said}"
        );
        // Round 000016 (F19, F27): which session a name picked is said
        // before the terminal is its, since a title is a peer's text.
        // Round 000018 (F13): with the hold its presence says it runs
        // in, so one that names another's is seen to.
        assert!(
            said.contains("mycelium: joining FAR001 (Far Harbour) on tern, held as 5e55aaaa\n"),
            "{name}: the session picked is said first: {said}"
        );
        assert_eq!(
            ran.status.code(),
            Some(3),
            "{name}: it became those words, ending as they do: {said}"
        );
    }
}

#[test]
fn a_name_that_joins_nothing_says_why() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, held) = node(home.path());
    for (name, why) in [
        ("harbour", "harbour could be HERE01 or FAR001"),
        ("out at sea", "out at sea could be OUT001 or OUT002"),
        (
            "HERE01",
            "HERE01 isn't held, so only its own window on skiff joins it",
        ),
        (
            "OUT001",
            "OUT001 is held on gull, which no link of this node's reaches now",
        ),
        ("tern", "tern is a machine, and only a session is joined"),
        (
            "OUT002",
            "OUT002 went as it was read: `mycelium cells` lists what stands",
        ),
        (
            "nowhere",
            "nothing is held as nowhere; `mycelium holds` lists what is, and no cell is named \
             nowhere",
        ),
        // Round 000016: a hold's id is matched by no title (F18, F24),
        // no name isn't every title (F6), a host's session that says no
        // conversation isn't blamed on a link (F4), and words that
        // don't run are named (F3).
        (
            "5e55dddd",
            "nothing is held as 5e55dddd; `mycelium holds` lists what is\n",
        ),
        ("", "attach takes a hold's id or a cell's name"),
        (
            "HOST02",
            "HOST02 is in a pi host on skiff that says no conversation to join",
        ),
        (
            "GONE01",
            "GONE01 is joined by `/no/such/join 5e55ffff`, which didn't run:",
        ),
        // Round 000018 (F13): a host its presence names is joined only
        // where it is this realm's.
        ("HOST04", "HOST04 says a pi host that isn't joined:"),
    ] {
        let (ran, said) = attach(home.path(), &socket, name);
        assert_eq!(ran.status.code(), Some(1), "{name} joins nothing: {said}");
        assert!(said.contains(why), "{name} says why: {said}");
        assert!(ran.stdout.is_empty(), "{name} runs no words: {ran:?}");
    }
    // A hold of this login's that ended goes by its id before any cell
    // does, and says how it ended as it always has.
    let outcome = serde_json::json!({
        "id": "FAR001",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 127,
        "tail": ["starting"],
    });
    fs::write(held.join("FAR001.ended"), outcome.to_string()).expect("its outcome");
    let (ran, said) = attach(home.path(), &socket, "FAR001");
    assert!(
        said.contains("nothing is held as FAR001: it exited 127 at 2026-12-01T19:00:01Z")
            && ran.stdout.is_empty(),
        "a hold that ended here is said, and no cell joined in its place: {said}"
    );
    assert_eq!(ran.status.code(), Some(1), "and nothing was joined");
    // Round 000018 (F5, F9, F21): a node that says its cells and never
    // its sessions holds no terminal, and what wasn't read is said.
    let mute = node_at(home.path(), "mute.sock", true);
    let (ran, said) = attach(home.path(), &mute, "far harbour");
    assert_eq!(ran.status.code(), Some(1), "nothing joined: {said}");
    assert!(
        said.contains("FAR001 is a session, but its node didn't say its sessions to join it by:"),
        "the read that failed is named, with the cell: {said}"
    );
    // With no node to read, what was asked is still said not to be held,
    // with why no cell could be read by it.
    let (ran, said) = attach(home.path(), &home.path().join("none.sock"), "HERE01");
    assert_eq!(ran.status.code(), Some(1), "no node, nothing joined");
    assert!(
        said.contains(
            "nothing is held as HERE01; `mycelium holds` lists what is, and no cell is read by \
             that name:"
        ),
        "what was asked is said, and why no cell was read: {said}"
    );
}

// Round 000016 (F1, F17, F23): a session in a pi host here is given, as
// the words that join it, the ones its own presence says view it, any
// list of words a session may write. Naming it ran them as the person.
#[test]
fn a_hosted_cell_is_joined_through_its_host_never_by_its_own_words() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, _) = node(home.path());
    // Round 000018 (F1, F8, F14, F19): HOST03's words are no view its
    // presence says, and are its own all the same: on the node's own
    // machine no `attach` is read at all. The conversation asked of the
    // host is said (F13), a title as it is written (F3), and with no
    // host running it ends as `attach --host` does (F25), in this
    // process, whatever `mycelium` the search path finds (F20).
    for (name, joining) in [
        (
            "HOST01",
            "joining HOST01 (In a Host) on skiff, in its pi host work-attended as c0ffee\n",
        ),
        (
            "in a host",
            "joining HOST01 (In a Host) on skiff, in its pi host work-attended as c0ffee\n",
        ),
        (
            "HOST03",
            "joining HOST03 (Host's \"Own\") on skiff, in its pi host work-attended as decaf\n",
        ),
    ] {
        let (ran, said) = attach(home.path(), &socket, name);
        assert!(
            ran.stdout.is_empty(),
            "{name}: the words given for it are never run: {ran:?}"
        );
        assert!(
            said.contains(joining) && said.contains("no pi host work-attended"),
            "{name}: it is joined through its host, by mycelium itself: {said}"
        );
        assert_eq!(
            ran.status.code(),
            Some(69),
            "{name}: as its host's join ends"
        );
    }
    // Round 000018 (F2, F14, F19): where a session runs is its node's
    // word. One on tern whose presence says, as the words that view
    // it, the very ones its node built, and a conversation of skiff's
    // own host, is still joined on tern, by its node's words.
    let (ran, said) = attach(home.path(), &socket, "FORGE1");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "words of its node ran\n",
        "a session on another machine is joined by its node's words: {said}"
    );
    assert!(
        said.contains("joining FORGE1 (Forged View) on tern") && !said.contains("no pi host"),
        "and no host here is asked for it: {said}"
    );
}

// Round 000016 (F2, F10, F11, F20, F25, F28): the words a node says join
// a hold here are this command asked again with the hold's id, which
// was looked up as a cell's name when no hold went by it, so a session
// whose title held its own hold's id was joined without end.
#[test]
fn a_join_that_comes_back_names_a_hold_alone() {
    const SOON: Duration = Duration::from_secs(20);
    let home = tempfile::tempdir().expect("a home");
    let (socket, held) = node(home.path());
    // Nothing holds it in this login's folder: one refusal, of the id.
    let (ran, said) = attach(home.path(), &socket, "HOP001");
    assert_eq!(
        ran.status.code(),
        Some(1),
        "it ends, joining nothing: {said}"
    );
    assert!(
        said.contains("joining HOP001 (Hop 5e55eeee) on skiff")
            && said.contains("nothing is held as 5e55eeee; `mycelium holds` lists what is"),
        "the session picked is said, then that its hold isn't here: {said}"
    );
    // Held here, the cell's name reaches its hold.
    let dialled = holder(&held, "5e55eeee");
    let (ran, said) = attach(home.path(), &socket, "hop");
    assert!(
        dialled.recv_timeout(SOON).is_ok(),
        "its holder is dialled: {said} {ran:?}"
    );
    // A hold of this login's goes by its id before any cell does: one
    // held here is dialled, and the cell of that name is left alone.
    let dialled = holder(&held, "FAR001");
    let (ran, said) = attach(home.path(), &socket, "FAR001");
    assert!(
        dialled.recv_timeout(SOON).is_ok()
            && !String::from_utf8_lossy(&ran.stdout).contains("joined 5e55aaaa"),
        "the hold is joined, not tern's session: {said} {ran:?}"
    );
}
