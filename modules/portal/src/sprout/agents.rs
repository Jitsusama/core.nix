//! New work asked of the agents daemon, where one listens: the
//! launcher's daemon asks the node for a start as Joel's own, and
//! says to the node which of his surfaces asked, which it reads of
//! its asker from the kernel and takes no asker's word for. A start
//! asked by the node's command says no surface, and reads as his
//! only by what he then types to its session (Joel, 14 December
//! 2026, of his window: "we should really use pi as an API that
//! ostiole and mycelium and my entire OS engage with"). So the
//! window asks the daemon first, on the socket its unit makes under
//! the login's runtime folder, one line of JSON each way, and the
//! node itself or the command only where it isn't there (node.rs).
//!
//! Not there is: no runtime folder, as on a Mac; nothing listening;
//! a daemon with no such ask, or one that keeps it for the launcher;
//! a daemon that doesn't take this window for a surface of his,
//! runs no node, or runs another realm's. So is a window started
//! with a node's socket, since the daemon asks only its own node,
//! and a place spelled as the daemon takes none: it takes a whole
//! path or one plain word, and the command reads a repository
//! named by its host and a folder below his home as well. So is
//! work asked with no need for a cloud machine into a place named
//! by a word: the daemon takes a name only for work that starts
//! elsewhere than here, and the command takes one either way.
//!
//! Once the daemon has the line, the work is its to answer for and
//! is never asked again by another road, whatever follows: a daemon
//! that says the node gave it no answer in time, one that hangs up
//! and one that says nothing in time may each have started it, and
//! a second ask could start it twice. The line then says what the
//! command's own silence says: that it may have started, and what
//! lists it once it has.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Cloud, LISTED, Road, Sprout, Started, begun, judged, unsprouted};
use crate::cells::Asks;
use crate::folders;

/// The daemon's socket, under the login's runtime folder.
const SOCKET: &str = "daemons/agents.sock";

/// How long the daemon has to answer: it gives the node eight
/// minutes for work that needs a cloud machine, which may be made
/// first, and then says the node was silent; this is a little past
/// that, so its word comes before the window stops waiting.
pub(super) const ANSWERS: Duration = Duration::from_secs(500);

/// How long the daemon has to take the line.
const TAKES: Duration = Duration::from_secs(5);

/// The number an ask bears, which its answer says back.
pub(crate) const ID: u64 = 1;

/// The daemon's codes for an ask it didn't send its node, each of
/// which leaves the work another road's to ask.
const ABSENT: [&str; 4] = ["unknown-ask", "unproved", "no-node", "other-realm"];

/// What a daemon from before it took the window's asks says of one,
/// under the code it refuses a start by (the agents daemon's
/// asker.rs): it asked its node nothing.
const LAUNCHERS: &str = "only the launcher starts new work here";

/// The daemon's code for a start it or its node refused.
const UNSPROUTED: &str = "unsprouted";

/// The daemon's code for a node it wrote to that gave no line in
/// time.
const UNANSWERED: &str = "unanswered";

/// What follows, on the line, each way the daemon may have started
/// the work and not said so.
pub(super) const MAYBE: &str = "the sprout may have started all the same";

/// What became of asking the daemon.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// It took the ask: what started, or the line's parts for why
    /// nothing is known to have.
    Answered(Result<Started, Vec<String>>),
    /// It wasn't there to ask, and why, for the journal: the work
    /// is another road's to ask.
    Absent(String),
}

/// Where the daemon listens, under the `runtime` folder the login
/// names; nowhere where it names none.
pub(crate) fn listens(runtime: Option<OsString>) -> Option<PathBuf> {
    Some(folders::named(runtime)?.join(SOCKET))
}

/// Whether `place` is one plain word, as the daemon takes a place's
/// name (its sprout.rs): letters, figures, `-`, `_` and `.`, opening
/// with no `-` and not dots alone.
pub(super) fn plain(place: &str) -> bool {
    let lettered = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    let dots = place.bytes().all(|byte| byte == b'.');
    !place.starts_with('-') && !dots && place.len() <= 200 && place.bytes().all(lettered)
}

/// The line that asks the daemon for `sprout`, of the realm the
/// window reads its cells from, on a cloud machine where `cloud`
/// says so, as the command is asked for it.
///
/// # Errors
///
/// Why it is no ask of the daemon's: a node's socket was given,
/// the place is spelled as the daemon takes none, or it is named
/// by a word for work that needs no cloud machine, which the
/// daemon takes a whole path for.
fn request(asks: Asks, sprout: &Sprout, cloud: Cloud) -> Result<Value, String> {
    if asks.socket.is_some() {
        return Err("the window was given a node's socket, and agents asks its own node".into());
    }
    let mut ask = json!({"id": ID, "ask": "sprout", "text": sprout.words});
    if cloud == Cloud::Needed {
        ask["needs"] = json!(["cloud"]);
    }
    if let Some(place) = sprout.place.as_deref() {
        if !place.starts_with('/') && !plain(place) {
            return Err(format!(
                "agents takes a place as a whole path or one plain word, and {place} is neither"
            ));
        }
        if !place.starts_with('/') && cloud == Cloud::Unasked {
            return Err(format!(
                "agents takes a place by its name only for work that needs a cloud machine, \
                 and {place} is asked with no such need"
            ));
        }
        ask["folder"] = json!(place);
    }
    if let Some(realm) = asks.realm {
        ask["realm"] = json!(realm);
    }
    Ok(ask)
}

/// The line's parts for work the daemon took and may have started,
/// `said` being what is known of it.
fn unknown(said: String) -> Asked {
    Asked::Answered(Err(vec![said, MAYBE.to_owned(), LISTED.to_owned()]))
}

/// Asks the daemon listening at `socket` to have `sprout` started,
/// on a cloud machine or with no such need, which it has `within`
/// to answer.
pub(super) fn ask(
    socket: Option<&Path>,
    asks: Asks,
    (sprout, cloud): (&Sprout, Cloud),
    within: Duration,
) -> Asked {
    let Some(socket) = socket else {
        return Asked::Absent("no runtime folder is named for agents to listen in".into());
    };
    let request = match request(asks, sprout, cloud) {
        Ok(request) => request,
        Err(why) => return Asked::Absent(why),
    };
    let stream = match sent(socket, &request) {
        Ok(stream) => stream,
        Err(why) => return Asked::Absent(why),
    };
    match heard(stream, within) {
        Ok(said) => read(&said, sprout.place.as_deref()),
        Err(unheard) => unknown(unheard.said(within)),
    }
}

/// The daemon at `socket` sent the line `ask`, and the connection
/// its answer comes on.
///
/// # Errors
///
/// Why it has no line of the ask: it isn't there, or took none.
pub(crate) fn sent(socket: &Path, ask: &Value) -> Result<UnixStream, String> {
    let absent = |why| format!("agents isn't at {}: {why}", socket.display());
    let mut stream = UnixStream::connect(socket).map_err(absent)?;
    // A line it didn't take whole is no ask: nothing reads half of one.
    let sent = stream.set_write_timeout(Some(TAKES));
    let sent = sent.and_then(|()| writeln!(stream, "{ask}"));
    sent.map_err(|why| format!("agents took no line: {why}"))?;
    Ok(stream)
}

/// Why what the daemon answered an ask isn't known, which isn't
/// that it did nothing of it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unheard {
    /// It said nothing in the time it had.
    Late,
    /// It hung up first.
    HungUp,
    /// Its line couldn't be read, and why.
    Unread(String),
}

impl Unheard {
    /// What is known of the ask, the daemon having had `within`.
    pub(crate) fn said(&self, within: Duration) -> String {
        match self {
            Self::Late => format!("agents hasn't answered in {} s", within.as_secs()),
            Self::HungUp => "agents hung up before it answered".to_owned(),
            Self::Unread(why) => format!("agents couldn't be heard: {why}"),
        }
    }
}

/// What the daemon answers the ask on `stream`, having `within` to:
/// the first line that bears the ask's number, whatever else it
/// says before.
///
/// # Errors
///
/// That no such line came, and how.
pub(crate) fn heard(stream: UnixStream, within: Duration) -> Result<Value, Unheard> {
    let until = Instant::now() + within;
    let mut lines = BufReader::new(stream);
    // Kept across reads: a line may come in parts, a wait between.
    let mut line = String::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() || lines.get_ref().set_read_timeout(Some(left)).is_err() {
            return Err(Unheard::Late);
        }
        match lines.read_line(&mut line) {
            Ok(0) => return Err(Unheard::HungUp),
            Ok(_) => {}
            Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err(Unheard::Late);
            }
            Err(why) => return Err(Unheard::Unread(why.to_string())),
        }
        let said = serde_json::from_str::<Value>(&line).unwrap_or_default();
        if said["id"] == json!(ID) {
            return Ok(said);
        }
        line.clear();
    }
}

/// What the daemon's answer says of work asked into `place`: a
/// start, as the node said it whole; that the daemon asked its node
/// nothing; or a refusal, the node's read as the command's is.
fn read(said: &Value, place: Option<&str>) -> Asked {
    if let Some(begun) = begun(&said["sprouted"], Road::Agents) {
        return Asked::Answered(Ok(begun));
    }
    let error = &said["error"];
    let code = error["code"].as_str().unwrap_or_default();
    let message = error["message"].as_str().unwrap_or_default();
    if ABSENT.contains(&code) || (code == UNSPROUTED && message == LAUNCHERS) {
        return Asked::Absent(format!("agents answered {code}: {message}"));
    }
    if code == UNANSWERED {
        return unknown("the node hasn't answered agents in time".to_owned());
    }
    let plainly = || {
        Some(message)
            .filter(|said| !said.is_empty())
            .map(unsprouted)
    };
    let why = judged(&error["judged"], place).or_else(plainly);
    let why = why.unwrap_or_else(|| unsprouted("agents answered no start"));
    Asked::Answered(Err(why))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Read;
    use std::os::unix::net::UnixListener;
    use std::thread::{self, JoinHandle};

    use test_pace::Timed;

    use super::super::UNPLACED;
    use super::super::tests::{by_either, mend};
    use super::*;
    use crate::cells::tests::work;
    use crate::journal::tests::{gone, listening, next};
    use crate::shell::tests::stand_in;

    /// What a stand-in for the daemon does once it has a line.
    pub(crate) enum Does {
        /// Answers these lines, in this order, and hangs up.
        Says(Vec<Value>),
        /// Hangs up with nothing said.
        HangsUp,
        /// Says nothing for as long as its asker stays.
        Holds,
    }

    /// A stand-in for the daemon, listening in a folder of the
    /// test's own for one asker.
    pub(crate) struct Door {
        folder: PathBuf,
        pub(crate) socket: PathBuf,
        took: JoinHandle<Option<Value>>,
    }

    pub(crate) fn door(test: &str, does: Does) -> Door {
        let named = format!("portal-agents-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("agents.sock");
        let listens = UnixListener::bind(&socket).expect("a socket to listen on");
        let took = thread::spawn(move || {
            let (stream, _) = listens.accept().ok()?;
            let mut lines = BufReader::new(stream);
            let mut line = String::new();
            lines.read_line(&mut line).ok()?;
            let mut stream = lines.into_inner();
            match does {
                Does::Says(answers) => {
                    for answer in answers {
                        writeln!(stream, "{answer}").ok()?;
                    }
                }
                Does::HangsUp => {}
                Does::Holds => {
                    // Until its asker hangs up.
                    let _ = stream.read_to_string(&mut String::new());
                }
            }
            serde_json::from_str(&line).ok()
        });
        Door {
            folder,
            socket,
            took,
        }
    }

    impl Door {
        /// The line it was asked, or none where nothing asked it;
        /// the door is gone after.
        pub(crate) fn asked(self) -> Option<Value> {
            // One that nothing asked is waiting for an asker still:
            // this one says nothing, and is no line.
            drop(UnixStream::connect(&self.socket));
            let asked = self.took.join().ok().flatten();
            gone(&self.folder);
            asked
        }
    }

    /// Asks the daemon for work as the window first asks all work:
    /// on a cloud machine.
    fn ask(socket: Option<&Path>, asks: Asks, sprout: &Sprout, within: Duration) -> Asked {
        super::ask(socket, asks, (sprout, Cloud::Needed), within)
    }

    /// The work asked into `place`.
    pub(crate) fn into(place: &str) -> Sprout {
        Sprout {
            place: Some(place.to_owned()),
            ..mend()
        }
    }

    /// What became of asking a stand-in that `does` so for `sprout`,
    /// of the realm named, and the line it was asked.
    fn asked_of(test: &str, does: Does, sprout: &Sprout) -> (Asked, Option<Value>) {
        let door = door(test, does);
        let brief = Duration::from_secs(20);
        let asked = ask(Some(&door.socket), work(), sprout, brief);
        (asked, door.asked())
    }

    /// What became of asking a stand-in that answers `said`, under
    /// the ask's number, for work asked into a zone.
    fn answered_with(test: &str, said: &Value) -> Asked {
        let mut said = said.clone();
        said["id"] = json!(1);
        asked_of(test, Does::Says(vec![said]), &into("//strait/scm/modreef")).0
    }

    fn refused(why: &[&str]) -> Asked {
        Asked::Answered(Err(why.iter().map(|part| (*part).to_owned()).collect()))
    }

    fn gate(by: Road) -> Started {
        Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: None,
            by,
        }
    }

    #[test]
    fn the_daemon_listens_under_the_login_s_runtime_folder_and_nowhere_where_none_is_named() {
        let under = |folder: &str| listens(Some(folder.into()));
        let there = PathBuf::from("/run/user/1000/daemons/agents.sock");
        assert_eq!(under("/run/user/1000"), Some(there), "under the login's");
        assert_eq!(under(""), None, "under a folder named as nothing");
        assert_eq!(listens(None), None, "with no folder named");
    }

    #[test]
    fn work_is_asked_of_the_daemon_in_its_words_and_a_start_read_as_the_node_said_it() {
        let started = json!({"machine": "kestrel", "held": "fc4a5671",
            "address": "GATE02", "no_starter": false});
        // A line that bears another number answers another ask.
        let says = vec![
            json!({"id": 7, "records": []}),
            json!({"id": 1, "sprouted": started}),
        ];
        let (answered, asked) = asked_of("started", Does::Says(says), &mend());
        let line = json!({"id": 1, "ask": "sprout", "text": "mend the gate's hinge",
            "needs": ["cloud"], "realm": "work"});
        assert_eq!(asked, Some(line), "the line the daemon was asked");
        let named = Started {
            address: Some("GATE02".to_owned()),
            ..gate(Road::Agents)
        };
        assert_eq!(
            answered,
            Asked::Answered(Ok(named)),
            "the start the daemon handed on, asked by its road"
        );
        // A place goes as the folder, where it is a whole path, a
        // zone or one plain word; and no realm is said where the
        // window keeps none, which is the daemon's own.
        for place in ["/home/joel/src/reef", "//strait/reef", "reef.nix", "none"] {
            let door = door("placed", Does::HangsUp);
            let brief = Duration::from_secs(20);
            ask(Some(&door.socket), Asks::default(), &into(place), brief);
            let line = json!({"id": 1, "ask": "sprout", "text": "mend the gate's hinge",
                "needs": ["cloud"], "folder": place});
            assert_eq!(door.asked(), Some(line), "asked into {place}");
        }
    }

    #[test]
    fn a_refusal_the_daemon_hands_on_is_said_as_the_command_s_is() {
        let unplaced = json!({"error": {"code": "unsprouted", "message": "it needs a place",
            "refusal": "needs_folder",
            "judged": {"code": "needs_folder", "why": "it needs a place"}}});
        assert_eq!(
            answered_with("unplaced", &unplaced),
            refused(&UNPLACED),
            "work with nowhere to begin, which the window asks again with none"
        );
        let why = "no checkout or zone here is named //strait/scm/modreef: `mycelium places` \
                   lists them";
        let unnamed = json!({"error": {"code": "unsprouted", "message": why,
            "refusal": "no_such_place",
            "judged": {"code": "no_such_place", "why": why, "nearest": ["//strait/reef"]}}});
        assert_eq!(
            answered_with("unnamed", &unnamed),
            refused(&[
                "not sprouted: no place here has that name",
                "the nearest: //strait/reef",
                ": and Up has it as typed",
            ]),
            "a zone that names none, with the nearest the node said"
        );
        // The node's plain words, and the daemon's own of an ask it
        // sends no node, are said as they are, on one line.
        let over = json!({"error": {"code": "unsprouted",
            "message": "kestrel is over its room\nfor now"}});
        assert_eq!(
            answered_with("over", &over),
            refused(&["not sprouted", "kestrel is over its room for now"]),
            "a refusal in plain words"
        );
        // An answer that says neither a start nor why is no start.
        let wordless = refused(&["not sprouted", "agents answered no start"]);
        let unheld = json!({"sprouted": {"machine": "kestrel", "held": " "}});
        for (test, said) in [("wordless", json!({"error": {}})), ("unheld", unheld)] {
            assert_eq!(answered_with(test, &said), wordless, "of {said}");
        }
    }

    #[test]
    fn work_the_daemon_took_and_never_answered_for_may_have_started_and_is_said_so() {
        let maybe = |said: &str| refused(&[said, MAYBE, LISTED]);
        let silent = json!({"error": {"code": "unanswered",
            "message": "the node didn't answer in time; it may still start it"}});
        assert_eq!(
            answered_with("silent", &silent),
            maybe("the node hasn't answered agents in time"),
            "a node the daemon wrote to and heard nothing from"
        );
        let (hung_up, asked) = asked_of("hung", Does::HangsUp, &mend());
        assert_eq!(asked.map(|line| line["ask"].clone()), Some(json!("sprout")));
        assert_eq!(
            hung_up,
            maybe("agents hung up before it answered"),
            "a daemon that took the line and went"
        );
        // One that says nothing is waited on no longer than it has.
        let never = Duration::from_secs(30);
        let begun = Timed::start().short_of(never);
        let door = door("holds", Does::Holds);
        let short = Duration::from_millis(60);
        let late = ask(Some(&door.socket), work(), &mend(), short);
        let soon = Duration::from_secs(5);
        assert!(
            begun.within(soon),
            "a daemon that never answered was waited on: it {}",
            begun.said(soon)
        );
        assert_eq!(
            late,
            maybe("agents hasn't answered in 0 s"),
            "a daemon that took the line and said nothing in time"
        );
        assert!(door.asked().is_some(), "the silent daemon was never asked");
    }

    #[test]
    fn a_daemon_that_isn_t_there_to_ask_is_told_from_one_that_refused_and_why() {
        let brief = Duration::from_secs(20);
        assert_eq!(
            ask(None, work(), &mend(), brief),
            Asked::Absent("no runtime folder is named for agents to listen in".to_owned()),
            "where the login names no runtime folder"
        );
        let nowhere = std::env::temp_dir().join("portal-agents-no-such-folder/agents.sock");
        let Asked::Absent(why) = ask(Some(&nowhere), work(), &mend(), brief) else {
            panic!("a socket nothing listens at answered");
        };
        let at = format!("agents isn't at {}: ", nowhere.display());
        assert!(why.starts_with(&at), "not why: {why}");
        // Each code the daemon says of an ask it sent its node
        // nothing of, and the words of one from before it took the
        // window's, which it says under the code of a refusal.
        let kept = "only the launcher starts new work here";
        let codes = [
            ("unknown-ask", "no ask \"sprout\" here"),
            ("unproved", "its program is /usr/bin/python3"),
            ("no-node", "this machine runs no node"),
            ("other-realm", "its node is of home"),
            ("unsprouted", kept),
        ];
        for (code, message) in codes {
            let said = json!({"error": {"code": code, "message": message}});
            assert_eq!(
                answered_with(code, &said),
                Asked::Absent(format!("agents answered {code}: {message}")),
                "the daemon's {code}"
            );
        }
    }

    #[test]
    fn a_window_given_a_socket_or_a_place_spelled_otherwise_asks_the_daemon_nothing() {
        let folder = std::env::temp_dir().join(format!("portal-agents-not-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("agents.sock");
        let listens = UnixListener::bind(&socket).expect("a socket to listen on");
        listens
            .set_nonblocking(true)
            .expect("a look that waits on nobody");
        let brief = Duration::from_secs(20);
        let given = Asks {
            realm: None,
            socket: Some("/run/user/1000/mycelium/work.sock"),
        };
        assert_eq!(
            ask(Some(&socket), given, &mend(), brief),
            Asked::Absent(
                "the window was given a node's socket, and agents asks its own node".to_owned()
            ),
            "a window started with a node's socket"
        );
        // A repository named by its host, a folder below where the
        // command stands, and what no place's name is.
        for place in ["github:joel/reef", "src/reef", "-odd", "..", "a reef"] {
            let neither = format!(
                "agents takes a place as a whole path or one plain word, and {place} is neither"
            );
            assert_eq!(
                ask(Some(&socket), work(), &into(place), brief),
                Asked::Absent(neither),
                "asked into {place}"
            );
        }
        assert!(
            listens.accept().is_err(),
            "the daemon was asked all the same"
        );
        gone(&folder);
    }

    #[test]
    fn work_with_no_need_for_a_cloud_machine_is_asked_of_the_daemon_into_no_place_s_name() {
        // The daemon takes a place by its name only for work that
        // starts elsewhere than here, and would refuse this one.
        let named = request(work(), &into("none"), Cloud::Unasked);
        let by_name = "agents takes a place by its name only for work that needs a cloud \
            machine, and none is asked with no such need";
        assert_eq!(named, Err(by_name.to_owned()), "a name, no such need");
        let needing = request(work(), &into("none"), Cloud::Needed);
        let folder = needing.map(|ask| ask["folder"].clone());
        assert_eq!(folder, Ok(json!("none")), "a name, a cloud machine needed");
        let whole = request(work(), &into("/home/joel/src/reef"), Cloud::Unasked);
        let line = json!({"id": 1, "ask": "sprout", "text": "mend the gate's hinge",
            "folder": "/home/joel/src/reef", "realm": "work"});
        assert_eq!(whole, Ok(line), "a whole path, no such need");
    }

    /// A command standing in for the node's, which says it started
    /// the work on the kestrel.
    fn kestrel() -> std::process::Command {
        stand_in("echo '{\"Ok\":{\"Started\":{\"machine\":\"kestrel\",\"held\":\"fc4a5671\"}}}'")
    }

    #[test]
    fn work_the_daemon_isn_t_there_for_is_asked_of_the_command_and_the_journal_told_why() {
        let (heard, journal, folder) = listening("sprout-absent");
        let unproved = json!({"id": 1, "error": {"code": "unproved",
            "message": "its program is /usr/bin/python3"}});
        let door = door("absent", Does::Says(vec![unproved]));
        let socket = Some(door.socket.as_path());
        let started = by_either(socket, kestrel(), &journal, work(), &mend(), None);
        assert_eq!(started, Ok(gate(Road::Command)), "asked by the command");
        let entry = next(&heard).expect("an entry for work asked by the command");
        let why = "MESSAGE=new work is asked by the node's command, not through agents: \
                   agents answered unproved: its program is /usr/bin/python3\n";
        assert!(entry.starts_with(why), "what the journal is told: {entry}");
        assert!(door.asked().is_some(), "the daemon was never asked");
        gone(&folder);
    }

    #[test]
    fn work_the_daemon_answers_for_is_never_asked_of_the_command() {
        let (heard, journal, folder) = listening("sprout-there");
        let tern = json!({"id": 1, "sprouted": {"machine": "tern", "held": "0a0a0a0a"}});
        let door = door("there", Does::Says(vec![tern]));
        let socket = Some(door.socket.as_path());
        let started = by_either(socket, kestrel(), &journal, work(), &mend(), None);
        let on_tern = Started {
            machine: "tern".to_owned(),
            held: "0a0a0a0a".to_owned(),
            ..gate(Road::Agents)
        };
        assert_eq!(started, Ok(on_tern), "the start the daemon answered");
        drop(door.asked());
        // Nor is work it refused, which a second ask could start.
        let over = json!({"id": 1, "error": {"code": "unsprouted",
            "message": "kestrel is over its room for now"}});
        let full = self::door("refused", Does::Says(vec![over]));
        let socket = Some(full.socket.as_path());
        let refused = by_either(socket, kestrel(), &journal, work(), &mend(), None);
        let why = ["not sprouted", "kestrel is over its room for now"].map(str::to_owned);
        assert_eq!(refused, Err(why.to_vec()), "the daemon's refusal");
        drop(full.asked());
        assert_eq!(
            next(&heard),
            None,
            "the journal was told of a command asked"
        );
        gone(&folder);
    }

    /// What a node says of work that needs a cloud machine where no
    /// machine of its realm is one and no provider makes one.
    const TAKES_NONE: &str =
        "nowhere: skiff hasn't said a cloud machine; and no provider offers a machine";

    /// What the journal is told of work asked once more.
    fn asked_again() -> String {
        format!(
            "MESSAGE=new work is asked again with no need for a cloud machine: {TAKES_NONE}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_NEED=none\n\
             PORTAL_SPROUT_CLOUDLESS={TAKES_NONE}\n"
        )
    }

    /// A command standing in for the node's on such a machine: asked
    /// for a cloud machine it refuses by the node's code, and asked
    /// for none it answers `unneeded`. Each ask is a line in `asks`.
    fn cloudless(asks: &Path, unneeded: &Value) -> std::process::Command {
        let quoted = |said: &Value| said.to_string().replace('\'', "'\\''");
        let refused = json!({"Refused": {"code": "no_machine", "why": TAKES_NONE}});
        stand_in(&format!(
            "echo asked >> '{}'; case \" $0 $* \" in *' --need=cloud '*) echo '{}';; \
             *) echo '{}';; esac",
            asks.display(),
            quoted(&refused),
            quoted(unneeded)
        ))
    }

    fn on_skiff(by: Road) -> Started {
        Started {
            machine: "skiff".to_owned(),
            held: "0b0b0b0b".to_owned(),
            ..gate(by)
        }
    }

    // On a machine with no cloud machine and no provider the window
    // started nothing: it asks all work to need a cloud machine, and
    // the node's refusal was said as any, against Joel's word of 11
    // December 2026 that the portal work well with his work's machines
    // and without them.
    #[test]
    fn work_no_cloud_machine_takes_is_asked_of_the_command_once_more_with_no_such_need() {
        let (heard, journal, folder) = listening("sprout-cloudless");
        let asks = folder.join("asks");
        let skiff = json!({"Ok": {"Started": {"machine": "skiff", "held": "0b0b0b0b"}}});
        // No daemon is there to ask, so each ask is the command's.
        let asked_of = |node| by_either(None, node, &journal, work(), &mend(), None);
        let started = asked_of(cloudless(&asks, &skiff));
        assert_eq!(
            started,
            Ok(on_skiff(Road::Command)),
            "work no cloud machine takes, begun on a machine that does"
        );
        let entries: Vec<String> = std::iter::from_fn(|| next(&heard)).collect();
        let by_command = "MESSAGE=new work is asked by the node's command, not through agents: ";
        assert!(
            entries.len() == 3
                && entries[0].starts_with(by_command)
                && entries[1] == asked_again()
                && entries[2].starts_with(by_command),
            "the journal is told of each ask's road and why it was asked again: {entries:?}"
        );
        // Refused with no such need too, it is said as the node said
        // it that second time, and asked no third.
        std::fs::remove_file(&asks).expect("the asks it counted");
        let full = json!({"Err": "nowhere: skiff takes no more for now"});
        let refused = asked_of(cloudless(&asks, &full));
        let why = ["not sprouted", "nowhere: skiff takes no more for now"].map(str::to_owned);
        assert_eq!(refused, Err(why.to_vec()), "the second ask's refusal");
        let asked = std::fs::read_to_string(&asks).expect("the asks it counted");
        assert_eq!(asked.lines().count(), 2, "asked once more and no oftener");
        // And one that says the same of both is said in the window's
        // words, the node's after.
        let none = json!({"Refused": {"code": "no_machine", "why": TAKES_NONE}});
        let twice = asked_of(cloudless(&asks, &none));
        let why = ["not sprouted: no cloud machine takes it", TAKES_NONE].map(str::to_owned);
        assert_eq!(twice, Err(why.to_vec()), "a node that takes it nowhere");
        gone(&folder);
    }

    #[test]
    fn work_the_daemon_s_node_has_no_cloud_machine_for_is_asked_of_it_with_no_such_need() {
        let (heard, journal, folder) = listening("sprout-cloudless-agents");
        let socket = folder.join("agents.sock");
        let listens = UnixListener::bind(&socket).expect("a socket to listen on");
        let refused = json!({"id": 1, "error": {"code": "unsprouted", "message": TAKES_NONE,
            "refusal": "no_machine", "judged": {"code": "no_machine", "why": TAKES_NONE}}});
        let skiff = json!({"id": 1, "sprouted": {"machine": "skiff", "held": "0b0b0b0b"}});
        // The daemon's stand-in answers two askers in turn, and
        // keeps the line each asked.
        let took = thread::spawn(move || {
            let mut asked = Vec::new();
            for answer in [refused, skiff] {
                let Ok((stream, _)) = listens.accept() else {
                    break;
                };
                let mut lines = BufReader::new(stream);
                let mut line = String::new();
                let _ = lines.read_line(&mut line);
                let _ = writeln!(lines.into_inner(), "{answer}");
                asked.extend(serde_json::from_str::<Value>(&line).ok());
            }
            asked
        });
        let started = by_either(Some(&socket), kestrel(), &journal, work(), &mend(), None);
        assert_eq!(
            started,
            Ok(on_skiff(Road::Agents)),
            "the start the daemon answered the second ask by"
        );
        // An asker that says nothing, should the second never have
        // come: the stand-in is waited on no longer than that.
        drop(UnixStream::connect(&socket));
        let asked = took.join().expect("the daemon's stand-in ended");
        let line = json!({"id": 1, "ask": "sprout", "text": "mend the gate's hinge",
            "realm": "work"});
        let mut needing = line.clone();
        needing["needs"] = json!(["cloud"]);
        assert_eq!(
            asked,
            [needing, line],
            "asked for a cloud machine, then with no such need"
        );
        assert_eq!(
            next(&heard),
            Some(asked_again()),
            "the journal is told why it was asked again"
        );
        assert_eq!(next(&heard), None, "and of no command asked");
        gone(&folder);
    }
}
