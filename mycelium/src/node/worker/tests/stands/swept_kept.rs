//! The marks of steers the end of a claim sends on, through the
//! node's own start: a node keeps its marks in a file beside its
//! carries and reads them as it begins again, so what the sweep
//! spends of one is spent there too.
//!
//! A steer that claims the person crosses only by the node's mark of
//! its very bytes, and the inbox is a folder the session's own
//! account writes. So a mark that outlived its steer's crossing
//! would vouch for the same bytes put back under the same name.

use std::path::Path;
use std::time::Duration;
use std::{fs, io};

use serde_json::json;
use tokio::sync::mpsc;

use super::claim_ended::{
    carried, lands_on_tern, lies_marked, lies_marked_for, marked, marked_for, parked_and_claimed,
    steers_in,
};
use crate::link::membership::{Membership as _, Realm};
use crate::node::tests::bare;
use crate::node::{Given, Shared};
use crate::store::memory::Memory;

/// The address of another session on skiff, which nothing carried.
const ANOTHER: &str = "OTHER1";

/// `shared` as it stands once its process has ended and one has
/// begun again over the same state: nothing of the marks it held in
/// memory, and what a node reads of them as it starts, beside the
/// carries `shared` keeps.
fn begun_again(shared: &Shared<Memory>) -> Shared<Memory> {
    let given = Given {
        carries: shared.carries.clone(),
        ..bare("/nowhere/steer".into(), None)
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let socket = shared.carries.with_file_name("begun-again.sock");
    let (anew, _) = Shared::of(
        Memory::default(),
        (membership.hello(), socket),
        given,
        to_dial,
    );
    let mut again = shared.clone();
    again.marks = anew.marks;
    again
}

/// `shared`, keeping its state under `dir` as a node run from its
/// flags does, where its kit keeps it nowhere.
fn kept_under(mut shared: Shared<Memory>, dir: &Path) -> Shared<Memory> {
    shared.carries = dir.join("carries.jsonl");
    begun_again(&shared)
}

/// Has no write of the marks' file under `dir` end well from here
/// on: a folder stands where each write makes the file anew.
async fn unwritable(dir: &Path) {
    let laying = dir.join("marks-work.laying");
    loop {
        match fs::create_dir(&laying) {
            Ok(()) => return,
            // A write of the node's own is making the file there now.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            Err(error) => panic!("a folder stands in the way of the next write: {error}"),
        }
    }
}

// A steer sent on has crossed, whatever the node can write after. So
// its mark is spent in the node's memory though the spending can't
// be kept: one left standing would vouch for the same bytes put back
// under that name, again and again, for as long as no write ended
// well.
#[tokio::test]
async fn a_steer_sent_on_is_marked_no_more_though_its_spending_cant_be_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = kept_under(parked_and_claimed(dir.path()).await, dir.path());
    let landing = lands_on_tern(&shared, dir.path()).await;
    let sent = lies_marked(&shared, "carry on");
    unwritable(dir.path()).await;

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        steers_in(&landing),
        [json!({"text": "carry on", "from": "person"})],
        "tern's end wrote the person's words"
    );
    assert!(
        !marked(&shared, &sent),
        "wanted the mark gone from the node that sent the steer on, whatever it could write"
    );
}

// A node begins again several times a day, and reads then the marks
// the one before it wrote. A steer sent on was vouched for as it
// crossed, so its mark is spent in what the node keeps through its
// start too: the same bytes put back under that name after a start
// cross as nobody's. The mark of a steer that never left stands.
#[tokio::test]
async fn a_node_begun_again_holds_the_mark_of_a_steer_that_stayed_and_none_of_one_sent_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = kept_under(parked_and_claimed(dir.path()).await, dir.path());
    let landing = lands_on_tern(&shared, dir.path()).await;
    let sent = lies_marked(&shared, "carry on");
    let stayed = lies_marked_for(&shared, ANOTHER, "wait there");

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        steers_in(&landing),
        [json!({"text": "carry on", "from": "person"})],
        "tern's end wrote the one steer of the session that was carried"
    );
    let again = begun_again(&shared);
    assert!(
        marked_for(&again, ANOTHER, &stayed),
        "wanted the node begun again to hold the mark of the steer that never left"
    );
    assert!(
        !marked(&again, &sent),
        "wanted it to hold no mark of the steer sent on, which vouches no second time"
    );
}
