//! A session that ended on a machine whose node speaks for its
//! sessions is reopened there. Such a node lets a session's presence
//! go as its hold ends, so none of its sessions says the session
//! ended; its own record of every end is what says so.

use super::every_end::{began, ended, looks};
use super::told_lost::{ended_here, started};
use super::*;

/// Whether skiff takes a reopening of `id` relayed to it, or why not.
fn reopened(skiff: &Shared<Memory>, id: &str) -> Result<(), String> {
    skiff.reopenable(&[id.to_owned()], &[], true).map(|_| ())
}

/// Why skiff refuses a reopening of `id` that never ended there.
fn never_ended(id: &str) -> Result<(), String> {
    Err(format!(
        "no session {id} ended on skiff, so nothing is reopened here"
    ))
}

// A session lay parked in a hold on a worker machine and the hold was
// ended. Its log lay there still, and every reopening of it relayed
// to that machine was refused as of a session that never ended there:
// the node had let its presence go with the hold, and a reopening
// asked the node's sessions alone for one that ended. The node's own
// record of every end kept it all the while. One that went on to
// another machine is that machine's, and one never here is nobody's.
#[tokio::test]
async fn a_session_whose_hold_ended_here_is_reopened_here_by_the_record_of_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let held_each = [
        ("0e81", "5e551081"),
        ("0e82", "5e551082"),
        ("0e83", "5e551083"),
    ];
    let says = |id: &str, hold: &str, state: &str| {
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": state,
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    };
    for (id, hold) in held_each {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        says(id, hold, "listening");
    }
    let skiff = started(dir.path(), &store);
    // The second parks in its hold, and the node sees it lie there.
    says("0e82", "5e551082", "parked");
    looks(&skiff);
    for (id, _) in held_each {
        let live = reopened(&skiff, id);
        assert!(live.is_err(), "{id} is reopened while it stands: {live:?}");
    }

    // Each hold ends as asked, and the node lets its presence go; the
    // third stands on kestrel after, as one carried there does.
    for (id, hold) in held_each {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir.path(), hold, 0, &json!({"code": 0, "asked": true}));
        store.remove_own_presence(id).expect("its presence goes");
    }
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(5);
    let there = json!({"session": "0e83", "addresses": ["0E83"], "groups": [],
                       "busy": false, "state": "listening", "at": later.to_string()});
    store.start_elsewhere("0e83", "kestrel", there);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e81", "0e82"],
        "the two whose holds are over ended here, and not the one that went on"
    );
    for id in ["0e81", "0e82"] {
        assert_eq!(
            reopened(&skiff, id),
            Ok(()),
            "{id} ended here by the node's own record, and is refused its reopening"
        );
    }
    assert_eq!(
        reopened(&skiff, "0e83"),
        never_ended("0e83"),
        "one that went on to another machine is reopened where it left"
    );
    assert_eq!(
        reopened(&skiff, "0e84"),
        never_ended("0e84"),
        "one that never stood here is reopened here"
    );
}
