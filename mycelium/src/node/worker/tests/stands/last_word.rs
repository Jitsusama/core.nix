//! The last word of a session that ends for good on a worker
//! machine, as the machine that made it lists it. A session takes
//! back what it asked of the person in the presences it says as it
//! ends, the last of them saying its end, and hangs up behind them:
//! all of it inside one pace of its machine's link. The machine that
//! made it lets an ask go only where a record of the session's
//! address bears a presence that asks nothing, so it has to list the
//! session by those last words before it lists it no more.
//!
//! So the worker machine's node leaves a presence that says its
//! session ended standing a minute past its own hold of the session,
//! for its link to tell, and the cases after the first say how that
//! minute goes on the worker machine alone.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::super::tests::bare;
use super::super::super::{Holdings, Present};
use super::super::{presence, reads};
use super::restarts::{ended, lives_to_a_link, says_ended};
use super::{connects, records, stands};
use crate::guarded::Guarded;
use crate::link::dial::{Connection, HELLO_WITHIN};
use crate::link::membership::{Membership as _, Realm};
use crate::link::starts::Starting;
use crate::node::Shared;
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::{daemon, facts, link};

/// The session that ends, and the address it answers to.
const SESSION: &str = "09w1";
const ADDRESS: &str = "3WRKR5";

/// The longest a case waits on the machine that made the worker
/// machine, by the paused clock: past every hold of an end there.
const PATIENCE: Duration = Duration::from_secs(10 * 60);

/// Tern, the machine that made skiff, as its node lists sessions.
fn maker(dir: &Path) -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let hello = (tern.hello(), dir.join("tern.sock"));
    let given = bare(dir.join("tern-steer"), None);
    Shared::of(Memory::default(), hello, given, to_dial).0
}

/// One end of a link over `pipe`, the other end a worker machine
/// where `worker` says so.
pub(super) fn piped(pipe: tokio::io::DuplexStream, worker: bool) -> Connection {
    let (reading, writing) = tokio::io::split(pipe);
    Connection {
        reading: Box::new(reading),
        writing: Box::new(writing),
        keep: Box::new(()),
        said: None,
        releases: false,
        worker,
        keeps_copies: None,
        named: None,
        booked: None,
        lined: None,
        way: None,
        reached: None,
        hello_within: Some(HELLO_WITHIN),
    }
}

/// Links skiff's store with tern's, over a pipe: skiff's end as any
/// machine's, and tern's as the end a node that is nobody's worker
/// keeps of a worker machine's link, which holds an end that machine
/// says before it carries it out.
fn linked(skiff: &Memory, tern: &Memory, dir: &Path) {
    let (near, far) = tokio::io::duplex(1 << 16);
    // Both are machines of the one realm.
    let of_work = |machine: &str| Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let (near_is, far_is) = (of_work("skiff"), of_work("tern"));
    let store = skiff.clone();
    tokio::spawn(async move {
        // The case judges the link by what tern lists.
        let _ = link::run(store, &near_is, piped(near, false), None, None).await;
    });
    let keeping = Starting {
        guarded: Guarded::of(&[]).into(),
        sources: Some(facts::Sources::declaring(dir.join("tern-declared.json"))),
        node: dir.join("tern.sock"),
        held: dir.join("tern-held"),
        asking: None,
        parked: dir.join("tern-parked"),
        steers: dir.join("tern-steer"),
        health: None,
        measure: None,
        lender: None,
        gates: None,
        relays: true,
        shown: None,
    };
    let store = tern.clone();
    tokio::spawn(async move {
        let _ = link::run(store, &far_is, piped(far, true), None, Some(keeping)).await;
    });
}

/// The presence tern's node lists [`SESSION`] by, as its daemon
/// interface holds the record: none where it lists no such session.
fn listed(tern: &Shared<Memory>) -> Option<Value> {
    tern.read_sessions();
    let records = tern.session_records();
    let record = records.get(&daemon::key("session", SESSION))?;
    Some(record.value()["presence"].clone())
}

/// Each presence tern's node lists [`SESSION`] by, in order, from
/// now until one `holds` or, having listed it, it lists it no more.
async fn listed_until(tern: &Shared<Memory>, holds: impl Fn(&Value) -> bool) -> Vec<Value> {
    let mut changes = tern
        .store
        .changes()
        .expect("a memory store tells its changes");
    let mut all: Vec<Value> = Vec::new();
    let listing = async {
        loop {
            match listed(tern) {
                Some(now) => {
                    if all.last() != Some(&now) {
                        all.push(now.clone());
                    }
                    if holds(&now) {
                        break;
                    }
                }
                None if !all.is_empty() => break,
                None => {}
            }
            changes.changes.recv().await;
        }
    };
    let listed = tokio::time::timeout(PATIENCE, listing).await;
    assert!(
        listed.is_ok(),
        "tern neither listed the session so nor listed it no more: {all:?}"
    );
    all
}

/// Whether the presence `body` asks something of the person, as the
/// reader that keeps his asks judges it: it says what its session
/// wants, or lists something it is wanting.
fn asks(body: &Value) -> bool {
    let wanting = body.get("wanting").and_then(Value::as_array);
    body.get("wants").is_some_and(|wants| !wants.is_null())
        || wanting.is_some_and(|wanting| !wanting.is_empty())
}

/// Whether the presence `body` says its session ended.
fn says_end(body: &Value) -> bool {
    body.get("ended").is_some_and(|ended| !ended.is_null())
}

// A session that ends for good on a worker machine takes its ask
// back in the presences its harness says as it ends. The link tells
// what a session asks no oftener than every ten seconds, so where
// the node takes the presence away as the connection closes the
// link reads no last word and says only that the session ended: the
// machine that made the worker machine lists it asking until it
// lists it no more, a row on the person's list with no session
// behind it, since an ask is let go by a presence that asks
// nothing, never by a session's absence.
#[tokio::test(start_paused = true)]
async fn a_session_that_ends_for_good_is_listed_where_its_machine_was_made_by_its_last_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let tern = maker(dir.path());
    linked(&skiff.store, &tern.store, dir.path());
    let holdings = Holdings::default();
    let present = connects(&skiff, &holdings, Some(500));
    let mut asking = presence(SESSION, ADDRESS);
    asking["state"] = json!("waiting");
    asking["wants"] = json!({
        "kind": "question", "since": "2026-11-24T07:01:00Z", "said": "Which tide?",
    });
    asking["wanting"] = json!([{"kind": "question", "forPerson": true}]);
    let answer = present.be(asking);
    assert!(answer.is_ok(), "it is present, asking: {answer:?}");
    let first = listed_until(&tern, asks).await;
    assert!(
        first.last().is_some_and(asks),
        "tern lists it asking: {first:?}"
    );

    // As its harness ends it for good: the ask taken back, then the
    // end, then the hang-up, with no wait between them.
    let answer = present.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it asks nothing now: {answer:?}");
    let answer = present.be(ended(SESSION, ADDRESS));
    assert!(answer.is_ok(), "and says it ended: {answer:?}");
    present.leave();

    let after = listed_until(&tern, says_end).await;
    let last = after.last().expect("tern listed it");
    assert!(
        says_end(last) && !asks(last),
        "tern listed it last as it stood before its last word, and then no more: {after:?}"
    );

    // And once tern lists it no more, what it keeps of a session
    // let go is that last word too.
    listed_until(&tern, |_| false).await;
    let kept = tern.store.gone();
    let let_go = kept.iter().find(|one| one.session == SESSION);
    assert!(
        let_go.is_some_and(|one| says_end(&one.body) && !asks(&one.body)),
        "tern keeps it, let go, by its last word: {kept:?}"
    );
}

/// A minute less a second, and that second: the two steps a case
/// takes past the node's letting go of a session.
const NEARLY: Duration = Duration::from_secs(59);
const THE_REST: Duration = Duration::from_secs(1);

/// The connection of a session of skiff's that presents as
/// [`SESSION`] and then says it ended.
fn says_its_end<'a>(skiff: &'a Shared<Memory>, holdings: &'a Holdings) -> Present<'a, Memory> {
    let present = connects(skiff, holdings, Some(500));
    let answer = present.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it says it ended: {answer:?}");
    present
}

/// Has a session of skiff's, in no hold, say its end and hang up,
/// and holds that its presence stands past that, saying its end.
fn ended_and_left(skiff: &Shared<Memory>, holdings: &Holdings) {
    says_its_end(skiff, holdings).leave();
    assert!(
        says_ended(&skiff.store, SESSION),
        "its presence stands past its hang-up, saying its end"
    );
}

/// Holds that the end skiff keeps of [`SESSION`] stands through a
/// look inside the minute and goes at the look a minute on.
async fn stands_its_minute(skiff: &Shared<Memory>, holdings: &Holdings) {
    tokio::time::advance(NEARLY).await;
    holdings.let_go_ended(skiff);
    assert!(
        says_ended(&skiff.store, SESSION),
        "a look inside the minute leaves it"
    );
    tokio::time::advance(THE_REST).await;
    holdings.let_go_ended(skiff);
    assert!(
        !stands(&skiff.store, SESSION),
        "the look a minute on lets it go"
    );
}

// What gives the link its reading: the end written as a session
// hangs up stands past the hang-up, saying that end, so no link
// says the session as living; a look inside the minute leaves it,
// and the look a minute on lets it go.
#[tokio::test(start_paused = true)]
async fn an_end_written_as_its_session_hangs_up_stands_a_minute_for_its_last_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    ended_and_left(&skiff, &holdings);
    assert!(
        !lives_to_a_link(&skiff.store, SESSION),
        "and no link says it as living"
    );
    stands_its_minute(&skiff, &holdings).await;
}

// The end a session says in a hold that starts it again is held,
// and written at the look that finds the hold ended: a session that
// ends for good in the hold it was started in ends so, its program
// first and its hold a moment after. That look let the presence go
// as it wrote the end. It stands the minute from that look.
#[tokio::test(start_paused = true)]
async fn an_end_written_at_the_look_that_finds_its_hold_ended_stands_a_minute_from_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_machine(dir.path(), None);
    let hold = skiff.held.join("5e551011.json");
    records(&hold, "command", json!(["pi", "--session", SESSION]));
    let holdings = Holdings::default();
    says_its_end(&skiff, &holdings).leave();
    assert!(
        lives_to_a_link(&skiff.store, SESSION),
        "the end is held while its hold is to start it again"
    );
    tokio::time::advance(Duration::from_secs(5)).await;
    fs::remove_file(&hold).expect("the hold's record is taken away");
    holdings.let_go_ended(&skiff);
    assert!(
        says_ended(&skiff.store, SESSION),
        "the look that finds its hold ended writes the end, and leaves it standing"
    );
    stands_its_minute(&skiff, &holdings).await;
}

// A quest's sessions answer to one address, each in its turn, so
// the session that comes after one that ended says the address the
// last word still lists. A presence that stands for its last word
// holds no name against it: the next session is taken, and stands
// once the last word has gone.
#[tokio::test(start_paused = true)]
async fn a_last_word_holds_no_name_against_the_next_session_of_its_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    ended_and_left(&skiff, &holdings);
    let next = connects(&skiff, &holdings, Some(500));
    let answer = next.be(presence("09w2", ADDRESS));
    assert!(answer.is_ok(), "the next session is present: {answer:?}");
    tokio::time::advance(NEARLY + THE_REST).await;
    holdings.let_go_ended(&skiff);
    assert!(!stands(&skiff.store, SESSION), "the last word has gone");
    assert!(
        lives_to_a_link(&skiff.store, "09w2"),
        "and the next session stands as it did"
    );
}

// A session that ended and is opened again presents as itself. It
// takes over the presence that stood for its last word, and the
// look a minute after its end lets nothing go.
#[tokio::test(start_paused = true)]
async fn a_session_that_presents_again_inside_the_minute_is_let_go_by_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    ended_and_left(&skiff, &holdings);
    let again = connects(&skiff, &holdings, Some(500));
    let answer = again.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it is present again: {answer:?}");
    assert!(
        lives_to_a_link(&skiff.store, SESSION),
        "and says no end now"
    );
    tokio::time::advance(NEARLY + THE_REST).await;
    holdings.let_go_ended(&skiff);
    assert!(
        lives_to_a_link(&skiff.store, SESSION),
        "the look a minute after its end leaves it"
    );
}

// A connection that says another session lets go of the one it
// held. Where that one had said its end, the end stands its minute
// as any does.
#[tokio::test(start_paused = true)]
async fn an_end_whose_connection_then_says_another_session_stands_its_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    let present = says_its_end(&skiff, &holdings);
    let answer = present.be(presence("09w2", "3WRKR6"));
    assert!(answer.is_ok(), "it is another session now: {answer:?}");
    assert!(
        says_ended(&skiff.store, SESSION),
        "the end of the one it held stands"
    );
    tokio::time::advance(NEARLY + THE_REST).await;
    holdings.let_go_ended(&skiff);
    assert!(!stands(&skiff.store, SESSION), "and goes a minute on");
    assert!(
        lives_to_a_link(&skiff.store, "09w2"),
        "the session it says now stands"
    );
}

// What a last word is not. A session that hangs up saying no end
// took nothing back, so its presence goes as its connection closes,
// as it did: no machine is to read it as living a minute longer.
#[tokio::test]
async fn a_session_that_hangs_up_saying_no_end_is_let_go_as_it_closes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_below(dir.path(), None, None);
    let holdings = Holdings::default();
    let present = connects(&skiff, &holdings, Some(500));
    let answer = present.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    present.leave();
    assert!(
        !stands(&skiff.store, SESSION),
        "its presence goes with its connection"
    );
}

// Nor is the end of a session that left for a carry: the machine it
// went to speaks for it, and a presence standing here would be read
// beside that machine's. One whose done file says it left, and one
// this node's carries say was carried from here, go as they close.
#[tokio::test]
async fn the_end_of_a_session_that_left_for_a_carry_is_let_go_as_it_closes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = super::restarts::carrying_worker_machine(dir.path());
    let hold = skiff.held.join("5e551011.json");
    let holdings = Holdings::default();
    let present = connects(&skiff, &holdings, Some(500));
    let answer = present.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    super::restarts::left_for_a_carry(&skiff, SESSION, 0);
    let answer = present.be(ended(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it says it ended: {answer:?}");
    assert!(says_ended(&skiff.store, SESSION), "its end is written");
    fs::remove_file(&hold).expect("the hold's record is taken away");
    present.leave();
    assert!(
        !stands(&skiff.store, SESSION),
        "one whose done file says it left goes as it closes"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = super::carried::carrying_worker_machine(dir.path());
    let hold = skiff.held.join("5e551011.json");
    let holdings = Holdings::default();
    let present = connects(&skiff, &holdings, Some(500));
    let answer = present.be(presence(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    super::carried::carried(&skiff, SESSION, 0);
    skiff.read_sessions();
    fs::remove_file(&hold).expect("the hold's record is taken away");
    let answer = present.be(ended(SESSION, ADDRESS));
    assert!(answer.is_ok(), "it says it ended: {answer:?}");
    assert!(says_ended(&skiff.store, SESSION), "its end is written");
    present.leave();
    assert!(
        !stands(&skiff.store, SESSION),
        "one this node's carries say was carried goes as it closes"
    );
}

// The session a hold starts next answers to the address of the one
// that ended in it, and presents as the node writes that one's end.
// It is taken, as it was while that end went with its writing.
#[tokio::test]
async fn the_next_session_of_an_address_presents_in_the_hold_the_last_ended_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = reads::worker_machine(dir.path(), None);
    let hold = skiff.held.join("5e551011.json");
    records(&hold, "command", json!(["pi", "--session", SESSION]));
    let holdings = Holdings::default();
    says_its_end(&skiff, &holdings).leave();
    let next = connects(&skiff, &holdings, Some(500));
    let answer = next.be(presence("09w2", ADDRESS));
    assert!(answer.is_ok(), "the next session is present: {answer:?}");
    assert!(
        lives_to_a_link(&skiff.store, "09w2"),
        "and stands as the hold's session"
    );
}
