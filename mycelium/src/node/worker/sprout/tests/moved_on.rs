//! A lane sprouted beside whose session a carry moved to another
//! machine: the cell that sprouted it ends it by the id its sprout
//! was answered, and its node asks the machine it hears that session
//! stand on now, in the hold heard there. Skiff holds the cell, tern
//! began the lane and kestrel is where a carry took it.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::ended::{answers_to, asks_socket};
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
