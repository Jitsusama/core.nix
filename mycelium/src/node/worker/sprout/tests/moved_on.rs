//! A lane sprouted beside whose session a carry moved to another
//! machine: the cell that sprouted it ends it by the id its sprout
//! was answered, and its node asks the machine it hears that session
//! stand on now, in the hold heard there. Until it ends there the
//! cell is told that lane where it stands, with the address heard
//! there, and no more once it ended. Skiff holds the cell, tern
//! began the lane and kestrel is where a carry took it.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::ended::{answers_to, asks_socket};
use super::ends_with::lane;
use super::sprouted_own::{lanes, told};
use super::*;
use crate::hold::end::Asker;

/// The session the machines' fixture stands in the lane's hold on
/// tern.
const LANE: &str = "lane-tern-7e7e7e7e";

/// The ends a machine standing in was asked: the hold each named and
/// whom it was asked for.
type Ends = Arc<Mutex<Vec<(String, Asker)>>>;

/// Skiff, its cell `4UHC5Q` having sprouted a lane on tern, held
/// there as `7e7e7e7e`, whose session its book keeps as naming that
/// hold; with what tern, standing in, is asked to end.
async fn sprouted_on_tern(dir: &Path) -> (Shared<Memory>, Ends) {
    let (skiff, _given, _book) = skiff_beside_machines(dir);
    let terns = skiff.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts on tern");
    skiff.read_sessions();
    let kept = skiff.starts.started("7e7e7e7e", "tern");
    assert_eq!(
        kept.map(|start| start.session),
        Some(vec![LANE.to_owned()]),
        "skiff's book keeps the session that named the lane's hold"
    );
    answers_to(&skiff, "4UHC5Q");
    (skiff, terns)
}

/// Has skiff hear `session` on `machine` in the hold `held`, as the
/// link from that machine tells a session a carry brought it.
fn heard_in(skiff: &Shared<Memory>, session: &str, machine: &str, held: &str) {
    let mut moved = presence(session, "T7E7E7");
    moved[crate::mesh::HELD_AS] = json!(held);
    skiff.store.start_elsewhere(session, machine, moved);
    skiff.read_sessions();
}

/// What the cell asks its worker socket: the end of the lane by the
/// id its sprout was answered.
fn end_of_its_lane() -> Value {
    json!({"EndStarted": {"held": "7e7e7e7e"}})
}

/// What a stand-in was asked to end, and for whom.
fn asked_of(ends: &Ends) -> Vec<(String, Asker)> {
    ends.lock().expect("what it was asked").clone()
}

// A cell on a worker sprouted a lane on the worker beside it, and
// that machine was emptied: the lane's session was carried to a third
// and stood there in another hold. The end its starter asked went
// where its book said the lane began, which held nothing as that id,
// and the hold the lane ran in was no start its book kept, so the
// cell could end its own lane by neither id. Its node asks the
// machine it hears the lane's session stand on now, in the hold heard
// there, for the cell as its starter, and answers of the id asked.
#[tokio::test]
async fn a_cell_ends_the_lane_it_sprouted_beside_on_the_machine_a_carry_took_it_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path()).await;
    let kestrels = skiff.asks.ending_as("kestrel", "0b0b0b0b", None);
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");

    assert_eq!(
        asks_socket(&skiff, &end_of_its_lane()).await,
        json!({"Ok": {"Ended": {"machine": "kestrel", "held": "7e7e7e7e", "ending": "gently"}}}),
        "answered of the id the cell asked and the machine its lane ended on"
    );
    assert_eq!(
        asked_of(&kestrels),
        vec![("0b0b0b0b".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "kestrel is asked to end the hold the lane stands in there, for its starter"
    );
    assert_eq!(asked_of(&terns), Vec::new(), "and tern is asked nothing");
    assert!(
        skiff.lost.end_relayed("kestrel", "0b0b0b0b"),
        "the end kestrel took is noted, so the cell is told of no loss"
    );
}

// A cell on a worker sprouts a lane on the worker beside it, carries
// it to a third and ends it there. Were the end noted of the hold
// the lane stood in on the third alone, and not of the machine and
// the id its book keeps the lane by, each read after would tell the
// cell that lane still, with no address.
// An end answered where a carry took the lane is kept of the
// machine it began on and the id its sprout was answered too.
#[tokio::test]
async fn a_cell_is_told_no_more_of_a_lane_it_ended_where_a_carry_took_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _terns) = sprouted_on_tern(dir.path()).await;
    let _kestrels = skiff.asks.ending_as("kestrel", "0b0b0b0b", None);
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");
    let living = told(&skiff).await;
    assert_eq!(
        living["Ok"]["SproutedOwn"]["lanes"][0]["held"], "7e7e7e7e",
        "moved and living, it is told by the id its sprout was answered: {living}"
    );

    let ended = asks_socket(&skiff, &end_of_its_lane()).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "kestrel",
        "it ends where the carry took it: {ended}"
    );

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "ended where the carry took it, it is told to its cell no more"
    );
}

// A cell that ends its work ends each lane it is told with an
// address, once that lane's work is over. A lane a carry moved
// lives in a hold its starter's book names nothing of, so told by
// the machine it began on it has no address, and its starter's end
// leaves it running where nobody ends it. It is told where this
// node hears it stand, with the address heard there, and by the id
// its sprout was answered, which is the id an end reaches it by.
#[tokio::test]
async fn a_cell_is_told_a_lane_a_carry_moved_where_it_stands_with_its_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path()).await;
    let kestrels = skiff.asks.ending_as("kestrel", "0b0b0b0b", None);
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");

    let living = told(&skiff).await;

    let stands = json!({"machine": "kestrel", "held": "7e7e7e7e", "address": "T7E7E7"});
    assert_eq!(
        living,
        lanes(&json!([stands])),
        "told on the machine it is heard on, by the id its sprout was answered"
    );
    let held = &living["Ok"]["SproutedOwn"]["lanes"][0]["held"];
    let ended = asks_socket(&skiff, &json!({"EndStarted": {"held": held}})).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "kestrel",
        "an end asked by the id that line names ends it where it stands: {ended}"
    );
    assert_eq!(
        asked_of(&kestrels),
        vec![("0b0b0b0b".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "kestrel is asked to end the hold the lane stands in"
    );
    assert_eq!(asked_of(&terns), Vec::new(), "and tern is asked nothing");
}

/// When `told` says the end of the first lane it tells was asked,
/// which a case holds to be a time.
fn end_asked_in(told: &Value) -> Value {
    let asked = told.pointer("/Ok/SproutedOwn/lanes/0/end_asked");
    let read = asked.and_then(Value::as_str).map(str::parse);
    assert!(
        matches!(read, Some(Ok::<jiff::Timestamp, _>(_))),
        "wanted the lane told with when its end was asked, a time: {told}"
    );
    asked.cloned().unwrap_or_default()
}

// An end asked where a carry took the lane that goes to the link
// unanswered may have ended it or left it running. Were the asking
// kept of the hold asked there alone, the cell would be told the
// lane by the machine it began on with no word that its end was
// asked. It is told with when that was, where it stands while it is
// heard there, and by the machine it began on once it is heard no
// more.
#[tokio::test]
async fn a_lane_whose_end_went_unanswered_where_a_carry_took_it_is_told_with_when_it_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _terns) = sprouted_on_tern(dir.path()).await;
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");
    skiff.asks.dropping_unanswered_as("kestrel");

    assert_eq!(
        asks_socket(&skiff, &end_of_its_lane()).await,
        json!({"Err": "0b0b0b0b may still end on kestrel, since the end went to the link to \
                       it: the link to kestrel dropped before it answered"}),
        "the end goes to the link to kestrel and no answer comes"
    );

    let heard = told(&skiff).await;
    let asked = end_asked_in(&heard);
    let stands = json!({"machine": "kestrel", "held": "7e7e7e7e", "address": "T7E7E7",
                        "end_asked": asked});
    assert_eq!(
        heard,
        lanes(&json!([stands])),
        "heard where the carry took it, it is told there with when its end was asked"
    );

    let gone = skiff.store.remove_presence(LANE, "kestrel");
    gone.expect("the lane's presence on kestrel goes");
    skiff.read_sessions();
    let unheard = told(&skiff).await;
    let asked = end_asked_in(&unheard);
    assert_eq!(
        unheard,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e", "end_asked": asked}])),
        "heard no more, it is told by the machine it began on, its end asked still"
    );
}

// Which session is the lane's can't be told where two claim the hold
// it stands in, so it is told there with no address, as a lane that
// never moved is. Lanes are told in the order of the machines they
// are told on.
#[tokio::test]
async fn a_lane_a_carry_moved_into_a_hold_two_sessions_claim_is_told_there_with_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _terns) = sprouted_on_tern(dir.path()).await;
    lane(&skiff, "c1c1c1c1", "5e551011");
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");
    heard_in(&skiff, "another-lane", "kestrel", "0b0b0b0b");

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([{"machine": "kestrel", "held": "7e7e7e7e"},
                      {"machine": "skiff", "held": "c1c1c1c1"}])),
        "where it stands and with no address, ahead of the lane held on skiff"
    );
}

// A carry that failed leaves the lane on the machine it began on,
// begun again there in another hold. Its end is asked of that
// machine by the id the cell asked, and answered of that id, so the
// end kept is of the lane as the book names it, and it is told no
// more.
#[tokio::test]
async fn a_lane_begun_again_where_it_began_and_ended_there_is_told_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path()).await;
    heard_in(&skiff, LANE, "tern", "0d0d0d0d");

    let ended = asks_socket(&skiff, &end_of_its_lane()).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "tern",
        "it ends where it began: {ended}"
    );
    assert_eq!(
        asked_of(&terns).last().map(|(held, _)| held.as_str()),
        Some("7e7e7e7e"),
        "asked by the id its sprout was answered"
    );
    assert_eq!(
        told(&skiff).await,
        lanes(&json!([])),
        "ended where it began, in whatever hold, it is told to its cell no more"
    );
}

// A lane begun again on the machine it began on stands there in a
// hold its starter's book names nothing of, and that machine's node
// alone follows it from the id asked. This node follows it nowhere,
// so it is told as the book names it, with no address.
#[tokio::test]
async fn a_lane_begun_again_where_it_began_is_told_as_its_book_names_it_with_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _terns) = sprouted_on_tern(dir.path()).await;
    heard_in(&skiff, LANE, "tern", "0d0d0d0d");

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([{"machine": "tern", "held": "7e7e7e7e"}])),
        "on the machine it began on, by the id its sprout was answered, with no address"
    );
}

// What the machine a lane moved to refuses is its own word, said as
// that machine's after this node's words of the machine and hold it
// asked, as a refusal from where a lane began is.
#[tokio::test]
async fn a_cell_is_told_as_its_own_what_the_machine_its_lane_moved_to_refuses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path()).await;
    let refusing = Some("kestrel ends 0b0b0b0b for no starter");
    let kestrels = skiff.asks.ending_as("kestrel", "0b0b0b0b", refusing);
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");

    assert_eq!(
        asks_socket(&skiff, &end_of_its_lane()).await,
        json!({"Err": "0b0b0b0b wasn't ended on kestrel, which refused in its own words: \
                       kestrel ends 0b0b0b0b for no starter"}),
        "as kestrel refused it, said as no word of this node's"
    );
    assert_eq!(asked_of(&kestrels).len(), 1, "kestrel is asked once");
    assert_eq!(asked_of(&terns), Vec::new(), "and tern is asked nothing");
}

// A hold is its presence's own word, so where this node hears the
// lane's session in a hold that is no id, or hears two sessions its
// book keeps of the lane in two holds, it follows neither and asks
// the machine the lane began on, as it did; a session of another
// start's, heard anywhere, moves no end of this lane; and a lane
// heard in another hold on the machine it began on was begun again
// there, which that machine follows from the id asked.
#[tokio::test]
async fn a_lane_heard_in_no_one_hold_is_ended_where_its_book_says_it_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path()).await;
    let kestrels = skiff.asks.ending_as("kestrel", "0b0b0b0b", None);
    let ospreys = skiff.asks.ending_as("osprey", "0c0c0c0c", None);
    heard_in(&skiff, "another-lane", "kestrel", "0b0b0b0b");
    heard_in(&skiff, LANE, "kestrel", "../0b0b0b0b");

    let ended = asks_socket(&skiff, &end_of_its_lane()).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "tern",
        "a hold that is no id is followed nowhere: {ended}"
    );
    assert_eq!(asked_of(&terns).len(), 1, "tern is asked, where it began");

    heard_in(&skiff, LANE, "tern", "0d0d0d0d");
    let ended = asks_socket(&skiff, &end_of_its_lane()).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "tern",
        "a lane begun again where it began is asked there: {ended}"
    );
    assert_eq!(
        asked_of(&terns).last().map(|(held, _)| held.as_str()),
        Some("7e7e7e7e"),
        "by the id the cell asked, which tern follows itself"
    );

    // A second session comes to name the lane's hold on tern, so the
    // book keeps two of it, and each is then heard in a hold apart.
    heard_in(&skiff, "lane-twin", "tern", "7e7e7e7e");
    heard_in(&skiff, LANE, "kestrel", "0b0b0b0b");
    heard_in(&skiff, "lane-twin", "osprey", "0c0c0c0c");
    let ended = asks_socket(&skiff, &end_of_its_lane()).await;
    assert_eq!(
        ended["Ok"]["Ended"]["machine"], "tern",
        "two sessions of the lane in two holds are followed to neither: {ended}"
    );
    assert_eq!(asked_of(&terns).len(), 3, "tern is asked again");
    assert_eq!(asked_of(&kestrels), Vec::new(), "kestrel is asked nothing");
    assert_eq!(
        asked_of(&ospreys),
        Vec::new(),
        "and osprey is asked nothing"
    );
}
