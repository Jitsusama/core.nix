//! The node's socket, asked as the portal asks it: a watch of its cells
//! heard whole and then mended by each change, a node that hangs up said
//! once and heard again, and one session got by its id.

mod support;

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use portal::cells;
use portal::node::{self, Heard, Named, Node};
use serde_json::{Value, json};
use support::{Folder, cell, start};

fn gate(standing: &str) -> Value {
    cell("GATE01", "π - Gate on a Room - core.nix", standing)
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
    let Ok(Heard::Answer(answer)) = told.recv_timeout(Duration::from_secs(10)) else {
        panic!("the change never came");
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
    stand_in.say.send(Value::Null).expect("the stand-in hears");
    assert!(
        matches!(
            told.recv_timeout(Duration::from_secs(10)),
            Ok(Heard::Silent)
        ),
        "its hanging up wasn't said"
    );
    let Ok(Heard::Answer(answer)) = told.recv_timeout(Duration::from_secs(10)) else {
        panic!("the node was never asked again");
    };
    held.took(&answer);
    assert_eq!(cells::wanting(&held), (0, 1));
}

#[test]
fn a_session_is_got_by_its_id() {
    let stand_in = start(json!([]), json!({"held": "h1"}));
    let session = node::session(&node_of(&stand_in), "s1").expect("the stand-in holds it");
    assert_eq!(session["held"], "h1");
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
