//! A ledger's journey that no reader asked for, through each write
//! of the ledger's text: a keep that writes the whole and one that
//! adds a line, a bound, a machine let go, a person's stop and a
//! rename each leave the journey's bytes on the disk as another
//! process wrote them, and a ledger looked at a hundred times still
//! says it; and that a ledger read holds none of the journey's
//! text, which is read from the file once, when it is asked for or
//! written. Each case tells by the text of a file, by what a
//! ledger says of itself, or by a count of the reads of a journey
//! from a file.

use serde_json::{Value, json};

use super::*;
use crate::stand_in::ledgers::kept_by_another;

/// The id the hypha is renamed to.
const RENAMED: &str = "QEST-20261216-SINCE2";

/// A journey, in words no path and no other part of a ledger holds.
const JOURNEY: &str = "# Journey\n\n- **2026-12-16**: a sextant was read.\n";

/// Lays `whole` under `dir` as the quest's ledger, as another
/// process wrote it: this process has read none of it.
fn laid(dir: &Path, whole: &Value) -> Ledgers {
    fs::create_dir_all(dir.join("shared")).expect("its folder made");
    let text = serde_json::to_vec(whole).expect("as JSON");
    fs::write(whole_at(dir), text).expect("the whole laid");
    Ledgers::in_state(dir)
}

/// The quest's ledger under `dir`, laid holding [`JOURNEY`] and no
/// file.
fn laid_with_a_journey(dir: &Path) -> Ledgers {
    laid(dir, &json!({"files": {}, "journey": JOURNEY}))
}

/// A file of the quest's scratch, which a case has a machine hold
/// and this one hold no longer.
const GONE: &str = "scratch/gone.md";

/// The journey `ledger` says, as its text would.
fn said_by(ledger: &Ledger) -> Option<String> {
    let whole = serde_json::to_value(ledger).expect("as JSON");
    whole.get("journey")?.as_str().map(str::to_owned)
}

/// The journey the ledger's text in `file` says.
fn journey_in(file: &Path) -> Option<String> {
    let text = fs::read(file).expect("the file read");
    let whole: Value = serde_json::from_slice(&text).expect("as JSON");
    whole.get("journey")?.as_str().map(str::to_owned)
}

/// Keeps the quest's ledger with `folder` of its scratch shared,
/// which a line can't hold: the whole is written.
fn kept_whole(ledgers: &Ledgers, folder: &str) {
    kept(ledgers, |ledger| {
        ledger.scratch.insert(folder.to_owned());
    });
}

#[test]
fn a_whole_written_over_a_journey_never_asked_for_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    for folder in ["handover", "notes"] {
        kept_whole(&ledgers, folder);
        assert_eq!(
            journey_in(&whole_at(dir.path())).as_deref(),
            Some(JOURNEY),
            "the whole written with {folder} holds the journey it was laid with"
        );
    }
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains("handover") && whole.contains("notes"),
        "and each keep wrote the whole: {whole}"
    );
}

#[test]
fn a_line_added_beside_a_journey_never_asked_for_leaves_the_whole_as_it_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    kept_whole(&ledgers, "handover");
    let whole = fs::read(whole_at(dir.path())).expect("the whole read");
    kept_notes(&ledgers, "one");
    assert_eq!(
        fs::read(whole_at(dir.path())).expect("the whole read"),
        whole,
        "a keep of one file's change writes no whole, so the journey stands in it"
    );
    let kept = on_disk(dir.path(), QUEST);
    assert_eq!(
        kept.files.get(NOTES),
        Some(&holding("one")),
        "and the change is on the disk all the same"
    );
}

#[test]
fn a_bound_kept_over_a_journey_never_asked_for_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    kept(&ledgers, |ledger| {
        let gone = holding("gone");
        let tern = ledger.theirs.entry("tern".to_owned()).or_default();
        tern.insert(GONE.to_owned(), gone.state());
        ledger.files.insert(GONE.to_owned(), gone);
        ledger.scratch.insert("handover".to_owned());
    });
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.remove(GONE);
    assert!(
        held.ledger.bound_theirs(),
        "a file this machine holds no longer drops from what tern holds"
    );
    held.keep().expect("kept");
    drop(held);
    let kept = on_disk(dir.path(), QUEST);
    assert_eq!(
        kept.theirs.get("tern").map_or(0, Stretches::len),
        0,
        "the ledger is kept bound"
    );
    assert_eq!(
        said_by(&kept).as_deref(),
        Some(JOURNEY),
        "and read from the disk it says the journey it was laid with"
    );
    assert_eq!(
        journey_in(&whole_at(dir.path())).as_deref(),
        Some(JOURNEY),
        "which its whole holds"
    );
}

#[test]
fn a_change_held_back_and_written_later_holds_a_journey_never_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    unwritten_for_here(Duration::from_secs(3600));
    kept_soon(&ledgers, QUEST, "handover");
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(!whole.contains("handover"), "it is held back: {whole}");
    ledgers.write_unwritten();
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(whole.contains("handover"), "it is written later: {whole}");
    assert_eq!(
        journey_in(&whole_at(dir.path())).as_deref(),
        Some(JOURNEY),
        "with the journey the ledger was laid with"
    );
}

#[test]
fn a_whole_written_after_another_process_wrote_one_holds_the_journey_that_one_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    drop(ledgers.look(QUEST).expect("looked"));
    kept_by_another(dir.path(), QUEST, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    kept_whole(&ledgers, "notes");
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains("handover") && whole.contains("notes"),
        "the whole holds what each process kept: {whole}"
    );
    assert_eq!(
        journey_in(&whole_at(dir.path())).as_deref(),
        Some(JOURNEY),
        "and the journey neither asked for"
    );
}

#[test]
fn a_machine_let_go_over_a_journey_never_asked_for_leaves_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let whole = json!({"files": {}, "journey": JOURNEY, "ends_for": "tern"});
    let ledgers = laid(dir.path(), &whole);
    let let_go = ledgers.let_go(&BTreeSet::from(["tern".to_owned()]));
    let let_go = let_go.expect("let go");
    assert_eq!(let_go.quests, [QUEST], "the ledger named the machine");
    assert_eq!(
        journey_in(&whole_at(dir.path())).as_deref(),
        Some(JOURNEY),
        "and kept without it holds the journey it was laid with"
    );
    let read = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(!read.contains("tern"), "the machine let go of: {read}");
}

#[test]
fn a_stops_mark_holds_a_journey_never_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    drop(ledgers.look(QUEST).expect("looked"));
    ledgers.stop(QUEST).expect("stopped");
    assert_eq!(
        journey_in(&ledgers.unshared_mark(QUEST)).as_deref(),
        Some(JOURNEY),
        "the mark of a person's stop holds the ledger's journey"
    );
    let mark = ledgers.kept_by_stop(QUEST).expect("the mark read");
    assert_eq!(
        said_by(&mark.expect("a ledger in it")).as_deref(),
        Some(JOURNEY),
        "and the ledger read from the mark says it"
    );
}

#[test]
fn a_ledger_set_by_and_laid_under_another_id_holds_a_journey_never_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let held = ledgers.hold(QUEST).expect("held");
    ledgers.set_by(&held, RENAMED).expect("set by");
    drop(held);
    let set_by = ledgers.lies(RENAMED).with_extension("moving");
    assert_eq!(
        journey_in(&set_by).as_deref(),
        Some(JOURNEY),
        "the ledger set by holds the journey"
    );
    let held = ledgers.hold(RENAMED).expect("held under the id renamed to");
    held.lay_set_by().expect("laid");
    assert_eq!(
        journey_in(&ledgers.lies(RENAMED)).as_deref(),
        Some(JOURNEY),
        "and so does the ledger laid under the id the hypha was renamed to"
    );
}

#[test]
fn a_ledger_looked_at_a_hundred_times_says_its_journey_and_writes_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let whole = fs::read(whole_at(dir.path())).expect("the whole read");
    for _ in 0..100 {
        drop(ledgers.look(QUEST).expect("looked"));
    }
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        said_by(&read).as_deref(),
        Some(JOURNEY),
        "asked after a hundred looks that never asked, the ledger says its journey"
    );
    assert_eq!(
        fs::read(whole_at(dir.path())).expect("the whole read"),
        whole,
        "and no look wrote its file"
    );
}

/// Words of [`JOURNEY`] that no other part of a ledger says.
const WORDS: &str = "a sextant was read";

#[test]
fn a_ledger_read_holds_none_of_its_journeys_text() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let looked = format!("{:?}", ledgers.look(QUEST).expect("looked"));
    assert!(
        looked.contains("journey") && !looked.contains(WORDS),
        "a ledger looked at holds its journey as left in its file, and none of its text"
    );
    let held = ledgers.hold(QUEST).expect("held");
    assert!(
        !format!("{:?}", held.ledger).contains(WORDS),
        "and so does one held"
    );
}

#[test]
fn a_keep_that_sets_a_journey_keeps_none_of_its_text_as_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        ledger.journey = Some(JOURNEY.to_owned()).into();
    });
    assert_eq!(
        journey_in(&whole_at(dir.path())).as_deref(),
        Some(JOURNEY),
        "the journey a holder set is written"
    );
    let looked = ledgers.look(QUEST).expect("looked");
    assert!(
        !format!("{looked:?}").contains(WORDS),
        "and the ledger kept as read holds none of its text from then"
    );
    assert_eq!(
        said_by(&looked).as_deref(),
        Some(JOURNEY),
        "which it says all the same once asked"
    );
}

#[test]
fn a_journey_left_is_read_from_the_file_once_and_only_when_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let before = journey::read_here();
    for _ in 0..100 {
        drop(ledgers.look(QUEST).expect("looked"));
    }
    drop(ledgers.hold(QUEST).expect("held"));
    assert_eq!(
        journey::read_here(),
        before,
        "a hundred looks and a hold that ask for no journey read none"
    );
    let looked = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        looked.journey.read().expect("its journey read"),
        Some(JOURNEY),
        "the first to ask is answered the journey the file holds"
    );
    assert_eq!(journey::read_here(), before + 1, "by one read of the file");
    let again = ledgers.look(QUEST).expect("looked again");
    assert_eq!(
        again.journey.read().expect("its journey read"),
        Some(JOURNEY),
        "a look after it is answered the same"
    );
    assert_eq!(
        journey::read_here(),
        before + 1,
        "from what the first ask read"
    );
}

#[test]
fn a_whole_written_reads_a_journey_left_once_and_a_line_reads_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let before = journey::read_here();
    kept_whole(&ledgers, "handover");
    assert_eq!(
        journey::read_here(),
        before + 1,
        "a whole written reads the journey left in the file it writes over, once"
    );
    kept_notes(&ledgers, "one");
    assert_eq!(
        journey::read_here(),
        before + 1,
        "and a keep of one file's change, which writes a line, reads none"
    );
}

#[test]
fn a_whole_is_not_written_where_the_journey_left_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = laid_with_a_journey(dir.path());
    let mut held = ledgers.hold(QUEST).expect("held");
    fs::remove_file(whole_at(dir.path())).expect("the whole taken away by a hand");
    held.ledger.scratch.insert("handover".to_owned());
    assert!(
        held.keep().is_err(),
        "a keep whose ledger's journey went with its file fails"
    );
    assert!(
        !whole_at(dir.path()).exists(),
        "and writes no ledger without the journey it had"
    );
}
