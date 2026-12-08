//! The node's socket, asked as the portal asks it: a watch of its cells
//! heard whole and then mended by each change, a node that hangs up said
//! once and heard again, one session got by its id, one of several
//! cells asked in a row told apart from a node that isn't answering,
//! and since when the cells that need Joel have, read from its sessions.

mod support;

use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use portal::cells;
use portal::node::{self, Heard, Named, Node};
use portal::reach::{self, Reach};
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
fn heard(told: &Receiver<Heard>, what: &str) -> Heard {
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
    // the one, and the stand-in gives what it is asked for: every
    // field where none is named.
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
        json!({"key": "session:id-GATE01", "kind": "session",
            "wants": {"since": "2026-12-08T09:30:00.250Z"}})
    );
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    // The mirror's session says no time, and the room at rest doesn't
    // need him, whatever its session wants.
    let read = [(
        "GATE01".to_owned(),
        "2026-12-08T09:30:00.250000000".to_owned(),
    )];
    assert_eq!(reach::waits(&node, &held), Some(cells::Waits::from(read)));
    // A node that isn't there gives none, which isn't waits read as
    // empty; and where no cell needs him none is asked for.
    let folder = Folder::new();
    let nowhere = Node {
        socket: folder.0.join("node.sock"),
        realm: None,
    };
    assert_eq!(reach::waits(&nowhere, &held), None);
    let resting = start(json!([gate("quiet")]), json!({}));
    let held = node::cells(&node_of(&resting), |_| {}).expect("the stand-in answers");
    assert_eq!(reach::waits(&nowhere, &held), Some(cells::Waits::new()));
    // An answer with no list of them is no word that none says a time.
    let unlisting = start(
        json!([gate("needs-you")]),
        json!({"key": "session:id-GATE01", "unlisted": true}),
    );
    let node = node_of(&unlisting);
    let failure = node::waits(&node).expect_err("it read waits out of no list");
    assert_eq!(failure.code(), Exit::Refused.code(), "{failure:?}");
    let held = node::cells(&node, |_| {}).expect("the stand-in answers");
    assert_eq!(reach::waits(&node, &held), None);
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
