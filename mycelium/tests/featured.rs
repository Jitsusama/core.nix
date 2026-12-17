//! `mycelium attach --host` saying the pi host what its viewer can do, in
//! the `features` of the attach each join opens with: the three it judges
//! of its own terminal, and after them the names a viewer that wraps it
//! says of itself in `MYCELIUM_VIEWER_FEATURES`, a list out of shape
//! refused whole before the host is asked anything. The attach is a
//! process of its own on a terminal of its own, as a viewer that wraps it
//! runs it, and the host a socket that keeps what each join opens with.
//!
//! `mycelium attach <id>`, joining a session held here, says those
//! names to its holder instead, in a frame of their own ahead of its
//! size, and only to a holder whose record says it reads them; a list
//! out of shape is refused the same way before its holder hears a
//! join. An attach a machine's key asks reads no such variable. The
//! holder is a socket that says the frames a join opens with.

use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::Shutdown;
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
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

/// What an attach says, and all it says, of a list of its viewer's
/// features it refuses, written out so words that moved fail a case.
const REFUSED: &str = "mycelium: MYCELIUM_VIEWER_FEATURES is no list of a viewer's features: \
                       it takes 8 names at most with a comma between, none said twice, each \
                       1 to 32 ASCII lowercase letters, digits and dashes, and none of edit, \
                       suspend and direct, which attach says for itself\n";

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
/// against a stand-in host in a home of its own ([`ran`]), and
/// [`VARIABLE`] set to `features`, or not set at all.
fn attached(features: Option<&OsStr>) -> Ended {
    let home = short_home();
    let heard = host(home.path());
    let asked = ["attach", "--host", "work-attended", "--session", "s1"];
    let (code, said) = ran(home.path(), &asked, None, features);
    let joins = heard
        .try_iter()
        .map(|opening| serde_json::from_str(&opening).expect("a join opens with a line of JSON"))
        .collect();
    Ended { code, said, joins }
}

/// `mycelium --realm work` and the words `asked` run to its end in
/// `home`, its input a terminal of its own, as a viewer that wraps an
/// attach gives it and as tests/through.rs gives a worker machine one, and
/// [`VARIABLE`] set to `features`, or not set at all: the code it
/// exited with, or none where a signal ended it, and what it said on
/// its standard error. Where `keyed` says what a key's client asked,
/// it is told that as SSH tells a pinned key's command, as
/// tests/ssh.rs runs one. It is given [`PATIENCE`] to end, so one that
/// never does fails its test rather than holding it.
fn ran(
    home: &Path,
    asked: &[&str],
    keyed: Option<&str>,
    features: Option<&OsStr>,
) -> (Option<i32>, String) {
    let (_terminal, pts) = pty_process::blocking::open().expect("a terminal");
    let mut attach = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    attach
        .args(["--realm", "work"])
        .args(asked)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("NO_COLOR", "1")
        // Nothing of a session or a hold the tests may run in: its
        // agents' runtime folder is read ahead of the one set here, and
        // an attach in a hold tells its holder how its host stands.
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .env_remove("MYCELIUM_FROM_A_WAY")
        .env_remove("JOURNAL_STREAM");
    match keyed {
        Some(keyed) => attach.env("SSH_ORIGINAL_COMMAND", keyed),
        None => attach.env_remove("SSH_ORIGINAL_COMMAND"),
    };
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
        panic!("{asked:?} with {VARIABLE} as {features:?} never ended");
    };
    (runs.wait().expect("it ended").code(), said)
}

/// What an attach to the hold `ab12` says last, and all it says, once
/// its holder lets it go and kept nothing of how its program ended.
const LET_GO: &str = "mycelium: the session held as ab12 has ended\n";

/// The frame a terminal that can't say its size says one in: the tag
/// 1, then 24 rows and 80 columns, two bytes each.
fn size() -> (u8, Vec<u8>) {
    (1, vec![0, 24, 0, 80])
}

/// The record of the hold `ab12` as a holder writes one, `more` its
/// last keys.
fn record(more: &str) -> String {
    format!(
        concat!(
            r#"{{"id":"ab12","command":["pi"],"folder":"/","holder":{holder},"#,
            r#""pid":{holder},"since":"2026-12-13T22:00:00Z"{more}}}"#
        ),
        holder = std::process::id(),
        more = more
    )
}

/// The tag of the lone frame a test says in a join of its own, which
/// no terminal says: a holder that says it first heard no join before.
const NONE_BEFORE: u8 = 0;

/// A stand-in holder of `ab12` in `held`, as tests/held.rs stands one
/// in: it takes one join, says the frames that join opens with, each
/// its tag and what it carries, up to the one that says its size, and
/// lets the join go as a holder whose program ended does.
fn holder(held: &Path) -> mpsc::Receiver<Vec<(u8, Vec<u8>)>> {
    let listener = UnixListener::bind(held.join("ab12.sock")).expect("a holder's socket");
    let (say, heard) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut joined, _) = listener.accept().expect("a join is taken");
        joined
            .set_read_timeout(Some(PATIENCE))
            .expect("each read is bounded");
        let mut frames = Vec::new();
        // A terminal opens with three at most: names, size, window.
        while frames.len() < 3 {
            let mut opens = [0u8; 3];
            if joined.read_exact(&mut opens).is_err() {
                break;
            }
            let [tag, high, low] = opens;
            let mut carried = vec![0u8; usize::from(u16::from_be_bytes([high, low]))];
            if joined.read_exact(&mut carried).is_err() {
                break;
            }
            frames.push((tag, carried));
            if tag == 1 {
                break;
            }
        }
        // Said before the join is let go, so whoever reads what an
        // attach that ended said finds what its holder heard.
        let _ = say.send(frames);
    });
    heard
}

/// How an attach to a hold ended.
struct Joined {
    /// The code it exited with, or none where a signal ended it.
    code: Option<i32>,
    /// What it said on its standard error.
    said: String,
    /// The frames its join opened with, as its holder heard them, or
    /// none where its holder heard no join of it.
    frames: Option<Vec<(u8, Vec<u8>)>>,
}

/// Holds that the attach `ended` as one its holder let go does: it
/// exits 0 and says only that its session ended. `why` names the case.
#[track_caller]
fn let_go(ended: &Joined, why: &str) {
    assert_eq!(
        ended.code,
        Some(0),
        "{why}: wanted it to end as its holder let it go: {}",
        ended.said
    );
    assert_eq!(
        ended.said, LET_GO,
        "{why}: wanted only that its session ended said"
    );
}

/// What stands where the record of the hold `ab12` goes, beside its
/// socket.
#[derive(Clone, Copy)]
enum Beside<'a> {
    /// Nothing.
    Nothing,
    /// A plain file that says this.
    Saying(&'a str),
    /// A link to a plain file elsewhere that says this.
    LinkTo(&'a str),
}

/// `mycelium attach ab12` run to its end ([`ran`]) against a stand-in
/// holder ([`holder`]) in a home of its own, `beside` its socket what
/// is given, and [`VARIABLE`] set to `features`, or not set at all.
fn joined(features: Option<&OsStr>, beside: Beside) -> Joined {
    joined_as(false, features, beside)
}

/// What [`joined`] runs, or, where `keyed`, the same attach asked by
/// the client of kestrel's pinned key, as SSH runs that key's command
/// on the machine that holds the session.
fn joined_as(keyed: bool, features: Option<&OsStr>, beside: Beside) -> Joined {
    let home = short_home();
    let held = home.path().join("r/mycelium/work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the folder of holds");
    let at = held.join("ab12.json");
    match beside {
        Beside::Nothing => {}
        Beside::Saying(said) => fs::write(&at, said).expect("its record"),
        Beside::LinkTo(said) => {
            let elsewhere = held.join("ab12.kept");
            fs::write(&elsewhere, said).expect("a record elsewhere");
            std::os::unix::fs::symlink(&elsewhere, &at).expect("a link to it");
        }
    }
    let heard = holder(&held);
    let kept = home.path().join("kept");
    let kept = kept.to_str().expect("a home whose path is UTF-8");
    let (code, said) = if keyed {
        let key = ["ssh", "--from", "kestrel", "--state", kept];
        let asked = "mycelium --realm work attach ab12";
        ran(home.path(), &key, Some(asked), features)
    } else {
        ran(home.path(), &["attach", "ab12"], None, features)
    };
    // A join of the test's own, behind any the attach made, so its
    // holder says what the first join it heard opened with, and one
    // that heard none of the attach's is told apart with no wait. It
    // shuts its writing way alone and stands until its holder has
    // said, since a Mac refuses to bound a read on a socket whose two
    // ways are both shut.
    let behind = UnixStream::connect(held.join("ab12.sock")).ok();
    if let Some(mut behind) = behind.as_ref() {
        let _ = behind.write_all(&[NONE_BEFORE, 0, 0]);
        let _ = behind.shutdown(Shutdown::Write);
    }
    let first = heard
        .recv_timeout(PATIENCE)
        .expect("its holder says what the first join it heard opened with");
    drop(behind);
    let own = [(NONE_BEFORE, Vec::new())];
    Joined {
        code,
        said,
        frames: (first != own).then_some(first),
    }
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

// A viewer that wraps an attach, drawing the session's status line
// itself, has no other way to tell the host so: the attach is the
// only one the host hears. What it names goes as it named it, after
// what attach judges of the terminal it was given.
#[test]
fn a_viewer_that_wraps_an_attach_says_features_of_its_own_after_attachs() {
    let ended = attached(Some(OsStr::new("status,wide-2")));
    assert_eq!(
        ended.code,
        Some(0),
        "it ends as its host let it go: {}",
        ended.said
    );
    assert_eq!(ended.said, CLOSED, "and says only what its host said");
    assert_eq!(
        ended.joins.len(),
        1,
        "it joins its host once: {:?}",
        ended.joins
    );
    assert_eq!(
        ended.joins[0]["features"],
        json!(["edit", "suspend", "direct", "status", "wide-2"]),
        "attach's own three first, then the viewer's as given, in the order given"
    );
}

// A list is taken whole or not at all: one name of it passed on, with
// the rest dropped, would have a host draw for a viewer other than
// the one that spoke. So each way a list breaks its shape ends the
// attach before its host hears anything, in words that say the shape.
#[test]
fn a_list_of_a_viewers_features_out_of_shape_is_refused_whole_and_its_host_asked_nothing() {
    use std::os::unix::ffi::OsStrExt as _;
    let nine = "a,b,c,d,e,f,g,h,i";
    let too_long = format!("status,{}", "x".repeat(33));
    for (list, why) in [
        (OsStr::new("status,,wide"), "two commas together"),
        (OsStr::new(",status"), "a comma first"),
        (OsStr::new("status,"), "a comma last"),
        (OsStr::new("status, wide"), "a space"),
        (OsStr::new("status,Wide"), "an upper-case letter"),
        (OsStr::from_bytes(b"status,\xff"), "what is no UTF-8"),
        (OsStr::new(nine), "a ninth name"),
        (OsStr::new(&too_long), "a name of 33 bytes"),
        (OsStr::new("status,wide,status"), "a name said twice"),
        (OsStr::new("status,direct"), "one attach judges for itself"),
        (OsStr::new("edit"), "another of them"),
        (OsStr::new("suspend,status"), "and the third"),
    ] {
        let ended = attached(Some(list));
        assert_eq!(
            ended.code,
            Some(1),
            "{why}: the attach fails: {}",
            ended.said
        );
        assert_eq!(
            ended.said, REFUSED,
            "{why}: saying the shape a list takes and the variable it is read from"
        );
        assert!(
            ended.joins.is_empty(),
            "{why}: and its host is asked nothing, no name of the list passed on: {:?}",
            ended.joins
        );
    }
}

// A terminal whose viewer names nothing says its size first, as an
// attach that says no names does: no frame of names goes ahead of
// it, an empty one neither, to a holder that would read one.
#[test]
fn an_attach_to_a_hold_says_its_size_first_where_its_viewer_names_nothing() {
    let reads_names = record(r#","viewers_say":[]"#);
    for features in [None, Some(OsStr::new(""))] {
        let ended = joined(features, Beside::Saying(&reads_names));
        let_go(&ended, &format!("{features:?}"));
        assert_eq!(
            ended.frames,
            Some(vec![size()]),
            "{features:?}: wanted its size the first frame its holder heard"
        );
    }
}

// A holder of a build that reads no names stops reading a terminal
// that sends their frame, which would leave its window dead. So names
// go only where the record is its holder's own word that it reads
// them: a record with no such key, what no holder wrote, names no
// holder would write, a link to a record and no record at all are
// each said the size first and no names.
#[test]
fn an_attach_to_a_hold_whose_record_says_no_names_are_read_names_none() {
    let said = |names: &str| record(&format!(r#","viewers_say":{names}"#));
    let no_hold = json!({"viewers_say": []}).to_string();
    let a_list = json!([["status"]]).to_string();
    for (beside, why) in [
        (Beside::Saying(&record("")), "a record with no such key"),
        (Beside::Saying(&said("null")), "nothing for a list"),
        (Beside::Saying("no record"), "what is no JSON"),
        (Beside::Saying(&no_hold), "the key and no hold beside it"),
        (Beside::Saying(&a_list), "a list for a record"),
        (Beside::Saying(&said(r#""status""#)), "a word for a list"),
        (Beside::Saying(&said(r#"[""]"#)), "a name of no bytes"),
        (Beside::Saying(&said(r#"["a,b"]"#)), "a comma in a name"),
        (
            Beside::Saying(&said(r#"["Status"]"#)),
            "an upper-case letter",
        ),
        (
            Beside::Saying(&said(r#"["edit"]"#)),
            "one attach says itself",
        ),
        (Beside::Saying(&said(r#"["a","a"]"#)), "a name said twice"),
        (
            Beside::Saying(&said(r#"["a","b","c","d","e","f","g","h","i"]"#)),
            "a ninth name",
        ),
        (Beside::LinkTo(&said("[]")), "a link to a record"),
        (Beside::Nothing, "no record beside its socket"),
    ] {
        let ended = joined(Some(OsStr::new("status,wide-2")), beside);
        let_go(&ended, why);
        assert_eq!(
            ended.frames,
            Some(vec![size()]),
            "{why}: wanted its size the first frame its holder heard, no names before it"
        );
    }
}

// A join a machine's key asks runs on the machine that holds the
// session, where the variable is that login's and no word of the
// viewer that asked from the other machine. So it names nothing to
// a holder that reads names, and a list out of shape there ends no
// join either: the viewer never wrote it.
#[test]
fn an_attach_a_machines_key_asks_names_nothing_whatever_its_login_names() {
    let reads_names = record(r#","viewers_say":[]"#);
    for list in ["status,wide-2", "status,,wide"] {
        let ended = joined_as(true, Some(OsStr::new(list)), Beside::Saying(&reads_names));
        let_go(&ended, list);
        assert_eq!(
            ended.frames,
            Some(vec![size()]),
            "{list}: wanted its size the first frame its holder heard, no names before it"
        );
    }
}

// A viewer that wraps an attach to a session held here draws some of
// it itself, and its holder's record says so to whoever reads it only
// if the attach names what it draws. The names go ahead of the size,
// since a holder counts a terminal at its size by the names said
// until then; the names its record has already, another terminal's,
// change nothing of what this one says.
#[test]
fn an_attach_to_a_hold_names_what_its_viewer_draws_before_its_size() {
    for (more, why) in [
        (r#","viewers_say":[]"#, "a holder named nothing yet"),
        (r#","viewers_say":["other"]"#, "a holder named another's"),
    ] {
        let ended = joined(
            Some(OsStr::new("status,wide-2")),
            Beside::Saying(&record(more)),
        );
        let_go(&ended, why);
        assert_eq!(
            ended.frames,
            Some(vec![(3, b"status,wide-2".to_vec()), size()]),
            "{why}: wanted the names as given in a frame tagged 3, then its size"
        );
    }
}

// A list out of shape ends an attach to a hold as it ends one to a pi
// host, whole and in the same words, whatever its holder reads: a
// viewer that got its list wrong is told so wherever it attaches, and
// its holder hears no join.
#[test]
fn a_list_out_of_shape_ends_an_attach_to_a_hold_and_its_holder_hears_no_join() {
    let reads_names = record(r#","viewers_say":[]"#);
    let reads_none = record("");
    for (list, beside, why) in [
        ("status,,wide", Beside::Saying(&reads_names), "two commas"),
        (
            "status,direct",
            Beside::Saying(&reads_names),
            "attach's own",
        ),
        ("status,Wide", Beside::Saying(&reads_none), "none read"),
        ("a,b,c,d,e,f,g,h,i", Beside::Nothing, "no record"),
    ] {
        let ended = joined(Some(OsStr::new(list)), beside);
        assert_eq!(
            ended.code,
            Some(1),
            "{why}: wanted the attach to fail: {}",
            ended.said
        );
        assert_eq!(
            ended.said, REFUSED,
            "{why}: wanted the shape a list takes and its variable said, and no more"
        );
        assert_eq!(
            ended.frames, None,
            "{why}: wanted its holder to hear no join"
        );
    }
}
