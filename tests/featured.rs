//! `mycelium attach --host` saying the pi host what its viewer can do, in
//! the `features` of the attach each join opens with: the three it judges
//! of its own terminal, and nothing more where no viewer says more. The
//! attach is a process of its own on a terminal of its own, as a viewer
//! that wraps it runs it, and the host a socket that keeps what each join
//! opens with.

use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

/// How long an attach has to end, however loaded the machine: a bound
/// that ends a test gone wrong, never waited out by one that goes right.
const PATIENCE: Duration = Duration::from_secs(60);

/// The variable a viewer that wraps an attach says its features in.
const VARIABLE: &str = "MYCELIUM_VIEWER_FEATURES";

/// How the stand-in pi host answers a join it takes, and then lets it
/// go as a conversation that closed does, so the attach ends by itself.
const ANSWERED: &str = concat!(
    r#"{"v": 1, "id": "attach", "ok": true, "result": {"sessionId": "s1"}}"#,
    "\n",
    r#"{"type": "detached", "reason": "Conversation closed"}"#,
    "\n",
);

/// What an attach says last where its host let it go so.
const CLOSED: &str = "mycelium: Conversation closed\n";

/// A temporary home short enough for the socket kept under it, as
/// tests/joined.rs makes one: a host's socket lies some 30 bytes below
/// its home and a socket's path holds a hundred or so, so under a
/// temporary folder longer than this one is made in `/tmp` instead.
fn short_home() -> tempfile::TempDir {
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

/// A stand-in pi host's socket for `work-attended` under `home`, as
/// tests/joined.rs stands one in: it says the first line each join
/// opens with, then answers the join and lets it go ([`ANSWERED`]).
fn host(home: &Path) -> mpsc::Receiver<String> {
    let folder = home.join("r").join("pi-host");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the hosts' folder");
    let listener = UnixListener::bind(folder.join("work-attended.sock")).expect("a host's socket");
    let (asked, heard) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut opening = String::new();
            let _ = BufReader::new(&stream).read_line(&mut opening);
            // Said before the join is answered, so whoever reads what an
            // attach that ended asked finds every join it made.
            if asked.send(opening).is_err() {
                return;
            }
            // A join that hung up already has nothing to be told.
            let _ = stream.write_all(ANSWERED.as_bytes());
        }
    });
    heard
}

/// How an attach ended.
struct Ended {
    /// The code it exited with, or none where a signal ended it.
    code: Option<i32>,
    /// What it said on its standard error.
    said: String,
    /// The attach each join it made opened with, as its host heard it.
    joins: Vec<Value>,
}

/// `mycelium attach --host work-attended --session s1` run to its end
/// against a stand-in host in a home of its own, its input a terminal
/// of its own, as a viewer that wraps it gives it and as
/// tests/through.rs gives a room one, and [`VARIABLE`] set to
/// `features`, or not set at all. It is given [`PATIENCE`] to end, so
/// one that never does fails its test rather than holding it.
fn attached(features: Option<&OsStr>) -> Ended {
    let home = short_home();
    let heard = host(home.path());
    let (_terminal, pts) = pty_process::blocking::open().expect("a terminal");
    let mut attach = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    attach
        .args(["--realm", "work", "attach", "--host", "work-attended"])
        .args(["--session", "s1"])
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env("NO_COLOR", "1")
        // Nothing of a session or a hold the tests may run in: its
        // agents' runtime folder is read ahead of the one set here, and
        // an attach in a hold tells its holder how its host stands.
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .env_remove("JOURNAL_STREAM");
    match features {
        Some(features) => attach.env(VARIABLE, features),
        None => attach.env_remove(VARIABLE),
    };
    let mut runs = pty_process::blocking::Command::from(attach)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn(pts)
        .expect("mycelium runs");
    // All it says, read to its end on a thread of its own: an attach
    // that never ended would hold a read here for good.
    let mut saying = runs.stderr.take().expect("its standard error");
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        let mut said = String::new();
        let _ = saying.read_to_string(&mut said);
        let _ = tell.send(said);
    });
    let Ok(said) = told.recv_timeout(PATIENCE) else {
        let _ = runs.kill();
        panic!("the attach with {VARIABLE} as {features:?} never ended");
    };
    let code = runs.wait().expect("it ended").code();
    let joins = heard
        .try_iter()
        .map(|opening| serde_json::from_str(&opening).expect("a join opens with a line of JSON"))
        .collect();
    Ended { code, said, joins }
}

// What attach said before any viewer could say more, pinned as the
// variable arrives: a viewer that sets none, or sets it to nothing,
// has an attach that asks its host exactly what it asked before.
#[test]
fn an_attach_on_a_terminal_says_its_own_three_features_where_no_viewer_says_more() {
    for features in [None, Some(OsStr::new(""))] {
        let ended = attached(features);
        assert_eq!(
            ended.code,
            Some(0),
            "{features:?}: it ends as its host let it go: {}",
            ended.said
        );
        assert_eq!(
            ended.said, CLOSED,
            "{features:?}: and says only what its host said"
        );
        assert_eq!(
            ended.joins.len(),
            1,
            "{features:?}: it joins its host once: {:?}",
            ended.joins
        );
        assert_eq!(
            ended.joins[0]["op"], "attach",
            "{features:?}: by an attach: {:?}",
            ended.joins
        );
        assert_eq!(
            ended.joins[0]["features"],
            json!(["edit", "suspend", "direct"]),
            "{features:?}: saying what it judges of its own terminal and no more"
        );
    }
}
