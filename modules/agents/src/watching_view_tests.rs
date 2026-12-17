//! What the node is said of the launcher's view (`in_view.rs`) from a
//! daemon's own socket, a node standing in: the shell's line believed
//! only while a watch holds what it names, the rows of the place shown
//! named as a making moves them, a drawer's cell named beside its
//! place or by a watch of its key, and another machine's node asked
//! what a cell uses only while its page is shown.
//! The loop's turns are taken by the case's own hand.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use serde_json::Value;

use super::tests::{SOCKET, Wired, asker, wired_to};
use super::*;
use crate::in_view::tests::{Node, shows};
use crate::measured::Told;

/// The node's keys of the sessions the cells' rows of `answer` name,
/// sorted as the node is said them.
fn sessions_of(answer: &Value) -> Vec<String> {
    let records = answer["records"].as_array().into_iter().flatten();
    let mut keys: Vec<String> = records
        .filter_map(|record| record["row"]["held"]["session"].as_str())
        .map(|session| format!("session:{session}"))
        .collect();
    keys.sort();
    keys
}

/// The `shows` a node is asked with the id `id`, naming `keys`.
fn said(id: u64, keys: &[String]) -> Value {
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    shows(id, &keys)
}

#[test]
fn the_node_is_said_what_the_shell_says_shown_while_a_watch_holds_it() {
    let node = Node::at("wired");
    let Wired {
        shared,
        mut places,
        heard,
        folder,
    } = wired_to("view", Some(&node.socket()));
    let mut dialled = node.dialled();
    let _hello = dialled.said();
    assert_eq!(
        dialled.said(),
        shows(2, &[]),
        "a daemon starting says that it shows nothing"
    );
    let inputs = places.holding(crate::contract::inputs());
    let mut ask = asker(&folder);

    let taken = ask(json!({"id": "at", "ask": "shown", "place": "cells"}));
    assert_eq!(
        taken,
        json!({"id": "at", "shown": {"place": "cells", "drawer": null}}),
        "the shell's line is answered as it was taken"
    );
    let rows = ask(
        json!({"id": "rows", "ask": "watch", "kind": ["row", "head"],
        "place": "cells"}),
    );
    let cells = sessions_of(&rows);
    assert!(
        cells.len() > 3,
        "the contract's Cells lists cells: {cells:?}"
    );
    assert_eq!(
        dialled.said(),
        said(3, &cells),
        "a place said shown is believed once a watch holds its rows, and the sessions those \
         rows name are said to the node"
    );

    let out = ask(json!({"id": "at", "ask": "shown", "place": "cells",
        "drawer": "drawer:cell:DORY01"}));
    assert_eq!(
        out["shown"]["drawer"], "drawer:cell:DORY01",
        "a drawer out is taken with its place: {out}"
    );
    let mut with_drawer = cells.clone();
    with_drawer.push("session:s-dory01".to_owned());
    with_drawer.sort();
    assert!(
        !cells.contains(&"session:s-dory01".to_owned()),
        "the contract's Cells doesn't list DORY01, which only its drawer names: {cells:?}"
    );
    assert_eq!(
        dialled.said(),
        said(4, &with_drawer),
        "the cell of a drawer out is said too, believed with the place said beside it though \
         no watch names its key"
    );

    // A cell asks him something, so Cells lists it: the loop's making
    // tells the watch a row, and the node is said its session.
    let mut asking = crate::contract::realm()["session"]["s-nets01"].clone();
    asking["key"] = json!("session:s-nets01");
    asking["presence"]["wants"] = json!({"kind": "approval", "title": "May I cast?"});
    assert!(
        !with_drawer.contains(&"session:s-nets01".to_owned()),
        "NETS01 is in no row of the contract's Cells: {with_drawer:?}"
    );
    {
        let mut inputs = written(&inputs);
        inputs.sessions.took(&json!({"changed": [asking]}));
        inputs.stamp(crate::contract::now_ms());
    }
    places.serve(&shared, &read(&inputs));
    // Read on a connection of its own, which holds no watch.
    let listed = asker(&folder)(json!({"id": "now", "ask": "list", "kind": "row",
        "place": "cells"}));
    let mut moved = sessions_of(&listed);
    assert!(
        moved.contains(&"session:s-nets01".to_owned()),
        "the making lists the cell that asks: {moved:?}"
    );
    moved.push("session:s-dory01".to_owned());
    moved.sort();
    assert_eq!(
        dialled.said(),
        said(5, &moved),
        "a making that tells the watch a row says the node the sessions its rows name now"
    );

    drop(ask);
    // Its watches end with its connection, which the loop is stirred
    // for; what the shell said stands, and is believed no more.
    let ended = std::iter::from_fn(|| heard.recv_timeout(Duration::from_secs(10)).ok())
        .any(|_| !shared.watches("row", "cells") && shared.keys_watched().is_empty());
    assert!(ended, "the shell's watches end with its connection");
    assert_eq!(
        dialled.said(),
        shows(6, &[]),
        "a shell that hung up shows nothing, though it never said so"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_drawer_said_with_no_place_is_believed_only_by_a_watch_of_its_key() {
    let node = Node::at("alone");
    let wired = wired_to("alone", Some(&node.socket()));
    let mut dialled = node.dialled();
    let _hello = dialled.said();
    assert_eq!(
        dialled.said(),
        shows(2, &[]),
        "a daemon starting says that it shows nothing"
    );
    let _inputs = wired.places.holding(crate::contract::inputs());
    let mut ask = asker(&wired.folder);

    // A cell found by typing where no place is shown: its drawer is
    // all the shell says.
    let alone = ask(json!({"id": "at", "ask": "shown", "drawer": "drawer:cell:DORY01"}));
    assert_eq!(
        alone["shown"],
        json!({"place": null, "drawer": "drawer:cell:DORY01"}),
        "a drawer is taken with no place beside it"
    );
    let _drawer = ask(json!({"id": "drawer", "ask": "watch", "kind": "drawer",
        "keys": ["drawer:cell:DORY01"]}));
    assert_eq!(
        dialled.said(),
        shows(3, &["session:s-dory01"]),
        "its cell is said once a watch names its key, and the node was said nothing before \
         that: no place stands beside it to believe it by"
    );
    let _ = std::fs::remove_dir_all(&wired.folder);
}

#[test]
fn another_machines_node_is_asked_what_a_cell_uses_only_while_its_page_is_shown() {
    let node = Node::at("far");
    let Wired {
        shared,
        mut places,
        heard,
        folder,
    } = wired_to("far", Some(&node.socket()));
    let mut dialled = node.dialled();
    let _said = (dialled.said(), dialled.said());
    let inputs = places.holding(crate::contract::inputs());
    let mut ask = asker(&folder);

    let _taken = ask(json!({"id": "at", "ask": "shown", "place": "cell/DORY01"}));
    assert!(
        unasked(&node),
        "a page said shown that no watch holds is not believed, and asks nothing"
    );
    let _taken = ask(json!({"id": "at", "ask": "shown", "place": "cells",
        "drawer": "drawer:cell:DORY01"}));
    let _rows = ask(
        json!({"id": "cells", "ask": "watch", "kind": ["row", "head"],
        "place": "cells"}),
    );
    let _drawer = ask(json!({"id": "drawer", "ask": "watch", "kind": "drawer",
        "keys": ["drawer:cell:DORY01"]}));
    assert!(
        unasked(&node),
        "a drawer out asks nothing of its cell's machine, believed and watched as it is"
    );
    let page = json!({"id": "rows", "ask": "watch", "kind": ["row", "head"],
        "place": "cell/DORY01"});
    let before = ask(page).to_string();
    assert!(
        !before.contains("2.00 GB"),
        "DORY01 runs on dory, and nothing says what it uses there yet: {before}"
    );
    assert!(
        unasked(&node),
        "a page only watched asks nothing of another machine"
    );

    let _taken = ask(json!({"id": "at", "ask": "shown", "place": "cell/DORY01"}));
    let mut asked = node.dialled();
    assert_eq!(
        asked.said(),
        json!({"UsesOn": {"machine": "dory", "sessions": ["s-dory01"]}}),
        "once the shell says it shows that page, this machine's node is asked of its cell, \
         by the machine it runs on"
    );
    asked.answers(&json!({"Ok": {"Uses": {"s-dory01": {
        "at": "2026-12-14T12:00:00Z", "since": "2026-12-14T08:00:00Z",
        "cpu_usec": 1, "memory_bytes": 2_000_000_000_u64,
        "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": 2,
        "written_bytes": 3, "processes": 19,
    }}}}));
    // Which sessions are asked of is heard ahead of the answer, and
    // taken as the loop takes it.
    let answered = std::iter::from_fn(|| heard.recv_timeout(Duration::from_secs(10)).ok())
        .filter_map(|heard| match heard {
            Heard::Measured(told) => Some(told),
            _ => None,
        })
        .any(|told| {
            let answer = matches!(&told, Told::Uses(answer) if answer.machine == "dory");
            written(&inputs).measured.hear(told, Instant::now());
            answer
        });
    assert!(answered, "the loop hears what dory's node answered");
    places.serve(&shared, &read(&inputs));
    let after = asker(&folder)(json!({"id": "now", "ask": "list", "kind": "row",
        "place": "cell/DORY01"}))
    .to_string();
    assert!(
        after.contains("2.00 GB"),
        "and its page says the reading dory's node passed on: {after}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_page_under_a_watch_is_told_what_its_cell_uses_as_its_first_reading_comes() {
    let Wired {
        shared,
        mut places,
        heard: _heard,
        folder,
    } = wired_to("pushed", None);
    // TIDE01 held on this machine, by a node that has said nothing yet.
    let inputs = places.holding(crate::contract::inputs_but(|realm| {
        realm["session"]["s-tide01"]["held"] = json!("h-tide01");
        realm["session"]["s-tide01"]["here"] = json!(true);
        realm["uses"] = json!([]);
    }));
    let mut asking = UnixStream::connect(folder.join(SOCKET)).expect("the daemon's socket");
    let waits = Some(Duration::from_secs(10));
    asking.set_read_timeout(waits).expect("a read that ends");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    let watch = json!({"id": "rows", "ask": "watch", "kind": ["row", "head"],
        "place": "cell/TIDE01"});
    writeln!(asking, "{watch}").expect("the watch is asked");
    let mut first = String::new();
    reading.read_line(&mut first).expect("its first answer");
    assert!(
        first.contains("was asked a moment ago") && !first.contains("2.00 GB"),
        "a page first read has no reading yet, and says its node is asked: {first}"
    );
    // The reader's answer, heard and served as the loop does both.
    let record = json!({"held": "h-tide01", "here": true, "machine": "harbour",
        "presence": {"session": "s-tide01"},
        "uses": {"at": "2026-12-14T12:00:00Z", "since": "2026-12-14T08:00:00Z",
            "cpu_usec": 1, "memory_bytes": 2_000_000_000_u64,
            "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": 2,
            "written_bytes": 3, "processes": 19}});
    let reply = json!({"Ok": {"Sessions": [record]}});
    let answer = crate::uses::Answer::of(Some(&reply), Instant::now());
    written(&inputs)
        .measured
        .hear(Told::Uses(answer), Instant::now());
    assert!(
        places.serve_moved(&shared, &read(&inputs)),
        "a reading heard owes the places a making, with nothing else moved"
    );
    let mut pushed = String::new();
    reading
        .read_line(&mut pushed)
        .expect("a line told on the watch, unasked");
    assert!(
        pushed.contains("2.00 GB"),
        "the watch is told the page's figures the moment the reading is in: {pushed}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// Whether `node` was dialled by nothing new, given long enough for
/// an asker that didn't wait to have dialled it; one slow to start
/// can only pass this, never fail it.
fn unasked(node: &Node) -> bool {
    std::thread::sleep(Duration::from_millis(100));
    node.undialled()
}

#[test]
fn the_lens_ordered_by_what_cells_use_asks_of_every_cell_elsewhere_while_shown() {
    let node = Node::at("lens");
    // Held whole: the asker ends with what hears it.
    let wired = wired_to("lens", Some(&node.socket()));
    let mut dialled = node.dialled();
    let _said = (dialled.said(), dialled.said());
    let _inputs = wired.places.holding(crate::contract::inputs());
    let mut ask = asker(&wired.folder);
    let mut watch = |id: &str, place: &str| {
        ask(json!({"id": id, "ask": "watch", "kind": ["row", "head"], "place": place}));
        ask(json!({"id": "at", "ask": "shown", "place": place}))
    };
    let _taken = watch("costly", "lens/costliest");
    assert!(
        unasked(&node),
        "a lens that orders by something else asks nothing, shown and watched as it is"
    );
    let _taken = watch("heavy", "lens/heaviest");
    assert_eq!(
        node.dialled().said(),
        json!({"UsesOn": {"machine": "dory", "sessions": ["s-dory01"]}}),
        "the lens ordered by what each cell uses asks of every live cell elsewhere, which \
         it has no figure to order by otherwise"
    );
    let _ = std::fs::remove_dir_all(&wired.folder);
}
