//! A worker's word that it holds a copy this end sent it, come as
//! this end wrote the file again: the copy is this end's own earlier
//! one, whatever count of the worker's own it is held under, where
//! this end said its copy over that count. And a reader's word of a
//! copy under a count of this end's own that this end holds no
//! longer: this end lost count of the file, and counts it past
//! that, once the reader's copy is kept here where it names a
//! change of the reader's own.

use super::*;

/// What `end` says at a look that walks every record.
fn says_at_a_look(end: &mut Exchange) -> Vec<Say> {
    end.watch.hear_anything();
    end.look().expect("it looks")
}

/// What `end` answers as it hears each of `says`.
fn answers(end: &mut Exchange, says: Vec<Say>) -> Vec<Say> {
    let hears = |say: Say| end.hear(say).expect("it hears");
    says.into_iter().flat_map(hears).collect()
}

/// Whether `say` carries the README's body.
fn sends_readme(say: &Say) -> bool {
    matches!(say, Say::File { file, .. } | Say::Piece { file, .. } if file == README)
}

/// [`QUEST`]'s README as skiff writes it, each of `sessions` working
/// in a folder under skiff's home.
fn readme_under(skiff: &Machine, sessions: &[&str]) -> String {
    let home = skiff.places.home.display();
    let session = |id: &&str| format!("{}    cwd: {home}/trees/{id}\n", session_of(id, "skiff"));
    readme_of(&sessions.iter().map(session).collect::<Vec<_>>())
}

/// Skiff and tern, a worker given [`QUEST`] only to read, and their
/// two ends. Tern holds skiff's README under a count of its own that
/// skiff's ledger never takes: its copy went there, and what skiff
/// wrote next landed in its place.
fn held_under_a_count_of_its_own() -> (Machine, Machine, Exchange, Exchange) {
    let skiff = Machine::new("skiff");
    let tern = Machine::new("tern");
    shared(&skiff, QUEST, &readme_under(&skiff, &["one"]));
    skiff.places.give("tern", QUEST).expect("given to read");
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    talked_out(&mut near, &mut far);
    fs::remove_file(tern.places.quests.join(QUEST).join("README.md")).expect("removed");
    talked_out(&mut near, &mut far);
    skiff.write("README.md", &readme_under(&skiff, &["one", "two"]));
    talked_out(&mut near, &mut far);
    let ours = skiff.places.ledgers().read(QUEST).expect("skiff's ledger");
    let theirs = tern.places.ledgers().read(QUEST).expect("tern's ledger");
    let (ours, theirs) = (ours.state_of(README), theirs.state_of(README));
    assert_eq!(theirs.hash, ours.hash, "tern holds skiff's README");
    assert!(
        !ours.version.holds(&theirs.version),
        "under a count of its own that skiff's ledger lacks: {theirs:?}"
    );
    let told = told_since(&mut near);
    assert!(told.is_empty(), "of which nobody is told: {told:?}");
    (skiff, tern, near, far)
}

/// Skiff and tern as [`held_under_a_count_of_its_own`] leaves them,
/// their two ends, and what skiff says to tern next, unheard yet:
/// the README skiff wrote a third time among it.
fn sent_a_third_copy() -> (Machine, Machine, Exchange, Exchange, Vec<Say>) {
    let (skiff, tern, mut near, mut far) = held_under_a_count_of_its_own();
    skiff.write("README.md", &readme_under(&skiff, &["one", "two", "three"]));
    let mut to_tern = says_at_a_look(&mut near);
    for _ in 0..20 {
        if to_tern.iter().any(sends_readme) {
            break;
        }
        let mut to_skiff = answers(&mut far, to_tern);
        if to_skiff.is_empty() {
            to_skiff = says_at_a_look(&mut far);
        }
        to_tern = answers(&mut near, to_skiff);
    }
    assert!(
        to_tern.iter().any(sends_readme),
        "skiff sends tern the README it wrote"
    );
    (skiff, tern, near, far, to_tern)
}

/// Skiff and tern, a worker given [`QUEST`] only to read, their two
/// ends, and the README skiff wrote last. Skiff wrote the README a
/// fourth time as the third copy crossed ([`sent_a_third_copy`]), so
/// tern's word that it holds the third comes once skiff holds the
/// fourth.
fn written_again_as_a_copy_crosses() -> (Machine, Machine, Exchange, Exchange, String) {
    let (skiff, tern, mut near, mut far, mut to_tern) = sent_a_third_copy();
    let last = readme_under(&skiff, &["one", "two", "three", "four"]);
    skiff.write("README.md", &last);
    to_tern.extend(says_at_a_look(&mut near));
    let to_skiff = answers(&mut far, to_tern);
    let to_tern = answers(&mut near, to_skiff);
    carry(to_tern, &mut near, &mut far);
    (skiff, tern, near, far, last)
}

// A hypha's owner was told that a worker given the hypha only to
// read «says it changed at least 1 of the files of its record
// there beside its own journal». The worker had written
// nothing. Its README was a copy home had sent it, held under a
// count of the worker's own that home's ledger never takes and home
// says each copy over. Home wrote the README again two seconds
// before that copy landed on the worker, so the worker's word that
// it held the copy, heard 29 ms after the landing, named a text
// home held no longer.
#[test]
fn a_readers_word_of_a_copy_sent_it_as_the_file_is_written_again_has_nobody_told() {
    let (_skiff, _tern, mut near, _far, _) = written_again_as_a_copy_crosses();
    let told = told_since(&mut near);
    assert!(
        told.is_empty(),
        "nobody is told that tern changed the copy skiff sent it: {told:?}"
    );
    assert!(
        !near.untaken.read_holds.contains_key(QUEST),
        "and no file is kept as one tern changed"
    );
}

// And the worker's README stood from then on as that first copy:
// home said what it wrote next over no count of the worker's, so
// the worker read the two as written apart and left them to home,
// which asks a reader for nothing.
#[test]
fn a_reader_behind_a_copy_sent_it_takes_what_is_written_next() {
    let (skiff, tern, mut near, mut far, last) = written_again_as_a_copy_crosses();
    talked_out(&mut near, &mut far);
    let skiffs = skiff.places.home.display().to_string();
    let terns = tern.places.home.display().to_string();
    assert_eq!(
        tern.read("README.md"),
        Some(last.replace(&skiffs, &terns)),
        "tern holds the README skiff wrote last, each place under its own home"
    );
}

/// What tern holds of the README once skiff and tern talk over a
/// link begun again, and whom skiff's end of it told of anything.
fn held_once_begun_again(skiff: &Machine, tern: &Machine) -> (Option<String>, Vec<String>) {
    let mut near = skiff.exchange(tern).for_worker();
    let mut far = tern.exchange(skiff);
    talked_out(&mut near, &mut far);
    (tern.read("README.md"), told_since(&mut near))
}

/// `text`, a README of skiff's, as tern holds it: each place under
/// tern's own home.
fn as_tern_holds(skiff: &Machine, tern: &Machine, text: &str) -> String {
    let skiffs = skiff.places.home.display().to_string();
    text.replace(&skiffs, &tern.places.home.display().to_string())
}

// A link holds the version it says its copies over, and no longer
// than it stands. A reader that held home's copy under a count of
// its own as its link ended read whatever home wrote meanwhile as
// written apart from its own, once a link began again, and stayed
// on its copy with nothing said: a cloud machine's README of the
// hypha that keeps every cell's standing rules was hours old.
#[test]
fn a_reader_behind_as_its_link_begins_again_takes_what_home_wrote_meanwhile() {
    let (skiff, tern, near, far) = held_under_a_count_of_its_own();
    drop((near, far));
    let last = readme_under(&skiff, &["one", "two", "three"]);
    skiff.write("README.md", &last);
    let (held, told) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote while no link stood"
    );
    assert!(
        told.is_empty(),
        "and nobody is told it changed one: {told:?}"
    );
}

// So did one whose link ended as a copy crossed: it holds a copy home
// sent it and never heard it took, behind the one home holds.
#[test]
fn a_reader_holding_a_copy_sent_it_unheard_takes_homes_as_its_link_begins_again() {
    let (skiff, tern, mut near, mut far, to_tern) = sent_a_third_copy();
    let last = readme_under(&skiff, &["one", "two", "three", "four"]);
    skiff.write("README.md", &last);
    says_at_a_look(&mut near);
    let unheard = answers(&mut far, to_tern);
    assert!(
        !unheard.is_empty(),
        "tern says what it took, to a link gone"
    );
    drop((near, far));
    let (held, told) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote as its third copy crossed"
    );
    assert!(
        told.is_empty(),
        "and nobody is told it changed one: {told:?}"
    );
}

// What a reader wrote itself is no copy of home's: it stands as its
// link begins again, whatever home wrote meanwhile, under every
// count of home's own that home holds. Under a count of home's that
// home holds no longer it gives way to home's, and is kept at home
// first (`a_readers_copy_is_kept_at_home_before_homes_is_said_over_it`).
#[test]
fn a_readers_own_writing_stands_as_its_link_begins_again() {
    let (skiff, tern, near, far) = held_under_a_count_of_its_own();
    drop((near, far));
    let held = tern.read("README.md").expect("tern holds a README");
    let own = format!("{held}a line of tern's own\n");
    tern.write("README.md", &own);
    skiff.write("README.md", &readme_under(&skiff, &["one", "two", "three"]));
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    talked_out(&mut near, &mut far);
    assert_eq!(
        tern.read("README.md"),
        Some(own),
        "tern holds the README it wrote, which skiff never sent it"
    );
}

/// How many changes of skiff's own `machine`'s ledger holds
/// [`QUEST`]'s README at.
fn skiffs_count(machine: &Machine) -> u64 {
    let ledger = machine.places.ledgers().read(QUEST).expect("its ledger");
    ledger.state_of(README).version.count_of("skiff")
}

/// Puts skiff's ledger back to its first count of [`QUEST`]'s
/// README, as a ledger written whole from an older state leaves it.
fn gone_back(skiff: &Machine) {
    let ledgers = skiff.places.ledgers();
    let mut held = ledgers.hold(QUEST).expect("skiff's ledger held");
    let entry = held.ledger.files.get(README).cloned();
    let entry = Entry {
        version: Version::default().changed_on("skiff"),
        seen: None,
        ..entry.expect("the README entered")
    };
    held.ledger.enter(README.to_owned(), entry);
    held.keep().expect("its count put back");
}

/// Skiff and tern, a worker given [`QUEST`] only to read, with no
/// link standing. Tern holds the README skiff wrote third, under a
/// count of its own; skiff's ledger then went back to its first
/// count of the file ([`gone_back`]).
fn behind_a_ledger_gone_back() -> (Machine, Machine) {
    let (skiff, tern, mut near, mut far) = held_under_a_count_of_its_own();
    skiff.write("README.md", &readme_under(&skiff, &["one", "two", "three"]));
    talked_out(&mut near, &mut far);
    drop((near, far));
    gone_back(&skiff);
    (skiff, tern)
}

/// Skiff and tern as [`behind_a_ledger_gone_back`] leaves them, and
/// the README skiff wrote a fourth time since: it stands under a
/// count of skiff's own below the one tern holds of the third.
fn under_a_count_gone_back() -> (Machine, Machine, String) {
    let (skiff, tern) = behind_a_ledger_gone_back();
    let last = readme_under(&skiff, &["one", "two", "three", "four"]);
    skiff.write("README.md", &last);
    says_at_a_look(&mut skiff.exchange(&tern).for_worker());
    assert_eq!(
        (skiffs_count(&skiff), skiffs_count(&tern)),
        (2, 3),
        "skiff counts its last write below the count tern holds of it"
    );
    (skiff, tern, last)
}

/// What tern's ledger holds of [`QUEST`]'s README, as tern says it.
fn terns_readme(tern: &Machine) -> State {
    let ledger = tern.places.ledgers().read(QUEST).expect("tern's ledger");
    ledger.state_of(README)
}

/// Has `near`, skiff's end of a link to tern, hear that tern holds
/// [`QUEST`]'s README as `theirs`, and nothing more: what skiff
/// answers.
fn hears_of_the_readme(near: &mut Exchange, theirs: State) -> Vec<Say> {
    let quest = QUEST.to_owned();
    let files = BTreeMap::from([(README.to_owned(), theirs)]);
    near.hear(Say::Holds { quest, files }).expect("skiff hears")
}

/// Whether `say` asks for [`QUEST`]'s README.
fn asks_readme(say: &Say) -> bool {
    matches!(say, Say::Want { file, .. } if file == README)
}

/// Each copy of [`QUEST`]'s README that skiff keeps as tern held
/// it, in mycelium's folder of what was.
fn kept_of_terns(skiff: &Machine) -> Vec<String> {
    let lots = skiff.places.state.join("before-share/deleted").join(QUEST);
    let Ok(lots) = fs::read_dir(lots) else {
        return Vec::new();
    };
    let kept = |lot: fs::DirEntry| lot.path().join("counted-past/tern").join(README);
    lots.filter_map(Result::ok)
        .filter_map(|lot| fs::read_to_string(kept(lot)).ok())
        .collect()
}

/// Skiff and tern talk over a link begun again until skiff counts
/// its README past the count tern named, and the link ends there:
/// what skiff said of it last is never heard.
fn ends_as_skiff_counts(skiff: &Machine, tern: &Machine) {
    let mut near = skiff.exchange(tern).for_worker();
    let mut far = tern.exchange(skiff);
    let mut to_tern = says_at_a_look(&mut near);
    let mut to_skiff = says_at_a_look(&mut far);
    for _ in 0..20 {
        if skiffs_count(skiff) == 4 {
            return;
        }
        let next = answers(&mut near, to_skiff);
        to_skiff = answers(&mut far, std::mem::replace(&mut to_tern, next));
    }
    panic!("skiff never counted its README past the count tern named");
}

/// Has `machine`'s ledger hold [`QUEST`]'s README as changed once on
/// osprey too, a machine of the person's that has no link here.
fn changed_on_osprey_too(machine: &Machine) {
    let ledgers = machine.places.ledgers();
    let mut held = ledgers.hold(QUEST).expect("its ledger held");
    let entry = held.ledger.files.get(README).cloned();
    let entry = entry.expect("the README entered");
    let version = entry.version.changed_on("osprey");
    held.ledger
        .enter(README.to_owned(), Entry { version, ..entry });
    held.keep().expect("osprey's change kept");
}

/// What skiff's log says of a file counted past the count a reader
/// named, past the file, the hypha, the worker and the counts.
const SAID_PAST: &str = "this machine lost count of it, so its copy is counted past what the \
                         worker said and is said to the worker again, and the copy the \
                         worker holds gives way to it there, kept ";

/// How that line goes on of a copy kept first, before where it is.
const SAID_KEPT: &str = "gives way to it there, kept here first at ";

/// How that line ends of a copy that names no change of the
/// reader's own.
const SAID_NOWHERE: &str = "gives way to it there, kept nowhere: it names no change of the \
                            worker's own";

/// What skiff's log says of a reader's copy that couldn't be kept.
const SAID_UNKEPT: &str = "couldn't be kept here before this machine's copy is said over it, \
                           so nothing is counted and nothing said of it on this link";

// Home's ledger of the hypha that keeps every cell's standing rules
// went back: an older build wrote it whole from a state hours old.
// Each cloud machine given the hypha only to read holds the README
// under a count of home's that home holds no longer, so its copy
// reads as the newer however often home writes the file: home's
// never crosses, and the hypha's sessions are told the machine
// changed a file it never wrote.
#[test]
fn a_reader_under_a_count_of_homes_gone_back_takes_homes_copy() {
    let (skiff, tern, last) = under_a_count_gone_back();
    let (held, told) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote last"
    );
    assert!(
        told.is_empty(),
        "and nobody is told it changed one: {told:?}"
    );
}

// Only home counts its own changes, and a reader writes none of the
// record: the count it names is one home gave an earlier copy. Home
// counts its copy past it, so no version of home's is said of two
// texts, and its log says which file gave way on the reader.
#[test]
fn a_count_of_homes_gone_back_is_counted_past_the_one_a_reader_names() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let before = crate::lines::said().len();
    held_once_begun_again(&skiff, &tern);
    assert_eq!(
        skiffs_count(&skiff),
        4,
        "skiff counts its README one past the count tern held of it"
    );
    let said = said_since(before, SAID_PAST);
    assert_eq!(said.len(), 1, "and its log says so once: {said:?}");
}

// A link that ends between home's word and the reader's taking
// leaves the reader on its copy, under a count home has passed and
// a count of its own: written apart, as home reads it then.
#[test]
fn a_reader_whose_link_ends_before_it_takes_homes_copy_takes_it_on_the_next() {
    let (skiff, tern, last) = under_a_count_gone_back();
    ends_as_skiff_counts(&skiff, &tern);
    let (held, told) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote last"
    );
    assert!(
        told.is_empty(),
        "and nobody is told it changed one: {told:?}"
    );
}

// A reader's version that names a change of its own may hold what
// the reader wrote on a copy home sent it, which nothing at home
// tells from a copy it only took. Home asks for it and keeps it
// before its own is said over it: what stood on the reader is read
// back whole at home, and the log says where.
#[test]
fn a_readers_copy_is_kept_at_home_before_homes_is_said_over_it() {
    let (skiff, tern, last) = under_a_count_gone_back();
    let held = tern.read("README.md").expect("tern holds a README");
    let own = format!("{held}a line of tern's own\n");
    tern.write("README.md", &own);
    let before = crate::lines::said().len();
    let (held, _) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote last"
    );
    let terns = tern.places.home.display().to_string();
    let own = own.replace(&terns, &skiff.places.home.display().to_string());
    assert_eq!(
        kept_of_terns(&skiff),
        [own],
        "and skiff keeps the one tern held, whole, as it would land on skiff"
    );
    let said = said_since(before, SAID_KEPT);
    let kept = "counted-past/tern/record/README.md";
    assert!(
        matches!(&said[..], [line] if line.ends_with(kept)),
        "which its log says once, with where it is kept: {said:?}"
    );
}

// Nothing is counted and nothing said over the reader's copy until
// it is kept: home's answer is the ask alone, and a link that ends
// before the copy comes leaves both ends as they were.
#[test]
fn a_readers_copy_asked_for_and_never_sent_leaves_both_ends_as_they_were() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let held = tern.read("README.md");
    let mut near = skiff.exchange(&tern).for_worker();
    let asked = hears_of_the_readme(&mut near, terns_readme(&tern));
    assert!(
        asked.iter().any(asks_readme),
        "skiff asks tern for its copy"
    );
    assert!(
        !asked.iter().any(|say| matches!(say, Say::Holds { .. })),
        "and says nothing over it"
    );
    drop(near);
    assert_eq!(skiffs_count(&skiff), 2, "skiff's count of it stands");
    assert_eq!(tern.read("README.md"), held, "and tern's README with it");
    assert!(kept_of_terns(&skiff).is_empty(), "with no copy kept");
}

// Where the copy can't be kept, nothing is counted and nothing is
// said over it on that link, which the log says once.
#[test]
fn a_readers_copy_that_cant_be_kept_leaves_both_ends_as_they_were() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let state = &skiff.places.state;
    fs::create_dir_all(state).expect("skiff's own folder made");
    fs::write(state.join("before-share"), "").expect("a file where the kept folder goes");
    let held = tern.read("README.md");
    let before = crate::lines::said().len();
    let (after, _) = held_once_begun_again(&skiff, &tern);
    assert_eq!(skiffs_count(&skiff), 2, "skiff's count of it stands");
    assert_eq!(after, held, "and tern holds the README it held");
    let said = said_since(before, SAID_UNKEPT);
    assert_eq!(said.len(), 1, "which skiff's log says once: {said:?}");
}

// A reader whose version names no change of its own holds a copy
// home sent it and nothing more: home counts past it at once, asks
// for nothing and keeps nothing.
#[test]
fn a_reader_naming_no_change_of_its_own_is_asked_for_nothing() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let theirs = State {
        version: Version::default().changed_past("skiff", 2),
        ..terns_readme(&tern)
    };
    assert_eq!(theirs.version.count_of("skiff"), 3, "the count tern holds");
    let before = crate::lines::said().len();
    let mut near = skiff.exchange(&tern).for_worker();
    let answered = hears_of_the_readme(&mut near, theirs);
    assert!(
        !answered.iter().any(asks_readme),
        "skiff asks tern for nothing"
    );
    assert_eq!(
        skiffs_count(&skiff),
        4,
        "and counts its README past the count tern named"
    );
    assert!(kept_of_terns(&skiff).is_empty(), "keeping no copy");
    let said = said_since(before, SAID_NOWHERE);
    assert_eq!(said.len(), 1, "which its log says once: {said:?}");
}

// A count of another of the person's machines that home holds too
// is no change home lacks: such a reader is brought up all the same.
#[test]
fn a_reader_naming_a_third_machines_count_that_home_holds_takes_homes_copy() {
    let (skiff, tern, last) = under_a_count_gone_back();
    changed_on_osprey_too(&skiff);
    changed_on_osprey_too(&tern);
    let (held, told) = held_once_begun_again(&skiff, &tern);
    assert_eq!(
        held,
        Some(as_tern_holds(&skiff, &tern, &last)),
        "tern holds the README skiff wrote last"
    );
    assert!(
        told.is_empty(),
        "and nobody is told it changed one: {told:?}"
    );
}

// The same bytes under a higher count of home's are home's own copy,
// held alike: nothing is counted and nothing crosses.
#[test]
fn a_reader_holding_homes_very_copy_under_a_count_gone_back_has_nothing_counted() {
    let (skiff, tern) = behind_a_ledger_gone_back();
    let before = crate::lines::said().len();
    let mut near = skiff.exchange(&tern).for_worker();
    hears_of_the_readme(&mut near, terns_readme(&tern));
    assert_eq!(skiffs_count(&skiff), 1, "skiff's count of it stands");
    let said = said_since(before, SAID_PAST);
    assert!(said.is_empty(), "and its log says nothing of it: {said:?}");
}

// A worker given the hypha to write counts its own changes and may
// hold what home never wrote: its copy is asked for as any is, and
// home's count stands.
#[test]
fn a_writer_naming_a_count_of_homes_gone_back_has_nothing_counted() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let gifts = &skiff.places;
    gifts.give_to_write("tern", QUEST).expect("given to write");
    let before = crate::lines::said().len();
    let mut near = skiff.exchange(&tern).for_worker();
    hears_of_the_readme(&mut near, terns_readme(&tern));
    assert_eq!(skiffs_count(&skiff), 2, "skiff's count of it stands");
    let said = said_since(before, SAID_PAST);
    assert!(said.is_empty(), "and its log says nothing of it: {said:?}");
}

// A worker names what it likes. A count past half the counts there
// are is counted past by nothing: counted to the top, home's next
// change of the file would have no count to take.
#[test]
fn a_count_of_homes_past_half_the_counts_there_are_is_counted_past_by_nothing() {
    let (skiff, tern, _) = under_a_count_gone_back();
    let theirs = terns_readme(&tern);
    let theirs = State {
        version: theirs.version.changed_past("skiff", u64::MAX / 2),
        ..theirs
    };
    let mut near = skiff.exchange(&tern).for_worker();
    hears_of_the_readme(&mut near, theirs);
    assert_eq!(skiffs_count(&skiff), 2, "skiff's count of it stands");
}

// A count of another of the person's machines above the one home
// holds is a change home lacks, more than a count it lost: nothing
// is counted, and the reader's copy stands.
#[test]
fn a_reader_naming_a_third_machines_count_above_homes_has_nothing_counted() {
    let (skiff, tern, _) = under_a_count_gone_back();
    changed_on_osprey_too(&tern);
    let before = tern.read("README.md");
    let (held, _) = held_once_begun_again(&skiff, &tern);
    assert_eq!(skiffs_count(&skiff), 2, "skiff's count of it stands");
    assert_eq!(held, before, "and tern holds the README it held");
}
