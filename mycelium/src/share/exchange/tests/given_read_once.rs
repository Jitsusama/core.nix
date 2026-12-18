//! Who was given what is read from what is kept of the marks: a
//! mark is opened again, and a folder of marks listed again, only
//! where its stamp moved, or where it was read too soon after its
//! last change to be sure of. And a link's look asks the disk of
//! a mark at all only once the table of what moved under its
//! state heard that mark's folder move, and of a hypha's ledger
//! only once it heard that ledger move.

use super::super::super::moved::{MOST, Moved};
use super::super::rests::{WHOLE_EVERY, ahead_here, whole_here};
use super::rests::{linked_to, rested};
use super::*;
use crate::stand_in::ledgers::{kept_by_another, on_disk};
use crate::store::folders::plain::{LISTED, OPENED};
use crate::store::folders::rows::tests::{aged, asked, settled};

mod whole;

/// Another quest, given beside the first.
const BESIDE: &str = "QEST-20261216-GIVEN2";

/// How many marks this thread has opened, and how many folders it
/// has listed.
fn read() -> (u64, u64) {
    (OPENED.get(), LISTED.get())
}

/// Asks `ask` three times, holding each answer to `wanted`, and says
/// how many marks that opened and how many folders it listed.
fn thrice<T: PartialEq + std::fmt::Debug>(ask: impl Fn() -> T, wanted: &T) -> (u64, u64) {
    let (opened, listed) = read();
    for _ in 0..3 {
        assert_eq!(&ask(), wanted, "what the gifts say");
    }
    (OPENED.get() - opened, LISTED.get() - listed)
}

/// Where `skiff` keeps the marks of what `machine` was given.
fn marks_of(skiff: &Machine, machine: &str) -> PathBuf {
    skiff.places.state.join("given").join(machine)
}

/// Lays the mark that gives `machine` quest `id`, holding `word`, as
/// a hand would, and says where.
fn marked(skiff: &Machine, machine: &str, id: &str, word: &[u8]) -> PathBuf {
    let folder = marks_of(skiff, machine);
    fs::create_dir_all(&folder).expect("its folder of marks");
    fs::write(folder.join(id), word).expect("the mark");
    folder.join(id)
}

/// The machines given [`QUEST`] to write or as a session, in the
/// order of their names: the gifts' folder listed, and each
/// machine's mark of the quest asked of.
fn writers(skiff: &Machine) -> Vec<String> {
    let places = &skiff.places;
    let writes =
        |name: &String| places.given_to_write(name, QUEST) || places.given_a_session(name, QUEST);
    places.given_machines().into_iter().filter(writes).collect()
}

/// The one quest, as the names of a machine's marks.
fn the_one() -> BTreeSet<String> {
    BTreeSet::from([QUEST.to_owned()])
}

/// Skiff's end of its link with `tern`, a worker given the one
/// quest to write, at rest under a table that is told by hand.
pub(super) fn rests_given(skiff: &Machine, tern: &Machine) -> Exchange {
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(skiff, tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    near
}

/// Takes tern's mark of the one quest away as a hand would, which
/// tells no table, and says where it was.
fn unmarked(skiff: &Machine) -> PathBuf {
    let mark = marks_of(skiff, "tern").join(QUEST);
    fs::remove_file(&mark).expect("the mark is taken away");
    mark
}

/// Has `near` make the whole look a minute brings, and says what
/// it said.
fn whole_look(near: &mut Exchange) -> Vec<Say> {
    let before = whole_here();
    ahead_here(WHOLE_EVERY);
    let said = near.look().expect("it looks");
    assert_eq!(whole_here() - before, 1, "a minute on, the look is whole");
    said
}

/// Whether the whole look a minute brings `near` says that the
/// other end is served no quest.
fn says_none_served(near: &mut Exchange) -> bool {
    let none = |say: &Say| matches!(say, Say::Shares { quests, .. } if quests.is_empty());
    whole_look(near).iter().any(none)
}

#[test]
fn a_hundred_asks_of_a_gift_open_its_mark_once() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, WRITES);
    settled();
    let (opened, _) = read();
    for _ in 0..100 {
        assert!(skiff.places.given_to_write("tern", QUEST), "given to write");
    }
    assert_eq!(OPENED.get() - opened, 1, "one open answers every ask");
}

#[test]
fn the_five_readers_of_a_gift_read_one_opening_of_its_mark() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, ATTACHED);
    settled();
    let places = &skiff.places;
    let (opened, _) = read();
    assert!(
        places.given_attachments("tern", QUEST),
        "its attachments are given whole"
    );
    assert!(
        places.given_by_a_person("tern", QUEST),
        "by a person's word"
    );
    assert!(!places.given_to_write("tern", QUEST), "not to write whole");
    assert!(!places.given_a_session("tern", QUEST), "nor as a session");
    assert!(
        !places.given_a_session_for_a_carry("tern", QUEST),
        "nor for a carry"
    );
    assert_eq!(OPENED.get() - opened, 1, "the five read one opening");
}

#[test]
fn a_gift_written_again_in_place_reads_as_it_now_says_and_is_opened_once_more() {
    let skiff = Machine::new("skiff");
    let mark = marked(&skiff, "tern", QUEST, WRITES);
    aged(&mark);
    settled();
    assert!(skiff.places.given_to_write("tern", QUEST), "to write first");
    // The same file under the same name, as a hand may write it.
    fs::write(&mark, ASKED).expect("written in place");
    let again = thrice(|| skiff.places.given_a_session("tern", QUEST), &true);
    assert_eq!(again.0, 1, "the mark written in place is opened once");
    assert!(!skiff.places.given_to_write("tern", QUEST), "and no more");
}

#[test]
fn a_gift_put_in_its_marks_place_reads_as_it_now_says_and_is_opened_once_more() {
    let skiff = Machine::new("skiff");
    let mark = marked(&skiff, "tern", QUEST, WRITES);
    settled();
    assert!(skiff.places.given_to_write("tern", QUEST), "to write first");
    let aside = skiff.places.state.join("aside");
    fs::write(&aside, ASKED).expect("written aside");
    fs::rename(&aside, &mark).expect("put in its place");
    let carried = || skiff.places.given_a_session_for_a_carry("tern", QUEST);
    let again = thrice(carried, &true);
    assert_eq!(again.0, 1, "the mark put in its place is opened once");
}

#[test]
fn a_gift_whose_mark_a_hand_took_away_gives_nothing_and_opens_nothing() {
    let skiff = Machine::new("skiff");
    let mark = marked(&skiff, "tern", QUEST, WRITES);
    settled();
    assert!(skiff.places.given_to_write("tern", QUEST), "while it stood");
    fs::remove_file(&mark).expect("taken away");
    let gone = thrice(|| skiff.places.given_to_write("tern", QUEST), &false);
    assert_eq!(gone.0, 0, "no mark is there to open");
}

// Two writes in one tick of the clock leave a mark one stamp, so
// what was read just after a write may not be what it holds.
#[test]
fn a_gift_just_marked_is_opened_at_each_ask_until_it_has_settled() {
    let skiff = Machine::new("skiff");
    let mark = marked(&skiff, "tern", QUEST, WRITES);
    asked(&[&mark], 50);
    let soon = thrice(|| skiff.places.given_to_write("tern", QUEST), &true);
    assert_eq!(soon.0, 3, "at each ask while just written");
    asked(&[&mark], 10_000);
    let later = thrice(|| skiff.places.given_to_write("tern", QUEST), &true);
    assert_eq!(later.0, 1, "and once when it no longer is");
}

#[test]
fn a_hundred_asks_who_writes_a_quest_list_the_gifts_once_and_open_each_mark_once() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, WRITES);
    marked(&skiff, "gull", QUEST, ASKED);
    marked(&skiff, "wren", QUEST, b"");
    settled();
    let (opened, listed) = read();
    for _ in 0..100 {
        assert_eq!(writers(&skiff), ["gull", "tern"], "the two that write it");
    }
    assert_eq!(LISTED.get() - listed, 1, "the gifts are listed once");
    assert_eq!(OPENED.get() - opened, 3, "and each mark opened once");
}

#[test]
fn a_machine_first_given_a_quest_is_named_at_the_next_ask_with_one_listing_more() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, WRITES);
    aged(&skiff.places.state.join("given"));
    settled();
    let tern = vec!["tern".to_owned()];
    let one = thrice(|| writers(&skiff), &tern);
    assert_eq!(one.1, 1, "the gifts are listed once while they stand");
    marked(&skiff, "gull", QUEST, WRITES);
    let two = vec!["gull".to_owned(), "tern".to_owned()];
    let both = thrice(|| writers(&skiff), &two);
    assert_eq!(both.1, 1, "and once more as a machine is first given");
}

#[test]
fn the_quests_given_a_machine_are_listed_once_and_once_more_as_one_is_given() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, WRITES);
    aged(&marks_of(&skiff, "tern"));
    settled();
    let stood = thrice(|| skiff.places.given_named("tern").ok(), &Some(the_one()));
    assert_eq!(stood.1, 1, "its marks are listed once while they stand");
    marked(&skiff, "tern", BESIDE, WRITES);
    let two = BTreeSet::from([QUEST.to_owned(), BESIDE.to_owned()]);
    let given = thrice(|| skiff.places.given_named("tern").ok(), &Some(two));
    assert_eq!(given.1, 1, "and once more as a quest is given");
}

#[test]
fn marks_that_cant_be_listed_are_tried_at_each_ask_and_listed_once_when_they_can() {
    let skiff = Machine::new("skiff");
    let terns = marks_of(&skiff, "tern");
    fs::create_dir_all(skiff.places.state.join("given")).expect("the gifts");
    fs::write(&terns, "").expect("a file where its marks go");
    settled();
    let unlisted = thrice(|| skiff.places.given_named("tern").is_err(), &true);
    assert_eq!(unlisted.1, 3, "what can't be listed is never kept");
    fs::remove_file(&terns).expect("the file gone");
    marked(&skiff, "tern", QUEST, WRITES);
    let listed = thrice(|| skiff.places.given_named("tern").ok(), &Some(the_one()));
    assert_eq!(listed.1, 1, "the folder put in its place is listed once");
}

#[test]
fn the_machines_given_each_quest_are_read_with_one_listing_a_folder() {
    let skiff = Machine::new("skiff");
    marked(&skiff, "tern", QUEST, WRITES);
    marked(&skiff, "gull", QUEST, ATTACHED);
    marked(&skiff, "gull", BESIDE, b"");
    settled();
    let gulls = BTreeSet::from([QUEST.to_owned(), BESIDE.to_owned()]);
    let terns = BTreeSet::from([QUEST.to_owned()]);
    let each = BTreeMap::from([("gull".to_owned(), gulls), ("tern".to_owned(), terns)]);
    let read = thrice(|| skiff.places.given_each("osprey"), &each);
    assert_eq!(read.1, 3, "the gifts and each machine's marks, once each");
    assert_eq!(read.0, 0, "and no mark is opened to name it");
}

#[test]
fn two_states_keep_their_gifts_apart() {
    let (skiff, heron) = (Machine::new("skiff"), Machine::new("heron"));
    marked(&skiff, "tern", QUEST, WRITES);
    marked(&heron, "tern", QUEST, ATTACHED);
    settled();
    let ours = thrice(|| skiff.places.given_to_write("tern", QUEST), &true);
    let theirs = thrice(|| heron.places.given_to_write("tern", QUEST), &false);
    assert_eq!((ours.0, theirs.0), (1, 1), "each opens its own mark once");
}

// A mark is opened as any file is, so a pipe laid in its place holds
// its reader until a writer comes, and reads as what that one wrote.
#[test]
fn a_mark_that_is_a_pipe_reads_as_what_is_written_into_it() {
    let skiff = Machine::new("skiff");
    let folder = marks_of(&skiff, "tern");
    fs::create_dir_all(&folder).expect("its folder of marks");
    let pipe = folder.join(QUEST);
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.expect("mkfifo runs").success(), "the pipe is laid");
    // A pipe opens to be written only once it is open to be read, so
    // this writes once the ask below has opened the mark.
    let wrote = std::thread::spawn(move || fs::write(pipe, WRITES));
    assert!(
        skiff.places.given_to_write("tern", QUEST),
        "the ask waits for the pipe's writer and reads what it wrote"
    );
    let wrote = wrote.join().expect("the writer ended");
    assert!(wrote.is_ok(), "which wrote into the pipe: {wrote:?}");
}

// As many folders of marks as are kept at the most, and one more.
#[test]
fn a_machine_past_the_most_kept_empties_the_keeping_and_is_kept_itself() {
    let skiff = Machine::new("skiff");
    for one in 0..=4_096 {
        marked(&skiff, &format!("m{one}"), QUEST, WRITES);
    }
    settled();
    for one in 0..=4_096 {
        let named = skiff.places.given_named(&format!("m{one}")).ok();
        assert_eq!(named, Some(the_one()), "each machine's marks are listed");
    }
    let last = thrice(|| skiff.places.given_named("m4096").ok(), &Some(the_one()));
    assert_eq!(last.1, 0, "the one past the most is kept");
    let first = thrice(|| skiff.places.given_named("m0").ok(), &Some(the_one()));
    assert_eq!(first.1, 1, "one kept before it is listed once more");
}

// A whole look asked the disk of every mark, though the table of
// what moved under its state had heard none move: of a node with
// 37 links, half of what its whole looks cost. A mark is asked of
// again once the table hears it move, and a hand that tells the
// table nothing stands for a watch that has yet to tell.
#[test]
fn a_look_asks_the_disk_of_a_gift_again_only_once_its_table_heard_it_move() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    let mark = unmarked(&skiff);
    assert!(
        !skiff.places.given("tern", QUEST),
        "whatever asks outside a look asks the disk"
    );
    assert!(
        !says_none_served(&mut near),
        "told of no mark that moved, a whole look asks the disk of none"
    );
    near.rest.moved.hear(&mark);
    assert!(
        says_none_served(&mut near),
        "told that the mark moved, the next look finds it gone"
    );
}

// Each quest a look serves was asked of the disk for a person's
// stop of it, at each whole look of each link.
#[test]
fn a_look_asks_the_disk_of_a_persons_stop_again_only_once_its_table_heard_it_move() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let mark = format!("{QUEST}.unshared");
    let mark = skiff.places.state.join("shared").join(mark);
    fs::write(&mark, "").expect("the stop is marked");
    whole_look(&mut near);
    assert!(
        skiff.places.ledgers().shares(QUEST),
        "told of no mark that moved, a whole look asks the disk of none"
    );
    near.rest.moved.hear(&mark);
    whole_look(&mut near);
    assert!(
        !skiff.places.ledgers().shares(QUEST),
        "told that the mark moved, the next look ends the share the stop left"
    );
}

// Each hypha a look serves was asked of the disk for its ledger,
// at each whole look of each link. An end another process keeps
// in one, which a look that reads it forgets where the README
// says the hypha is live, stands for any change of a ledger.
#[test]
fn a_whole_look_reads_a_ledger_another_process_kept_only_once_its_table_heard_it() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let state = &skiff.places.state;
    kept_by_another(state, QUEST, |ledger| {
        ledger.ended_by = Some("heron".to_owned());
    });
    whole_look(&mut near);
    assert!(
        on_disk(state, QUEST).ended_by.is_some(),
        "told of no ledger that moved, a whole look asks the disk of none"
    );
    let ledger = format!("{QUEST}.json");
    near.rest.moved.hear(&state.join("shared").join(ledger));
    whole_look(&mut near);
    assert!(
        on_disk(state, QUEST).ended_by.is_none(),
        "told that the ledger moved, the next look reads it and forgets the end"
    );
}

// A look is answered of a mark without the disk only while its
// table can say what moved. Each of these leaves it unable to, or
// tells it that anything may have, and the look asks the disk of
// the mark as every look did.
#[test]
fn a_look_whose_table_hears_no_watch_asks_the_disk_of_each_gift() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    near.rest.moved = Moved::of(&skiff.places.state);
    whole_look(&mut near);
    unmarked(&skiff);
    assert!(
        says_none_served(&mut near),
        "a table that watches nothing can't say that no mark moved"
    );
}

#[test]
fn a_look_told_of_more_than_its_table_keeps_asks_the_disk_of_each_gift() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    unmarked(&skiff);
    let ledger = format!("{BESIDE}.json");
    let ledger = skiff.places.state.join("shared").join(ledger);
    for _ in 0..=MOST {
        near.rest.moved.hear(&ledger);
    }
    assert!(
        says_none_served(&mut near),
        "more moved than the table keeps, the mark perhaps among it"
    );
}

#[test]
fn a_look_told_that_anything_moved_asks_the_disk_of_each_gift() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    unmarked(&skiff);
    let begun = skiff.places.state.join("begun").join("tern");
    near.rest.moved.hear(&begun.join(BESIDE));
    assert!(
        says_none_served(&mut near),
        "what moved names no machine's gifts, so it may be any of them"
    );
}

#[test]
fn a_look_told_of_a_gift_by_a_name_in_other_letters_asks_the_disk_of_it() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    unmarked(&skiff);
    let given = skiff.places.state.join("given");
    near.rest.moved.hear(&given.join("TERN").join(QUEST));
    assert!(
        says_none_served(&mut near),
        "a disk that folds letters keeps one folder for both names"
    );
}

#[test]
fn a_look_whose_watch_is_to_be_asked_again_asks_the_disk_of_each_gift() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    unmarked(&skiff);
    near.rest.moved.hear(&skiff.places.state.join("siblings"));
    assert!(
        says_none_served(&mut near),
        "a folder of marks was made, and what it held before its watch told nothing"
    );
}

// What this process writes holding the gifts it may ask of at
// once, before any watch has told of it.
#[test]
fn a_look_finds_a_gift_this_process_took_back_though_its_table_heard_nothing() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    let taken = skiff.places.take_back("tern", QUEST);
    taken.expect("the quest is taken back from tern");
    assert!(
        says_none_served(&mut near),
        "taken back holding the gifts, which every look of this process is told of"
    );
}

// One that holds the gifts may ask at once of what it wrote, so
// while this process holds them a look asks the disk of each.
#[test]
fn a_look_made_while_this_process_holds_the_gifts_asks_the_disk_of_each_gift() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    gifts_wait_here(Duration::from_millis(50));
    let held = skiff.places.holds_gifts();
    let held = held.expect("held, as a person's word holds them");
    unmarked(&skiff);
    assert!(
        says_none_served(&mut near),
        "the gifts are held, and what their holder wrote no table has heard yet"
    );
    drop(held);
}

// A look that stops an ended quest takes it back from its worker
// holding no gifts, and no look goes on by the mark it remembers.
#[test]
fn a_look_finds_a_gift_taken_back_as_its_quest_ended_though_its_table_heard_nothing() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    skiff.write("README.md", &shared_readme("concluded"));
    let ended = near.stops_ended(&skiff.places.ledgers(), QUEST);
    assert!(ended.expect("stopped"), "ended here, it is shared no more");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    assert!(
        says_none_served(&mut near),
        "shared again, it is tern's no longer: its mark went as the quest ended"
    );
}
