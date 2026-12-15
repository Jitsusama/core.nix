//! A quest given or taken back on the machine that made a worker,
//! between two looks of its link to that worker: named to the
//! worker, or named no longer, on the first look after, and the
//! marks read once for however many gifts came between.
//! And a quest a look first says is said with who was given it,
//! though no gift moved since the look before.

use super::passed_by::{FIRST, SECOND};
use super::*;

/// Skiff, where [`FIRST`] is shared and given to kestrel, a worker
/// it made, and osprey was given [`SECOND`]; and what its end of
/// the link to kestrel is made of.
fn made_kestrel() -> (Machine, Machine) {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    for (machine, quest) in [("kestrel", FIRST), ("osprey", SECOND)] {
        let given = skiff.places.give(machine, quest);
        given.expect("the quest given");
    }
    (skiff, kestrel)
}

// A quest this look first says is said with who was given it, so
// the other end never holds the quest for ten looks with none:
// whenever its gifts were made, and though none moved since.
#[test]
fn a_quest_first_said_after_a_look_since_its_gift_is_said_with_who_was_given_it() {
    let (skiff, kestrel) = made_kestrel();
    let mut near = skiff.exchange(&kestrel).judged_by(noting_judge);
    near.made = Made::ByThisEnd;
    near.worker = true;
    let look = |near: &mut Exchange, quests: &[&str]| {
        let said = quests.iter().map(|id| ((*id).to_owned(), Told::default()));
        let mut shares = said.collect();
        near.name_given(&mut shares);
        near.told = shares;
    };
    look(&mut near, &[FIRST]);
    look(&mut near, &[FIRST, SECOND]);

    let given = near.told.get(SECOND).map(|told| &told.given);
    let named: Option<Vec<String>> = given.map(|given| given.iter().cloned().collect());
    assert_eq!(
        named,
        Some(vec!["osprey".to_owned()]),
        "wanted osprey, given the quest before the look before, named as it was first said"
    );
}

/// The machines `near`'s next look says were given [`FIRST`] beside
/// the one it is linked to; nothing where it says no shares.
fn named_given(near: &mut Exchange) -> Option<Vec<String>> {
    let says = near.look().expect("the look stands");
    says.into_iter().find_map(|say| match say {
        Say::Shares { given, .. } => {
            let named = given.get(FIRST).cloned().unwrap_or_default();
            Some(named.into_iter().collect())
        }
        _ => None,
    })
}

/// A judge by which nothing reaches, that gives heron [`FIRST`] as
/// it judges: a gift that ends once the look that asked the judging
/// has read the marks.
fn giving_judge(places: &Places, asked: &[&(String, String)], _: &str, _: bool) -> Vec<bool> {
    let given = places.give("heron", FIRST);
    given.expect("given as the look judges");
    vec![false; asked.len()]
}

// A session's move to a worker beside begins with a gift of its
// quest to that worker, and the worker it leaves answers the move
// only once it holds the word of that gift: so the word goes with
// the first look after the gift, and no ten looks on.
#[test]
fn a_quest_given_between_two_looks_is_named_on_the_first_look_after() {
    let (skiff, kestrel) = made_kestrel();
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.made = Made::ByThisEnd;
    let none: Vec<String> = Vec::new();
    assert_eq!(
        named_given(&mut near),
        Some(none),
        "the control: none is named beside kestrel"
    );

    let given = skiff.places.give("osprey", FIRST);
    given.expect("given to osprey");
    assert_eq!(
        named_given(&mut near),
        Some(vec!["osprey".to_owned()]),
        "wanted osprey named on the first look after it was given the quest"
    );
}

// A gift taken back is a word as owed: the worker goes on answering
// the one it names until it hears the name no longer.
#[test]
fn a_quest_taken_back_between_two_looks_is_named_no_longer_on_the_first_after() {
    let (skiff, kestrel) = made_kestrel();
    let given = skiff.places.give("osprey", FIRST);
    given.expect("given to osprey");
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.made = Made::ByThisEnd;
    assert_eq!(
        named_given(&mut near),
        Some(vec!["osprey".to_owned()]),
        "the control: osprey is named"
    );

    let back = skiff.places.take_back("osprey", FIRST);
    back.expect("taken back from osprey");
    let none: Vec<String> = Vec::new();
    assert_eq!(
        named_given(&mut near),
        Some(none),
        "wanted osprey named no longer on the first look after the quest was taken back"
    );
}

// When the gifts last moved is read before the marks are: a gift
// that ends between the two is in neither, and read after them
// its time would be the one the next look finds unchanged.
#[test]
fn a_gift_that_ends_while_a_look_reads_the_marks_is_named_on_the_next() {
    let (skiff, kestrel) = made_kestrel();
    let near = skiff.exchange(&kestrel).for_worker();
    let mut near = near.judged_by(giving_judge);
    near.made = Made::ByThisEnd;
    let none: Vec<String> = Vec::new();
    assert_eq!(
        named_given(&mut near),
        Some(none),
        "the control: the look that judged named none, heron given as it did"
    );

    assert_eq!(
        named_given(&mut near),
        Some(vec!["heron".to_owned()]),
        "wanted heron, given while the look before read the marks, named on this one"
    );
}

// Another time, and no later one, is what tells a look that the
// gifts moved: where the clock was set back before a gift was let
// go, its time is earlier than the one the last look found.
#[test]
fn a_gift_let_go_at_an_earlier_time_than_the_last_is_named_on_the_next_look() {
    let (skiff, kestrel) = made_kestrel();
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.made = Made::ByThisEnd;
    named_given(&mut near).expect("the control: a look that reads the marks");

    let given = skiff.places.give("osprey", FIRST);
    given.expect("given to osprey");
    let earlier = std::time::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let held_by = skiff.places.state.join("given.lock");
    let opened = fs::File::options().write(true).open(held_by);
    let timed = opened.and_then(|file| file.set_modified(earlier));
    timed.expect("the file the gifts are held by, timed earlier");
    assert_eq!(
        named_given(&mut near),
        Some(vec!["osprey".to_owned()]),
        "wanted osprey named on the first look after its gift, let go at an earlier time"
    );
}

// Gifts may come faster than looks. The marks are read by the one
// look after them, with the judging that goes with a reading asked
// in its round and not afresh, and the look after that reads none.
#[test]
fn gifts_that_come_between_two_looks_are_read_by_the_one_look_after_them() {
    let (skiff, kestrel) = made_kestrel();
    let mut near = skiff.exchange(&kestrel).judged_by(noting_judge);
    near.made = Made::ByThisEnd;
    near.worker = true;
    let look = |near: &mut Exchange| {
        let mut shares = BTreeMap::from([(FIRST.to_owned(), Told::default())]);
        near.name_given(&mut shares);
        near.told = shares;
    };
    JUDGINGS.with_borrow_mut(Vec::clear);
    look(&mut near);
    for machine in ["gull", "heron", "wren"] {
        let given = skiff.places.give(machine, FIRST);
        given.expect("the quest given");
    }
    look(&mut near);
    look(&mut near);

    let kestrel = |afresh: bool| ("kestrel".to_owned(), afresh);
    assert_eq!(
        JUDGINGS.with_borrow(Vec::clone),
        [kestrel(true), kestrel(false)],
        "wanted the marks read by the look that first said the quest and once more by \
         the look after the three gifts, in its round, and by no look after that"
    );
}
