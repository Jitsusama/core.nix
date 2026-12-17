//! A quest whose ledger is there and can't be read: whether its
//! record waits to move aside for another machine's copy isn't
//! known, so its README is taken to say nothing of the shared quest,
//! as one that waits is.

use super::*;

/// A quest no machine here holds, to name above another.
const ABOVE: &str = "QEST-20261212-ABOVE1";

/// Another, which a README names above its quest.
const OTHER: &str = "QEST-20261212-OTHER1";

/// A README that says its quest concluded.
const ENDED: &str = "---\nstatus: concluded\n---\n# Ended\n";

/// How a ledger that is there fails its read.
#[derive(Debug, Clone, Copy)]
pub(super) enum Unread {
    /// Text that is no ledger, which fails as it is parsed.
    Text,
    /// A folder at the ledger's name, which fails as it is read.
    Folder,
}

/// Lays `how` where `machine` keeps the ledger of `quest`, in place
/// of any there, and holds that its read fails: as other than
/// absent, and by a kind of `how`'s own.
pub(super) fn lay_unread(machine: &Machine, quest: &str, how: Unread) {
    let shared = machine.places.state.join("shared");
    fs::create_dir_all(&shared).expect("made");
    let ledger = shared.join(format!("{quest}.json"));
    if ledger.exists() {
        fs::remove_file(&ledger).expect("the ledger there taken away");
    }
    match how {
        Unread::Text => fs::write(&ledger, "not a ledger").expect("written"),
        Unread::Folder => fs::create_dir(&ledger).expect("made"),
    }
    let read = machine.places.ledgers().read(quest);
    let kind = read.map(|_| ()).expect_err("no read").kind();
    assert_ne!(kind, io::ErrorKind::NotFound, "the ledger is there");
    let parsed = kind == io::ErrorKind::InvalidData;
    let text = matches!(how, Unread::Text);
    assert_eq!(parsed, text, "it fails as {how:?} does: {kind:?}");
}

/// Writes a README of `quest` on `machine` that names `above` as
/// the quest above it.
fn names_above(machine: &Machine, quest: &str, above: &str) {
    let record = machine.places.quests.join(quest);
    fs::create_dir_all(&record).expect("the record made");
    let readme = format!("---\nparent: {above}\n---\n# Shared\n");
    fs::write(record.join("README.md"), readme).expect("its README written");
}

#[test]
fn a_quest_whose_ledger_cant_be_read_isnt_taken_as_ended() {
    for how in [Unread::Text, Unread::Folder] {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", ENDED);
        assert!(
            skiff.places.ended(QUEST),
            "the control: with no ledger, its README's end is read"
        );
        lay_unread(&skiff, QUEST, how);
        assert!(
            !skiff.places.ended(QUEST),
            "a README beside a ledger that can't be read says nothing: {how:?}"
        );
    }
}

#[test]
fn a_look_takes_no_end_of_a_quest_whose_ledger_cant_be_read() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", ENDED);
    let mut near = skiff.exchange(&kestrel);
    assert!(
        near.ended_as_looked(QUEST),
        "the control: with no ledger, a look reads its README's end"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    assert!(
        !near.ended_as_looked(QUEST),
        "a look takes no end from a README beside a ledger that can't be read"
    );
}

#[test]
fn a_quest_whose_ledger_cant_be_read_counts_as_not_arrived_above() {
    let skiff = Machine::new("skiff");
    names_above(&skiff, QUEST, OTHER);
    let sharing = BTreeSet::from([QUEST.to_owned()]);
    assert!(
        !skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "the control: with no ledger, its README names another above it"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    assert!(
        skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "its README unread, a shared quest may yet name any above it"
    );
}

// The walk asks it of each quest it climbs to, not of the one it
// starts at alone.
#[test]
fn a_quest_above_whose_ledger_cant_be_read_counts_as_not_arrived_too() {
    const THIRD: &str = "QEST-20261212-THIRD1";
    let skiff = Machine::new("skiff");
    names_above(&skiff, QUEST, OTHER);
    names_above(&skiff, OTHER, THIRD);
    let sharing = BTreeSet::from([QUEST.to_owned(), OTHER.to_owned()]);
    assert!(
        !skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "the control: with no ledger, the quest above names a third above it"
    );
    lay_unread(&skiff, OTHER, Unread::Text);
    assert!(
        skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "its README unread, the shared quest above may yet name any above it"
    );
}

// A worker's word is kept only on the link of a worker given the
// quest to write, which is waited on for what it holds. Its hearing
// reads the ledger and failed there at each look, saying so each
// time, the word kept all the while.
#[test]
fn what_a_worker_holds_of_a_quest_whose_ledger_cant_be_read_is_kept_unheard() {
    const PLAN: &str = "record/plans/PLAN-20261212-KEPT01.md";
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    shared(&skiff, QUEST, "# Shared\n");
    skiff
        .places
        .give_to_write("kestrel", QUEST)
        .expect("the quest given to write");
    let mut near = skiff.exchange(&kestrel).for_worker();
    let theirs = State {
        hash: Some(content(b"kestrel's plan\n").hash),
        version: Version::default().changed_on("kestrel"),
    };
    let kept = BTreeMap::from([(PLAN.to_owned(), theirs)]);
    near.ungiven_holds.insert(QUEST.to_owned(), kept.clone());
    near.hear_ungiven_holds();
    assert!(
        !near.ungiven_holds.contains_key(QUEST),
        "the control: its ledger read, what the worker holds is heard"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    near.ungiven_holds.insert(QUEST.to_owned(), kept.clone());
    let before = crate::lines::said().len();
    let wants = near.hear_ungiven_holds();
    assert!(wants.is_empty(), "nothing is asked of it: {wants:?}");
    assert_eq!(
        near.ungiven_holds.get(QUEST),
        Some(&kept),
        "what the worker holds is kept for a later look"
    );
    assert_eq!(near.waiting(), 1, "and the worker is waited on for it");
    let said = said_since(before, "hearing what");
    assert!(said.is_empty(), "with no hearing tried: {said:?}");
}

// No ledger is kept under an id that is no quest's, and the read of
// one refuses the id before it looks: that is no ledger that is
// there and can't be read.
#[test]
fn an_id_that_is_no_quests_has_no_ledger_to_wait_on() {
    let skiff = Machine::new("skiff");
    let record = skiff.places.quests.join("notes");
    fs::create_dir_all(&record).expect("the folder made");
    fs::write(record.join("README.md"), ENDED).expect("its README written");
    let read = skiff.places.ledgers().read("notes");
    let kind = read.map(|_| ()).expect_err("no read").kind();
    assert_eq!(kind, io::ErrorKind::InvalidInput, "the id is refused");
    let waits = skiff.places.waits_aside("notes");
    assert!(!waits, "so nothing waits under it");
}

// A look of a quest holds or reads its ledger before it acts on the
// quest, so it meets the fault there, whichever way the README
// beside the ledger was taken, and passes the quest by: the look
// stands, and a quest no look has said is named by its id alone, as
// one above others and not as ended. That is a frame the other end
// takes as any naming of a quest above: with none under it there,
// it takes nothing up.
#[test]
fn a_look_of_a_quest_whose_ledger_cant_be_read_stands_and_names_it_as_one_above() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", ENDED);
    let mut near = skiff.exchange(&kestrel);
    lay_unread(&skiff, QUEST, Unread::Text);
    let says = near.look().expect("the look stands");
    let named = Say::Shares {
        quests: vec![QUEST.to_owned()],
        scratch: BTreeMap::new(),
        clones: BTreeMap::new(),
        ended: BTreeSet::new(),
        above: BTreeSet::from([QUEST.to_owned()]),
        given: BTreeMap::new(),
        reaches: BTreeMap::new(),
        known: BTreeSet::new(),
        writes: BTreeMap::new(),
    };
    let said = std::slice::from_ref(&named);
    assert_eq!(says, said, "its id, as one above, and nothing else of it");
    let mut far = kestrel.exchange(&skiff);
    far.hear(named).expect("the other end takes the frame");
    let taken = kestrel.places.ledgers().shares(QUEST);
    assert!(!taken, "and takes up no quest above, none under it there");
}

/// Skiff's end of its link to kestrel, a worker, the quest shared and
/// given it: to write where `write`, and else only to read.
fn kestrel_given(skiff: &Machine, write: bool) -> Exchange {
    shared(skiff, QUEST, "# Shared\n");
    let given = if write {
        skiff.places.give_to_write("kestrel", QUEST)
    } else {
        skiff.places.give("kestrel", QUEST)
    };
    given.expect("the quest given");
    skiff.exchange(&Machine::new("kestrel")).for_worker()
}

/// A plan kestrel wrote, as a worker says it holds one: its name in
/// the quest and its state.
fn plan(name: &str) -> (String, State) {
    let state = State {
        hash: Some(content(name.as_bytes()).hash),
        version: Version::default().changed_on("kestrel"),
    };
    (format!("record/plans/PLAN-20261212-{name}.md"), state)
}

/// Kestrel's word that it holds each of `plans` of the quest.
fn holds(plans: &[&str]) -> Say {
    Say::Holds {
        quest: QUEST.to_owned(),
        files: plans.iter().map(|name| plan(name)).collect(),
    }
}

/// The line the log says once a wait of kestrel's word kept for a
/// ledger skiff can't read, what it holds being `then` once it reads.
fn kept_line(skiff: &Machine, then: &str) -> String {
    let read = skiff.places.ledgers().read(QUEST);
    let error = read.map(|_| ()).expect_err("no read");
    format!(
        "kestrel holds {QUEST}, whose ledger is there and can't be read, so what it holds \
         of it is {then} once the ledger reads: {error}"
    )
}

/// Each line the log said since `before` of a ledger that can't be
/// read.
fn said_unread(before: usize) -> Vec<String> {
    said_since(before, "whose ledger is there and can't be read")
}

/// Lays a ledger of the quest that reads where one on skiff didn't.
fn lay_read(skiff: &Machine) {
    let ledger = skiff.places.state.join("shared");
    fs::remove_file(ledger.join(format!("{QUEST}.json"))).expect("taken away");
    shared(skiff, QUEST, "# Shared\n");
}

/// Lays a ledger of the quest that reads in place of the one skiff
/// has: one whose record waits to move aside for osprey's copy where
/// `waits`, and else one whose record waits for none.
fn lay_waiting(skiff: &Machine, waits: bool) {
    let ledger = skiff.places.state.join("shared");
    fs::remove_file(ledger.join(format!("{QUEST}.json"))).expect("taken away");
    let mut held = skiff.places.ledgers().hold(QUEST).expect("its ledger held");
    held.ledger.aside = waits;
    held.ledger.waits_for = waits.then(|| "osprey".to_owned());
    held.keep().expect("the ledger kept");
}

// A worker's live word of a quest whose ledger couldn't be read
// took what the link kept of it out of the keep and kept neither:
// the failed read answered that nothing was asked, and the worker
// was waited on no longer.
#[test]
fn a_workers_next_word_of_a_quest_whose_ledger_cant_be_read_is_kept_with_its_last() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    lay_unread(&skiff, QUEST, Unread::Text);
    let (first, state) = plan("FIRST1");
    let kept = BTreeMap::from([(first, state)]);
    near.ungiven_holds.insert(QUEST.to_owned(), kept);
    let heard = near.hear(holds(&["NEXT01"]));
    assert!(heard.is_err(), "its hearing fails at the ledger: {heard:?}");
    let kept = near.ungiven_holds.get(QUEST);
    let named: Vec<&String> = kept.into_iter().flat_map(BTreeMap::keys).collect();
    assert_eq!(
        named,
        [&plan("FIRST1").0, &plan("NEXT01").0],
        "what it held before and what it says now are both kept"
    );
    assert_eq!(near.waiting(), 2, "and it is waited on for both");
}

// A hand-over is judged by what the link waits on, with no look
// before it: a worker that leaves while the ledger can't be read
// isn't let go holding the only copy.
#[test]
fn a_worker_that_leaves_while_a_ledger_cant_be_read_isnt_let_go() {
    for how in [Unread::Text, Unread::Folder] {
        let skiff = Machine::new("skiff");
        let mut near = kestrel_given(&skiff, true);
        lay_unread(&skiff, QUEST, how);
        near.hear(holds(&["ONLY01"])).expect_err("no hearing");
        let (files, quests) = near.waiting_on();
        assert_eq!(files, 1, "its one file is waited on: {how:?}");
        assert_eq!(quests, [format!("{QUEST} (1)")], "of its quest: {how:?}");
    }
}

// The log says so once a wait, in the words of a worker that writes:
// not at each word of the worker's, nor at each look, and again only
// once the ledger has read and fails again.
#[test]
fn the_log_says_once_a_wait_that_a_writers_word_is_kept_for_an_unread_ledger() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    lay_unread(&skiff, QUEST, Unread::Text);
    let line = kept_line(&skiff, "kept, waited on and asked for");
    let before = crate::lines::said().len();
    near.hear(holds(&["ONCE01"])).expect_err("no hearing");
    near.hear(holds(&["ONCE02"])).expect_err("no hearing");
    assert!(near.hear_ungiven_holds().is_empty(), "a look asks nothing");
    assert!(near.hear_ungiven_holds().is_empty(), "nor does the next");
    let once = std::slice::from_ref(&line);
    assert_eq!(said_unread(before), once, "said once");
    lay_read(&skiff);
    let asked = near.hear_ungiven_holds();
    assert!(!asked.is_empty(), "the ledger read, what it holds is asked");
    assert_eq!(near.waiting(), 2, "and waited on until it is taken");
    let kept = &near.ungiven_holds;
    assert!(kept.is_empty(), "out of the keep: {kept:?}");
    lay_unread(&skiff, QUEST, Unread::Text);
    near.hear(holds(&["ONCE03"])).expect_err("no hearing");
    assert_eq!(said_unread(before), [line.clone(), line], "and once more");
}

// A word the link keeps no longer, as where the quest stopped on it,
// ends the wait the line was said for: kept again, it is said again.
#[test]
fn a_word_kept_again_after_the_link_let_it_go_is_said_anew() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    lay_unread(&skiff, QUEST, Unread::Text);
    let line = kept_line(&skiff, "kept, waited on and asked for");
    let before = crate::lines::said().len();
    near.hear(holds(&["ANEW01"])).expect_err("no hearing");
    near.ungiven_holds.remove(QUEST);
    near.hear_ungiven_holds();
    near.hear(holds(&["ANEW02"])).expect_err("no hearing");
    assert_eq!(said_unread(before), [line.clone(), line], "said for each");
}

// A word kept before the give is passed by at each look while the
// ledger can't be read, with no word of the worker's since: the look
// says the line, since no failed hearing is left to say one.
#[test]
fn a_look_says_once_that_a_word_kept_before_the_give_waits_on_an_unread_ledger() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    near.ungiven_holds
        .insert(QUEST.to_owned(), BTreeMap::from([plan("GIVEN1")]));
    lay_unread(&skiff, QUEST, Unread::Folder);
    let before = crate::lines::said().len();
    near.hear_ungiven_holds();
    near.hear_ungiven_holds();
    let line = kept_line(&skiff, "kept, waited on and asked for");
    assert_eq!(said_unread(before), [line], "said by the look, once");
}

// Our council on this mend: a word kept while the ledger couldn't be
// read marked no wait. Where the ledger then read and said its
// record waits to move aside, the word was heard as the record
// moved, at the copy's first file, with no README here to weigh the
// worker's against.
#[test]
fn a_word_kept_for_an_unread_ledger_waits_for_the_copys_readme_where_the_record_waits() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    lay_unread(&skiff, QUEST, Unread::Text);
    near.hear(holds(&["ASIDE1"])).expect_err("no hearing");
    let before = crate::lines::said().len();
    lay_waiting(&skiff, true);
    let asked = near.hear_ungiven_holds();
    assert!(asked.is_empty(), "none is asked of a record that waits");
    let asked = near.hear_ungiven_holds();
    assert!(asked.is_empty(), "nor at the next look: {asked:?}");
    let said = said_since(before, "waits to move aside for osprey's copy");
    assert_eq!(said.len(), 1, "the wait is said once: {said:?}");

    // The record moves at the copy's first file, its README to come.
    lay_waiting(&skiff, false);
    let readme = skiff.places.quests.join(QUEST).join("README.md");
    fs::remove_file(&readme).expect("skiff's README moved aside");
    let asked = near.hear_ungiven_holds();
    assert!(asked.is_empty(), "none is asked with no README here");
    assert_eq!(near.waiting(), 1, "and its one file is waited on still");

    fs::write(&readme, "# Shared\n").expect("the copy's README here");
    let asked = near.hear_ungiven_holds();
    assert!(!asked.is_empty(), "the README here, what it holds is asked");
    assert_eq!(near.waiting(), 1, "and waited on until it is taken");
}

// A worker given the quest only to read says what it changed there,
// kept for the day it is given the quest to write. A failed read
// counted none changed and kept nothing. It is waited on for none
// of it, as a reader is for nothing, and the line says so.
#[test]
fn a_readers_word_of_a_quest_whose_ledger_cant_be_read_is_kept_and_heard_once_it_reads() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, false);
    lay_unread(&skiff, QUEST, Unread::Text);
    let line = kept_line(&skiff, "kept and heard");
    let before = crate::lines::said().len();
    near.hear(holds(&["READ01"])).expect_err("no hearing");
    assert_eq!(said_unread(before), [line], "said as of a reader");
    assert_eq!(near.waiting(), 0, "a reader is waited on for nothing");
    lay_read(&skiff);
    near.hear_ungiven_holds();
    let changed = near.untaken.read_holds.get(QUEST);
    let named: Vec<&String> = changed.into_iter().flat_map(BTreeMap::keys).collect();
    assert_eq!(
        named,
        [&plan("READ01").0],
        "the ledger read, what it changed is kept as a reader's is"
    );
}

// An id a peer names reaches this before anything holds it to a
// quest's shape, and a quest's record is its id under the quests'
// folder: an id that is no quest's names a README anywhere, and
// whether that file says an end is no word of a quest's.
#[test]
fn a_readme_under_an_id_that_is_no_quests_ends_nothing() {
    let skiff = Machine::new("skiff");
    for id in ["notes", "../aside"] {
        let record = skiff.places.quests.join(id);
        fs::create_dir_all(&record).expect("the folder made");
        fs::write(record.join("README.md"), ENDED).expect("its README written");
        ended_read_here();
        assert!(!skiff.places.ended(id), "no end is read under {id}");
        let read = ended_read_here();
        assert!(read.is_empty(), "nor any README, to say one: {read:?}");
    }
    skiff.write("README.md", ENDED);
    assert!(skiff.places.ended(QUEST), "the control: a quest's is read");
}

/// Takes away the ledger of the quest skiff has, as a stop of the
/// quest on another link leaves it.
fn lay_gone(skiff: &Machine) {
    let shared = skiff.places.state.join("shared");
    let ledger = shared.join(format!("{QUEST}.json"));
    fs::remove_file(ledger).expect("the ledger taken away");
}

// A worker given the quest only to read is waited on for nothing, so
// a record found to wait marks no wait of its word and says none;
// and the word is passed by, weighed against no record that waits.
#[test]
fn a_readers_word_kept_for_an_unread_ledger_says_no_wait_where_the_record_waits() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, false);
    lay_unread(&skiff, QUEST, Unread::Text);
    near.hear(holds(&["ASIDE2"])).expect_err("no hearing");
    let before = crate::lines::said().len();
    lay_waiting(&skiff, true);
    let asked = near.hear_ungiven_holds();
    assert!(asked.is_empty(), "none is asked of a record that waits");
    let said = said_since(before, "waits to move aside");
    assert!(said.is_empty(), "and no wait is said of it: {said:?}");
    let kept = near.ungiven_holds.get(QUEST);
    let named: Vec<&String> = kept.into_iter().flat_map(BTreeMap::keys).collect();
    assert_eq!(named, [&plan("ASIDE2").0], "the word is kept, unheard");
    let changed = near.untaken.read_holds.get(QUEST);
    assert!(changed.is_none(), "weighed against no record: {changed:?}");
}

// A ledger found gone is a quest shared here no longer: a word kept
// while it couldn't be read is let go unheard, a writer's and a
// reader's alike.
#[test]
fn a_word_kept_for_an_unread_ledger_is_let_go_where_the_ledger_is_found_gone() {
    for write in [true, false] {
        let skiff = Machine::new("skiff");
        let mut near = kestrel_given(&skiff, write);
        lay_unread(&skiff, QUEST, Unread::Text);
        near.hear(holds(&["GONE02"])).expect_err("no hearing");
        let kept = near.ungiven_holds.contains_key(QUEST);
        assert!(kept, "the control: the word is kept: {write}");
        lay_gone(&skiff);
        let before = crate::lines::said().len();
        let asked = near.hear_ungiven_holds();
        assert!(asked.is_empty(), "nothing is asked: {asked:?}");
        let kept = &near.ungiven_holds;
        assert!(kept.is_empty(), "and the word is let go: {kept:?}");
        assert_eq!(near.waiting(), 0, "its worker waited on for none");
        let said = said_since(before, "hearing what");
        assert!(said.is_empty(), "and no hearing is tried: {said:?}");
    }
}

// A wait a look marked ends with the quest: where the ledger is found
// gone before the copy's README came, the word is let go and the
// wait is marked no longer.
#[test]
fn a_wait_marked_for_a_kept_word_ends_where_the_ledger_is_found_gone() {
    let skiff = Machine::new("skiff");
    let mut near = kestrel_given(&skiff, true);
    lay_unread(&skiff, QUEST, Unread::Text);
    near.hear(holds(&["GONE03"])).expect_err("no hearing");
    lay_waiting(&skiff, true);
    near.hear_ungiven_holds();
    lay_waiting(&skiff, false);
    let record = skiff.places.quests.join(QUEST);
    fs::remove_file(record.join("README.md")).expect("its README moved aside");
    near.hear_ungiven_holds();
    assert_eq!(near.waiting(), 1, "the control: the README is waited for");
    lay_gone(&skiff);
    near.hear_ungiven_holds();
    let kept = &near.ungiven_holds;
    assert!(kept.is_empty(), "the word is let go: {kept:?}");
    assert_eq!(near.waiting(), 0, "and its worker waited on for none");
    let marked = &near.untaken.mark.waited;
    assert!(marked.is_empty(), "nor is the wait marked: {marked:?}");
}

// A ledger that isn't there is a quest shared no longer: nothing a
// worker says of it is kept, to write or only to read, and the log
// says nothing of a ledger.
#[test]
fn a_workers_word_of_a_quest_whose_ledger_isnt_there_is_kept_nowhere() {
    for write in [true, false] {
        let skiff = Machine::new("skiff");
        let mut near = kestrel_given(&skiff, write);
        let ledger = skiff.places.state.join("shared");
        fs::remove_file(ledger.join(format!("{QUEST}.json"))).expect("taken away");
        let before = crate::lines::said().len();
        let files = BTreeMap::from([plan("GONE01")]);
        let asked = near.written_by_worker(QUEST, &files);
        assert!(asked.is_empty(), "nothing is asked: {asked:?}");
        assert_eq!(near.keeps_changed(QUEST, &files), 0, "none counts changed");
        let kept = &near.ungiven_holds;
        assert!(kept.is_empty(), "and nothing is kept: {kept:?}");
        let said = said_unread(before);
        assert!(said.is_empty(), "nor said: {said:?}");
    }
}
