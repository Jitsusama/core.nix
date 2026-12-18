//! New work asked of the node itself, on its own socket, where no
//! agents daemon is there to ask. The daemon tells the node that
//! the window asked, and a machine that runs none, as a Mac, had
//! the node's command asked instead: the node then saw the command
//! and not the window, so a start from his window read there as no
//! surface of his. The window writes the node's own `Sprout`
//! (mycelium's protocol, the socket) and says beside it that the
//! surface `portal` asks. The node keeps that word only where it
//! proves the process at the connection is the portal its machine
//! declares, and drops it else, starting the work all the same
//! (mycelium's `src/node/asker/surface/portal.rs`). It says
//! nothing of whether the words were typed here (`typed_here`):
//! the node keeps no start as typed by a portal's word, which it
//! proves by less than it proves a surface's own program.
//!
//! The line is the one the daemon writes of a start (its
//! sprout.rs): the words as one, a need for a cloud machine where
//! the window asks one, and a place as a whole path, or as one
//! plain word for work that needs a cloud machine. The node judges
//! the rest, as it does of the daemon's.
//!
//! Not there to ask is: a window told no socket of the node's, a
//! node that isn't at it or took no line, a place spelled as that
//! line takes none, work whose session pi is to draw nothing of,
//! which the node starts for no ask that says its surface
//! (draws.rs), and a node that read no such line, which began
//! nothing: one from before a sprout said its surface. The command
//! is asked then, as it was. Once the node has the line the work
//! is its to answer for and is never asked again, whatever
//! follows: one that hangs up, and one that says nothing in time,
//! may have started it.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use terminal_kit::layout::one_line;

use super::agents::{self, Asked, MAYBE};
use super::draws::Draws;
use super::{Cloud, LISTED, Road, Sprout, Started, begun, judged, unsprouted};
use crate::journal::Journal;
use crate::node::SURFACE;

/// How long the node has to answer: it answers once a session of
/// the start is present, which a cloud machine made first takes
/// minutes to be, and this is what the daemon's asker is given
/// (agents.rs).
const ANSWERS: Duration = agents::ANSWERS;

/// How long the node has to take the line.
const TAKES: Duration = Duration::from_secs(5);

/// How a node refuses a line it couldn't read as a request, so
/// that nothing of it began (the agents daemon's sprout.rs).
const UNREAD: &str = "not a request";

/// Where the window asks for new work before it runs the command.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Doors<'a> {
    /// The agents daemon's socket, where a runtime folder is named.
    pub(super) agents: Option<&'a Path>,
    /// The socket of the node the window reads its cells from.
    pub(super) node: Option<&'a Path>,
}

#[cfg(test)]
impl<'a> Doors<'a> {
    /// The daemon's door alone, no node being there to ask past it.
    pub(super) fn daemon(agents: Option<&'a Path>) -> Self {
        Self { agents, node: None }
    }
}

/// The node's `Sprout` for `work`, on a cloud machine where
/// `cloud` says so, saying that the window asks.
///
/// # Errors
///
/// Why it is no line the node's socket takes of the window: its
/// session is one pi draws nothing of, or its place is spelled as
/// the line takes none.
fn request((work, cloud, draws): (&Sprout, Cloud, Draws)) -> Result<Value, String> {
    if draws == Draws::Nothing {
        return Err(
            "the node starts no session without a screen of pi's for an ask that says \
             its surface"
                .to_owned(),
        );
    }
    let mut sprout = json!({"words": [work.words], "surface": SURFACE});
    if cloud == Cloud::Needed {
        sprout["needs"] = json!(["cloud"]);
    }
    if let Some(place) = work.place.as_deref() {
        let named = cloud == Cloud::Needed && agents::plain(place);
        if !place.starts_with('/') && !named {
            return Err(format!(
                "the node's line takes a place as a whole path, or as one plain word for \
                 work that needs a cloud machine, and {place} is neither"
            ));
        }
        sprout["folder"] = json!(place);
    }
    Ok(json!({"Sprout": sprout}))
}

/// Asks the node at `socket` to start the work, which it has
/// `within` to answer.
fn ask(socket: &Path, work: (&Sprout, Cloud, Draws), within: Duration) -> Asked {
    let request = match request(work) {
        Ok(request) => request,
        Err(why) => return Asked::Absent(why),
    };
    let absent = |why| format!("the node isn't at {}: {why}", socket.display());
    let mut stream = match UnixStream::connect(socket).map_err(absent) {
        Ok(stream) => stream,
        Err(why) => return Asked::Absent(why),
    };
    // A line it didn't take whole is no ask: nothing reads half of one.
    let sent = stream.set_write_timeout(Some(TAKES));
    if let Err(why) = sent.and_then(|()| writeln!(stream, "{request}")) {
        return Asked::Absent(format!("the node took no line: {why}"));
    }
    match heard(stream, within) {
        Ok(said) => read(&said, work.0.place.as_deref()),
        Err(unheard) => Asked::Answered(Err(vec![unheard, MAYBE.to_owned(), LISTED.to_owned()])),
    }
}

/// The one line the node answers on `stream`, having `within` to.
///
/// # Errors
///
/// That no line came, and how, which isn't that nothing started.
fn heard(stream: UnixStream, within: Duration) -> Result<Value, String> {
    let late = || format!("the node hasn't answered in {} s", within.as_secs());
    stream.set_read_timeout(Some(within)).map_err(|_| late())?;
    let mut line = String::new();
    match BufReader::new(stream).read_line(&mut line) {
        Ok(0) => Err("the node hung up before it answered".to_owned()),
        Ok(_) => Ok(serde_json::from_str(&line).unwrap_or_default()),
        Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Err(late())
        }
        Err(why) => Err(format!("the node couldn't be heard: {why}")),
    }
}

/// What the node's answer says of work asked into `place`: a
/// start; that it read no such line, and so began nothing; or a
/// refusal, read as the command's is.
fn read(said: &Value, place: Option<&str>) -> Asked {
    if let Some(begun) = begun(&said["Ok"]["Started"], Road::Node) {
        return Asked::Answered(Ok(begun));
    }
    let erred = said["Err"].as_str();
    if let Some(unread) = erred.filter(|why| why.starts_with(UNREAD)) {
        return Asked::Absent(format!("the node read no such line: {}", one_line(unread)));
    }
    let refused = said.get("Refused").unwrap_or(&said["Ok"]["Refused"]);
    let why = judged(refused, place).or_else(|| erred.map(unsprouted));
    Asked::Answered(Err(
        why.unwrap_or_else(|| unsprouted("the node answered no start"))
    ))
}

/// Asks the node at `socket` for the work the agents daemon wasn't
/// there to ask, `why` saying why not, and tells `journal` that it
/// was asked so.
///
/// # Errors
///
/// Why the command is asked, for the journal: `why`, and why the
/// node wasn't there to ask where the window was told its socket.
pub(super) fn asked(
    socket: Option<&Path>,
    work: (&Sprout, Cloud, Draws),
    journal: &Journal,
    why: String,
) -> Result<Result<Started, Vec<String>>, String> {
    let Some(socket) = socket else {
        return Err(why);
    };
    match ask(socket, work, ANSWERS) {
        Asked::Answered(answered) => {
            journal.sprouted_by_node(&why);
            Ok(answered)
        }
        Asked::Absent(nor) => Err(format!("{why}; nor was the node itself asked: {nor}")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::agents::tests::{Does, door};
    use super::super::tests::mend;
    use super::super::{UNPLACED, by_either, started};
    use super::*;
    use crate::cells::tests::work;
    use crate::journal;
    use crate::journal::tests::{gone, listening, next};
    use crate::shell::tests::stand_in;

    /// The work asked as the window first asks all work: on a
    /// cloud machine, its session one pi draws.
    fn first(sprout: &Sprout) -> (&Sprout, Cloud, Draws) {
        (sprout, Cloud::Needed, Draws::Pi)
    }

    fn into(place: &str) -> Sprout {
        Sprout {
            place: Some(place.to_owned()),
            ..mend()
        }
    }

    /// What became of asking a stand-in for the node that `does`
    /// so, and the line it was asked.
    fn asked_of(test: &str, does: Does, sprout: &Sprout) -> (Asked, Option<Value>) {
        let node = door(test, does);
        let asked = ask(&node.socket, first(sprout), Duration::from_secs(20));
        (asked, node.asked())
    }

    /// The work started on the kestrel, as the node says it.
    fn on_kestrel() -> (Value, Started) {
        let says = json!({"Ok": {"Started": {"machine": "kestrel", "held": "fc4a5671",
            "address": "GATE01"}}});
        let started = Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: Some("GATE01".to_owned()),
            by: Road::Node,
        };
        (says, started)
    }

    #[test]
    fn the_node_is_asked_its_own_sprout_saying_the_window_asks_and_nothing_of_typing() {
        let (says, on_kestrel) = on_kestrel();
        let (asked, line) = asked_of("node-asked", Does::Says(vec![says]), &mend());
        assert_eq!(asked, Asked::Answered(Ok(on_kestrel)), "the start it said");
        let whole = json!({"Sprout": {"words": ["mend the gate's hinge"],
            "needs": ["cloud"], "surface": "portal"}});
        assert_eq!(line, Some(whole), "the line the node was asked, whole");
        // A place goes as he named it, and no need where none is asked.
        let reef = into("/home/joel/src/reef");
        let placed = request((&reef, Cloud::Unasked, Draws::Pi));
        let whole = json!({"Sprout": {"words": ["mend the gate's hinge"],
            "folder": "/home/joel/src/reef", "surface": "portal"}});
        assert_eq!(placed, Ok(whole), "a whole path, no cloud machine needed");
        let named = request(first(&into("none"))).map(|line| line["Sprout"]["folder"].clone());
        assert_eq!(named, Ok(json!("none")), "a name, a cloud machine needed");
    }

    #[test]
    fn work_the_node_s_line_has_no_words_for_is_left_to_the_command_and_nothing_asked() {
        let node = door("node-unasked", Does::HangsUp);
        let brief = Duration::from_secs(20);
        let undrawn = ask(
            &node.socket,
            (&mend(), Cloud::Needed, Draws::Nothing),
            brief,
        );
        let why = "the node starts no session without a screen of pi's for an ask that says \
                   its surface";
        assert_eq!(undrawn, Asked::Absent(why.to_owned()), "no screen of pi's");
        let named = ask(
            &node.socket,
            (&into("none"), Cloud::Unasked, Draws::Pi),
            brief,
        );
        let why = "the node's line takes a place as a whole path, or as one plain word for \
                   work that needs a cloud machine, and none is neither";
        assert_eq!(named, Asked::Absent(why.to_owned()), "a name, no such need");
        let spelled = ask(&node.socket, first(&into("~/src/reef")), brief);
        assert!(
            matches!(&spelled, Asked::Absent(why) if why.ends_with("~/src/reef is neither")),
            "a folder below his home: {spelled:?}"
        );
        assert_eq!(node.asked(), None, "the node was asked for one of them");
        // A node that isn't there was asked nothing either.
        let nowhere = std::env::temp_dir().join("portal-node-none.sock");
        let absent = ask(&nowhere, first(&mend()), brief);
        assert!(
            matches!(&absent, Asked::Absent(why) if why.starts_with("the node isn't at ")),
            "no node listening: {absent:?}"
        );
    }

    #[test]
    fn a_node_that_read_no_such_line_began_nothing_and_any_other_answer_is_its_last() {
        let unread = json!({"Err": "not a request: unknown field `surface`, expected one of"});
        let (asked, line) = asked_of("node-unread", Does::Says(vec![unread]), &mend());
        let why = "the node read no such line: not a request: unknown field `surface`, \
                   expected one of";
        assert_eq!(asked, Asked::Absent(why.to_owned()), "a node from before");
        assert!(line.is_some(), "the node was never asked");
        // What its judging refused is read as the command's is.
        let unhoused = json!({"Refused": {"code": "needs_folder", "why": "it needs a place"}});
        let (asked, _) = asked_of("node-unplaced", Does::Says(vec![unhoused]), &mend());
        let unplaced = UNPLACED.map(str::to_owned).to_vec();
        assert_eq!(asked, Asked::Answered(Err(unplaced)), "work with no place");
        let over = json!({"Ok": {"Refused": {"why": "kestrel is over its room for now"}}});
        let (asked, _) = asked_of("node-refused", Does::Says(vec![over]), &mend());
        let why = ["not sprouted", "kestrel is over its room for now"].map(str::to_owned);
        assert_eq!(asked, Asked::Answered(Err(why.to_vec())), "its refusal");
        let erred = json!({"Err": "skiff: the link to it is down"});
        let (asked, _) = asked_of("node-erred", Does::Says(vec![erred]), &mend());
        let why = ["not sprouted", "skiff: the link to it is down"].map(str::to_owned);
        assert_eq!(asked, Asked::Answered(Err(why.to_vec())), "another's words");
        // One that hangs up may have started it, and is asked no more.
        let (asked, _) = asked_of("node-hung-up", Does::HangsUp, &mend());
        let maybe = [
            "the node hung up before it answered",
            "the sprout may have started all the same",
            ":ls lists it once it has",
        ];
        let maybe = maybe.map(str::to_owned).to_vec();
        assert_eq!(asked, Asked::Answered(Err(maybe)), "a node that hung up");
    }

    /// A command standing in for the node's, which writes that it
    /// ran to `ran` and says the work started on the tern.
    fn tern(ran: &Path) -> std::process::Command {
        let says = "{\"Ok\":{\"Started\":{\"machine\":\"tern\",\"held\":\"0a0a0a0a\"}}}";
        stand_in(&format!("echo ran >> '{}'; echo '{says}'", ran.display()))
    }

    #[test]
    fn with_no_daemon_to_ask_the_node_is_asked_before_the_command_and_the_journal_told() {
        let (heard, _journal, folder) = listening("sprout-by-node");
        let ran = folder.join("ran");
        let (says, on_kestrel) = on_kestrel();
        let node = door("node-first", Does::Says(vec![says]));
        // A login that names no runtime folder, as a Mac's.
        let journal = folder.join("socket").into_os_string();
        let login = |name: &str| (name == journal::ELSEWHERE).then(|| journal.clone());
        let socket = Some(node.socket.as_path());
        let started = started(work(), socket, &mend(), tern(&ran), login);
        assert_eq!(started, Ok(on_kestrel), "the start the node answered");
        assert!(node.asked().is_some(), "the node was never asked");
        assert!(!ran.exists(), "the command was run as well");
        let entry = next(&heard).expect("an entry for work asked of the node");
        let why = "no runtime folder is named for agents to listen in";
        let said = format!(
            "MESSAGE=new work is asked of the node itself, not through agents: {why}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_BY=node\n\
             PORTAL_AGENTS={why}\n"
        );
        assert_eq!(entry, said, "what the journal is told of the road");
        assert_eq!(next(&heard), None, "more was journalled of it");
        gone(&folder);
    }

    #[test]
    fn a_node_that_isn_t_there_to_ask_leaves_the_work_to_the_command_which_says_why() {
        let (heard, journal, folder) = listening("sprout-past-node");
        let ran = folder.join("ran");
        let unread = json!({"Err": "not a request: unknown field `surface`"});
        let node = door("node-before", Does::Says(vec![unread]));
        let doors = Doors {
            agents: None,
            node: Some(&node.socket),
        };
        let drawn = (&mend(), Draws::Pi);
        let started = by_either(doors, tern(&ran), &journal, work(), drawn, None);
        let by = started.map(|started| (started.machine, started.by));
        assert_eq!(by, Ok(("tern".to_owned(), Road::Command)), "by the command");
        assert!(ran.exists(), "the command never ran");
        let entry = next(&heard).expect("an entry for work asked by the command");
        let why = "PORTAL_AGENTS=no runtime folder is named for agents to listen in; nor was \
                   the node itself asked: the node read no such line: not a request: unknown \
                   field `surface`\n";
        assert!(entry.ends_with(why), "why neither was asked: {entry}");
        assert!(entry.contains("\nPORTAL_SPROUT_BY=command\n"), "{entry}");
        drop(node.asked());
        gone(&folder);
    }
}
