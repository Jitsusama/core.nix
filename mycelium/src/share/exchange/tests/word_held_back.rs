//! What a worker says it holds, held back to be written once its
//! ledger comes due and no sooner: as its link opens, of a file
//! that changed on this machine, of a line it wrote itself, of
//! another copy of a file than a gift said, and of a hypha of more
//! files than a link awaits.

use super::gift_written::{HELD_BACK, held_back, opened_with};
use super::*;

/// How many attachments the large hypha holds: with its README,
/// more files than a link awaits, and as many more as leave some
/// held back whichever word a ledger holding a thousand back is
/// written at.
const MANY: usize = 1040;

/// How many times the two ends look before a hypha of [`MANY`]
/// files is taken as never held whole.
const LOOKS: usize = 64;

/// How many turns two ends take between two looks at the most.
const TURNS: usize = 1024;

// A link's first looks say every hypha anew, and a worker that
// holds forty hyphae says so of each: none of them was just
// given, and nothing waits on any.
#[test]
fn what_a_worker_holds_as_its_link_opens_is_held_back_to_be_written() {
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let (skiff, tern, _near, _far) = given_a_session_under_two();
    assert_eq!(
        there(&tern, QUEST, "README.md"),
        there(&skiff, QUEST, "README.md"),
        "the control: tern holds the hypha it was given"
    );
    assert!(
        held_back(&skiff, QUEST),
        "what tern said it holds as its link opened was written as it was heard"
    );
    skiff.places.ledgers().write_unwritten();
}

// The README of a hypha above many is served to each worker given
// one under it: a change of it written at each worker's word would
// be a write a worker, where one a ledger serves.
#[test]
fn what_a_worker_holds_of_a_readme_above_that_changed_is_held_back_to_be_written() {
    let (skiff, tern, mut near, mut far) = given_a_session_under_two();
    skiff.places.ledgers().write_unwritten();
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let newer = "---\nrealm: work\nparent: null\n---\n# Top, said anew\n";
    written(&skiff, TWO_ABOVE, newer);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(newer),
        "the control: tern holds the README as skiff wrote it since"
    );
    assert!(
        held_back(&skiff, TWO_ABOVE),
        "what tern said it holds of a README above that changed was written as it was \
         heard"
    );
    skiff.places.ledgers().write_unwritten();
}

// A session writes a line of its journey every few seconds, and
// its worker says so each time: a word of the worker's own writing
// answers no gift.
#[test]
fn what_a_worker_says_of_a_line_it_wrote_in_its_journey_is_held_back_to_be_written() {
    let home = entry(17, "home's");
    let (skiff, _tern, mut near, _far) = lent("tern", "# A Hypha\n", &journey_of(&[&home]));
    skiff.places.ledgers().write_unwritten();
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let own = journey_of(&[&home, &entry(18, "tern's own")]);
    let files = BTreeMap::from([(JOURNEY.to_owned(), terns(&own, 1))]);
    let holds = Say::Holds {
        quest: QUEST.to_owned(),
        files,
    };
    near.hear(holds).expect("skiff hears");
    assert!(
        held_back(&skiff, QUEST),
        "what tern said of a line it wrote in its own journey was written as it was heard"
    );
    skiff.places.ledgers().write_unwritten();
}

// A worker may hold its own writing of a file a gift says: it
// holds no copy of the hypha as given, so a share waiting for it
// to hold that hypha is answered by nothing this word writes.
#[test]
fn what_a_worker_holds_of_a_file_just_given_as_another_copy_is_held_back_to_be_written() {
    let skiff = Machine::new("skiff");
    shared(&skiff, QUEST, "# Given\n");
    let (_tern, mut near, _far) = opened_with(&skiff);
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    // Said, and answered by hand: tern takes none of it.
    near.watch.hear_anything();
    let said = near.look().expect("skiff looks");
    assert!(
        said.iter()
            .any(|say| matches!(say, Say::Holds { quest, .. } if quest == QUEST)),
        "the control: skiff says what it holds of the hypha just given"
    );
    let files = BTreeMap::from([(README.to_owned(), terns("# Tern's own\n", 1))]);
    let holds = Say::Holds {
        quest: QUEST.to_owned(),
        files,
    };
    near.hear(holds).expect("skiff hears");
    assert!(
        held_back(&skiff, QUEST),
        "what tern said it holds of a file just given it, as another copy than skiff \
         said, was written as it was heard"
    );
    skiff.places.ledgers().write_unwritten();
}

/// Passes what each end says to the other until neither has more
/// to say, after each has looked once, as [`talk`] does, through
/// as many turns as a hypha of [`MANY`] files takes.
fn talk_long(one: &mut Exchange, two: &mut Exchange) {
    one.watch.hear_anything();
    two.watch.hear_anything();
    let mut to_two = one.look().expect("one looks");
    let mut to_one = two.look().expect("two looks");
    for _ in 0..TURNS {
        if to_one.is_empty() && to_two.is_empty() {
            return;
        }
        let mut from_two = Vec::new();
        for say in to_two.drain(..) {
            from_two.extend(two.hear(say).expect("two hears"));
        }
        let mut from_one = Vec::new();
        for say in to_one.drain(..) {
            from_one.extend(one.hear(say).expect("one hears"));
        }
        to_one = from_two;
        to_two = from_one;
    }
    panic!("the two ends never stopped talking");
}

// A link awaits a thousand files at the most, and a hypha of more
// is awaited not at all: one awaited in part would be written as
// the part was held, with the rest of it still crossing.
#[test]
fn what_a_worker_holds_of_a_hypha_of_more_files_than_a_link_awaits_is_held_back() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, "# Large\n");
    for note in 0..MANY {
        skiff.write(&format!("attachments/{note}.md"), "a note\n");
    }
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    talk(&mut near, &mut far);
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    let lacks = || (0..MANY).any(|note| tern.read(&format!("attachments/{note}.md")).is_none());
    let mut looks = 0;
    while lacks() {
        assert!(
            looks < LOOKS,
            "tern never held the whole hypha, {LOOKS} looks on"
        );
        talk_long(&mut near, &mut far);
        looks += 1;
    }
    assert!(
        held_back(&skiff, QUEST),
        "what tern said it holds of a hypha of more files than a link awaits was written \
         as its last word was heard"
    );
    skiff.places.ledgers().write_unwritten();
}
