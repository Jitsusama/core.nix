//! A wait for a shared quest to reach a machine, under a node that
//! gives no answer of what it guards.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;

use crate::placement::tests::machine;
use crate::share::reached::{Node, Watching};
use crate::wire::{Reply, Response};

/// A node at `socket` that says skiff's machines are skiff, a tern
/// that always reaches `cove` and a wren that always reaches the one
/// network the source names, and answers what it guards with
/// `guards`, or hangs up on that ask where it is none.
fn node_at(socket: &Path, guards: Option<Vec<String>>) {
    let node = UnixListener::bind(socket).expect("a socket");
    let machines = vec![
        machine("skiff", "linux", 60, &[]),
        machine("tern", "linux", 60, &["cove"]),
        machine("wren", "linux", 60, &[crate::guarded::ALWAYS]),
    ];
    std::thread::spawn(move || {
        for asker in node.incoming() {
            let Ok(mut asker) = asker else { return };
            let mut said = String::new();
            let read = BufReader::new(&asker).read_line(&mut said);
            let answer: Option<Reply> = match read {
                Ok(_) if said.contains("Machines") => {
                    Some(Ok(Response::Machines(machines.clone())))
                }
                Ok(_) => guards.clone().map(|guards| Ok(Response::Guarded(guards))),
                Err(_) => None,
            };
            if let Some(answer) = answer {
                let mut line = serde_json::to_vec(&answer).expect("an answer");
                line.push(b'\n');
                let _ = asker.write_all(&line);
            }
        }
    });
}

// A lead's rulings of 11 and 12 December 2026, and our councils
// 000016 and 000017: for a wait, that the quests above are withheld
// from a machine is the answer that ends it sooner, so it is given
// by a reach, never held to: only where the wait's node named a
// network the machine says it reaches, or the source names one,
// which the last rows hold of a node that names none and of one
// that gives no answer. A node that says its
// machines and gives no answer of what it guards withholds nothing
// by that silence, as one that names no network does, and the wait
// counts the quests above.
//
// A look that reads nothing of its node's machines says what the
// look before it said, and a first such look that nothing is
// withheld, so a look that judged is told from one that read
// nothing by what came before it. A wait made anew says the quests
// above are withheld only by a look that judged. To see them
// counted, a wait first looks at a machine its node doesn't know,
// which a look that judged withholds from: a look at tern that
// then says they are counted judged tern. A wait asks once what
// its node guards and keeps what it read, and a loaded machine may
// answer a look late, so each is tried in a wait made anew,
// fifteen at most. That a named network's wait never counts them
// is not asked: one answer of what is guarded come late reads as
// none, and such a wait counts them, as it should.
#[test]
fn a_wait_counts_the_quests_above_for_a_machine_that_says_a_reach_unless_its_node_named_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let waits_at = |name: &str, guards: Option<Vec<String>>| {
        let socket = dir.path().join(name);
        node_at(&socket, guards);
        move || Node::new(socket.clone())
    };
    let withheld = |wait: &dyn Fn() -> Node| (0..15).any(|_| wait().withholds_above("tern"));
    let counted = |wait: &dyn Fn() -> Node| {
        (0..15).any(|_| {
            let mut wait = wait();
            wait.withholds_above("heron") && !wait.withholds_above("tern")
        })
    };
    let named = waits_at("cove.sock", Some(vec!["cove".to_owned()]));
    assert!(
        withheld(&named),
        "withheld from a worker, which a reach makes it where the node named that network"
    );
    let none = waits_at("none.sock", Some(Vec::new()));
    assert!(
        counted(&none),
        "counted for one of the person's own, to a node that guards nothing"
    );
    let silent = waits_at("silent.sock", None);
    assert!(
        counted(&silent),
        "and counted where the node gives no answer of what it guards"
    );
    for (wait, answer) in [
        (&none, "that guards nothing"),
        (&silent, "that gives no answer"),
    ] {
        assert!(
            (0..15).any(|_| wait().withholds_above("wren")),
            "but withheld from one that reaches the network the source names, by a node {answer}"
        );
    }
}
