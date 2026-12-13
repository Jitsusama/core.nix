//! A quest a link's looks pass by, its ledger there and unread, as
//! it leaves that passing by, and what is said of it meanwhile that
//! a look names anew: the roads out, what the log says of each, and
//! what a look that fails between leaves owed.

use super::ended_unread::{Unread, lay_unread};
use super::passed_by::{
    FIRST, SECOND, ledger_of, named, named_alone, passed_by_at_a_worker,
    shared_there_only_as_above, sharing,
};
use super::*;

/// The lines the log was said since its first `before` of a quest
/// passed by no longer.
fn left(before: usize) -> Vec<String> {
    let mut said = said_since(before, "passes it by no longer");
    said.extend(said_since(before, "leaves it out, where it passed it by"));
    said
}

/// Holds that `near`'s next three looks stand and that the log says
/// `line`, of a quest passed by no longer, once since its first
/// `before`.
fn says_once(near: &mut Exchange, before: usize, line: &str) {
    for _ in 0..3 {
        near.look().expect("the look stands");
    }
    let said = left(before);
    assert!(
        said.len() == 1 && said[0].contains(line),
        "said once over three looks, as {line}: {said:?}"
    );
}

// A fault that was every link's each second is one line as it
// begins. Whoever mends the ledger reads in the log that each link
// took the quest up again, by a line as it leaves the passing by.
#[test]
fn a_ledger_that_reads_again_is_said_once_as_its_quest_is_passed_by_no_longer() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    let lies = ledger_of(&tern, FIRST);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    let before = crate::lines::said().len();
    fs::write(&lies, stood).expect("the ledger put back");
    let line = format!(
        "{FIRST}'s ledger reads again, so the look of what is shared with skiff passes it by \
         no longer"
    );
    says_once(&mut near, before, &line);
}

#[test]
fn a_ledger_there_no_longer_is_said_once_as_its_quest_is_passed_by_no_longer() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    let before = crate::lines::said().len();
    fs::remove_file(ledger_of(&tern, FIRST)).expect("the ledger taken away");
    let line = format!(
        "{FIRST}'s ledger is there no longer, so the look of what is shared with skiff passes \
         it by no longer"
    );
    says_once(&mut near, before, &line);
}

// A quest may leave what a link is served for more causes than one,
// a gift taken back among them, so the line says the least.
#[test]
fn a_quest_served_no_longer_is_said_once_as_left_out_where_it_was_passed_by() {
    let (skiff, mut near) = passed_by_at_a_worker();
    let before = crate::lines::said().len();
    let taken = skiff.places.take_back("kestrel", FIRST);
    taken.expect("the quest taken back");
    let line = format!(
        "{FIRST} isn't among what is shared with kestrel now, so the look of what is shared \
         with kestrel leaves it out, where it passed it by"
    );
    says_once(&mut near, before, &line);
}

// A link begins sent no quest above others, until the other end's
// machine is heard as one that lasts. So a link made anew meets a
// ledger that can't be read withheld first, where its look fails
// whole, and passes the quest by from the look that is sent them.
#[test]
fn a_link_made_anew_passes_a_quest_by_once_it_is_sent_the_quests_above() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    shared(&tern, SECOND, "# Shared\n");
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    near.withhold_above(true);
    let looked = near.look();
    assert!(looked.is_err(), "withheld, the look fails: {looked:?}");
    near.withhold_above(false);
    let says = near.look().expect("sent them, the look stands");
    let both = [FIRST, SECOND].map(str::to_owned).to_vec();
    assert_eq!(named(&says), Some(both), "and names the quest by its id");
}

// A quest no look has said is named only to an end that is sent the
// quests above others. Where that end comes to be sent none while
// the quest is passed by, nothing may be said of it there any more
// than where it was first met: the look fails whole.
#[test]
fn a_quest_named_by_its_id_alone_fails_the_look_once_no_quest_above_is_sent() {
    let (_tern, _skiff, mut near) = named_alone();
    let before = crate::lines::said().len();
    near.withhold_above(true);
    let looked = near.look();
    assert!(looked.is_err(), "the look fails whole: {looked:?}");
    let said = left(before);
    assert!(said.is_empty(), "and no line says it left: {said:?}");
}

// What a quest's leaving the passing by owes outlives a look that
// fails: the next that stands says the quests shared without it.
#[test]
fn a_quest_named_by_its_id_alone_is_named_no_longer_past_a_look_that_fails() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    let notes = with_notes(&tern, SECOND);
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    let says = near.look().expect("the look stands");
    let both = [FIRST, SECOND].map(str::to_owned).to_vec();
    assert_eq!(named(&says), Some(both), "the control: it is named");
    fs::remove_file(ledger_of(&tern, FIRST)).expect("the ledger taken away");
    assert!(look_failed_at(&notes, &mut near), "a look fails past it");
    near.watch.hear_anything();
    let says = near.look().expect("the look stands");
    let one = vec![SECOND.to_owned()];
    assert_eq!(named(&says), Some(one), "and named no longer");
}

// The machines given a quest are named anew to a worker this end
// made, at each tenth look: of a quest passed by too, or one whose
// gift was taken back while the ledger can't be read would stay
// named, and the worker would go on answering it.
#[test]
fn a_gift_taken_back_is_named_no_longer_of_a_quest_passed_by() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    for machine in ["kestrel", "osprey", "heron"] {
        skiff.places.give(machine, FIRST).expect("the quest given");
    }
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.made = Made::ByThisEnd;
    let given = |says: Vec<Say>| {
        says.into_iter().find_map(|say| match say {
            Say::Shares { given, .. } => Some(given.get(FIRST).cloned()),
            _ => None,
        })
    };
    let beside = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let both: BTreeSet<String> = beside(&["heron", "osprey"]);
    let first = given(near.look().expect("the look stands"));
    assert_eq!(first, Some(Some(both)), "the control: both are named");
    lay_unread(&skiff, FIRST, Unread::Text);
    // One gift taken back leaves the other named, and the last none.
    for (taken, left) in [("osprey", Some(beside(&["heron"]))), ("heron", None)] {
        let back = skiff.places.take_back(taken, FIRST);
        back.expect("the gift taken back");
        let mut last = None;
        for _ in 0..=GIVEN_LOOKED_EVERY {
            last = given(near.look().expect("the look stands")).or(last);
        }
        assert_eq!(last, Some(left), "{taken} is named no longer");
    }
}

// The machines that reach a quest are named anew with those given
// it, of a quest passed by too: here by an end that judges none to
// reach it, of a quest the last look that stood said osprey reached.
#[test]
fn the_machines_that_reach_a_quest_passed_by_are_named_anew() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    let given = skiff.places.give("kestrel", FIRST);
    given.expect("the quest given");
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.made = Made::ByThisEnd;
    near.look().expect("the look stands");
    let told = near.told.get_mut(FIRST).expect("the quest was said");
    told.reaches.insert("osprey".to_owned());
    lay_unread(&skiff, FIRST, Unread::Text);
    let mut last = None;
    for _ in 0..=GIVEN_LOOKED_EVERY {
        let says = near.look().expect("the look stands");
        let reaches = says.into_iter().find_map(|say| match say {
            Say::Shares { reaches, .. } => Some(reaches.get(FIRST).cloned()),
            _ => None,
        });
        last = reaches.or(last);
    }
    assert_eq!(last, Some(None), "osprey is said to reach it no longer");
}

// A quest a look had said owes the quests above the same as it
// leaves the passing by: the look that finds its ledger read decides
// them anew, as that ledger may say other than it did.
#[test]
fn a_quest_said_before_has_the_quests_above_decided_anew_as_its_ledger_reads() {
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    let mut near = kestrel.exchange(&skiff);
    near.look().expect("the look stands");
    shared_there_only_as_above(&mut near, top);
    lay_unread(&kestrel, child, Unread::Text);
    near.look().expect("the look stands");
    let ledgers = kestrel.places.ledgers();
    assert!(ledgers.shares(top), "the control: kept while it can't say");
    // The ledger reads again, its quest shared only as one above.
    fs::remove_file(ledger_of(&kestrel, child)).expect("taken away");
    let mut held = ledgers.hold(child).expect("its ledger held");
    held.ledger.above = true;
    held.keep().expect("kept so");
    drop(held);
    near.look().expect("the look stands");
    assert!(!ledgers.shares(top), "none under it is shared for itself");
}

// What a quest named by its id alone owes the quests above it by
// leaving the passing by outlives a look that fails too: the next
// that stands asks whether one shared only as above others is spent.
#[test]
fn a_quest_above_is_asked_whether_it_is_spent_past_a_look_that_fails() {
    // Looked at before the quest above, by the order of their ids.
    const EARLY: &str = "QEST-20261001-EARLY1";
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    let notes = with_notes(&kestrel, EARLY);
    lay_unread(&kestrel, child, Unread::Text);
    let mut near = kestrel.exchange(&skiff);
    near.look().expect("the look stands");
    shared_there_only_as_above(&mut near, top);
    let ledgers = kestrel.places.ledgers();
    assert!(ledgers.shares(top), "the control: kept while it can't say");
    fs::remove_file(ledger_of(&kestrel, child)).expect("the ledger taken away");
    assert!(look_failed_at(&notes, &mut near), "a look fails past it");
    near.watch.hear_anything();
    assert!(ledgers.shares(top), "the look that failed decided nothing");
    near.look().expect("the look stands");
    assert!(!ledgers.shares(top), "the next that stands finds it spent");
}

// A quest new to a look is put to the watcher with the look's other
// new quests, so the watcher starts once for them all. One named by
// its id alone is new to the look that finds its ledger read, and
// is in that look's batch as any other.
#[test]
fn a_quest_named_by_its_id_alone_joins_the_batch_of_the_look_that_reads_its_ledger() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    // A link before this one looked, so the ledger holds its README.
    tern.exchange(&skiff).look().expect("an earlier link looks");
    let lies = ledger_of(&tern, FIRST);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    near.look().expect("the look stands");
    fs::write(&lies, stood).expect("the ledger put back");
    let _ = batch_looked_here();
    near.look().expect("the look stands");
    let batch = batch_looked_here();
    assert_eq!(batch, [FIRST], "it is asked for with the look's new quests");
}

// A look that passes a quest by and finds nothing changed says
// nothing, as any look that finds none does.
#[test]
fn a_look_that_passes_a_quest_by_and_finds_nothing_new_says_nothing() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    for _ in 0..3 {
        let says = near.look().expect("the look stands");
        assert!(says.is_empty(), "nothing is said again: {says:?}");
    }
}
