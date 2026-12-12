//! What the cases of `mycelium attach CELL` share (tests/joined.rs):
//! a stand-in node that lists cells, says its sessions and its
//! machine as each case has it stand, a pi host and a holder that
//! say what they were asked, and the command run against them.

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
pub enum Stand {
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
pub fn short_home() -> tempfile::TempDir {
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
pub fn node(home: &Path) -> (PathBuf, PathBuf) {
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
pub fn node_at(home: &Path, file: &str, stands: Stand) -> PathBuf {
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
pub fn host(home: &Path, key: &str) -> std::sync::mpsc::Receiver<String> {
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
pub fn holder(held: &Path, id: &str) -> std::sync::mpsc::Receiver<()> {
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
pub fn attach(home: &Path, node: &Path, name: &str) -> (Output, String) {
    attach_by(home, node, &[name])
}

/// `mycelium attach` with `words` after it, as [`attach`] asks one.
pub fn attach_by(home: &Path, node: &Path, words: &[&str]) -> (Output, String) {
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
