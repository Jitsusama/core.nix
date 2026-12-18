//! The node's socket, asked as the portal asks it: a watch of its cells
//! heard whole and then mended by each change, a node that hangs up said
//! once and heard again, one session got by its id, one of several
//! cells asked in a row told apart from a node that isn't answering,
//! since when the cells that need Joel have, read from its sessions,
//! how each session stands, read from them too and on its thread,
//! what every cell keeps above its prompt, read from them too,
//! one session watched while its cell is looked at and no longer,
//! a cell closed by the steer only its person sends, and the session
//! that holds new work found among its sessions.
//!
//! Long because every ask is tried here against the one stand-in node,
//! an ask at a time.

mod support;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use portal::cells;
use portal::crossing::here::{Here, Known};
use portal::lines;
use portal::looks::answer::{Answer, Names, Pick};
use portal::node::machine::Here as Machine;
use portal::node::{self, Heard, Named, Node};
use portal::reach::{self, Reach, Sprouting};
use portal::sprout::{Road, Started};
use serde_json::{Value, json};
use support::{Folder, cell, start};
use terminal_kit::Exit;
use test_pace::Timed;

fn gate(standing: &str) -> Value {
    cell("GATE01", "π - Gate on a Room - core.nix", standing)
}

/// How long an idle host may take over any one step, the longest of
/// which waits out the node's own five seconds, or its two before it's
/// asked again.
const PATIENCE: Duration = Duration::from_secs(20);

/// The next thing heard of the node, which the test calls `what`.
fn heard<Said>(told: &Receiver<Said>, what: &str) -> Said {
    let started = Timed::start();
    loop {
        if let Ok(heard) = told.recv_timeout(Duration::from_millis(200)) {
            return heard;
        }
        assert!(
            started.within(PATIENCE),
            "{what} never came: it {}",
            started.said(PATIENCE)
        );
    }
}

fn node_of(stand_in: &support::StandIn) -> Node {
    Node {
        socket: stand_in.socket.clone(),
        realm: None,
    }
}

#[test]
fn the_cells_are_heard_whole_and_then_each_change_mends_them() {
    let stand_in = start(json!([gate("moving")]), json!({}));
    let (tell, told) = mpsc::channel();
    let mut held = node::cells(&node_of(&stand_in), move |heard| {
        let _ = tell.send(heard);
    })
    .expect("the stand-in answers");
    assert_eq!(cells::wanting(&held), (0, 0));
    stand_in
        .say
        .send(json!({"changed": [{"key": "cell:GATE01", "standing": "needs-you"}]}))
        .expect("the stand-in hears");
    let Heard::Answer(answer) = heard(&told, "the change") else {
        panic!("the node went silent");
    };
    held.took(&answer);
    assert_eq!(cells::wanting(&held), (1, 0));
    assert_eq!(
        cells::at(&held, "GATE01").expect("still held").name,
        "Gate on a Room",
        "a change lost a field it didn't name"
    );
}

#[test]
fn a_node_that_hangs_up_is_said_silent_and_heard_again_whole() {
    let stand_in = start(json!([gate("stuck")]), json!({}));
    let (tell, told) = mpsc::channel();
    let mut held = node::cells(&node_of(&stand_in), move |heard| {
        let _ = tell.send(heard);
    })
    .expect("the stand-in answers");
    assert_eq!(cells::wanting(&held), (0, 1));
    // While it's away one cell goes and another comes, needing him.
    let now = cell("MIRROR", "π - The Mirror Builds - world", "needs-you");
    stand_in
        .say
        .send(json!({"holds": [now]}))
        .expect("the stand-in hears");
    stand_in.say.send(Value::Null).expect("the stand-in hears");
    assert!(
        matches!(heard(&told, "its hanging up"), Heard::Silent),
        "its hanging up wasn't said first"
    );
    let Heard::Answer(answer) = heard(&told, "the node asked again") else {
        panic!("the node went silent twice");
    };
    held.took(&answer);
    assert_eq!(
        cells::wanting(&held),
        (1, 0),
        "what it said on answering again didn't stand for all that was held"
    );
    assert!(
        cells::at(&held, "GATE01").is_none(),
        "a cell that went while the node was away is still held"
    );
}

#[test]
fn a_node_that_takes_the_connection_and_says_nothing_isn_t_waited_on_for_ever() {
    let folder = Folder::new();
    let socket = folder.0.join("node.sock");
    // Nothing ever takes what connects here, so nothing is ever said.
    let _listener = UnixListener::bind(&socket).expect("a socket to say nothing on");
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        let node = Node {
            socket,
            realm: None,
        };
        let _ = tell.send(node::cells(&node, |_| {}).map(|_| ()));
    });
    let started = Timed::start();
    loop {
        if let Ok(asked) = told.recv_timeout(Duration::from_millis(200)) {
            let failure = asked.expect_err("a node that said nothing was taken as answering");
            assert_eq!(failure.code(), Exit::Unavailable.code());
            break;
        }
        assert!(
            started.within(PATIENCE),
            "a silent node was still waited on: it {}",
            started.said(PATIENCE)
        );
    }
}

/// Waits until the stand-in counts `open` watches of a session.
fn watches(stand_in: &support::StandIn, open: usize, what: &str) {
    let started = Timed::start();
    while stand_in.watches().1 != open {
        assert!(
            started.within(PATIENCE),
            "{what}: it {}",
            started.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Two sessions, each saying what it does now.
fn two_that_say_now() -> Value {
    json!([
        {"key": "session:id-GATE01", "held": "h1",
            "presence": {"strip": {"now": {"text": "Cutting the gate"}}}},
        {"key": "session:id-MIRROR", "held": "h2",
            "presence": {"strip": {"now": {"text": "Polishing the glass"}}}},
    ])
}

#[test]
fn a_session_watched_is_heard_whole_and_at_each_change_until_the_watch_is_dropped() {
    let stand_in = start(json!([]), two_that_say_now());
    let (tell, told) = mpsc::channel();
    let watched = node::watching(&node_of(&stand_in), "id-MIRROR", move |session| {
        let _ = tell.send(session);
    })
    .expect("the stand-in listens");
    let now = |session: Option<Value>| {
        let session = session.expect("the node holds it");
        (
            session["held"].clone(),
            session["presence"]["strip"]["now"]["text"].clone(),
        )
    };
    assert_eq!(
        now(heard(&told, "the session whole")),
        (json!("h2"), json!("Polishing the glass")),
        "it wasn't the session asked for"
    );
    let strip = json!({"strip": {"now": {"text": "The glass is clear"}}});
    let change = json!({"changed": [{"key": "session:id-MIRROR", "presence": strip}]});
    stand_in
        .say
        .send(json!({ "tells": change }))
        .expect("the stand-in hears");
    assert_eq!(
        now(heard(&told, "the change")),
        (json!("h2"), json!("The glass is clear")),
        "a change wasn't mended into the session held"
    );
    watches(&stand_in, 1, "the node never held one watch");
    // Dropped, the watch is shut at the node and says nothing more:
    // what hears it has gone with its thread.
    drop(watched);
    watches(&stand_in, 0, "the node still holds a watch nobody reads");
    let started = Timed::start();
    loop {
        match told.recv_timeout(Duration::from_millis(200)) {
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => assert!(
                started.within(PATIENCE),
                "the dropped watch's thread never went: it {}",
                started.said(PATIENCE)
            ),
            Ok(more) => panic!("a watch that was dropped said something more: {more:?}"),
        }
    }
}

#[test]
fn a_watch_the_node_ends_or_holds_nothing_for_says_so() {
    let stand_in = start(json!([]), two_that_say_now());
    let (tell, told) = mpsc::channel();
    let hears = move |session: Option<Value>| {
        let _ = tell.send(session.map(|session| session["held"].clone()));
    };
    let _watched = node::watching(&node_of(&stand_in), "id-GATE01", hears.clone())
        .expect("the stand-in listens");
    assert_eq!(
        heard(&told, "the session whole"),
        Some(json!("h1")),
        "it wasn't the session asked for"
    );
    // The node hangs the watch up, as it does when it starts again.
    stand_in
        .say
        .send(json!({ "tells": null }))
        .expect("the stand-in hears");
    assert_eq!(heard(&told, "the watch's end"), None, "its end wasn't said");
    // A watch the node refuses on is said ended, and is shut at the
    // node though what holds it hasn't been dropped: the node isn't
    // left saying changes to nobody.
    let _refused = node::watching(&node_of(&stand_in), "id-MIRROR", hears.clone())
        .expect("the stand-in listens");
    assert_eq!(heard(&told, "the mirror whole"), Some(json!("h2")));
    let refusal = json!({"error": "the watch is no longer held"});
    stand_in
        .say
        .send(json!({ "tells": refusal }))
        .expect("the stand-in hears");
    assert_eq!(heard(&told, "the refusal"), None, "a refusal wasn't said");
    watches(
        &stand_in,
        0,
        "a watch given up on is still open at the node",
    );
    // A session the node doesn't hold is said as nothing, at once.
    let _unheld =
        node::watching(&node_of(&stand_in), "id-NOBODY", hears).expect("the stand-in listens");
    assert_eq!(heard(&told, "nothing held"), None, "nothing was a session");
    // And where nothing listens no watch opens, which a window that
    // looks at a cell there is told as its session not being said.
    let nowhere = Node {
        socket: stand_in.socket.with_extension("gone"),
        realm: None,
    };
    assert!(
        node::watching(&nowhere, "id-GATE01", |_| {}).is_err(),
        "a watch opened on no node"
    );
    let reach = Reach {
        node: nowhere,
        socket: None,
    };
    let (tell, told) = mpsc::channel();
    let looks = reach::looking(reach, move |answered| {
        let _ = tell.send(format!("{answered:?}"));
    });
    let gate = cells::at(&held_of("GATE01"), "GATE01").expect("it's held");
    looks.send(Some(gate)).expect("the thread listens");
    assert_eq!(
        heard(&told, "that nothing was seen"),
        r#"Seen("id-GATE01", None)"#,
        "a look at no node wasn't answered"
    );
}

#[test]
fn one_cell_is_watched_at_a_time_and_none_once_the_finder_looks_away() {
    let stand_in = start(json!([]), two_that_say_now());
    let reach = Reach {
        node: node_of(&stand_in),
        socket: None,
    };
    let (tell, told) = mpsc::channel();
    let looks = reach::looking(reach, move |answered| {
        let reach::Answered::Seen(id, session) = answered else {
            panic!("a look was answered with {answered:?}");
        };
        let now = session.map(|session| session["presence"]["strip"]["now"]["text"].clone());
        let _ = tell.send((id, now));
    });
    let looked = |address: &str| {
        let cell = cells::at(&held_of(address), address).expect("it's held");
        looks.send(Some(cell)).expect("the thread listens");
    };
    looked("GATE01");
    assert_eq!(
        heard(&told, "the gate's session"),
        ("id-GATE01".to_owned(), Some(json!("Cutting the gate"))),
        "the cell looked at wasn't the one seen"
    );
    // The choice moves: the gate's watch is shut as the mirror's opens.
    looked("MIRROR");
    assert_eq!(
        heard(&told, "the mirror's session"),
        ("id-MIRROR".to_owned(), Some(json!("Polishing the glass"))),
        "the cell looked at next wasn't the one seen"
    );
    watches(
        &stand_in,
        1,
        "the node holds a watch for each cell looked at",
    );
    // The finder goes: no session is watched.
    looks.send(None).expect("the thread listens");
    watches(&stand_in, 0, "the node still holds a watch with no finder");
    // And a window that closes leaves none either.
    looked("GATE01");
    let _ = heard(&told, "the gate's session again");
    drop(looks);
    watches(
        &stand_in,
        0,
        "the node holds a watch for a window that closed",
    );
}

/// The cells held where the node says one at `address`.
fn held_of(address: &str) -> daemon_serve::watch::Held {
    let mut held = daemon_serve::watch::Held::default();
    held.took(&json!({"records": [cell(address, "π - A Cell - world", "moving")]}));
    held
}

#[test]
fn a_session_is_got_by_its_id() {
    let stand_in = start(json!([]), json!({"key": "session:s1", "held": "h1"}));
    let session = node::session(&node_of(&stand_in), "s1").expect("the stand-in holds it");
    assert_eq!(session["held"], "h1");
    let other = node::session(&node_of(&stand_in), "s2").expect_err("no session is s2");
    assert_eq!(other.code(), Exit::NotFound.code());
}

#[test]
fn a_session_the_node_refuses_to_say_is_said_refused_with_its_own_words() {
    let unsaid = json!({"key": "session:s1", "refused": "not yours to read"});
    let stand_in = start(json!([]), unsaid);
    let refused = node::session(&node_of(&stand_in), "s1").expect_err("the node refused it");
    assert_eq!(
        refused.code(),
        Exit::Refused.code(),
        "a node that answered no was taken for one not answering"
    );
    let said = refused.json(false).to_string();
    assert!(
        said.contains("refused to say session s1")
            && said.contains("it answered: not yours to read\""),
        "the refusal doesn't carry the node's own words, and only them: {said}"
    );
}

#[test]
fn a_cell_asked_among_several_is_told_apart_from_a_node_that_isn_t_answering() {
    let held = json!([
        gate("needs-you"),
        cell("MIRROR", "π - The Mirror Builds - world", "needs-you"),
        cell("FAR001", "π - A Room Far Off - world", "needs-you"),
        cell("GONE01", "π - A Room Long Gone - world", "needs-you"),
    ]);
    let sessions = json!([
        {"key": "session:id-GATE01", "held": "h1", "here": true,
            "attach": ["sh", "-c", "true"]},
        {"key": "session:id-MIRROR", "refused": "not yours to read"},
        {"key": "session:id-FAR001", "held": "h3", "here": false, "state": "unreachable"},
    ]);
    let stand_in = start(held, sessions);
    let node = node_of(&stand_in);
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    let at = |address: &str| cells::at(&held, address).expect("the node holds it");
    let reach = Reach { node, socket: None };
    let joined = reach
        .joins(&at("GATE01"))
        .expect("the node answered")
        .expect("a session held here is joined");
    assert_eq!(joined, ["sh", "-c", "true"]);
    // Each of these is said of its own cell, by a node that answered:
    // one it won't say, one on a machine out of reach, one it doesn't
    // hold. None says anything of the cell asked next.
    for (address, exit) in [
        ("MIRROR", Exit::Refused),
        ("FAR001", Exit::Unavailable),
        ("GONE01", Exit::NotFound),
    ] {
        let refused = reach
            .joins(&at(address))
            .unwrap_or_else(|silent| {
                panic!("{address} was taken for the node's silence: {silent:?}")
            })
            .expect_err("nothing joins it");
        assert_eq!(refused.code(), exit.code(), "{address}");
    }
    // A socket nothing listens on is the node's own silence, which
    // every cell asked after would only say again.
    let folder = Folder::new();
    let nowhere = Reach {
        node: Node {
            socket: folder.0.join("node.sock"),
            realm: None,
        },
        socket: None,
    };
    let silent = nowhere
        .joins(&at("GATE01"))
        .expect_err("a node that isn't there was taken as answering");
    assert_eq!(silent.code(), Exit::Unavailable.code());
}

#[test]
fn since_when_the_cells_that_need_him_have_is_read_from_the_node_s_sessions() {
    let held = json!([
        gate("needs-you"),
        cell("MIRROR", "π - The Mirror Builds - world", "needs-you"),
        cell("QUIET1", "π - A Room at Rest - world", "quiet"),
    ]);
    // A session's record is hundreds of fields; the node is asked for
    // its wait and what its want points him at, and the stand-in
    // gives what it is asked for: every field where none is named.
    let sessions = json!([
        {"key": "session:id-GATE01", "held": "h1",
            "wants": {"kind": "question", "since": "2026-12-08T09:30:00.250Z", "said": "Which?"}},
        {"key": "session:id-MIRROR", "wants": {"kind": "question", "said": "Which?"}},
        {"key": "session:id-QUIET1", "wants": {"since": "2026-12-08T08:00:00Z"}},
    ]);
    let stand_in = start(held, sessions);
    let node = node_of(&stand_in);
    let listed = node::waits(&node).expect("the stand-in lists them");
    assert_eq!(
        listed[0],
        json!({"key": "session:id-GATE01", "kind": "session", "wants": {"kind": "question",
            "since": "2026-12-08T09:30:00.250Z", "said": "Which?"}})
    );
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    // The mirror's session says no time, and the room at rest doesn't
    // need him, whatever its session wants.
    let read = [(
        "GATE01".to_owned(),
        "2026-12-08T09:30:00.250000000".to_owned(),
    )];
    let since = |node: &Node, held: &_| reach::waits(node, held).map(|read| read.0);
    assert_eq!(since(&node, &held), Some(cells::Waits::from(read)));
    // No node gives none, not waits read as empty; none is asked where none needs him.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert_eq!(since(&nowhere, &held), None);
    let resting = start(json!([gate("quiet")]), json!({}));
    let held = node::cells(&node_of(&resting), |_| {}).expect("the stand-in answers");
    assert_eq!(since(&nowhere, &held), Some(cells::Waits::new()));
    // An answer with no list of them is no word that none says a time.
    let unlisting = start(
        json!([gate("needs-you")]),
        json!({"key": "session:id-GATE01", "unlisted": true}),
    );
    let node = node_of(&unlisting);
    let failure = node::waits(&node).expect_err("it read waits out of no list");
    assert_eq!(failure.code(), Exit::Refused.code(), "{failure:?}");
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    assert_eq!(since(&node, &held), None);
}

#[test]
fn what_every_cell_keeps_above_its_prompt_is_read_from_the_node_s_sessions() {
    let held = json!([
        gate("moving"),
        cell("MIRROR", "π - The Mirror Builds - world", "quiet"),
    ]);
    // The node is asked for the lines and what a session did alone,
    // whatever else it holds, and one that keeps neither is listed by
    // its key.
    let strip = json!({"now": {"text": "Reading the room's log", "at": 1}});
    let events = json!([{"at": "2026-12-08T20:09:00Z", "what": "merge",
        "where": "github:rooms/core.nix", "title": "Let the Gate Open Once"}]);
    let sessions = json!([
        {"key": "session:id-GATE01", "held": "h1", "events": events,
            "presence": {"strip": strip, "seat": "the first"}},
        {"key": "session:id-MIRROR", "held": "h2"},
    ]);
    let stand_in = start(held, sessions);
    let node = node_of(&stand_in);
    let listed = node::lines(&node).expect("the stand-in lists them");
    let wanted = [
        json!({"key": "session:id-GATE01", "kind": "session", "events": events,
            "presence": {"strip": strip}}),
        json!({"key": "session:id-MIRROR", "kind": "session"}),
    ];
    assert_eq!(
        listed, wanted,
        "more of a session than its lines and what it did, or less"
    );
    // What it lists is what each cell says, under the cell.
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    let under = lines::among(&cells::sessions(&held), &listed, &cells::wants(&held), &[]);
    let said: Vec<(&str, &str)> = under
        .iter()
        .flat_map(|(cell, lines)| {
            lines
                .iter()
                .map(|line| (cell.address.as_str(), &*line.says))
        })
        .collect();
    let wanted = [
        ("GATE01", "  now       Reading the room's log"),
        ("GATE01", "  merged    Let the Gate Open Once  core.nix"),
    ];
    assert_eq!(said, wanted, "what the cell says and did");
    // That stand-in was given nothing murmured and refused to list
    // any, as a node from before the kind does: its sessions' lines
    // stood. A node that holds what its cells murmured lists that
    // after its sessions, cut to who said each, its words and when.
    let murmur = json!({"key": "murmur:GATE01:1765224000", "writer": "GATE01",
        "machine": "skiff", "at": 1_765_224_000, "text": "The gate opens once"});
    let murmuring = start(
        json!([gate("moving")]),
        json!([{"key": "session:id-GATE01", "held": "h1"}, murmur]),
    );
    let listed = node::lines(&node_of(&murmuring)).expect("the stand-in lists both");
    let wanted = [
        json!({"key": "session:id-GATE01", "kind": "session"}),
        json!({"key": "murmur:GATE01:1765224000", "kind": "murmur", "writer": "GATE01",
            "at": 1_765_224_000, "text": "The gate opens once"}),
    ];
    assert_eq!(listed, wanted, "its sessions, then what was murmured");
    // A node that isn't there, or lists nothing, says no lines: which
    // isn't every cell saying nothing.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert_eq!(node::lines(&nowhere), None, "a node that isn't there");
    let unlisting = start(
        json!([gate("moving")]),
        json!({"key": "session:id-GATE01", "unlisted": true}),
    );
    assert_eq!(node::lines(&node_of(&unlisting)), None, "no list at all");
}

#[test]
fn the_session_that_holds_a_start_is_found_among_the_node_s_sessions() {
    // The stand-in gives what it is asked for, as it does the waits:
    // each session's hold and machine, and nothing else of it.
    let sessions = json!([
        {"key": "session:id-GATE01", "held": "h1", "machine": "kestrel",
            "here": true, "presence": {"cwd": "/home/joel/src/core.nix"},
            "wants": {"kind": "question", "said": "Which?"}},
        {"key": "session:id-MIRROR", "machine": "kestrel"},
    ]);
    let mirror = cell("MIRROR", "π - The Mirror Builds - world", "quiet");
    let stand_in = start(json!([gate("quiet"), mirror]), sessions);
    let node = node_of(&stand_in);
    let listed = node::holds(&node).expect("the stand-in lists them");
    assert_eq!(
        listed[0],
        json!({"key": "session:id-GATE01", "kind": "session",
            "held": "h1", "machine": "kestrel"})
    );
    // Asked which session holds a start, its thread says the one, and none for a hold none names.
    let (tell, told) = mpsc::channel();
    let reach = Reach { node, socket: None };
    let asks = reach::sprouting(reach, move |answered| {
        // A test that has ended hears nothing more.
        let _ = tell.send(answered);
    });
    let started = |held: &str| Started {
        machine: "kestrel".to_owned(),
        held: held.to_owned(),
        address: None,
        by: Road::Command,
    };
    for (held, holder) in [("h1", Some("id-GATE01")), ("h2", None)] {
        let find = Sprouting::Find(started(held));
        asks.send(find).expect("the thread is there");
        let reach::Answered::Held(of, by) = heard(&told, "which session holds it") else {
            panic!("a hold was answered with something else");
        };
        assert_eq!((of, by.as_deref()), (started(held), holder));
    }
    // A node that isn't there lists none, which isn't that none holds it.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert_eq!(node::holds(&nowhere), None);
}

#[test]
fn how_every_session_stands_is_read_from_the_node_s_sessions() {
    // The stand-in gives what it is asked for: each session's state,
    // its machine, when its record last changed, since when its
    // machine hasn't been reached, whether its node brings it
    // back, whole, when its run began, and the address it went by,
    // and nothing else of it.
    let since = 1_796_731_020_000_i64;
    let began = "2026-12-08T11:40:00.000Z";
    let returning = json!({"state": "waits", "was": "h1",
        "why": "its start was refused for now, and it is asked again"});
    let sessions = json!([
        {"key": "session:id-GATE01", "state": "ended", "machine": "kestrel",
            "at": "2026-12-08T11:48:00.000Z", "held": "h1", "address": "GATE01",
            "returning": returning,
            "presence": {"cwd": "/home/joel/src/core.nix", "began": began}},
        {"key": "session:id-MIRROR", "state": "unreachable", "machine": "room-7",
            "presence": {"unreachableSince": since, "cwd": "/world"}},
    ]);
    let stand_in = start(json!([gate("quiet")]), sessions);
    let node = node_of(&stand_in);
    let listed = node::states(&node).expect("the stand-in lists them");
    let ended = json!({"key": "session:id-GATE01", "kind": "session",
        "state": "ended", "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z",
        "address": "GATE01", "returning": returning,
        "presence": {"began": began}});
    let unreached = json!({"key": "session:id-MIRROR", "kind": "session",
        "state": "unreachable", "machine": "room-7",
        "presence": {"unreachableSince": since}});
    assert_eq!(listed, [ended, unreached], "each cut to how it stands");
    // Asked on its thread, the window is answered the same list,
    // and nothing of a node that isn't there, which isn't that no
    // session ended.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert_eq!(node::states(&nowhere), None);
    for (node, said) in [(node, Some(listed)), (nowhere, None)] {
        let (tell, told) = mpsc::channel();
        let reach = Reach { node, socket: None };
        let asks = reach::asking(reach, move |answered| {
            // A test that has ended hears nothing more.
            let _ = tell.send(answered);
        });
        asks.send(reach::Asked::States)
            .expect("the thread is there");
        let reach::Answered::States(states) = heard(&told, "how they stand") else {
            panic!("how they stand was answered with something else");
        };
        assert_eq!(states, said);
    }
}

/// A node that answers the hello and then whatever is asked after it
/// as `answers` says, handing the test each thing so asked. It lives
/// as long as the folder given with it.
fn answering(answers: fn(&Value) -> Value) -> (Folder, Node, Receiver<Value>) {
    let folder = Folder::new();
    let socket = folder.0.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a socket to stand in on");
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let asks = BufReader::new(stream.try_clone().expect("its other end"));
            for ask in asks.lines().map_while(Result::ok) {
                let asked: Value = serde_json::from_str(&ask).expect("an ask is JSON");
                let answer = if asked["ask"] == "hello" {
                    json!({"id": asked["id"], "version": 1, "domain": "node"})
                } else {
                    // A test that reads no asks has let this go.
                    let _ = tell.send(asked.clone());
                    answers(&asked)
                };
                if writeln!(stream, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    let node = Node {
        socket,
        realm: None,
    };
    (folder, node, told)
}

#[test]
fn the_sessions_that_ended_for_good_are_watched_and_a_node_without_the_kind_holds_none() {
    let (_folder, node, asked) = answering(|asked| {
        let end = json!({"key": "end:id-GATE01", "kind": "end", "session": "id-GATE01"});
        json!({"id": asked["id"], "records": [end]})
    });
    let held = node::ends(&node, |_| {}).expect("the node holds its ends");
    assert!(
        held.get("end:id-GATE01").is_some(),
        "its first answer isn't held"
    );
    let watch = json!({"id": 2, "ask": "watch", "kind": "end"});
    assert_eq!(heard(&asked, "the watch"), watch, "asked otherwise");
    // A node from before the kind refuses it, in these words of a
    // room's node on 11 December 2026, and that is no word that
    // nothing ended.
    let (_folder, node, _asked) = answering(|asked| {
        let refused = json!({"code": "unknown-kind", "message": "this node holds no \"end\""});
        json!({"id": asked["id"], "error": refused})
    });
    assert!(
        node::ends(&node, |_| {}).is_none(),
        "a node that refused the kind was taken to hold no ends"
    );
}

#[test]
fn a_choice_he_picked_is_his_answer_s_steer_with_the_choice_s_value_whole() {
    let (_folder, node, told) =
        answering(|asked| json!({"id": asked["id"], "steered": {"machine": "skiff"}}));
    let picked = Pick::Choice {
        value: " keep\tit".to_owned(),
        label: "Keep It".to_owned(),
    };
    let answer = Answer {
        address: "gate01".to_owned(),
        names: Names::Look("L7".to_owned()),
        raised: Some(4),
        picked: Some(Box::new(picked)),
    };
    let talk = node::saw(&node, &answer, 1_796_731_200).expect("the node hands it on");
    // The steer that says he saw a look, with the choice's value in
    // that word's place letter for letter, and never its label.
    let steer = json!({"act": "answer", "look": "L7", "from": "joel", "id": talk,
        "at": "2026-12-08T12:00:00.000Z", "value": " keep\tit", "raised": 4});
    assert_eq!(
        heard(&told, "the steer"),
        json!({"id": 2, "ask": "steer", "address": "GATE01", "steer": steer, "surface": "portal"})
    );
}

#[test]
fn a_cell_is_closed_by_its_person_s_steer_and_a_refusal_is_said_in_the_node_s_words() {
    let (_folder, node, told) =
        answering(|asked| json!({"id": asked["id"], "steered": {"machine": "skiff"}}));
    node::close(&node, "gate01").expect("the node hands it on");
    // The steer his launcher's Close sends, to the address as the
    // node spells one, and from nobody but him.
    assert_eq!(
        heard(&told, "the steer"),
        json!({"id": 2, "ask": "steer", "address": "GATE01", "surface": "portal",
            "steer": {"act": "close", "from": "joel"}})
    );
    let (_folder, node, _told) = answering(|asked| {
        daemon_serve::asks::error(&asked["id"], "refused", "only its person closes it")
    });
    let refused = node::close(&node, "GATE01").expect_err("the node refused it");
    assert_eq!(
        refused.code(),
        Exit::Refused.code(),
        "a node that answered no was taken for one not answering"
    );
    assert_eq!(refused.what, "the node refused to close GATE01");
    assert_eq!(
        refused.why.as_deref(),
        Some("it answered: only its person closes it")
    );
    // A node that isn't there has closed nothing, and is said as
    // one not answering, which a refusal isn't.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    let silent = node::close(&nowhere, "GATE01").expect_err("nothing listens there");
    assert_eq!(silent.code(), Exit::Unavailable.code());
}

#[test]
fn a_recall_is_asked_as_the_node_takes_one_and_a_node_without_the_word_is_told_apart() {
    use portal::node::Unrecalled;
    let (_folder, node, told) = answering(
        |asked| json!({"id": asked["id"], "recalled": [], "unread": [asked["sessions"][0]["id"]]}),
    );
    let sessions = [json!({"id": "s1", "all": ["keys"], "any": []})];
    let answer = node::recall(&node, &sessions, 20, 5000).expect("the node answers");
    assert_eq!(
        heard(&told, "the recall"),
        json!({"id": 2, "ask": "recall", "sessions": sessions, "most": 20, "within": 5000}),
        "the ask isn't what a node takes for a recall"
    );
    assert_eq!(answer["unread"], json!(["s1"]), "the node's answer whole");
    // A node from before the word is told from one that refused
    // this ask, and from one that isn't there.
    let (_folder, node, _told) =
        answering(|asked| daemon_serve::asks::error(&asked["id"], "unknown-ask", "no such ask"));
    let unknown = node::recall(&node, &sessions, 20, 5000);
    assert_eq!(unknown, Err(Unrecalled::Unknown), "a node before the word");
    let (_folder, node, _told) =
        answering(|asked| daemon_serve::asks::error(&asked["id"], "refused", "not his login"));
    let refused = node::recall(&node, &sessions, 20, 5000);
    assert_eq!(refused, Err(Unrecalled::Unsaid), "a node that refused");
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    let silent = node::recall(&nowhere, &sessions, 20, 5000);
    assert_eq!(silent, Err(Unrecalled::Unsaid), "nothing listens there");
}

#[test]
fn what_s_typed_is_asked_of_the_node_on_a_thread_and_its_answer_told_with_the_ask() {
    use portal::far::{Ask, Far, Told};
    let (_folder, node, told) = answering(|asked| {
        let line = json!({"entry": "e1", "nth": 2, "who": "model", "text": "The keys are cut."});
        let id = &asked["sessions"][0]["id"];
        json!({"id": asked["id"], "recalled": [{"id": id, "lines": [line], "older": 0}]})
    });
    let reach = Reach { node, socket: None };
    let (tell, answers) = mpsc::channel();
    let asks = reach::recalling_afar(reach, move |answered| {
        let _ = tell.send(answered);
    });
    let mirror = cells::at(&held_of("MIRROR"), "MIRROR").expect("it's held");
    let unlogged = [mirror.session.clone()];
    let ask = |typed: &str| {
        Ask::of(std::slice::from_ref(&mirror), &unlogged, typed, |_| {
            String::new()
        })
        .expect("a session to ask of")
    };
    // Typed a letter at a time, it is asked once, for the last.
    for typed in ["k", "ke", "keys"] {
        asks.send(ask(typed)).expect("the thread listens");
    }
    let recall = heard(&told, "the recall");
    assert_eq!(recall["ask"], "recall", "what the node was asked");
    let sought = json!([{"id": mirror.session, "all": ["keys"], "any": []}]);
    assert_eq!(recall["sessions"], sought, "the words he stopped at");
    assert_eq!(recall["most"], 20, "as many lines as a cell lists");
    assert_eq!(recall["within"], 5000, "how long its reader is given");
    let reach::Answered::Far(asked, answer) = heard(&answers, "its answer") else {
        panic!("a recall was answered with something else");
    };
    assert_eq!(asked, ask("keys"), "the answer names what was asked");
    let mut far = Far::default();
    far.told(asked, answer.clone());
    let here = portal::wrote::Written::new();
    let read = far.beside(here, std::slice::from_ref(&mirror), "keys");
    let wrote = &read[&mirror.session];
    assert_eq!(wrote[0].words, "The keys are cut.", "the line it found");
    assert_eq!(wrote[0].at, "e1 2", "by its entry and which line of it");
    assert_ne!(answer, Told::Unknown, "the node knows the word");
    assert!(
        told.recv_timeout(Duration::from_millis(300)).is_err(),
        "a letter typed on the way was asked of the node too"
    );
}

#[test]
fn a_cell_s_session_is_read_just_before_it_is_closed_and_no_read_stops_the_close() {
    // What brings a closed cell back is in its session's record,
    // which the node may hold no more once the session has ended.
    let (_folder, node, told) = answering(|asked| {
        if asked["ask"] == "get" {
            let gate = json!({"key": "session:id-GATE01", "here": true,
                "presence": {"cwd": "/home/joel/notes"}});
            json!({"id": asked["id"], "records": [gate]})
        } else {
            json!({"id": asked["id"], "steered": {"machine": "skiff"}})
        }
    });
    let gate = cells::at(&held_of("GATE01"), "GATE01").expect("it's held");
    let reach = Reach { node, socket: None };
    let session = reach.closes(&gate).expect("the node hands it on");
    assert_eq!(
        session.map(|session| session["presence"]["cwd"].clone()),
        Some(json!("/home/joel/notes"))
    );
    assert_eq!(
        heard(&told, "the read")["keys"],
        json!(["session:id-GATE01"])
    );
    assert_eq!(heard(&told, "the steer")["ask"], "steer");
    // A node that won't say the session closes the cell all the same.
    let (_folder, node, told) = answering(|asked| {
        if asked["ask"] == "get" {
            daemon_serve::asks::error(&asked["id"], "refused", "not yours to read")
        } else {
            json!({"id": asked["id"], "steered": {"machine": "skiff"}})
        }
    });
    let reach = Reach { node, socket: None };
    assert_eq!(reach.closes(&gate).map_err(|no| no.what), Ok(None));
    heard(&told, "the read");
    assert_eq!(heard(&told, "the steer")["address"], "GATE01");
    // And a refusal to close is the cell's, whatever was read.
    let (_folder, node, _told) = answering(|asked| {
        if asked["ask"] == "get" {
            json!({"id": asked["id"], "records": [{"key": "session:id-GATE01"}]})
        } else {
            daemon_serve::asks::error(&asked["id"], "refused", "only its person closes it")
        }
    });
    let reach = Reach { node, socket: None };
    let refused = reach.closes(&gate).expect_err("the node refused it");
    assert_eq!(refused.code(), Exit::Refused.code());
}

#[test]
fn the_realm_the_node_keeps_is_read_where_none_is_named() {
    let folder = Folder::new();
    std::fs::create_dir_all(folder.0.join("mycelium")).expect("its folder");
    std::fs::write(folder.0.join("mycelium/realm"), "home\n").expect("its realm");
    let node = Named {
        socket: None,
        realm: None,
        runtime: Some("/run/user/1000".into()),
        state: Some(folder.0.clone()),
    }
    .node()
    .expect("the kept realm names it");
    assert_eq!(node.socket, Path::new("/run/user/1000/mycelium/home.sock"));
}

#[test]
fn the_machine_the_node_runs_on_is_the_one_its_list_of_machines_marks_here() {
    // Its machines as a room's node listed them on 12 December
    // 2026, cut to `here` as they are asked for.
    let (_folder, node, asked) = answering(|asked| {
        let machines = json!([
            {"here": false, "key": "machine:kestrel", "kind": "machine"},
            {"here": true, "key": "machine:wren", "kind": "machine"},
        ]);
        json!({"id": asked["id"], "records": machines})
    });
    let named = node::machine::here(&node).expect("the node answers");
    assert_eq!(named, Machine::Named("wren".to_owned()));
    let list = json!({"id": 2, "ask": "list", "kind": "machine", "fields": ["here"]});
    assert_eq!(heard(&asked, "the list"), list, "asked otherwise");
    // One that lists none as its own hasn't measured its own yet,
    // which is told from one that refuses the list and from one
    // that isn't there.
    let (_folder, unmeasured, _asked) = answering(|asked| {
        let other = json!({"here": false, "key": "machine:kestrel", "kind": "machine"});
        json!({"id": asked["id"], "records": [other]})
    });
    let said = node::machine::here(&unmeasured).expect("the node answers");
    assert_eq!(said, Machine::Unmeasured);
    let (_folder, refusing, _asked) = answering(|asked| {
        let refused = json!({"code": "unknown-kind", "message": "this node holds no \"machine\""});
        json!({"id": asked["id"], "error": refused})
    });
    let said = node::machine::here(&refusing).expect("the node answers");
    assert_eq!(said, Machine::Unlisted);
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert!(
        node::machine::here(&nowhere).is_err(),
        "a node that isn't there said which machine it runs on"
    );
}

/// What a node came to say of its machine, waited for.
fn said(here: &Here) -> Known<'_> {
    let started = Timed::start();
    while here.known() == Known::Unsaid {
        assert!(
            started.within(PATIENCE),
            "what the node said of its machine was never kept: it {}",
            started.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(10));
    }
    here.known()
}

/// How often the node of the case below has been asked its machines.
static MEASURING: AtomicUsize = AtomicUsize::new(0);

#[test]
fn a_window_is_told_its_node_s_machine_once_the_node_has_measured_it() {
    // A node in its first minute lists no machine as its own, and
    // is asked again until it does: the third time, here.
    let (_folder, node, asked) = answering(|asked| {
        let here = MEASURING.fetch_add(1, Ordering::SeqCst) >= 2;
        let own = json!({"here": here, "key": "machine:wr\u{1b}en\n", "kind": "machine"});
        json!({"id": asked["id"], "records": [own]})
    });
    let here = Here::asked(node, Duration::from_millis(20));
    assert_eq!(
        here.known(),
        Known::Unsaid,
        "said before the node was heard"
    );
    for nth in ["first", "second", "third"] {
        heard(&asked, &format!("the {nth} ask"));
    }
    // Its name is kept on one line, as a cell's machine is read.
    assert_eq!(said(&here), Known::Named("wren"), "its name as kept");
    // Once named it is asked no more, and a node that refuses the
    // list is asked once and known never to say.
    let quiet = asked.recv_timeout(Duration::from_millis(200));
    assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "asked again");
    let (_folder, refusing, asked) = answering(|asked| {
        let refused = json!({"code": "unknown-kind", "message": "this node holds no \"machine\""});
        json!({"id": asked["id"], "error": refused})
    });
    let unlisted = Here::asked(refusing, Duration::from_millis(20));
    heard(&asked, "its one ask");
    let quiet = asked.recv_timeout(Duration::from_millis(200));
    assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "asked again");
    assert_eq!(said(&unlisted), Known::Unlisted, "a refusal read otherwise");
}
