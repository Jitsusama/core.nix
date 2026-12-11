//! A portal started before what it opens is there. After a boot the
//! node begins the sessions it brings back one at a time, over
//! minutes, and whatever opens the portal's window again then (the
//! desktop's shell, or Joel himself in the first seconds) is ahead of
//! it: the node isn't answering yet, or holds no session's cell, or
//! not the one the line names. A portal asked to `--wait` says which
//! of those it waits on, once, and opens as it would have once that is
//! there, in place of ending as one that found nothing to open (Joel,
//! 2026-12-10, after a boot: "from the portal I could not load the
//! buffers with them at all, i got an error").
//!
//! Nothing is drawn while it waits and no key is read: the line it
//! says is written where the portal was typed, and Ctrl+C ends it as
//! it ends any program there. A portal not asked to wait ends as it
//! always has.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use daemon_serve::watch::Held;
use terminal_kit::{Exit, Failure};

use crate::cells;
use crate::node::Heard;
use crate::window::Told;

/// How long a node that isn't answering is left before it's asked
/// again: as long as a watch its node hung up waits to open again.
pub const AGAIN: Duration = Duration::from_secs(2);

/// Whether what the line asks for is among the cells `held`: the
/// cell it names, or any session's where it names none. A name that
/// several cells answer to is there, and is refused as it always is
/// once the line is read.
#[must_use]
pub fn there(held: &Held, named: Option<&str>) -> bool {
    match named {
        Some(named) => {
            cells::found(held, named).map_or_else(|why| why.exit != Exit::NotFound, |_| true)
        }
        None => !cells::sessions(held).is_empty(),
    }
}

/// The node's cells, watched as `watched` opens the watch, and once
/// what the line asks for is among them where it `waits`: a node
/// that isn't answering is asked again after each `pause`, and one
/// that holds nothing to open is heard through `told`, which the
/// watch tells of every change, until it does. What is waited on is
/// said through `says`, each thing once.
///
/// # Errors
///
/// What `watched` failed with: any failure where the line doesn't
/// wait, and any but a node not answering where it does.
pub fn held(
    (waits, named): (bool, Option<&str>),
    mut watched: impl FnMut() -> Result<Held, Failure>,
    told: &Receiver<Told>,
    mut says: impl FnMut(&str),
    pause: impl Fn(),
) -> Result<Held, Failure> {
    if !waits {
        return watched();
    }
    let mut unsaid = true;
    let mut held = loop {
        match watched() {
            Err(why) if why.exit == Exit::Unavailable => {
                if std::mem::take(&mut unsaid) {
                    says("the node isn't answering yet: waiting for it · Ctrl+C leaves");
                }
                pause();
            }
            answered => break answered?,
        }
    };
    if !there(&held, named) {
        says(&match named {
            Some(named) => {
                format!("no cell answers to {named} yet: waiting for it · Ctrl+C leaves")
            }
            None => "no session is here yet: waiting for one · Ctrl+C leaves".to_owned(),
        });
    }
    while !there(&held, named) {
        // The watch says every change, and nothing ends it while
        // the portal runs.
        match told.recv() {
            Ok(Told::Node(Heard::Answer(answer))) => drop(held.took(&answer)),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::sync::mpsc;

    use serde_json::{Value, json};

    use super::*;

    /// What the node holds once it has said `records`.
    fn holding(cells: &Value) -> Held {
        let mut node = Held::default();
        node.took(&json!({"records": cells}));
        node
    }

    /// A session's cell as the node says one.
    fn cell(address: &str, title: &str) -> Value {
        json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
            "name": address, "title": title, "id": format!("id-{address}"), "standing": "quiet"})
    }

    #[test]
    fn a_line_that_doesn_t_wait_ends_as_the_watch_does() {
        let (_tell, told) = mpsc::channel();
        let refused = || Err(Failure::new(Exit::Unavailable, "the node isn't answering"));
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let ended = held((false, None), refused, &told, says, || {});
        assert_eq!(ended.err().map(|why| why.exit), Some(Exit::Unavailable));
        // A node that holds nothing is what it's given, and nothing
        // is waited for.
        let nothing = || Ok(Held::default());
        let ended = held((false, Some("gate")), nothing, &told, says, || {});
        assert!(ended.is_ok(), "a node that holds nothing was waited on");
        assert_eq!(*said.borrow(), [""; 0], "something was said of a wait");
    }

    #[test]
    fn a_node_not_answering_is_asked_again_and_said_once() {
        let (_tell, told) = mpsc::channel();
        let asked = Cell::new(0);
        let watched = || {
            asked.set(asked.get() + 1);
            if asked.get() < 4 {
                return Err(Failure::new(Exit::Unavailable, "the node isn't answering"));
            }
            Ok(holding(&json!([cell(
                "GATE01",
                "π - Gate on a Room - core.nix"
            )])))
        };
        let paused = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let pause = || paused.set(paused.get() + 1);
        let ended = held((true, None), watched, &told, says, pause);
        assert!(
            ended.is_ok_and(|held| there(&held, None)),
            "its cell is held"
        );
        assert_eq!(
            (asked.get(), paused.get()),
            (4, 3),
            "asked after each pause"
        );
        let waited = ["the node isn't answering yet: waiting for it · Ctrl+C leaves"];
        assert_eq!(*said.borrow(), waited);
        // Any other failure ends it, as it would a line that doesn't
        // wait.
        let refused = || Err(Failure::new(Exit::Config, "nothing says which realm"));
        let ended = held((true, None), refused, &told, |_: &str| {}, || {});
        assert_eq!(ended.err().map(|why| why.exit), Some(Exit::Config));
    }

    #[test]
    fn a_node_that_holds_nothing_to_open_is_heard_until_it_does() {
        let (tell, told) = mpsc::channel();
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        // What a window hears that isn't the node's cells changes
        // nothing; a cell that isn't a session's is none to open.
        let receptor = json!({"key": "cell:mail", "kind": "cell", "type": "receptor",
            "name": "mail"});
        let mirror = cell("MIRROR", "π - The Mirror Builds - world");
        for heard in [
            Told::Stop,
            Told::Node(Heard::Silent),
            Told::Node(Heard::Answer(json!({"changed": [receptor]}))),
            Told::Node(Heard::Answer(json!({"changed": [mirror]}))),
        ] {
            tell.send(heard).expect("it's heard");
        }
        let ended = held((true, None), || Ok(Held::default()), &told, says, || {});
        let held_now = ended.expect("the node answered");
        assert_eq!(cells::sessions(&held_now).len(), 1, "the mirror alone");
        assert_eq!(
            *said.borrow(),
            ["no session is here yet: waiting for one · Ctrl+C leaves"]
        );
        assert!(
            told.try_recv().is_err(),
            "it heard on past what it waited for"
        );
    }

    #[test]
    fn a_cell_named_is_waited_for_by_its_address_and_by_its_name() {
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        let mirror = cell("MIRROR", "π - The Mirror of a Room - world");
        let one = holding(&json!([mirror.clone()]));
        assert!(!there(&one, Some("gate01")), "a cell not held is there");
        for named in ["mirror", "of a room"] {
            assert!(there(&one, Some(named)), "{named} isn't there");
        }
        // A name two cells answer to is there: it's the line's to
        // refuse, not to wait on.
        let both = holding(&json!([gate.clone(), mirror]));
        assert!(there(&both, Some("room")), "a name of two was waited on");
        let (tell, told) = mpsc::channel();
        let changed = json!({"changed": [gate]});
        tell.send(Told::Node(Heard::Answer(changed)))
            .expect("it's heard");
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let watched = || {
            Ok(holding(&json!([cell(
                "MIRROR",
                "π - The Mirror Builds - world"
            )])))
        };
        let ended = held((true, Some("gate01")), watched, &told, says, || {});
        assert!(
            ended.is_ok_and(|held| there(&held, Some("gate01"))),
            "the gate is held"
        );
        assert_eq!(
            *said.borrow(),
            ["no cell answers to gate01 yet: waiting for it · Ctrl+C leaves"]
        );
    }
}
