//! A worker's word that it holds a copy this end sent it, come as
//! this end wrote the file again: the copy is this end's own earlier
//! one, whatever count of the worker's own it is held under, where
//! this end said its copy over that count.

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
// link begins again, whatever home wrote meanwhile.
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
