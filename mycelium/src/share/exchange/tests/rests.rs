//! A look that rests, and one that looks at what stirred alone: a
//! link whose last whole look stood looks at the hyphae something
//! named, at none where nothing was, and whole again only where it
//! can't tell which they are, or a minute passed.

use std::sync::Mutex;

use super::super::super::moved::Moved;
use super::super::quest_looked::shares_said;
use super::super::rests::{WHOLE_EVERY, ahead_here, narrow_here, whole_here};
use super::*;

/// Another quest shared on skiff, which no worker here is given.
const BESIDE: &str = "QEST-20261216-RESTS2";

/// A third, shared after the second.
const THIRD: &str = "QEST-20261216-RESTS3";

/// How many of the next `looks` looks of `near` were whole.
fn whole_of(near: &mut Exchange, looks: usize) -> usize {
    let before = whole_here();
    for _ in 0..looks {
        near.look().expect("it looks");
    }
    whole_here() - before
}

/// The hyphae each of the next `looks` looks of `near` looked at,
/// of those that were neither whole nor at rest.
fn narrow_of(near: &mut Exchange, looks: usize) -> Vec<Vec<String>> {
    let before = narrow_here().len();
    for _ in 0..looks {
        near.look().expect("it looks");
    }
    narrow_here().split_off(before)
}

/// How many of the next `looks` looks of `near` did not rest.
fn looked_of(near: &mut Exchange, looks: usize) -> usize {
    let narrow = narrow_here().len();
    whole_of(near, looks) + narrow_here().len() - narrow
}

/// Has `near` look until a look rests, and says whether one did
/// within the few looks a link takes to say all it found.
fn rested(near: &mut Exchange) -> bool {
    (0..8).any(|_| looked_of(near, 1) == 0)
}

/// Skiff's end of a link with `other`, sharing the one quest, its
/// table one that watches nothing and is told only by hand, as a
/// state's own is told by its watch. What the watcher was
/// to tell of the quest's record being made has come before it is
/// answered, so nothing late ends a rest.
fn linked_to(skiff: &Machine, other: &Machine) -> Exchange {
    skiff.write("README.md", "# Shared\n");
    share(skiff, QUEST);
    let mut near = skiff.exchange(other);
    near.rest.moved = Moved::by_hand(&skiff.places.state);
    near.look().expect("skiff looks");
    let mark = skiff.places.quests.join(QUEST).join("mark");
    fs::create_dir(&mark).expect("the mark is made");
    let heard = near.watch.wait_for(&mark, HEARD_WITHIN);
    assert!(heard, "the watcher hears the mark");
    near
}

/// Where skiff keeps the ledger of quest `id`.
fn ledger_of(skiff: &Machine, id: &str) -> PathBuf {
    skiff.places.state.join("shared").join(format!("{id}.json"))
}

#[test]
fn a_look_that_finds_nothing_moved_rests_and_says_nothing() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let said = near.look().expect("it looks");
    assert_eq!(said, Vec::new(), "a look at rest says nothing");
    assert_eq!(whole_of(&mut near, 5), 0, "and every look after rests");
}

#[test]
fn a_link_whose_states_watch_hears_nothing_never_rests() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    near.rest.moved = Moved::of(&skiff.places.state);
    assert_eq!(whole_of(&mut near, 5), 5, "unwatched, each look is whole");
    near.rest.moved = Moved::by_hand(&skiff.places.state);
    assert!(rested(&mut near), "and it rests once its state is heard");
}

#[test]
fn a_ledger_kept_ends_the_rest_of_a_link_served_every_quest() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    near.rest.moved.hear(&ledger_of(&skiff, BESIDE));
    assert_eq!(whole_of(&mut near, 1), 1, "a ledger of any quest moved");
    assert!(rested(&mut near), "and it rests again after");
    near.rest
        .moved
        .hear(&ledger_of(&skiff, QUEST).with_extension("lock"));
    near.rest
        .moved
        .hear(&skiff.places.state.join("claims").join("a.json"));
    assert_eq!(whole_of(&mut near, 3), 0, "a lock and a claim tell nothing");
}

#[test]
fn a_workers_link_rests_through_a_ledger_kept_of_a_quest_it_isnt_given() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, BESIDE, "# Beside\n");
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    near.rest.moved.hear(&ledger_of(&skiff, BESIDE));
    assert_eq!(whole_of(&mut near, 3), 0, "another quest's ledger moved");
    near.rest
        .moved
        .hear(&ledger_of(&skiff, QUEST).with_extension("since"));
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "its own quest's lines moved");
}

/// Adds to skiff's journal a line that names quest `id`, as a keep
/// of its ledger does, and tells `near`'s table the journal moved.
fn journal_gains(skiff: &Machine, near: &Exchange, id: &str) {
    use std::io::Write as _;
    let journal = ledger_of(skiff, id).with_file_name("ledgers.since");
    let line = format!("\n{{\"quest\":\"{id}\",\"follows\":1,\"line\":1,\"moved\":{{}}}}\n");
    let file = (fs::OpenOptions::new().append(true).create(true)).open(&journal);
    let mut file = file.expect("the journal opened");
    file.write_all(line.as_bytes()).expect("a line added");
    near.rest.moved.hear(&journal);
}

/// Tells `near`'s table that skiff's journal moved, as its watch
/// does at each line a look's own keep adds, until a look rests.
fn rested_heard(skiff: &Machine, near: &mut Exchange) -> bool {
    let journal = ledger_of(skiff, QUEST).with_file_name("ledgers.since");
    (0..8).any(|_| {
        near.rest.moved.hear(&journal);
        whole_of(near, 1) == 0
    })
}

#[test]
fn a_workers_link_rests_through_a_line_the_journal_gains_of_a_quest_it_isnt_given() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, BESIDE, "# Beside\n");
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    journal_gains(&skiff, &near, BESIDE);
    assert_eq!(
        whole_of(&mut near, 1),
        1,
        "a journal first heard may hold a line of any quest"
    );
    assert!(rested_heard(&skiff, &mut near), "and it rests again after");
    journal_gains(&skiff, &near, BESIDE);
    assert_eq!(whole_of(&mut near, 3), 0, "another quest's line was added");
    journal_gains(&skiff, &near, QUEST);
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "its own quest's line was added");
}

#[test]
fn a_mark_laid_under_the_state_ends_the_rest_of_a_workers_link() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    let mark = skiff.places.state.join("given").join("tern").join(BESIDE);
    near.rest.moved.hear(&mark);
    assert_eq!(whole_of(&mut near, 1), 1, "a gift may have moved");
    assert!(rested(&mut near), "and it rests again after");
    near.rest.moved.hear(&skiff.places.state.join("begun"));
    assert_eq!(whole_of(&mut near, 1), 1, "a folder of marks was made");
}

#[test]
fn what_the_other_end_says_ends_the_rest() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let holds = Say::Holds {
        quest: QUEST.to_owned(),
        files: BTreeMap::new(),
    };
    near.hear(holds).expect("it hears");
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "a word of the quest was heard");
    assert!(rested(&mut near), "and it rests again after");
    let shares = shares_said(&BTreeMap::new(), &BTreeMap::new(), BTreeSet::new());
    near.hear(shares).expect("it hears");
    assert_eq!(whole_of(&mut near, 1), 1, "a word that names no quest");
}

#[test]
fn a_file_written_in_a_quests_record_ends_the_rest() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    skiff.write("notes.md", "more\n");
    let notes = skiff.places.quests.join(QUEST).join("notes.md");
    let heard = near.watch.wait_for(&notes, HEARD_WITHIN);
    assert!(heard, "the watcher hears the file");
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "the record is walked");
    assert!(rested(&mut near), "and the link rests again after");
}

#[test]
fn a_ledger_held_back_unwritten_keeps_a_link_from_resting() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let held = skiff.places.ledgers().hold(QUEST).expect("held");
    held.keep_soon(|_| {}).expect("kept soon");
    drop(held);
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "a ledger waits to be written");
    skiff.places.ledgers().write_unwritten();
    assert!(rested(&mut near), "and it rests once that is written");
}

// A node's links to its workers are ends of one process, which
// holds a ledger back for each word a worker says: with any
// ledger's waiting ending every link's rest, a busy node's links
// never rested.
#[test]
fn a_workers_link_rests_through_a_ledger_held_back_of_a_quest_it_isnt_given() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, BESIDE, "# Beside\n");
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    let held_back = |id: &str| {
        let held = skiff.places.ledgers().hold(id).expect("held");
        held.keep_soon(|_| {}).expect("kept soon");
    };
    held_back(BESIDE);
    assert_eq!(
        whole_of(&mut near, 3),
        0,
        "another quest's ledger waits to be written"
    );
    held_back(QUEST);
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[QUEST]], "its own quest's waits too");
    skiff.places.ledgers().write_unwritten();
    assert!(rested(&mut near), "and it rests once both are written");
}

#[test]
fn a_look_that_rests_is_counted_among_those_that_read_who_was_given_what() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    near.made = Made::ByThisEnd;
    assert!(rested(&mut near), "a look rests once nothing moves");
    assert!(!near.rest.looks.reads_next(), "it read them lately");
    let whole: usize = (0..GIVEN_LOOKED_EVERY)
        .map(|_| whole_of(&mut near, 1))
        .sum();
    assert_eq!(whole, 0, "as many looks rest as lie between two readings");
    assert!(
        near.rest.looks.reads_next(),
        "so the next look that looks reads who was given what"
    );
}

#[test]
fn a_minute_after_its_last_whole_look_a_link_looks_whole_once() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    ahead_here(WHOLE_EVERY);
    assert_eq!(whole_of(&mut near, 3), 1, "one whole look, a minute on");
}

#[test]
fn a_whole_look_that_says_what_a_rest_kept_back_tells_the_log_once() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    // The table told by hand hears nothing of it: a thing that
    // moved and told no table.
    shared(&skiff, BESIDE, "# Beside\n");
    assert_eq!(whole_of(&mut near, 3), 0, "untold, the link rests on");
    ahead_here(WHOLE_EVERY);
    let said = near.look().expect("it looks");
    assert_ne!(said, Vec::new(), "the whole look says the quest");
    let line = "a look at rest would have missed";
    assert_eq!(said_holding(line).len(), 1, "and the log is told");
    assert!(rested(&mut near), "it rests again");
    shared(&skiff, THIRD, "# Third\n");
    ahead_here(WHOLE_EVERY);
    let said = near.look().expect("it looks");
    assert_ne!(said, Vec::new(), "the whole look says the third quest");
    assert_eq!(said_holding(line).len(), 1, "once a link");
}

#[test]
fn an_ask_out_and_a_wait_that_is_over_keep_a_link_from_resting() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let later = Instant::now() + Duration::from_secs(30);
    near.take_up_again = Some(later);
    assert_eq!(whole_of(&mut near, 3), 0, "a wait not yet over");
    ahead_here(Duration::from_secs(31));
    assert_eq!(whole_of(&mut near, 1), 1, "the wait is over");
    near.take_up_again = None;
    assert!(rested(&mut near), "it rests again");
    let file = (QUEST.to_owned(), "README.md".to_owned());
    near.unanswered.insert(file);
    let looked = narrow_of(&mut near, 2);
    assert_eq!(looked, [[QUEST], [QUEST]], "an ask is waited on");
}

#[test]
fn a_machine_this_nodes_links_newly_reach_ends_the_rest() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let reached = Arc::new(Mutex::new(BTreeSet::new()));
    let read = Arc::clone(&reached);
    let linked: Linked = Box::new(move || read.lock().expect("unpoisoned").clone());
    let mut near = linked_to(&skiff, &kestrel).linked_by(linked);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let mut now = reached.lock().expect("unpoisoned");
    now.insert("osprey".to_owned());
    drop(now);
    assert_eq!(whole_of(&mut near, 1), 1, "a link came");
}

#[test]
fn a_workers_link_rests_under_the_states_own_watch() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    near.made = Made::ByThisEnd;
    near.rest.moved = Moved::apart(&skiff.places.state);
    assert!(rested(&mut near), "no whole look of its own keeps it up");
    assert_eq!(whole_of(&mut near, 5), 0, "and every look after rests");
}

#[test]
fn a_state_whose_folders_cant_be_watched_is_said_once_and_never_trusted() {
    let skiff = Machine::new("skiff");
    let none = skiff.places.state.join("none");
    let table = Moved::apart(&none);
    assert_eq!(table.since(0), None, "nothing is told of what moved");
    assert_eq!(table.since(0), None, "however often it is asked");
    let line = format!("the folders of {} that hold", none.display());
    assert_eq!(said_holding(&line).len(), 1, "and the log is told once");
}

// A machine that has shared nothing has no folder of ledgers. Its
// lack read as a watch refused, so a machine new to sharing said
// it was deaf and its links looked whole, though the state's own
// watch hears that folder made.
#[test]
fn a_state_with_no_ledger_yet_is_trusted_and_hears_the_first_kept() {
    let skiff = Machine::new("skiff");
    let state = &skiff.places.state;
    fs::create_dir_all(state).expect("the state is there");
    let table = Moved::apart(state);
    let before = table.count();
    assert!(table.since(before).is_some(), "what moved can be told");
    let line = format!("the folders of {} that hold", state.display());
    let said = said_holding(&line);
    assert!(said.is_empty(), "and the log is told nothing: {said:?}");
    let keep = |id: &str| {
        let mut held = skiff.places.ledgers().hold(id).expect("held");
        held.ledger.scratch.insert("notes".to_owned());
        held.keep().expect("kept");
    };
    keep(QUEST);
    let heard = table.waits_past(before, HEARD_WITHIN);
    assert!(heard, "the folder of ledgers is heard made");
    let told = table.since(before);
    assert_eq!(told, None, "that look is whole, to read the folder");
    let after = table.count();
    assert!(table.since(after).is_some(), "it is told again after");
    keep(BESIDE);
    let heard = table.waits_past(after, HEARD_WITHIN);
    assert!(heard, "a ledger kept in it after is heard");
}

#[test]
fn a_ledger_kept_is_heard_by_the_states_watch() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    let table = Moved::apart(&skiff.places.state);
    near.rest.moved = Arc::clone(&table);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let before = table.count();
    let mut held = skiff.places.ledgers().hold(QUEST).expect("held");
    held.ledger.scratch.insert("notes".to_owned());
    held.keep().expect("kept");
    drop(held);
    assert!(table.waits_past(before, HEARD_WITHIN), "the watch hears it");
    assert_eq!(looked_of(&mut near, 1), 1, "the ledger moved");
}

// A word of one hypha is not to cost a walk of every hypha its
// worker is given: a node's busy workers hold hundreds, and say
// a word each second.
#[test]
fn a_word_of_one_hypha_has_the_next_look_at_that_one_alone() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, BESIDE, "# Beside\n");
    for id in [QUEST, BESIDE] {
        let given = skiff.places.give_to_write("tern", id);
        given.expect("tern is given it");
    }
    let mut near = linked_to(&skiff, &tern).for_worker();
    assert!(rested(&mut near), "a look rests once nothing moves");
    let holds = Say::Holds {
        quest: BESIDE.to_owned(),
        files: BTreeMap::new(),
    };
    near.hear(holds).expect("it hears");
    let looked = narrow_of(&mut near, 1);
    assert_eq!(looked, [[BESIDE]], "one was named, of the two it is given");
    // A worker's first word of a hypha is kept, and written soon.
    skiff.places.ledgers().write_unwritten();
    assert!(rested(&mut near), "and it rests again after");
}

/// The key of the note [`note_written`] writes.
const NOTE: &str = "record/attachments/notes.md";

/// Writes a note among the quest's attachments on skiff, and waits
/// until the watcher of `near` has heard their folder made.
fn note_written(skiff: &Machine, near: &mut Exchange) {
    skiff.write("attachments/notes.md", "more\n");
    let folder = skiff.places.quests.join(QUEST).join("attachments");
    let heard = near.watch.wait_for(&folder, HEARD_WITHIN);
    assert!(heard, "the watcher hears the folder");
}

/// Whether `said` says the quest's note among the files held.
fn says_note(said: &[Say]) -> bool {
    let names = |say: &Say| {
        let Say::Holds { quest, files } = say else {
            return false;
        };
        quest == QUEST && files.contains_key(NOTE)
    };
    said.iter().any(names)
}

// A look that says something is to leave a place to rest from: a
// busy worker's link says something each second, and would never
// rest.
#[test]
fn what_a_look_at_one_hypha_says_leaves_the_link_at_rest() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    note_written(&skiff, &mut near);
    let said = near.look().expect("it looks");
    assert!(says_note(&said), "the look says the file: {said:?}");
    assert_eq!(whole_of(&mut near, 3), 0, "and no look after is whole");
}

#[test]
fn a_whole_look_that_said_something_is_stood_on_by_the_looks_after() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    note_written(&skiff, &mut near);
    // A ledger of a quest this link never said has the look whole.
    near.rest.moved.hear(&ledger_of(&skiff, BESIDE));
    let whole = whole_here();
    let said = near.look().expect("it looks");
    assert_eq!(whole_here() - whole, 1, "the look is whole");
    assert!(says_note(&said), "and says the file: {said:?}");
    assert_eq!(whole_of(&mut near, 3), 0, "and the looks after stand on it");
}
