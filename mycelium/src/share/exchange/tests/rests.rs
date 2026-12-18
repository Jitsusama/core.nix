//! A look that rests, and one that looks at what stirred alone: a
//! link whose last whole look stood looks at the hyphae something
//! named, at none where nothing was, and whole again only where it
//! can't tell which they are, or a minute passed.

use std::sync::Mutex;

use super::super::super::moved::{MOST, Moved};
use super::super::quest_looked::shares_said;
use super::super::rests::{WHOLE_EVERY, WOKEN_EVERY, ahead_here, narrow_here, whole_here};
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
pub(super) fn rested(near: &mut Exchange) -> bool {
    (0..8).any(|_| looked_of(near, 1) == 0)
}

/// Skiff's end of a link with `other`, sharing the one quest, its
/// table one that watches nothing and is told only by hand, as a
/// state's own is told by its watch. What the watcher was
/// to tell of the quest's record being made has come before it is
/// answered, so nothing late ends a rest.
pub(super) fn linked_to(skiff: &Machine, other: &Machine) -> Exchange {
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

// A machine given many hyphae has more to judge of who reaches
// what than one look judges, for as long as its link stands, and
// what is left over is judged by the next look that reads who was
// given what. Were it to end the rest of every look between, each
// look of the busiest links would be whole.
#[test]
fn judgings_left_over_wait_for_the_look_that_reads_who_was_given_what() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    near.made = Made::ByThisEnd;
    assert!(rested(&mut near), "a look rests once nothing moves");
    assert!(!near.rest.looks.reads_next(), "it read them lately");
    near.judged_to = Some(("heron".to_owned(), QUEST.to_owned()));
    let between = whole_of(&mut near, 1);
    assert_eq!(between, 0, "a look that reads no mark rests");
    let whole: usize = (0..GIVEN_LOOKED_EVERY)
        .map(|_| whole_of(&mut near, 1))
        .sum();
    assert_eq!(whole, 1, "the one that reads them is whole, and judges");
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

/// A second of the link's clock, which is a look at its pace.
const A_LOOK: Duration = Duration::from_secs(1);

/// No time to speak of on the link's clock: a wait that needs none
/// of it ends within this.
const AT_ONCE: Duration = Duration::from_millis(1);

/// The end `near` holds.
fn end(near: &mut Option<Exchange>) -> &mut Exchange {
    near.as_mut().expect("an end of a link")
}

/// Tells `near`'s table that the file at `path` moved.
fn told(near: &mut Option<Exchange>, path: &Path) {
    end(near).rest.moved.hear(path);
}

/// Whether `near`'s share calls its link for a look ahead of the
/// link's pace within `within` of the link's clock, which stands
/// still but for such waits.
async fn woken_within(near: &mut Option<Exchange>, within: Duration) -> bool {
    let woken = tokio::time::timeout(within, Exchange::woken(near));
    woken.await.is_ok()
}

// A link looks each second and looked no sooner: a first gift
// between two nodes took 1.30 s, a second of it spent waiting for
// looks. A gift to another machine wakes no link but that
// machine's, or every gift woke every link of its node. And a gift
// to a worker beside this one wakes no link at all: said before
// that worker marked the arrival, the hypha's record crosses only
// by what that worker keeps of it until then, in memory alone.
#[tokio::test(start_paused = true)]
async fn a_gift_to_its_other_end_wakes_a_link_and_one_to_another_machine_does_not() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let wren = Machine::new("wren");
    shared(&skiff, BESIDE, "# Beside\n");
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let near = &mut Some(linked_to(&skiff, &tern).for_worker());
    let state = skiff.places.state.clone();
    assert!(!woken_within(near, A_LOOK).await, "nothing moved yet");
    // The gift is told while the link waits, as a watch tells it.
    let table = Arc::clone(&end(near).rest.moved);
    let tells = async {
        tokio::time::sleep(AT_ONCE).await;
        table.hear(&state.join("given").join("tern").join(BESIDE));
    };
    let (woken, ()) = tokio::join!(woken_within(near, AT_ONCE * 2), tells);
    assert!(
        woken,
        "tern was given a quest, and its link waits out its pace to say so"
    );
    end(near).look().expect("it looks");
    told(near, &state.join("given").join("osprey").join(BESIDE));
    told(near, &state.join("begun").join("tern").join(BESIDE));
    told(near, &ledger_of(&skiff, BESIDE));
    told(near, &ledger_of(&skiff, QUEST));
    assert!(
        !woken_within(near, A_LOOK).await,
        "a gift to another machine, a mark that is no gift and a ledger, of a quest tern \
         is given or of one it isn't, each wake a link, where a look at its pace is owed"
    );
    for _ in 0..=MOST {
        told(near, &state.join("begun").join("tern").join(BESIDE));
    }
    assert!(
        !woken_within(near, A_LOOK).await,
        "more moved than the table keeps, which wakes every link of the node at once"
    );
    let mut beside = skiff.exchange(&wren).for_sibling();
    beside.rest.moved = Arc::clone(&end(near).rest.moved);
    let beside = &mut Some(beside);
    assert!(!woken_within(beside, A_LOOK).await, "nothing moved yet");
    told(near, &state.join("given").join("wren").join(QUEST));
    told(near, &ledger_of(&skiff, QUEST));
    assert!(
        !woken_within(beside, A_LOOK).await,
        "wren, a worker beside this one, was given a quest, and their link is woken to \
         say it before wren marked the arrival"
    );
}

// Things that move faster than a link can look cost it one look a
// quarter of a second, and a wait the link's loop gives up for
// other work, as it does at each frame, loses nothing it found.
#[tokio::test(start_paused = true)]
async fn looks_a_link_is_woken_for_come_no_closer_than_a_quarter_of_a_second() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let near = &mut Some(linked_to(&skiff, &tern).for_worker());
    let mark = skiff.places.state.join("given").join("tern").join(BESIDE);
    // The gift moves once the link's first look began and before
    // the link first waits, as one may while a link opens.
    end(near).look().expect("it looks");
    told(near, &mark);
    assert!(
        woken_within(near, AT_ONCE).await,
        "tern was given a quest after its link first looked and before the link first \
         waited, and its link waits out its pace to say so"
    );
    end(near).look().expect("it looks");
    told(near, &mark);
    assert!(
        !woken_within(near, WOKEN_EVERY.saturating_sub(AT_ONCE * 2)).await,
        "it moved again at once, and the link is woken with no time between the two looks"
    );
    assert!(
        woken_within(near, AT_ONCE * 3).await,
        "the wait was given up and begun again, and the look it had found wanted is \
         called for no longer once the least time between two has passed"
    );
}

// A word heard brings no look with it, so what a worker said it
// holds, held back as its link heard it, was written at the link's
// next look at its pace: the second half of a first gift's wait.
// A ledger that no word of this link's held back is another's to
// look for: woken for it too, every link that minds a hypha looked
// whole as each word any worker said of it came due.
#[tokio::test(start_paused = true)]
async fn what_a_worker_says_it_holds_wakes_its_link_as_it_comes_due() {
    /// How long a ledger stays unwritten here, so no look of this
    /// case finds one due by the machine's clock, however slow.
    const HELD_BACK: Duration = Duration::from_secs(3600);
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, BESIDE, "# Beside\n");
    for quest in [QUEST, BESIDE] {
        let given = skiff.places.give_to_write("tern", quest);
        given.expect("tern is given both quests");
    }
    let near = &mut Some(linked_to(&skiff, &tern).for_worker());
    assert!(rested(end(near)), "a look rests once nothing moves");
    assert!(!woken_within(near, A_LOOK).await, "nothing moved yet");
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let held = skiff.places.ledgers().hold(QUEST).expect("held");
    held.keep_soon(|_| {}).expect("kept soon");
    drop(held);
    end(near).look().expect("it looks");
    assert!(
        !woken_within(near, HELD_BACK * 2).await,
        "the ledger of a quest tern is given was held back by no word this link heard, \
         and wakes it as it comes due"
    );
    skiff.places.ledgers().write_unwritten();
    for quest in [QUEST, BESIDE] {
        let holds = Say::Holds {
            quest: quest.to_owned(),
            files: BTreeMap::new(),
        };
        end(near).hear(holds).expect("it hears");
        let unwritten = skiff.places.ledgers().unwritten_here();
        let held_back = unwritten.iter().any(|id| id == quest);
        assert!(held_back, "what tern first says it holds is held back");
    }
    assert!(
        !woken_within(near, HELD_BACK.saturating_sub(A_LOOK)).await,
        "the link is woken for what its worker said before that is due to be written"
    );
    assert!(
        woken_within(near, A_LOOK * 2).await,
        "what tern said it holds came due, and its link waits out its pace to write it"
    );
    end(near).look().expect("it looks");
    assert!(
        woken_within(near, HELD_BACK * 2).await,
        "what tern said it holds of a second quest was held back after the first, and \
         its link waits out its pace to write that"
    );
    end(near).look().expect("it looks");
    assert!(
        !woken_within(near, HELD_BACK * 2).await,
        "the looks it was woken for left the ledgers unwritten, and it is woken again"
    );
    let holds = Say::Holds {
        quest: QUEST.to_owned(),
        files: BTreeMap::new(),
    };
    end(near).hear(holds).expect("it hears");
    assert!(
        !woken_within(near, HELD_BACK * 2).await,
        "tern said again what it holds, which held nothing back, and its link is woken \
         for a ledger held back before that word"
    );
    skiff.places.ledgers().write_unwritten();
}

// The marks of who was given what are read on each tenth look of a
// link's pace. Looks it is woken for come between those, up to four
// a second: counted with them, the marks were read that much
// oftener.
#[tokio::test(start_paused = true)]
async fn a_look_a_link_is_woken_for_is_counted_among_none_that_read_who_was_given_what() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    let mut near = linked_to(&skiff, &tern).for_worker();
    near.made = Made::ByThisEnd;
    let near = &mut Some(near);
    assert!(rested(end(near)), "a look rests once nothing moves");
    assert!(!woken_within(near, A_LOOK).await, "nothing moved yet");
    for _ in 0..GIVEN_LOOKED_EVERY {
        if !end(near).rest.looks.reads_next() {
            end(near).look().expect("it looks");
        }
    }
    let reads_next = end(near).rest.looks.reads_next();
    assert!(reads_next, "the next look that looks reads the marks");
    // The link's own look comes first to a gift, and reads the
    // marks: one look since. The look the gift then wakes it for,
    // which finds nothing more and rests, and those eight more
    // gifts do, which look, are none of its pace's.
    let mark = skiff.places.state.join("given").join("tern").join(BESIDE);
    told(near, &mark);
    assert_eq!(whole_of(end(near), 1), 1, "a gift may have moved");
    for gift in 0..GIVEN_LOOKED_EVERY - 1 {
        let woken = woken_within(near, WOKEN_EVERY + AT_ONCE).await;
        assert!(woken, "a gift wakes the link, as the {gift}th did not");
        end(near).look().expect("it looks");
        told(near, &mark);
    }
    assert!(
        !end(near).rest.looks.reads_next(),
        "nine looks the link was woken for were counted with the one of its pace, so \
         the marks are read at the next: woken looks have them read oftener"
    );
    for _ in 0..GIVEN_LOOKED_EVERY - 2 {
        end(near).look().expect("it looks");
    }
    assert!(
        !end(near).rest.looks.reads_next(),
        "eight looks of its pace after the one that read them, the marks are read at the \
         next: a look the link was woken for was counted with them"
    );
    end(near).look().expect("it looks");
    assert!(
        end(near).rest.looks.reads_next(),
        "nine looks of its pace after the one that read them, the marks are read again"
    );
}

// A folder of marks made after the watch began is watched from the
// next look that asks, and what was written in it before told
// nothing: that look is owed at once, by one link and no more,
// since it asks for them all and a node may have dozens. Any other
// mark is found at each link's pace.
#[tokio::test(start_paused = true)]
async fn a_folder_of_marks_made_wakes_one_link_and_a_mark_that_is_no_gift_wakes_none() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let tern = Machine::new("tern");
    let near = &mut Some(linked_to(&skiff, &kestrel));
    let mut beside = skiff.exchange(&tern);
    beside.rest.moved = Arc::clone(&end(near).rest.moved);
    let beside = &mut Some(beside);
    let begun = skiff.places.state.join("begun");
    assert!(rested(end(near)), "a look rests once nothing moves");
    assert!(!woken_within(near, A_LOOK).await, "nothing moved yet");
    assert!(!woken_within(beside, A_LOOK).await, "nothing moved yet");
    told(near, &begun);
    assert!(
        woken_within(near, AT_ONCE).await,
        "a folder of marks was made, and the link waits out its pace to look into it"
    );
    told(near, &skiff.places.state.join("siblings"));
    assert!(
        !woken_within(beside, A_LOOK).await,
        "one link was woken to ask the watch again, and the link beside it is woken too, \
         for that folder or for a second made before the first link looked"
    );
    assert!(rested(end(near)), "it looks whole, and rests again after");
    told(near, &skiff.places.state.join("asking"));
    assert!(
        woken_within(beside, AT_ONCE).await,
        "a look asked the watch again, and the next folder of marks made wakes no link"
    );
    told(near, &begun.join("tern").join(BESIDE));
    assert!(
        !woken_within(near, A_LOOK).await,
        "a mark that is no gift wakes every link, where a look at its pace is owed"
    );
}
