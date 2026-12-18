//! A lane sprouted beside that the cell that sprouted it asks
//! carried: its node asks the machine the lane stands on, saying
//! which cell asks and from which hold, and answers of the id asked;
//! what it refuses itself, with that machine asked nothing; and
//! what it says as its own word where no answer came.
//! Skiff holds the cell, tern began the lane and kestrel is where a
//! carry took it.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::ended::{answers_to, asks_socket};
use super::ends_with::lane;
use super::*;

/// The session the machines' fixture stands in the lane's hold on
/// tern.
const LANE: &str = "lane-tern-7e7e7e7e";

/// The hypha every session these stand says it works.
const HYPHA: &str = "QEST-20261106-KP0L6A";

/// Why the cell asks.
const WHY: &str = "tern is to be emptied";

/// The carries a machine standing in was asked, each as it was said.
type Carries = Arc<Mutex<Vec<Value>>>;

/// Skiff, its cell `4UHC5Q` having sprouted a lane on tern, held
/// there as `7e7e7e7e`; with what tern, standing in, is asked to
/// carry, each of which it refuses with `refusing` where that says
/// why.
async fn sprouted_on_tern(dir: &Path, refusing: Option<&str>) -> (Shared<Memory>, Carries) {
    let (skiff, _given, _book) = skiff_beside_machines(dir);
    let terns = skiff.asks.carrying_as("tern", "7e7e7e7e", refusing);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts on tern");
    skiff.read_sessions();
    answers_to(&skiff, "4UHC5Q");
    (skiff, terns)
}

/// Has skiff hear `session` on `machine` in the hold `held`, as the
/// link from that machine tells a session, saying the hypha it works
/// where `works`.
fn heard_in(skiff: &Shared<Memory>, session: &str, (machine, held): (&str, &str), works: bool) {
    let mut heard = presence(session, "T7E7E7");
    heard[crate::mesh::HELD_AS] = json!(held);
    if !works {
        heard.as_object_mut().expect("a presence").remove("quest");
    }
    skiff.store.start_elsewhere(session, machine, heard);
    skiff.read_sessions();
}

/// What the cell asks its worker socket: the carry to wren of the
/// lane held as `held`, the id its sprout was answered, for `why`.
fn carry_of(held: &str, why: &str) -> Value {
    json!({"CarryStarted": {"held": held, "to": "wren", "why": why}})
}

/// The carry a machine is asked for the cell of the lane it holds as
/// `stands`: the hypha its session says, the hold the cell asks
/// from as the unit, and never as the person's.
fn asked_for(stands: &str) -> Value {
    json!({"quest": HYPHA, "to": "wren", "checked": false,
           "asked": {"unit": "5e551011", "why": WHY,
                     "starter": {"cell": "4UHC5Q", "held": stands}}})
}

/// What a stand-in asked no carry holds.
const NONE: [Value; 0] = [];

/// What a stand-in was asked to carry.
fn asked_of(carries: &Carries) -> Vec<Value> {
    carries.lock().expect("what it was asked").clone()
}

// A cell that sprouted a lane on the machine beside its own could end
// it and move it nowhere: its worker socket took no such ask, so a
// lane on a machine being emptied waited on its own session, a
// program on the machine that made it, or the person. The cell asks
// by the id its sprout was answered, a machine and a reason, and its
// node asks the machine the lane began on, saying the hypha it hears
// the lane's session work, the cell and the hold it asks from.
#[tokio::test]
async fn a_cell_has_the_lane_it_sprouted_beside_carried_by_the_machine_it_began_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path(), None).await;

    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        json!({"Ok": {"CarriedStarted": {"machine": "tern", "held": "7e7e7e7e", "to": "wren"}}}),
        "answered of the id the cell asked, the machine asked and where the lane goes"
    );
    assert_eq!(
        asked_of(&terns),
        vec![asked_for("7e7e7e7e")],
        "tern is asked once, for the cell as the starter of the hold its lane stands in"
    );
}

// A lane moves as its machine is emptied. The node follows it as it
// follows it for an end: it asks the machine it hears the lane's
// session stand on now, of the hold heard there, and answers of the
// id the cell asked.
#[tokio::test]
async fn a_cell_has_its_lane_carried_on_from_the_machine_a_carry_took_it_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path(), None).await;
    let kestrels = skiff.asks.carrying_as("kestrel", "0b0b0b0b", None);
    heard_in(&skiff, LANE, ("kestrel", "0b0b0b0b"), true);

    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        json!({"Ok": {"CarriedStarted": {"machine": "kestrel", "held": "7e7e7e7e", "to": "wren"}}}),
        "answered of the id the cell asked and the machine its lane stands on now"
    );
    assert_eq!(
        asked_of(&kestrels),
        vec![asked_for("0b0b0b0b")],
        "kestrel is asked, of the hold the lane stands in there"
    );
    assert_eq!(asked_of(&terns), NONE, "and tern is asked nothing");
}

// What the lane's machine refuses is its own word, judged by its own
// book, so the cell is told it as that machine's after this node's
// words of what it asked.
#[tokio::test]
async fn a_cell_is_told_as_its_own_what_the_lanes_machine_refuses_of_its_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refusing = Some("tern's book doesn't say the session asking on skiff began it");
    let (skiff, terns) = sprouted_on_tern(dir.path(), refusing).await;

    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        json!({"Err": "skiff asked tern to carry 7e7e7e7e, and tern refused in its own words: \
                       tern's book doesn't say the session asking on skiff began it"}),
        "as tern refused it, said as no word of this node's"
    );
    assert_eq!(asked_of(&terns).len(), 1, "tern is asked once");
}

// What a cell is given of a hold is what its node's own book says,
// so a carry is asked of no machine for the hold the cell runs in, a
// hold the book keeps no sprout of its as, a lane another cell in
// its hold names, a lane two sessions claim, or one whose session
// says no hypha; and a reason is one plain line. Each is refused in
// words that end on what to do, with tern asked nothing.
#[tokio::test]
async fn a_cell_is_refused_the_carry_of_a_hold_its_nodes_book_doesnt_name_its_lane() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path(), None).await;
    let refused = |why: String| json!({ "Err": why });
    let no_sprout = |address: &str, held: &str| {
        refused(format!(
            "skiff's book names no lane held as {held} that {address} sprouted from \
             5e551011, so nothing is carried: a session carries a lane it sprouted from \
             the hold it runs in, by the id its sprout was answered"
        ))
    };

    assert_eq!(
        asks_socket(&skiff, &carry_of("5e551011", WHY)).await,
        refused(
            "skiff holds 5e551011 as the hold this session runs in, which is no lane it \
             sprouted, so nothing is carried: a session asks its own carry with `mycelium \
             carry HYPHA --to MACHINE --itself --why WHY`"
                .to_owned()
        ),
        "its own hold is no lane of its"
    );
    for held in ["0a0a0a0a", "../7e7e7e7e"] {
        assert_eq!(
            asks_socket(&skiff, &carry_of(held, WHY)).await,
            no_sprout("4UHC5Q", held),
            "{held} is no lane it sprouted"
        );
    }
    answers_to(&skiff, "7WRKR9");
    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        no_sprout("7WRKR9", "7e7e7e7e"),
        "a cell the book doesn't name the lane's starter"
    );
    answers_to(&skiff, "4UHC5Q");
    let long = "x".repeat(513);
    for why in ["", " ", long.as_str(), "a line\nand another"] {
        assert_eq!(
            asks_socket(&skiff, &carry_of("7e7e7e7e", why)).await,
            refused(
                "skiff asks a lane's carry for its starter only with a reason of 512 bytes \
                 at most, in one line that holds no control or format character, so nothing \
                 was asked: say why in such a line"
                    .to_owned()
            ),
            "a reason of {} bytes is none it asks with",
            why.len()
        );
    }

    heard_in(&skiff, LANE, ("tern", "7e7e7e7e"), false);
    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        refused(
            "skiff hears no one session in 7e7e7e7e on tern that says the hypha it \
             extends, so nothing was asked: ask again once that session is listed"
                .to_owned()
        ),
        "a lane whose session says no hypha is asked carried under none"
    );
    heard_in(&skiff, LANE, ("tern", "7e7e7e7e"), true);
    heard_in(&skiff, "lane-twin", ("tern", "7e7e7e7e"), true);
    assert_eq!(
        asks_socket(&skiff, &carry_of("7e7e7e7e", WHY)).await,
        refused(
            "skiff's book can't say which of the sessions that claim 7e7e7e7e on tern \
             4UHC5Q started, so nothing is carried: ask that session to carry itself"
                .to_owned()
        ),
        "a hold two sessions claim is no one cell's to carry"
    );
    assert_eq!(asked_of(&terns), NONE, "and tern is asked nothing");
}

// What the link to the lane's machine says where no answer came is
// this node's own word, told apart from that machine's refusal: a
// carry that went and was not answered may be carried all the same,
// one that never left is not, and an answer that is no carry is
// said as none, by nothing of what it held.
#[tokio::test]
async fn a_carry_no_answer_came_to_is_told_apart_from_one_the_lanes_machine_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _terns) = sprouted_on_tern(dir.path(), None).await;
    let carry = carry_of("7e7e7e7e", WHY);

    skiff.asks.dropping_unanswered_as("tern");
    assert_eq!(
        asks_socket(&skiff, &carry).await,
        json!({"Err": "skiff sent tern the carry of 7e7e7e7e and no answer came, so it may be \
                       carried all the same; look where it runs before asking again: the \
                       link to tern dropped before it answered"}),
        "a carry that went and was not answered"
    );

    skiff.asks.taking_no_ask_as("tern");
    assert_eq!(
        asks_socket(&skiff, &carry).await,
        json!({"Err": "skiff asked tern nothing, so 7e7e7e7e isn't carried: the link to tern \
                       has just dropped"}),
        "a carry that never left this node"
    );

    let odd = Ok(Response::StartedBy(
        [("0a0a0a0a".to_owned(), "osprey".to_owned())].into(),
    ));
    let _carries = skiff.asks.answering_each_carry_as("tern", "7e7e7e7e", odd);
    assert_eq!(
        asks_socket(&skiff, &carry).await,
        json!({"Err": "skiff asked tern to carry 7e7e7e7e, and tern answered with no carry: \
                       ask again"}),
        "an answer that is no carry"
    );
}

// A carry is asked on a connection of its own, as a lane's end is:
// one asked after a presence is refused in the words every such ask
// is, and no machine is asked.
#[tokio::test]
async fn a_carry_asked_after_a_presence_is_refused_as_one_that_opens_a_connection() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path(), None).await;
    let present = json!({"Presence": {"presence": presence("01c3", "8WRKR2")}});
    let carry = carry_of("7e7e7e7e", WHY);
    let own = "a sprout, its end or carry, a lend, a run or naming opens a connection";

    assert_eq!(
        sprouted_own::answers_each(&skiff, &[&present, &carry]).await,
        [json!({"Ok": "Present"}), json!({"Err": own})],
        "held to a presence, the connection carries no lane"
    );
    assert_eq!(asked_of(&terns), NONE, "and tern is asked nothing");
}

// A lane that stands on the cell's own machine has a session that
// carries itself, and a node asks a starter's carry only through a
// link: it is refused, saying so.
#[tokio::test]
async fn a_cell_is_refused_the_carry_of_a_lane_that_stands_on_its_own_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, terns) = sprouted_on_tern(dir.path(), None).await;
    lane(&skiff, "c1c1c1c1", "5e551011");

    assert_eq!(
        asks_socket(&skiff, &carry_of("c1c1c1c1", WHY)).await,
        json!({"Err": "skiff holds c1c1c1c1 itself, and asks a lane's carry for its starter \
                       only of a machine beside it, so nothing was carried: ask its session \
                       to carry itself"}),
        "a lane sprouted below its own hold is carried for no starter"
    );
    assert_eq!(asked_of(&terns), NONE, "and tern is asked nothing");
}
