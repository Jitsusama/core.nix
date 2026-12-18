//! What a session writes in a quest's record on the machine it was
//! carried to on the word of the machine it left, of a quest that
//! machine began, before the machine that made both gives the
//! machine landed on the quest: the quest's end, any other change
//! to its README, and a file of the record written anew. The
//! machine that made both never sent the machine landed on the
//! copies the session came with and never heard it hold them, so
//! what it keeps of the copies that worker held says nothing of
//! what those writes were written on.

use super::*;

/// A plan skiff's session wrote before it was carried.
const PLAN: &str = "plans/PLAN-20261013-LANDED.md";

/// What skiff's session wrote as [`PLAN`].
const DRAFT: &str = "a draft the session wrote\n";

/// The quest's README saying `status` and `priority`, over `said`.
fn readme_with(status: &str, priority: &str, said: &str) -> String {
    format!("---\nid: {QUEST}\nstatus: {status}\npriority: {priority}\n---\n# Shared\n{said}")
}

/// The README skiff's session began the quest with.
fn begun() -> String {
    readme_with("active", "active", "")
}

/// The README of the quest put off, as a session on it writes.
fn put_off() -> String {
    readme_with("active", "someday", "")
}

/// The README of the quest closed, as its session writes it.
fn closed() -> String {
    readme_with("retired", "someday", "")
}

/// What `machine` holds beside its README as tern's copy of it.
fn beside_as_terns(machine: &Machine) -> Option<String> {
    machine.read("README.md.from-tern")
}

/// The hash of osprey's copy of the README that osprey keeps tern
/// as holding.
fn tern_held(osprey: &Machine) -> Option<String> {
    let ledger = osprey.places.ledgers().read(QUEST);
    let ledger = ledger.expect("its ledger read");
    ledger.built_on("tern", README).map(str::to_owned)
}

/// The three of [`Carried`] with [`QUEST`] begun on skiff, which
/// osprey took up as one given skiff to write. Skiff's session
/// wrote [`PLAN`] and was carried to tern on skiff's own word, the
/// record crossing on the two workers' own link, and tern has
/// spoken to osprey since. Osprey has given tern nothing of the
/// quest.
fn begun_and_carried() -> Carried {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, &begun());
    skiff.write(PLAN, DRAFT);
    shared(&osprey, OTHER, "# Other\n");
    for worker in ["skiff", "tern"] {
        let given = osprey.places.give_to_write(worker, OTHER);
        given.expect("given to write");
    }
    let mut all = Carried {
        with_skiff: maker_and(&osprey, &skiff),
        with_tern: maker_and(&osprey, &tern),
        beside: beside(&skiff, &tern),
        osprey,
        skiff,
        tern,
        works: Arc::new(AtomicBool::new(false)),
    };
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert!(
        all.osprey.places.given_to_write("skiff", QUEST),
        "the control: osprey took the quest up as one given skiff to write"
    );
    carries_on_its_word(&all);
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert_eq!(
        (all.tern.read("README.md"), all.tern.read(PLAN)),
        (Some(begun()), Some(DRAFT.to_owned())),
        "the control: the record crossed to tern on skiff's word"
    );
    all
}

/// Osprey, told of the carry by skiff, gives tern a session on the
/// quest.
fn given_where_it_landed(all: &Carried) {
    let home = &all.osprey.places;
    let gave = home.give_as_carried_beside("skiff", "tern", QUEST);
    gave.expect("osprey, told of the carry, gives tern a session on the quest");
}

/// Tern's session writes `text` as the quest's README and tern says
/// so to osprey, which has given it nothing of the quest; then
/// osprey, told of the carry, gives tern a session on it.
fn written_before_the_gift(all: &mut Carried, text: &str) {
    all.tern.write("README.md", text);
    all.tern_hears_its_maker();
    given_where_it_landed(all);
}

// A session on osprey changed the README too, so the two were
// written apart and neither is another's to write over.
#[test]
fn a_readme_changed_on_the_machine_that_made_both_keeps_a_landed_sessions_copy_beside() {
    let mut all = begun_and_carried();
    all.osprey.write("README.md", &put_off());
    written_before_the_gift(&mut all, &closed());
    for _ in 0..2 {
        all.tern_hears_its_maker();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(put_off()), Some(closed())),
        "osprey keeps the README a session on it changed, with tern's beside it"
    );
}

// Skiff changed the README after the session left with its copy,
// and osprey took that: what tern writes on the copy it came with
// is written on one osprey has moved on from.
#[test]
fn a_readme_changed_where_the_session_left_keeps_a_landed_sessions_copy_beside() {
    let mut all = begun_and_carried();
    all.skiff.write("README.md", &put_off());
    all.skiff_hears_its_maker();
    assert_eq!(
        all.osprey.read("README.md"),
        Some(put_off()),
        "the control: osprey took what skiff wrote on its copy"
    );
    written_before_the_gift(&mut all, &closed());
    for _ in 0..2 {
        all.tern_hears_its_maker();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(put_off()), Some(closed())),
        "osprey keeps the README skiff changed, with tern's beside it"
    );
}

// Tern said it held a copy of osprey's, so what it writes next is
// judged by that copy, which osprey has moved on from.
#[test]
fn a_readme_written_on_a_copy_a_landed_worker_held_before_keeps_its_copy_beside() {
    let mut all = begun_and_carried();
    given_where_it_landed(&all);
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert_eq!(
        tern_held(&all.osprey),
        Some(content(begun().as_bytes()).hash),
        "the control: osprey heard tern hold its copy of the README"
    );
    all.skiff.write("README.md", &put_off());
    all.skiff_hears_its_maker();
    all.tern.write("README.md", &closed());
    for _ in 0..2 {
        all.tern_hears_its_maker();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(put_off()), Some(closed())),
        "osprey keeps the README skiff changed since, with tern's beside it"
    );
}

// A person gave tern the quest to read, which lets it write
// nothing of it, whatever a session carried there holds.
#[test]
fn a_readme_from_a_landed_worker_given_the_quest_to_read_is_never_taken() {
    let mut all = begun_and_carried();
    all.tern.write("README.md", &closed());
    all.tern_hears_its_maker();
    let given = all.osprey.places.give("tern", QUEST);
    given.expect("given to read");
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(begun()), None),
        "osprey keeps its README, and takes nothing of tern's, neither over it nor beside it"
    );
}

// Tern holds a README it never changed: a copy under a version
// that counts a second change of skiff's and none of tern's. A
// worker's copy is its own writing only where its version counts
// a change of its own, so this one is a copy passed on, written
// apart from osprey's, whatever it counts of skiff's.
#[test]
fn a_readme_a_landed_worker_holds_and_never_changed_keeps_its_copy_beside() {
    let mut all = begun_and_carried();
    all.tern.write("README.md", &put_off());
    let held = all.tern.places.ledgers().hold(QUEST);
    let mut held = held.expect("tern's ledger held");
    let came = held.ledger.files.get(README).cloned();
    let came = came.expect("the README that came with the session");
    let passed_on = Entry {
        hash: Some(content(put_off().as_bytes()).hash),
        version: came.version.changed_on("skiff"),
        seen: None,
    };
    held.ledger.enter(README.to_owned(), passed_on);
    held.keep().expect("its copy entered");
    drop(held);
    all.with_tern = maker_and(&all.osprey, &all.tern);
    all.tern_hears_its_maker();
    given_where_it_landed(&all);
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(begun()), Some(put_off())),
        "osprey keeps its README, with the copy tern passed on beside it"
    );
}

/// The README of the quest put off under a section of notes.
fn noted() -> String {
    readme_with("active", "someday", "\n## Notes\n\nPut off.\n")
}

// A session carried to tern closes its quest there before osprey
// hears of the carry. Were osprey to lay that README beside its
// own as one written apart, the quest would read live on osprey
// and on the machine the session left, and count as live under
// the quest above it, with nothing on either ending what the
// session left behind.
#[test]
fn a_quest_closed_where_its_session_was_carried_reads_ended_at_its_maker_and_where_it_left() {
    let mut all = begun_and_carried();
    written_before_the_gift(&mut all, &closed());
    for _ in 0..4 {
        all.each_link_talks();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(closed()), None),
        "osprey takes the README tern's session closed, written on the copy that came \
         with the session, and lays none beside its own"
    );
    assert!(
        all.osprey.places.ended(QUEST),
        "so the quest reads ended on osprey"
    );
    assert_eq!(
        all.skiff.read("README.md"),
        Some(closed()),
        "and on skiff, which the session left"
    );
    assert_eq!(
        all.tern.read("README.md"),
        Some(closed()),
        "and tern's README stands as its session closed it"
    );
}

// A change that ends nothing is the session's writing as its end
// is: a README put off where the session landed and laid beside
// would stand on osprey, and every machine after it, as it was
// before the session touched it.
#[test]
fn a_readme_a_session_changed_where_it_landed_is_taken_by_the_machine_that_made_both() {
    let mut all = begun_and_carried();
    written_before_the_gift(&mut all, &noted());
    for _ in 0..3 {
        all.each_link_talks();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(noted()), None),
        "osprey takes the README tern's session put off and added a section to"
    );
    assert_eq!(
        (all.tern.read("README.md"), all.skiff.read("README.md")),
        (Some(noted()), Some(noted())),
        "which stands on tern, and reaches skiff"
    );
}

// Once osprey took tern's copy it holds tern as holding that copy,
// so what tern writes next is judged as any worker's writing is,
// by the copy it last held.
#[test]
fn what_a_landed_session_writes_after_its_first_copy_is_taken_is_judged_by_that_copy() {
    let mut all = begun_and_carried();
    written_before_the_gift(&mut all, &put_off());
    for _ in 0..3 {
        all.each_link_talks();
    }
    let ledger = all.osprey.places.ledgers().read(QUEST);
    let ledger = ledger.expect("its ledger read");
    assert_eq!(
        (tern_held(&all.osprey), ledger.by_workers.get(README)),
        (Some(content(put_off().as_bytes()).hash), Some(&2)),
        "osprey keeps tern as holding the README it took of it, and the README as \
         workers' writing alone at osprey's second count"
    );
    all.tern.write("README.md", &closed());
    for _ in 0..4 {
        all.each_link_talks();
    }
    assert_eq!(
        (all.osprey.read("README.md"), beside_as_terns(&all.osprey)),
        (Some(closed()), None),
        "and takes what tern's session writes on that copy next"
    );
}

// The plan came to tern with the session as the README did, so
// osprey heard tern hold no copy of it either.
#[test]
fn a_plan_a_session_rewrote_where_it_landed_is_taken_by_the_machine_that_made_both() {
    const REWRITTEN: &str = "what the session wrote in its place\n";
    let mut all = begun_and_carried();
    assert_eq!(
        all.osprey.read(PLAN).as_deref(),
        Some(DRAFT),
        "the control: osprey holds the plan skiff's session wrote"
    );
    all.tern.write(PLAN, REWRITTEN);
    all.tern_hears_its_maker();
    given_where_it_landed(&all);
    for _ in 0..3 {
        all.each_link_talks();
    }
    let beside = format!("{PLAN}.from-tern");
    assert_eq!(
        (all.osprey.read(PLAN).as_deref(), all.osprey.read(&beside)),
        (Some(REWRITTEN), None),
        "osprey takes the plan tern's session rewrote, and lays none beside its own"
    );
    assert_eq!(
        all.tern.read(PLAN).as_deref(),
        Some(REWRITTEN),
        "which stands on tern"
    );
}
