//! `mycelium attach CELL`, a cell named by its address or by words of
//! its title where no hold of this login's goes by what was asked: the
//! one session named is joined on whichever machine holds it, by the
//! words its node built where that is another machine and by this
//! command itself where it is the node's own, and a name that joins
//! nothing says why. Several words are one name, and bare `attach`
//! joins the cell that has needed its person longest.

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
/// host on tern; then one on skiff whose presence says a hold that is
/// no hold's id, one in a pi host on gull, and two whose addresses
/// differ only in case; then three on tern, a machine a link reaches:
/// two whose presences say holds that are no hold's id, and one held
/// as an id of no eight digits of hex; then four more in a pi host on
/// tern, two whose presences name what is no host of the realm and a
/// conversation that is no id, twice. Three wait on their person: skiff's own
/// window the longest, then the one whose title holds a hold's id,
/// then tern's.
const CELLS: [&str; 23] = [
    r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far Harbour","state":"busy","machine":"tern","groups":[],"wants":{"kind":"question","since":"2026-12-05T20:30:00Z","said":"which way?"}}"#,
    r#"{"key":"session:HERE01","id":"01a1","address":"HERE01","title":"Near Harbour","state":"busy","machine":"skiff","groups":[],"wants":{"kind":"question","since":"2026-12-05T20:00:00Z","said":"which berth?"}}"#,
    r#"{"key":"session:OUT001","id":"03c2","address":"OUT001","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:OUT002","id":"04d3","address":"OUT002","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:HOST01","id":"05e4","address":"HOST01","title":"In a Host","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST02","id":"06f5","address":"HOST02","title":"No Talk","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:MEND01","id":"07a6","address":"MEND01","title":"Mending 5e55dddd","state":"busy","machine":"tern","groups":[],"wants":{"kind":"approval","since":"2026-12-05T20:10:00Z","said":"may I?"}}"#,
    r#"{"key":"session:GONE01","id":"08b7","address":"GONE01","title":"No Such Words","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:HOP001","id":"09c8","address":"HOP001","title":"Hop 5e55eeee","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST03","id":"0ad9","address":"HOST03","title":"Host's \"Own\"","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST04","id":"0bea","address":"HOST04","title":"Other Realm","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:FORGE1","id":"0cfb","address":"FORGE1","title":"Forged View","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:SLIP01","id":"0d0c","address":"SLIP01","title":"Slipped Mooring","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST05","id":"0e1d","address":"HOST05","title":"Beyond Reach","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:TWIN01","id":"0f2e","address":"TWIN01","title":"Elder Twin","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:twin01","id":"0a3f","address":"twin01","title":"Younger Twin","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:ODD001","id":"0b4a","address":"ODD001","title":"Odd Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD002","id":"0c5b","address":"ODD002","title":"Odder Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD003","id":"0d6c","address":"ODD003","title":"Long Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD004","id":"0e7d","address":"ODD004","title":"Odd Host","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD005","id":"0f8e","address":"ODD005","title":"Odd Talk","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD006","id":"0a9f","address":"ODD006","title":"Odd Host Unsaid","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD007","id":"0bb0","address":"ODD007","title":"Odd Talk Unsaid","state":"busy","machine":"tern","groups":[]}"#,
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
/// it, and a conversation of skiff's own host. Round 000020 (F2, F7):
/// the two on skiff that nothing joins are given words too, which are
/// never run. The one whose hold is no hold's id names a socket beside
/// the held folder; gull's hosted one has no words while no link
/// reaches it; and of the twins tern's is held and skiff's is not.
/// Of the three after them, on tern, two are held as a word that reads as
/// an option and as the word for an asker's own hold: for the first
/// its node says no words though its link reaches tern, and for the
/// second it says words, as a node from before 8 December 2026 built
/// them for any hold. The third is held as an id that is no eight
/// digits of hex, with the words its node says join it. The last four
/// are in a pi host on tern: the first names, as its host, a word
/// that reads as an option, with words as a node from before 9
/// December 2026 built them for any host; the second names a
/// conversation that reads as one, with words built so too; and the
/// last two name the same with no words, as a node says them now.
const SESSIONS: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["sh","-c","echo joined $0; exit 3","5e55aaaa"],"#,
    r#""wants":{"kind":"question","since":"2026-12-05T20:30:00Z","said":"which way?"},"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"01a1","address":"HERE01","machine":"skiff","groups":[],"state":"busy","#,
    r#""attach":["sh","-c","echo own words ran"],"#,
    r#""wants":{"kind":"question","since":"2026-12-05T20:00:00Z","said":"which berth?"},"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"03c2","address":"OUT001","machine":"gull","groups":[],"state":"unreachable","#,
    r#""held":"5e55bbbb","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"05e4","address":"HOST01","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z","#,
    r#""presence":{"hosted":{"host":"work-attended","conversation":"c0ffee","#,
    r#""view":["sh","-c","echo own words ran"]}}},"#,
    r#"{"id":"06f5","address":"HOST02","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","attach":["sh","-c","echo own words ran"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"07a6","address":"MEND01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55dddd","attach":["sh","-c","echo joined $0; exit 3","5e55dddd"],"#,
    r#""wants":{"kind":"approval","since":"2026-12-05T20:10:00Z","said":"may I?"},"#,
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
    r#""view":["sh","-c","echo words of its node ran"]}}},"#,
    r#"{"id":"0d0c","address":"SLIP01","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"../5e55aaaa","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0e1d","address":"HOST05","machine":"gull","groups":[],"state":"unreachable","#,
    r#""host":"work-attended","conversation":"c0ffee","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0f2e","address":"TWIN01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55cccc","attach":["sh","-c","echo joined $0; exit 3","5e55cccc"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0a3f","address":"twin01","machine":"skiff","groups":[],"state":"busy","#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0b4a","address":"ODD001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"--host=x","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0c5b","address":"ODD002","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"self","attach":["sh","-c","echo words for no id ran"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0d6c","address":"ODD003","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"trial1","attach":["sh","-c","echo joined $0; exit 3","trial1"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0e7d","address":"ODD004","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"--through-here","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo words for no host ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0f8e","address":"ODD005","machine":"tern","groups":[],"host":"work-attended","#,
    r#""state":"busy","conversation":"--help","attach":["id"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0a9f","address":"ODD006","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"--through-here","conversation":"c0ffee","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0bb0","address":"ODD007","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"--help","at":"2026-12-05T21:00:00Z"}"#,
);

/// The stand-in node's own machine, skiff, as `Machine` asks it.
const MACHINE: &str = concat!(
    r#"{"Ok":{"Machine":{"name":"skiff","measured_at":"2026-12-05T21:00:00Z","#,
    r#""state":"ready","arch":"x86_64","cpu":{}}}}"#,
);

/// How a stand-in node answers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stand {
    /// Everything asked of it.
    Whole,
    /// Never its sessions.
    Mute,
    /// Never its machine.
    Nowhere,
    /// Its machine as something that is no machine.
    Astray,
    /// Its cells with none that waits on its person.
    Calm,
}

/// What the stand-in node answers `line` as it `stands`: the daemon
/// interface as a read of the cells speaks it, its sessions as
/// `Sessions` asks them, and its machine.
fn answer(line: &str, stands: Stand) -> String {
    if line == r#""Sessions""# {
        return format!(r#"{{"Ok":{{"Sessions":[{SESSIONS}]}}}}"#);
    }
    if line == r#""Machine""# {
        return if stands == Stand::Astray {
            r#"{"Ok":{"Sessions":[]}}"#.to_owned()
        } else {
            MACHINE.to_owned()
        };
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
        let waits = |cell: &&str| cell.contains(r#""wants""#);
        let cells = CELLS
            .iter()
            .filter(|cell| stands != Stand::Calm || !waits(cell));
        cells.copied().collect::<Vec<_>>().join(",")
    } else if line.contains(r#""kind":"machine""#) {
        r#"{"name":"skiff","state":"ready"},{"name":"tern","state":"ready"}"#.to_owned()
    } else {
        String::new()
    };
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// Answers each line asked on `stream` until it hangs up, as it
/// `stands`: never what it is mute of.
fn answered(stream: UnixStream, stands: Stand) {
    let mut writing = stream.try_clone().expect("the socket clones");
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let unsaid = match stands {
            Stand::Mute => r#""Sessions""#,
            Stand::Nowhere => r#""Machine""#,
            Stand::Whole | Stand::Astray | Stand::Calm => "",
        };
        if line == unsaid {
            continue;
        }
        if writeln!(writing, "{}", answer(&line, stands)).is_err() {
            break;
        }
    }
}

/// A temporary home short enough for the sockets kept under it, as
/// tests/gone.rs makes one: a hold's socket lies some 46 bytes below
/// its home and a socket's path holds a hundred or so, so under a
/// temporary folder longer than this one is made in `/tmp` instead
/// (FCF1K1 de3f7cfd: a gate whose own was 46 bytes long, with a
/// shell's below it, could bind none).
fn short_home() -> tempfile::TempDir {
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

/// A stand-in node's socket under `home`, and the realm's folder of held
/// sessions there, made; and, first on the search path `attach` is
/// given, a `mycelium` that is not this one and says so (round 000020,
/// F8), so a join that ran what the path finds shows.
fn node(home: &Path) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt as _;
    let held = home.join("r").join("mycelium").join("work.held");
    for folder in [held.clone(), home.join("bin")] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)
            .expect("a folder under its home");
    }
    let decoy = home.join("bin").join("mycelium");
    fs::write(&decoy, "#!/bin/sh\necho the search path ran\n").expect("a decoy");
    fs::set_permissions(&decoy, fs::Permissions::from_mode(0o755)).expect("it may run");
    (node_at(home, "node.sock", Stand::Whole), held)
}

/// A stand-in node's socket `file` under `home`, answering as it
/// `stands`.
fn node_at(home: &Path, file: &str, stands: Stand) -> PathBuf {
    let path = home.join(file);
    let listener = UnixListener::bind(&path).expect("a node's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || answered(stream, stands));
        }
    });
    path
}

/// A stand-in pi host's socket for `key` under `home`, which says the
/// first line each join opens with and hangs up.
fn host(home: &Path, key: &str) -> std::sync::mpsc::Receiver<String> {
    let folder = home.join("r").join("pi-host");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the hosts' folder");
    let listener = UnixListener::bind(folder.join(format!("{key}.sock"))).expect("a host's socket");
    let (asked, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut opening = String::new();
            let _ = BufReader::new(stream).read_line(&mut opening);
            if asked.send(opening).is_err() {
                return;
            }
        }
    });
    heard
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
    attach_by(home, node, &[name])
}

/// `mycelium attach` with `words` after it, as [`attach`] asks one.
fn attach_by(home: &Path, node: &Path, words: &[&str]) -> (Output, String) {
    const WITHIN: Duration = Duration::from_secs(60);
    let name = words.join(" ");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(home.join("bin")).chain(std::env::split_paths(&path)))
            .expect("a search path");
    let mut child = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .arg("attach")
        .args(words)
        .env("PATH", path)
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
    let home = short_home();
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
    let home = short_home();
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
        // Round 000018 (F12, F24): and the refusal says no cell was
        // looked for, so a title that holds the id isn't wondered at.
        (
            "5e55dddd",
            "nothing is held as 5e55dddd; `mycelium holds` lists what is; a word shaped as a \
             hold's id names a hold alone, so no cell was looked for\n",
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
        // Round 000020 (F4): the hosted half of a machine out of reach.
        (
            "HOST05",
            "HOST05 is in a pi host on gull, which no link of this node's reaches now",
        ),
        // Round 000020 (F10): an address that is another's but for its
        // case takes no join from it, whichever of the two is typed.
        ("twin01", "twin01 could be TWIN01 or twin01"),
        ("TWIN01", "TWIN01 could be TWIN01 or twin01"),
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
    // Round 000020 (F12): a wait that ran out is said as one.
    let mute = node_at(home.path(), "mute.sock", Stand::Mute);
    let (ran, said) = attach(home.path(), &mute, "far harbour");
    assert_eq!(ran.status.code(), Some(1), "nothing joined: {said}");
    assert!(
        said.contains(
            "FAR001 is a session, but its node didn't say its sessions to join it by: it \
             didn't answer within 4s\n"
        ),
        "the read that failed is named, with the cell: {said}"
    );
    // Round 000020 (F4, F6, F9): which machine is the node's own is
    // what keeps a session's own words from being run, so a node that
    // never says it, or says something else, joins nothing.
    for (file, stands, why) in [
        ("nowhere.sock", Stand::Nowhere, "it didn't answer within 4s"),
        ("astray.sock", Stand::Astray, "it answered something else"),
    ] {
        let node = node_at(home.path(), file, stands);
        let (ran, said) = attach(home.path(), &node, "HOST01");
        assert_eq!(ran.status.code(), Some(1), "{file}: nothing joined: {said}");
        assert!(
            said.contains(&format!(
                "HOST01 is a session, but its node didn't say its machine to join it by: {why}\n"
            )) && ran.stdout.is_empty(),
            "{file}: the read that failed is named, and no words run: {said} {ran:?}"
        );
    }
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
    let home = short_home();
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
    // Round 000020 (F5): and the conversation said is the one its host
    // is asked for.
    let asked = host(home.path(), "work-attended");
    let (ran, said) = attach(home.path(), &socket, "HOST03");
    let opening = asked.recv_timeout(Duration::from_secs(20));
    assert!(
        opening
            .as_ref()
            .is_ok_and(|opening| opening.contains(r#""op":"attach""#)
                && opening.contains(r#""sessionId":"decaf""#)),
        "its host is asked for the conversation said: {opening:?} {said}"
    );
    // What its join shows is the terminal put back as its host hangs
    // up, so only what the words would say is looked for.
    assert!(
        !String::from_utf8_lossy(&ran.stdout).contains("ran"),
        "and no words of its own ran: {ran:?}"
    );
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
    let home = short_home();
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
    // Round 000020 (F2, F8): by this command, not by its node's words,
    // which the search path would find another `mycelium` for.
    assert!(ran.stdout.is_empty(), "nothing on the path ran: {ran:?}");
    // Held here, the cell's name reaches its hold.
    let dialled = holder(&held, "5e55eeee");
    let (ran, said) = attach(home.path(), &socket, "hop");
    assert!(
        dialled.recv_timeout(SOON).is_ok() && ran.stdout.is_empty(),
        "its holder is dialled, by this command: {said} {ran:?}"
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

// KP0L6A's 9593e3b3, for Joel's one terminal: bare `attach` joins the
// next cell that needs him, which is the one that has waited on him
// longest, wherever it is held.
#[test]
fn a_bare_attach_joins_the_cell_that_has_needed_its_person_longest() {
    let home = short_home();
    let (socket, _) = node(home.path());
    let (ran, said) = attach_by(home.path(), &socket, &[]);
    // MEND01 has waited since 20:10 and FAR001, listed before it, since
    // 20:30. HERE01 has waited longest of all, in a window of its own
    // that nothing joins from here, so it is said and passed over.
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "joined 5e55dddd\n",
        "the one that has waited longest, of those joined from here: {said}"
    );
    assert_eq!(
        ran.status.code(),
        Some(3),
        "ending as its join does: {said}"
    );
    let passed = said.find(
        "mycelium: HERE01 needs you and isn't joined from here: HERE01 isn't held, so only its \
         own window on skiff joins it\n",
    );
    let joining =
        said.find("mycelium: joining MEND01 (Mending 5e55dddd) on tern, held as 5e55dddd\n");
    assert!(
        passed.is_some() && passed < joining,
        "one that waits longer and can't be joined is said first, then the one picked: {said}"
    );
    assert!(
        !said.contains("FAR001"),
        "and nothing of one that has waited less: {said}"
    );
    // Where none waits on its person, nothing is joined, and it says so.
    let calm = node_at(home.path(), "calm.sock", Stand::Calm);
    let (ran, said) = attach_by(home.path(), &calm, &[]);
    assert_eq!(ran.status.code(), Some(1), "nothing to join: {said}");
    assert!(
        said.contains("mycelium: nothing needs you\n") && ran.stdout.is_empty(),
        "it says nothing needs its person, and runs nothing: {said} {ran:?}"
    );
    // And with no node to read, why no cell was read.
    let (ran, said) = attach_by(home.path(), &home.path().join("none.sock"), &[]);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "no node, nothing joined: {said}"
    );
    assert!(
        said.contains("mycelium: no cell that needs you is read:"),
        "why none was read is said: {said}"
    );
}

// A title's words need no quotes: every word after `attach` is one
// name, as `cells` takes them.
#[test]
fn several_words_after_attach_are_one_name() {
    let home = short_home();
    let (socket, _) = node(home.path());
    let (ran, said) = attach_by(home.path(), &socket, &["far", "harbour"]);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "joined 5e55aaaa\n",
        "two words name tern's session by its title: {said}"
    );
    assert_eq!(ran.status.code(), Some(3), "joined as one word is: {said}");
    let (ran, said) = attach_by(home.path(), &socket, &["out", "at", "sea"]);
    assert_eq!(ran.status.code(), Some(1), "several go by it: {said}");
    assert!(
        said.contains("out at sea could be OUT001 or OUT002") && ran.stdout.is_empty(),
        "and what was asked is said whole: {said}"
    );
}

// Round 000020 (F1): which hold a session on the node's own machine is
// held as is read from its presence, which a file laid in the mesh's
// folder may say as it likes, so only an id shaped as a hold's is
// joined: any other names a socket of its choosing.
#[test]
fn a_hold_a_presence_says_is_joined_only_where_it_is_shaped_as_a_holds_id() {
    let home = short_home();
    let (socket, held) = node(home.path());
    let beside = held.parent().expect("the held folder is in one");
    let dialled = holder(beside, "5e55aaaa");
    let (ran, said) = attach(home.path(), &socket, "SLIP01");
    assert_eq!(ran.status.code(), Some(1), "nothing is joined: {said}");
    assert!(
        said.contains("SLIP01 says it is held as \"../5e55aaaa\", which is no hold's id"),
        "the id it said is refused, and said: {said}"
    );
    assert!(
        dialled.try_recv().is_err() && ran.stdout.is_empty(),
        "and the socket it named beside the held folder is never dialled: {ran:?}"
    );
}

// A node says no words for a session held as what is no hold's id,
// whatever reaches its machine, and until 9 December 2026 that was
// said to the person as a link that reaches it no more: of tern here,
// which a link does reach. What tern said is what was wrong, so that
// is what is said, quoted, and no link is blamed. The council on
// this change: the command and its node may be two builds, and a
// node from before that day built words for any hold, the hold one
// word of them; so the command holds the rule itself, and runs no
// words its node says for such a hold. A hold that is an id, eight
// digits of hex or not, is joined by its node's words as before.
#[test]
fn a_hold_that_is_no_id_on_a_machine_a_link_reaches_is_not_blamed_on_a_link() {
    let home = short_home();
    let (socket, _) = node(home.path());
    for (name, held) in [("ODD001", "--host=x"), ("ODD002", "self")] {
        let (ran, said) = attach(home.path(), &socket, name);
        assert_eq!(ran.status.code(), Some(1), "nothing is joined: {said}");
        let why = format!("tern says {name} is held as {held:?}, which is no hold's id");
        assert!(
            said.contains(&why),
            "the hold tern said is what is refused, and said: {said}"
        );
        assert!(
            !said.contains("no link") && ran.stdout.is_empty(),
            "no link is blamed for it, and no words run: {said} {ran:?}"
        );
    }
    let (ran, said) = attach(home.path(), &socket, "ODD003");
    assert_eq!(
        (String::from_utf8_lossy(&ran.stdout), ran.status.code()),
        ("joined trial1\n".into(), Some(3)),
        "an id that is no eight digits of hex is joined by tern's words: {said}"
    );
}

// The reviewer of risk's row on that change (8 December): the host
// and the conversation tern says a session of its own is in are two
// more words of the command that joins it from here. So what tern
// said is what is said, quoted, and the words a node from before 9
// December 2026 built for any host are not run. Round 000017 (F1):
// so it is said with no words too, as a node says such a one now.
#[test]
fn a_host_or_conversation_that_is_none_on_a_machine_a_link_reaches_is_said_as_that() {
    let home = short_home();
    let (socket, _) = node(home.path());
    let host = "is in a pi host that isn't joined: \"--through-here\" is no host of realm work";
    let talk = "is in its pi host work-attended as \"--help\", which is no conversation's id";
    let whys = [("4", host), ("5", talk), ("6", host), ("7", talk)];
    for (name, why) in whys.map(|(one, why)| (format!("ODD00{one}"), why)) {
        let (ran, said) = attach(home.path(), &socket, &name);
        assert_eq!(ran.status.code(), Some(1), "nothing is joined: {said}");
        let why = format!("tern says {name} {why}");
        assert!(
            said.contains(&why) && !said.contains("no link") && ran.stdout.is_empty(),
            "what tern said is said, no link is blamed and no words run: {said} {ran:?}"
        );
    }
}
