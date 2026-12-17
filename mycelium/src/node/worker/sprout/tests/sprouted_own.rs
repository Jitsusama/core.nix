//! The lanes a cell sprouted, as the worker socket tells them to it:
//! each its node's book names its cell the starter of and the hold it
//! runs in the one sprouted from, here or on a machine beside this
//! one, with the address of the one session listed in the lane's hold
//! where one alone is; none that ended, and none another cell's.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

use super::beside::{skiff_beside_machines, sprouts};
use super::ended::{SHARED, answers_to};
use super::ends_with::{goes_unasked, lane};
use super::*;
use crate::node::Shared;
use crate::node::ended::lost::{Telling, relayed_in};

/// How long an answer of the worker socket is waited for: twice the
/// five minutes a sprout's asker is kept for its lane's session,
/// which cases beside these run out under a paused clock, so the
/// bound ends a connection that hangs and no answer that is late by
/// the node's own wait.
const ANSWERS_WITHIN: Duration = Duration::from_secs(600);

/// What `node`'s worker socket answers each of `asked`, in turn, on
/// one connection of this process's, as a line's JSON each: the
/// connection is read until every ask is answered or it closes, so
/// fewer answers than asks say it hung up. Each answer is waited for
/// [`ANSWERS_WITHIN`] and no longer.
pub(super) async fn answers_each(node: &Shared<Memory>, asked: &[&Value]) -> Vec<Value> {
    let (mut ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    let answers = super::super::super::socket::Answers {
        uid: rustix::process::geteuid().as_raw(),
        senses: false,
    };
    let holdings = super::super::super::Holdings::default();
    tokio::spawn(super::super::super::serve(
        theirs,
        node.clone(),
        answers,
        holdings,
    ));
    let (reading, mut writing) = ours.split();
    let mut lines = BufReader::new(reading).lines();
    let mut answered = Vec::new();
    for one in asked {
        let said = writing.write_all(format!("{one}\n").as_bytes()).await;
        if said.is_err() {
            break;
        }
        let line = tokio::time::timeout(ANSWERS_WITHIN, lines.next_line()).await;
        let line = line.unwrap_or_else(|_| panic!("{one} is answered within {ANSWERS_WITHIN:?}"));
        let Some(line) = line.expect("it is read") else {
            break;
        };
        answered.push(serde_json::from_str(&line).expect("an answer is JSON"));
    }
    answered
}

/// What a cell asks to be told the lanes it sprouted.
fn its_lanes() -> Value {
    json!({"SproutedOwn": {}})
}

/// What skiff's worker socket answers this process's cell of the
/// lanes it sprouted.
pub(super) async fn told(skiff: &Shared<Memory>) -> Value {
    let mut answered = answers_each(skiff, &[&its_lanes()]).await;
    answered.pop().expect("the read is answered")
}

/// The answer that tells `lanes` and nothing else.
pub(super) fn lanes(lanes: &Value) -> Value {
    json!({"Ok": {"SproutedOwn": {"lanes": lanes}}})
}

/// Has 4UHC5Q, in hold 5e551011 on `skiff`, sprout a lane on tern,
/// which begins it as 7e7e7e7e, where one session answers to T7E7E7.
pub(super) async fn sprouts_on_tern(skiff: &Shared<Memory>) {
    let _ends = skiff.asks.ending_as("tern", "7e7e7e7e", None);
    let on_tern = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(skiff, on_tern).await.expect("it sprouts on tern");
}

// A cell that ends its work ends the lanes it sprouted, as their
// starter, and nothing told it which those were: what each sprout
// answered is gone once its session has started again. The worker
// socket tells it, of its node's book: each lane by its machine and
// its hold, in their order, and the address of the one session
// listed in that hold where one alone is. The read writes nothing.
#[tokio::test]
async fn a_cell_is_told_each_lane_it_sprouted_here_and_on_a_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    lane(&skiff, "c1c1c1c1", "5e551011");
    let kept = fs::read(&book).expect("the book of starts");

    let answered = told(&skiff).await;

    assert_eq!(
        answered,
        lanes(&json!([
            {"machine": "skiff", "held": "c1c1c1c1"},
            {"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"},
        ])),
        "skiff's lane, whose hold lists no session, with no word for an address, then \
         tern's with the address its one session is listed as"
    );
    assert_eq!(
        fs::read(&book).expect("the book of starts"),
        kept,
        "the read writes nothing in the book of starts"
    );
}

// Which of two sessions listed in a lane's hold is the lane's own
// can't be told, so neither address is said, and the word is left
// out: whoever reads the lane ends nothing by it.
#[tokio::test]
async fn a_lane_whose_hold_lists_two_sessions_is_told_with_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    let mut second = presence("lane-second", "SECOND");
    second[crate::mesh::HELD_AS] = json!("7e7e7e7e");
    skiff.store.start_elsewhere("lane-second", "tern", second);
    skiff.read_sessions();

    let answered = told(&skiff).await;

    assert_eq!(
        answered,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e"}])),
        "the lane, and neither session's address"
    );
}

// An address told is what a cell ends a lane by, and its end is
// refused its starter while more than one session claims the lane's
// hold, listed by an address or not. So a session that claims the
// hold under a word that is no address costs the lane its address,
// as it costs its starter the end.
#[tokio::test]
async fn a_lane_whose_end_is_refused_as_shared_is_told_with_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    let mut unlisted = presence("lane-unlisted", "no address");
    unlisted[crate::mesh::HELD_AS] = json!("7e7e7e7e");
    skiff
        .store
        .start_elsewhere("lane-unlisted", "tern", unlisted);
    skiff.read_sessions();

    let answered = told(&skiff).await;
    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    let ended = answers_each(&skiff, &[&end]).await;

    assert_eq!(
        answered,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e"}])),
        "the lane, and no address to end it by"
    );
    assert_eq!(
        ended,
        [json!({"Err": SHARED})],
        "its end is refused as one more than one session claims"
    );
}

// The book says who started a lane and from which hold, and the
// asker is the one session listed in the hold the kernel shows its
// process below. So a cell is told no lane another cell sprouted,
// though it runs in the same hold, and none sprouted from another
// hold than the one it runs in, though the book names it the
// starter: the lanes told are those an end asked as their starter
// would take.
#[tokio::test]
async fn a_cell_is_told_no_lane_another_cell_sprouted_nor_one_sprouted_from_another_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    lane(&skiff, "c2c2c2c2", "b0b0d1ce");

    answers_to(&skiff, "7WRKR9");
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "a cell the book names the starter of none is told none"
    );

    answers_to(&skiff, "4UHC5Q");
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"}])),
        "the lane it sprouted from the hold it runs in, and not the one the book says it \
         sprouted from another hold"
    );
}

// A lane that ended is one nobody ends, so it is told no more: one
// held here once nothing of it lies among the held sessions, or once
// how it ended is kept there, and one on a machine beside once this
// node has relayed an end of it.
#[tokio::test]
async fn a_lane_that_ended_is_told_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    lane(&skiff, "c1c1c1c1", "5e551011");
    lane(&skiff, "c4c4c4c4", "5e551011");
    let here = |held: &str| json!({"machine": "skiff", "held": held});
    let on_tern = json!({"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"});
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([here("c1c1c1c1"), here("c4c4c4c4"), on_tern])),
        "each of the three while it lives"
    );

    goes_unasked(&skiff, "c1c1c1c1");
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([here("c4c4c4c4"), on_tern])),
        "one whose record and socket went is told no more"
    );

    fs::write(skiff.held.join("c4c4c4c4.ended"), "{}").expect("how it ended is kept");
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([on_tern])),
        "one whose end is kept beside its record is told no more"
    );

    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    let ended = answers_each(&skiff, &[&end]).await;
    assert_eq!(
        ended,
        [json!({"Ok": {"Ended": {"machine": "tern", "held": "7e7e7e7e", "ending": "gently"}}})],
        "tern ends the lane for its starter"
    );
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "one this node relayed an end of is told no more"
    );
}

/// What 4UHC5Q is answered where the end it asked of the lane it
/// sprouted on tern went to the link and no answer came.
const UNANSWERED: &str = "7e7e7e7e may still end on tern, since the end went to the link to it: \
                          the link to tern dropped before it answered";

/// When skiff tells its cell the end of its one lane, on tern, was
/// asked, having told that lane and no other with `address`.
async fn end_asked_of_its_lane(skiff: &Shared<Memory>, address: &Value) -> jiff::Timestamp {
    let told = told(skiff).await;
    let asked = told.pointer("/Ok/SproutedOwn/lanes/0/end_asked");
    let asked = asked.and_then(Value::as_str).map(str::parse);
    let Some(Ok(asked)) = asked else {
        panic!("wanted the lane told with when its end was asked, a time: {told}");
    };
    let lane = json!({"machine": "tern", "held": "7e7e7e7e", "address": address,
                      "end_asked": asked});
    assert_eq!(told, lanes(&json!([lane])), "the one lane, whole");
    asked
}

// An end that went to the link and was not answered may have taken
// the lane or left it running, and this node can't tell which. A
// lane left out then is one its cell never ends and never hears of,
// so it is told still, with when its end was asked, and the same by
// what a node started again reads of the file this one kept.
#[tokio::test]
async fn a_lane_beside_whose_end_went_unanswered_is_told_with_when_it_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let kept = dir.path().join("lost-asked.jsonl");
    let read_anew = |skiff: &mut Shared<Memory>| {
        let told = crate::node::idle::Told::keeping_in(dir.path().join("lost-told.jsonl"));
        let relayed = relayed_in(&kept, jiff::Timestamp::now());
        skiff.lost = Arc::new(Telling::keeping(told, relayed));
    };
    read_anew(&mut skiff);
    sprouts_on_tern(&skiff).await;
    skiff.asks.dropping_unanswered_as("tern");
    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    let before = jiff::Timestamp::now();
    assert_eq!(
        answers_each(&skiff, &[&end]).await,
        [json!({"Err": UNANSWERED})],
        "the end goes to the link and no answer comes"
    );
    let asked = end_asked_of_its_lane(&skiff, &json!("T7E7E7")).await;
    let off = asked.duration_since(before).abs();
    assert!(
        off < jiff::SignedDuration::from_hours(1),
        "wanted the end said as asked about when it was, and it is {off:?} off: {asked}"
    );

    read_anew(&mut skiff);
    assert_eq!(
        end_asked_of_its_lane(&skiff, &json!("T7E7E7")).await,
        asked,
        "what a node started again reads of the file tells the same time"
    );
}

// An end asked again that the lane's machine answers settles the
// one that went unanswered: the lane ended, and is told no more.
#[tokio::test]
async fn a_lane_beside_whose_unanswered_end_is_answered_since_is_told_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    skiff.asks.dropping_unanswered_as("tern");
    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    assert_eq!(
        answers_each(&skiff, &[&end]).await,
        [json!({"Err": UNANSWERED})],
        "the end goes to the link and no answer comes"
    );
    end_asked_of_its_lane(&skiff, &json!("T7E7E7")).await;

    let _ends = skiff.asks.ending_as("tern", "7e7e7e7e", None);
    assert_eq!(
        answers_each(&skiff, &[&end]).await,
        [json!({"Ok": {"Ended": {"machine": "tern", "held": "7e7e7e7e", "ending": "gently"}}})],
        "tern answers the end asked again"
    );
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "a lane whose end its machine answered is told no more"
    );

    skiff.asks.dropping_unanswered_as("tern");
    assert_eq!(
        answers_each(&skiff, &[&end]).await,
        [json!({"Err": UNANSWERED})],
        "an end asked once more goes unanswered"
    );
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "and the lane tern answered as ended stays told no more"
    );
}

// The book keeps one id on two machines as two holds, which only
// chance gives, and an end asked by that id goes to the machine its
// newest start landed on. So of two lanes a cell sprouted under one
// id the one begun last is told, and the other, which no end asked
// as its starter would take, is not.
#[tokio::test]
async fn of_two_lanes_held_by_one_id_the_one_begun_last_is_told_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    lane(&skiff, "7e7e7e7e", "5e551011");

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"}])),
        "tern's lane, begun last, and not the one skiff's book dates before it under \
         the same id"
    );
}

// The read takes nothing, so one that names anything is refused
// whole, in words that say no call asks it and whom a session tells:
// a word a later build may give it must not be read as none by a
// node from before.
#[tokio::test]
async fn a_read_of_its_lanes_that_names_anything_is_refused_and_says_whom_to_tell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    lane(&skiff, "c1c1c1c1", "5e551011");
    let named = json!({"SproutedOwn": {"held": "c1c1c1c1"}});

    let refused = answers_each(&skiff, &[&named]).await;

    assert_eq!(
        refused,
        [json!({"Err": format!(
            "a read of the lanes a cell sprouted names nothing, and this one names \
             something, so no lane is told: no call of mycelium's asks this read, so {}",
            crate::acts::TELLS
        )})],
        "a read that names a hold is answered as one that names none"
    );
}

// A connection that holds a presence answers that presence's asks,
// and a read is asked on a connection of its own, as every other
// read is: the lanes are told to a connection that opens with the
// ask.
#[tokio::test]
async fn a_connection_holding_a_presence_is_told_no_lanes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    lane(&skiff, "c1c1c1c1", "5e551011");
    let present = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});

    let answered = answers_each(&skiff, &[&present, &its_lanes()]).await;

    assert_eq!(
        answered,
        [
            json!({"Ok": "Present"}),
            json!({"Err": "a watch or a read is asked on a connection of its own"}),
        ],
        "its presence is held, and the read is refused on that connection"
    );
}

/// What skiff's worker socket answers this process's hold a sprout, a
/// read of its lanes and an end of a lane, each asked on a connection
/// of its own, in that order.
async fn each_ask_answered(skiff: &Shared<Memory>) -> Vec<Value> {
    let sprout = json!({"Sprout": {"words": ["Look"]}});
    let read = its_lanes();
    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    let mut answered = Vec::new();
    for ask in [&sprout, &read, &end] {
        answered.extend(answers_each(skiff, &[ask]).await);
    }
    answered
}

/// Each of the three asks ([`each_ask_answered`]) refused as `why`.
fn each_refused(why: &str) -> Vec<Value> {
    vec![json!({"Err": why}); 3]
}

// Which cell asks is the one session the node lists in the asking
// hold. Where it lists none, every ask from that hold is refused in
// one line that names no act, where a read of its lanes and an end
// were told no cell was there to sprout. A hold no session says at
// all may hold one that hasn't said its presence yet, so there the
// line ends on asking again.
#[tokio::test]
async fn an_ask_from_a_hold_no_session_says_is_refused_in_one_line_ending_on_asking_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    // Its presence names no owner now, so it is listed in no hold.
    skiff
        .store
        .start_here("01a1", presence("01a1", "4UHC5Q"), true);
    skiff.read_sessions();

    assert_eq!(
        each_ask_answered(&skiff).await,
        each_refused(
            "no session is listed in 5e551011, so which cell asks can't be told; ask again \
             once its session is listed"
        ),
        "a sprout, a read of its lanes and an end of a lane, each in the one line"
    );
}

// Asking again changes nothing where the hold's session says it has
// ended: none is to be listed there by waiting, so the line names no
// way.
#[tokio::test]
async fn an_ask_from_a_hold_whose_session_ended_is_refused_in_the_line_with_no_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let mut ended = presence("01a1", "4UHC5Q");
    ended["owner"] = json!({"pid": P4242});
    skiff.store.start_here("01a1", ended, false);
    skiff.read_sessions();

    assert_eq!(
        each_ask_answered(&skiff).await,
        each_refused("no session is listed in 5e551011, so which cell asks can't be told"),
        "each in the one line, which ends on no way"
    );
}

// Nor can it be told where two sessions are listed in the asking
// hold: the same line, of more than one, and no way.
#[tokio::test]
async fn an_ask_from_a_hold_that_lists_two_sessions_is_refused_in_the_line_of_more_than_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let mut second = presence("01c3", "SECOND");
    second["owner"] = json!({"pid": P4242});
    skiff.store.start_here("01c3", second, true);
    skiff.read_sessions();

    assert_eq!(
        each_ask_answered(&skiff).await,
        each_refused(
            "more than one session is listed in 5e551011, so which cell asks can't be told"
        ),
        "each in the one line"
    );
}

/// What skiff's worker socket tells this process's cell of its lanes,
/// with how many times the node's thread took hold of a book of
/// starts to tell it.
async fn told_holding_the_book(skiff: &Shared<Memory>) -> (Value, usize) {
    use crate::node::starts::Starts;
    let before = Starts::held_by_this_thread();
    let answered = told(skiff).await;
    (answered, Starts::held_by_this_thread() - before)
}

// U30BT9 01fdfc55: the read took hold of the book once for who
// started each hold, once for each machine a lane landed on and
// once more for every lane, on the node's thread, so a cell with
// many starts held the book that many times in one answer. The
// book is read once for the whole answer, however many lanes.
#[tokio::test]
async fn a_read_of_its_lanes_holds_the_book_once_however_many_lanes_it_tells() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    let (one, for_one) = told_holding_the_book(&skiff).await;
    for n in 0..12 {
        lane(&skiff, &format!("c{n:07}"), "5e551011");
    }

    let (thirteen, for_thirteen) = told_holding_the_book(&skiff).await;

    let told_of = |answered: &Value| {
        let lanes = answered.pointer("/Ok/SproutedOwn/lanes");
        lanes.and_then(Value::as_array).map(Vec::len)
    };
    assert_eq!(
        (told_of(&one), told_of(&thirteen)),
        (Some(1), Some(13)),
        "tern's lane alone, then it and twelve held here: {thirteen}"
    );
    assert_eq!(
        (for_one, for_thirteen),
        (1, 1),
        "the book is held once to tell one lane, and once to tell thirteen"
    );
}

// The same finding: whether each lane ended is looked for among the
// held sessions, a file at a time, and that was done on the node's
// thread, which every other ask waits on. It is done apart from it.
#[tokio::test]
async fn a_read_of_its_lanes_looks_for_each_lanes_end_apart_from_the_nodes_thread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    lane(&skiff, "c1c1c1c1", "5e551011");

    let answered = told(&skiff).await;

    assert_eq!(
        answered,
        lanes(&json!([{"machine": "skiff", "held": "c1c1c1c1"}])),
        "its lane here, which was looked for"
    );
    let on = lanes::looked_from(&skiff.held);
    // A test's runtime has one thread, this one, which is the node's.
    assert!(
        on.is_some_and(|on| on != std::thread::current().id()),
        "wanted the look made on a thread apart from the node's, and it was on {on:?}"
    );
}
