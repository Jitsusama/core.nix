//! What a node says it has on each machine it links itself, asked at
//! its socket: how many sessions it holds there, how many parked ones
//! that stand though they ended, whether it is no worker of the
//! node's, and none of these where the node weighed none.

use super::shown_alone::{Home, home, home_of, runs, tells, told};
use super::*;

/// What the node answers a client that asks what it has on the
/// machines it links, once `settled` holds of it: nothing tells a
/// client when a link comes or a session is heard, so it asks again
/// every few milliseconds. A node that refuses the word fails here at
/// once, saying what it answered.
async fn business(skiff: &Home, settled: impl Fn(&Value) -> bool) -> Value {
    let asking = async {
        loop {
            let mut reply = skiff.answers("\"Business\"").await;
            let business = reply["Ok"]["Business"].take();
            assert!(
                business.is_object(),
                "the node says what it has on the machines it links, not {reply}"
            );
            if settled(&business) {
                return business;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node says so in time")
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». His node held 69 rooms' links that evening, 35 of
// them rooms where no session lived (K205V7's read of 23:05Z). Before
// any link is ended, the node says of each machine it links what it
// has there, so the number is read at home and not guessed.
#[tokio::test]
async fn a_machine_is_said_with_its_living_sessions_and_an_empty_one_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "wren"], &[]);
    machines[0].opens(&[]).await;
    machines[1].opens(&[]).await;
    let lives = [runs("s-one", "ONEAAA"), runs("s-two", "TWOAAA")];
    machines[0].says(&lives).await;

    let whole = json!([
        {"machine": "tern", "sessions": 2},
        {"machine": "wren"},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 2; with sessions living there: 1, 2 in all; \
         with parked sessions alone: 0; no worker of its own: 0; with nothing weighed \
         here: 1",
        "and the whole in a line a person reads"
    );
    assert_eq!(
        said["weighs"],
        json!(["sessions", "parked", "lasting"]),
        "with what it weighed, so none of these isn't read as nothing at all"
    );
}

// A parked session reads as ended and stands still for its address: a
// line to that address wakes it, so the room that holds one is none
// with nothing on it. Council 000002 (F1, F7) read that the count let
// such a room read as empty, the number a link would be ended on.
#[tokio::test]
async fn a_parked_session_is_said_apart_and_its_worker_machine_is_none_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "wren"], &[]);
    machines[0].opens(&[]).await;
    machines[1].opens(&[]).await;
    let parked = |session: &str, address: &str| {
        told(json!({
            "session": session, "addresses": [address], "groups": [], "state": "parked",
            "at": jiff::Timestamp::now().to_string(),
        }))
    };
    let lives = [runs("s-one", "ONEAAA"), parked("s-two", "TWOAAA")];
    machines[0].says(&lives).await;
    machines[1].says(&[parked("s-three", "THREEA")]).await;

    let whole = json!([
        {"machine": "tern", "sessions": 1, "parked": 1},
        {"machine": "wren", "parked": 1},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 2; with sessions living there: 1, 1 in all; \
         with parked sessions alone: 1; no worker of its own: 0; with nothing weighed \
         here: 0",
    );
}

// A session whose end the machine said is held no more, so it is counted no
// more: an agents' machine whose last session ended so reads as one with
// none.
#[tokio::test]
async fn a_session_whose_end_was_heard_is_counted_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &[]);
    let tern = &mut machines[0];
    tern.opens(&[]).await;
    tern.says(&[runs("s-one", "ONEAAA")]).await;
    let lived = json!([{"machine": "tern", "sessions": 1}]);
    business(&skiff, |said| said["linked"] == lived).await;

    let ended = link::Frame::Ended {
        session: "s-one".to_owned(),
    };
    tern.says(&[ended]).await;

    let empty = json!([{"machine": "tern"}]);
    business(&skiff, |said| said["linked"] == empty).await;
}

// Only a link this node's own process holds is one it could end, so a
// machine whose link ended is no row, whatever the node still holds of
// its sessions.
#[tokio::test]
async fn a_machine_whose_link_ended_is_none_this_node_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "wren"], &[]);
    machines[0].opens(&[]).await;
    machines[1].opens(&[]).await;
    machines[0].says(&[runs("s-one", "ONEAAA")]).await;
    let both = json!([
        {"machine": "tern", "sessions": 1},
        {"machine": "wren"},
    ]);
    business(&skiff, |said| said["linked"] == both).await;

    machines[0].stops().await;

    let one = json!([{"machine": "wren"}]);
    let said = business(&skiff, |said| said["linked"] == one).await;
    assert_eq!(
        said["says"],
        "machines this node links itself: 1; with sessions living there: 0, 0 in all; \
         with parked sessions alone: 0; no worker of its own: 0; with nothing weighed \
         here: 1",
        "the line counts the machines linked alone"
    );
}

// A machine that is no worker of this node's, as a person's other
// machine, is none its link would ever be ended for, so it is said as
// one, with a session or with none, and is never among those with
// nothing: only a worker is. They are said in the order of their
// names, whichever was dialled first.
#[tokio::test]
async fn a_machine_that_is_no_worker_is_said_as_one_and_never_as_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machines = [("osprey", false), ("tern", true), ("gull", false)];
    let (skiff, mut played) = home_of(dir.path(), &store, &machines, &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    played[2].opens(&[]).await;
    played[0].says(&[runs("s-one", "ONEAAA")]).await;

    let whole = json!([
        {"machine": "gull", "lasting": true},
        {"machine": "osprey", "sessions": 1, "lasting": true},
        {"machine": "tern"},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 3; with sessions living there: 1, 1 in all; \
         with parked sessions alone: 0; no worker of its own: 2; with nothing weighed \
         here: 1",
    );
}

// A view asks this over and over, and it only reads what the node
// keeps: answered on the node's one thread, every link's hearing and
// sending would wait behind it.
#[test]
fn what_a_node_has_on_its_links_is_answered_apart_from_its_one_thread() {
    let asked: Request = serde_json::from_str("\"Business\"").expect("a node takes the word");
    assert!(
        read_apart(&asked),
        "it is read apart, as the sessions held are"
    );
}

// Councils 000003 (F25, F30) and 000004 (F45, F52): a session that
// waits for work lives as one in a turn does, and no test held that a
// room with idle sessions alone is none with nothing.
#[tokio::test]
async fn a_session_that_waits_for_work_is_counted_as_living() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &[]);
    machines[0].opens(&[]).await;
    let waits = told(json!({
        "session": "s-one", "addresses": ["ONEAAA"], "groups": [], "state": "listening",
        "at": jiff::Timestamp::now().to_string(),
    }));
    machines[0].says(&[waits]).await;

    let lives = json!([{"machine": "tern", "sessions": 1}]);
    business(&skiff, |said| said["linked"] == lives).await;
    let held = skiff.holds().await;
    assert!(
        held.iter()
            .any(|one| one.id == "s-one" && one.state == record::State::Idle),
        "the node holds it as idle: {held:?}"
    );
}

// The same councils: a session held out of reach may live still, so a
// machine linked anew whose sessions are yet to be said again is none
// with nothing.
#[tokio::test]
async fn a_session_held_out_of_reach_is_counted_as_living() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &[]);
    machines[0].opens(&[]).await;
    machines[0].says(&[runs("s-one", "ONEAAA")]).await;
    let lives = json!([{"machine": "tern", "sessions": 1}]);
    business(&skiff, |said| said["linked"] == lives).await;

    let at = jiff::Timestamp::now().as_millisecond();
    store::out_of_reach(&store, "tern", at, Some(at), i64::MAX);
    let out = async {
        loop {
            let held = skiff.holds().await;
            if (held.iter()).any(|one| one.id == "s-one" && one.state == record::State::Unreachable)
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, out)
        .await
        .expect("the node holds it out of reach");

    let said = business(&skiff, |_| true).await;
    assert_eq!(said["linked"], lives, "and counts it still");
}

// Council 000004 (F54): what a room tells of the room beside it is
// kept for the list alone and weighed nowhere here, so its teller
// reads with nothing while the rows it told hang on its link. The
// pull that rests a link must weigh them; this holds what is said
// until it does.
#[tokio::test]
async fn a_machine_that_tells_of_the_worker_machine_beside_it_is_said_with_nothing_of_that() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    machines[0].opens(&["wren"]).await;
    machines[0].says(&[tells("s-wren", "WRENAA", "wren")]).await;
    skiff.lists_one("s-wren").await;

    let said = business(&skiff, |_| true).await;

    assert_eq!(
        said["linked"],
        json!([{"machine": "tern"}]),
        "tern reads with nothing, and wren, which this node links not, is no row"
    );
}

// Councils 000002 (F11) and 000004 (F53): only a claim this node's
// own process holds is a link of its own, so a machine claimed by a
// process apart, as the end of a link that machine dialled is, is no
// row.
#[tokio::test]
async fn a_machine_a_process_apart_holds_the_claim_of_is_no_row() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &[]);
    machines[0].opens(&[]).await;
    let apart = store.apart();
    let claim = apart.claim("gull").expect("the store answers");
    assert!(claim.is_some(), "a process apart claims gull");

    let one = json!([{"machine": "tern"}]);
    let said = business(&skiff, |said| said["linked"] == one).await;

    assert_eq!(said["linked"], one, "gull is none this node links");
}

// Council 000006 (F1, F8): the command refuses an answer that names
// nothing it weighed, so a node that links no machine at all must
// still name what it would weigh of one, or the command would fail at
// every such node.
#[tokio::test]
async fn a_node_that_links_no_machine_still_names_what_it_weighs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _machines) = home(dir.path(), &store, &[], &[]);

    let said = business(&skiff, |_| true).await;

    assert_eq!(said["linked"], json!([]), "it links none");
    assert_eq!(
        said["weighs"],
        json!(crate::wire::Linked::WEIGHS),
        "and names each word it would weigh"
    );
}

// Council 000004 (F51): a reader checks an answer's `weighs` against
// the names this build reads, so a word added to a row and not to
// those names would be said by a node whose answer still claimed it
// weighed less.
#[test]
fn every_word_a_row_says_of_a_machine_is_among_those_named_as_weighed() {
    let row = crate::wire::Linked {
        machine: "tern".to_owned(),
        sessions: Some(1),
        parked: Some(1),
        lasting: true,
    };
    let said = serde_json::to_value(row).expect("a row says itself");
    let words: Vec<&str> = (said.as_object().expect("words by name").keys())
        .map(|word| &word[..])
        .filter(|word| *word != "machine")
        .collect();
    let mut named = crate::wire::Linked::WEIGHS.to_vec();
    named.sort_unstable();
    assert_eq!(words, named, "each but its name, and no name with no word");
}

// Councils 000002 (F12), 000003 (F32) and 000004 (F57): the ask is
// named as one read apart, and nothing held that its line is written
// with the node's lock free, as each other read's is.
#[test]
fn the_nodes_lock_is_free_as_what_it_has_on_its_links_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    let free = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    AS_A_LINE_BEGINS.set(Some(Box::new({
        let (shared, free) = (shared.clone(), free.clone());
        move || free.borrow_mut().push(shared.inner.try_lock().is_ok())
    })));
    shared.line(Request::Business).expect("a line");
    AS_A_LINE_BEGINS.set(None);
    assert_eq!(*free.borrow(), [true], "as its one line is written");
}
