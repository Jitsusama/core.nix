//! The sessions of one quest carried together between two worker
//! machines, held to what the machine they go to is asked of them
//! and to the places it has: it is asked of each before any is
//! told, a yes to them all lets them all, a no to one lets none, and
//! a machine with a place for one of two is carried neither. And
//! where the quest's own trees go, of a carry that told only some.

use super::super::carries_itself::{listed, skiff_given_a_session_alone};
use super::super::run_whole::QUEST as ITS_QUEST;
use super::super::weighed::{WEIGHED, handed, weighs_beside, weighs_when_told};
use super::leaves::{NONE, asks_carried, harbour_has_another, skiff_left_by_its_unit};
use super::*;
use crate::node::carried::together::parted;
use crate::node::weighed::{Ask, Owing};

/// Why the two are carried, as each is told and kept.
const REASON: &str = "asked by mover.service on kestrel: tern is idle";

/// What tern answers an arrival weighed that it won't let.
const NO: &str = r#"{"Err":"tern would start no arrival for skiff: its launcher is away"}"#;

/// The asks a carry to tern owes of skiff's session and of one more
/// of its quest, 8WRKR2, which stands for the second as the node
/// would list it.
fn asks_of_both(machine: &Shared<Memory>) -> Vec<Ask> {
    let one = listed(machine, "01b2");
    let mut two = one.clone();
    "01b3".clone_into(&mut two.id);
    let mut says = Value::clone(&one.presence);
    says["session"] = json!("01b3");
    two.presence = Arc::new(says);
    let carried = |target: &Session, address: &str| {
        Ask::of(target, address, (ITS_QUEST, "tern"), ("node@skiff", REASON))
    };
    vec![carried(&one, "7WRKR1"), carried(&two, "8WRKR2")]
}

/// The session the arrival tern was asked to weigh would start.
fn weighed_of(asked: &Value) -> &Value {
    &asked["asked"]["Weigh"]["start"]["command"][6]
}

// A carry of one session asked the machine beside once. A quest's
// sessions go together, and a yes is to one arrival and no other, so
// that machine is asked of each, once, before any is told, and its
// yes to them all lets them all.
#[tokio::test]
async fn a_machine_beside_is_asked_of_each_session_carried_together_and_its_yes_lets_them_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&machine, "tern", Some(WEIGHED)).await;
    let mut first = Owing::default();
    let unasked = machine.let_each_first(asks_of_both(&machine), &mut first);
    assert!(
        unasked.is_err(),
        "neither goes on before tern is asked: {unasked:?}"
    );
    assert_eq!(
        machine.asks_first(&mut first).await,
        Ok(true),
        "tern is asked what the judging owed it"
    );
    let asked = [handed(&mut asks).await, handed(&mut asks).await];
    let of: Vec<Option<&Value>> = asked
        .iter()
        .map(|one| one.as_ref().map(weighed_of))
        .collect();
    assert_eq!(
        of,
        [Some(&json!("01b2")), Some(&json!("01b3"))],
        "asked of each, in the order they are told: {asked:?}"
    );
    assert_eq!(
        machine.let_each_first(asks_of_both(&machine), &mut first),
        Ok(()),
        "and on its yes to each both go on"
    );
    let again = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(again.is_err(), "tern is asked of each once: {again:?}");
}

// One that the machine beside would not let keeps the others here
// too: a quest that left one session behind would run on two
// machines.
#[tokio::test]
async fn a_no_to_one_session_carried_together_lets_none_of_them_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    for reply in [WEIGHED, NO] {
        says.send(reply)
            .expect("the stand-in takes what it answers");
    }
    let mut first = Owing::default();
    let unasked = machine.let_each_first(asks_of_both(&machine), &mut first);
    assert!(unasked.is_err(), "tern is asked first: {unasked:?}");
    let refused = machine.asks_first(&mut first).await;
    assert_eq!(
        refused,
        Err(
            "8WRKR2 isn't carried to tern, and still runs on skiff: tern was asked first \
             whether it would let its arrival, and didn't say it would: tern would start no \
             arrival for skiff: its launcher is away"
                .to_owned()
        ),
        "refused in the words of the one tern would not let"
    );
    assert!(
        handed(&mut asks).await.is_some() && handed(&mut asks).await.is_some(),
        "tern was asked of both by then"
    );
    let judged = machine.let_each_first(asks_of_both(&machine), &mut first);
    assert!(
        judged.is_err(),
        "and a judging after it lets neither go on its yes to one: {judged:?}"
    );
}

// A machine was counted as a carry of one counts it, so one with a
// place for one more was carried two together and held one past its
// most. The others are counted as if they stood there already,
// whether its sessions are listed here or its node says how many it
// holds.
#[tokio::test]
async fn a_machine_with_a_place_for_one_is_carried_no_two_sessions_together() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some("7WRKR1".to_owned());
    made.sessions_at_most = Some(2);
    machine.book_for(&made);
    let holds = |many: u32| {
        let mut tern = (store.machines().into_iter())
            .find(|one| one.name == "tern")
            .expect("tern stands in its realm");
        tern.holds = Some(many);
        store.put_machine(&tern).expect("what it said is kept");
    };
    holds(1);
    assert_eq!(
        machine.takes_them_all("tern", (2, "7WRKR1, 8WRKR2")),
        Err(
            "tern holds 2 sessions at most and has no place for 2 more, so 7WRKR1, 8WRKR2 \
             aren't carried there"
                .to_owned()
        ),
        "two together have no place on a machine that holds one of its two"
    );
    holds(0);
    assert_eq!(
        machine.takes_them_all("tern", (2, "7WRKR1, 8WRKR2")),
        Ok(()),
        "and both go where it holds none"
    );
}

// A program's asking judges each session as a carry of one is
// judged, and each of two finds a place on a machine with one
// place left. So the two are counted together before any is told:
// the asking is refused, naming both, and neither hears of it.
#[tokio::test]
async fn a_programs_carry_of_two_is_refused_untold_by_a_machine_with_a_place_for_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    harbour_has_another(&store, &socket, json!({})).await;
    let mut tern = (store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern stands in its realm");
    tern.holds = Some(1);
    let declared = tern.declared.as_mut().expect("what tern declares");
    declared.sessions_at_most = Some(2);
    store.put_machine(&tern).expect("what it said is kept");

    let answered = asks_carried(&socket, "tern").await;

    assert_eq!(
        message(&answered),
        "tern holds 2 sessions at most and has no place for 2 more, so HARBOR, HARBR2 \
         aren't carried there",
        "the two are counted together: {answered}"
    );
    let told: Vec<usize> = ["HARBOR", "HARBR2"]
        .iter()
        .map(|address| held_in(&inboxes(&socket).join(address)).len())
        .collect();
    assert_eq!(told, [0, 0], "and neither is told a carry");
}

// A carry that told one session and not the next carries the one
// told on, and the other stays, still working in the quest's own
// trees: those trees go only with a carry that told every session,
// and never with one that was to take none.
#[test]
fn a_quests_own_trees_go_only_with_a_carry_that_told_every_session() {
    let going = ["7WRKR1", "8WRKR2"];
    assert_eq!(
        parted(&going, 2, true),
        (&going[..], &going[2..], true),
        "both told, the trees go with them"
    );
    assert_eq!(
        parted(&going, 1, true),
        (&going[..1], &going[1..], false),
        "one told nothing stays, and the trees stay with it"
    );
    assert_eq!(
        parted(&going, 2, false),
        (&going[..], &going[2..], false),
        "a carry that was to take no trees takes none, whoever was told"
    );
}
