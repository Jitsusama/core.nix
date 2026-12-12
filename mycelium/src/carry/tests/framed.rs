//! What a node asked to carry for the person answers once the carry
//! failed: the step that failed, behind words naming the quest and
//! the machine, and then the carry's last line, less its opening
//! where it opens as a find's own line of starts not found taken
//! does, which names the quest again.
//!
//! Each case runs the carry as such a node does, and as a link's
//! end does for the person, its hands asking a node on a socket
//! that names skiff and wren as its machines and no session. A
//! command typed where the sessions run prints each line of its
//! carry, the find's own among them, and frames none.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};

use super::*;
use crate::carry::through;
use crate::guarded::Guarded;
use crate::share::exchange::Places;
use crate::wire::{Reply, Request, Response};

/// What a node answers a carry's ask where a case says nothing of
/// it: skiff and wren as its machines, and no session.
fn plainly(request: &Request) -> Reply {
    let nowhere = crate::facts::Sources::nowhere();
    match request {
        Request::Machines => Ok(Response::Machines(
            ["skiff", "wren"]
                .iter()
                .map(|name| crate::facts::measure(name, &nowhere))
                .collect(),
        )),
        Request::Sessions => Ok(Response::Sessions(Vec::new())),
        other => Err(format!("asked {other:?}")),
    }
}

/// Why a carry of the quest from skiff to wren, asked for the person,
/// went no further, where its node answers each ask as `says` does
/// and, where that says nothing, plainly ([`plainly`]).
fn refused(says: fn(&Request) -> Option<Reply>) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("the node listens");
    let node = std::thread::spawn(move || {
        // A listener that fails ends the node, so its case fails
        // rather than spins.
        for stream in listener.incoming().map_while(Result::ok) {
            let mut line = String::new();
            // An asker that says nothing ends the node.
            if BufReader::new(&stream).read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            let reply = match serde_json::from_str(&line) {
                Ok(request) => says(&request).unwrap_or_else(|| plainly(&request)),
                Err(error) => Err(format!("not a request: {error}")),
            };
            let mut said = serde_json::to_vec(&reply).expect("a reply");
            said.push(b'\n');
            (&stream).write_all(&said).expect("the node answers");
        }
    });
    let places = Places {
        quests: dir.path().join("quests"),
        scratch: dir.path().join("scratch"),
        home: dir.path().join("home"),
        state: dir.path().join("state"),
    };
    let names = (QUEST, "skiff", "wren");
    let why = through::for_the_person(socket.clone(), places, names, Guarded::of(&[]))
        .expect_err("no carry here ends well");
    drop(UnixStream::connect(&socket).expect("the node is reached"));
    node.join().expect("the node ends");
    why
}

// The node can't say its sessions, and its refusal quotes how a
// find's own line opens. The answer keeps that line whole behind the
// step's words: only a line's opening is ever a find's.
#[test]
fn a_last_line_that_only_quotes_a_finds_opening_is_answered_whole() {
    let why = refused(|request| {
        matches!(request, Request::Sessions).then(|| {
            Err(format!(
                "a session said: {QUEST} isn't carried to wren now: no"
            ))
        })
    });
    assert_eq!(
        why,
        format!(
            "{QUEST} wasn't carried to wren: its find failed: a session said: {QUEST} \
             isn't carried to wren now: no"
        )
    );
}

// The node refuses the carry's look. The find's own line names the
// quest and the machine, as the step's words before it do, so the
// answer says each once and ends on why the node refused.
#[test]
fn a_find_whose_starts_the_node_refused_is_answered_with_why_once() {
    let why = refused(|request| {
        matches!(request, Request::Takes(_)).then(|| Err("it takes none now".to_owned()))
    });
    assert_eq!(
        why,
        format!("{QUEST} wasn't carried to wren: its find failed: it takes none now")
    );
}

// The node is too old to know the look, so it couldn't say. The
// find's own line opens on the quest, which the answer leaves out,
// and what is left still says whose node's word is missing, by its
// machine's name, and of which machine.
#[test]
fn a_find_the_node_could_not_judge_is_answered_with_who_could_not_say_once() {
    let why = refused(|request| {
        matches!(request, Request::Takes(_))
            .then(|| Err("not a request: unknown variant `Takes`".to_owned()))
    });
    assert_eq!(
        why,
        format!(
            "{QUEST} wasn't carried to wren: its find failed: skiff's node couldn't say \
             whether wren would start its sessions: it runs a mycelium too old to know the \
             ask, so restart it on the new build and carry again"
        ),
        "the answer names the machine whose node couldn't say"
    );
}
