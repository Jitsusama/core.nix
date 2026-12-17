//! How soon a ledger held back unwritten is written, and how long
//! after a write of it failed it is tried again.

use super::*;

const QUEST: &str = "QEST-20261217-SOONER";

/// The ledgers under `dir`, with `QUEST`'s written and one change of
/// it kept soon after.
fn one_kept_soon(dir: &Path) -> Ledgers {
    let ledgers = Ledgers::in_state(dir);
    let first = ledgers.hold(QUEST).expect("held");
    first.keep().expect("kept, so its file is there");
    drop(first);
    kept_soon(&ledgers, QUEST, "one");
    ledgers
}

// A share's wait is a process of its own and reads the ledger's file,
// so it learns what a worker holds only as long after its node did as
// that word stays unwritten.
#[test]
fn a_change_kept_soon_is_written_by_a_look_inside_a_second() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = one_kept_soon(dir.path());
    let until = Instant::now() + Duration::from_secs(1);
    while on_disk(dir.path(), QUEST).scratch.is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
        ledgers.write_due();
    }
    assert_eq!(
        on_disk(dir.path(), QUEST).scratch.len(),
        1,
        "a second of looks left what was kept soon unwritten, so a wait in another \
         process learns what a worker holds that long after its node did"
    );
}

// A disk that takes no write is asked, and its failure said, once a
// try: tried as often as a change is written, a full disk would be
// asked four times a second for each ledger held back.
#[test]
fn a_write_that_failed_is_not_tried_again_as_soon_as_a_change_kept_anew_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wait = Duration::from_secs(1);
    unwritten_for_here(wait);
    let ledgers = one_kept_soon(dir.path());
    // Nothing can be written where the write is staged.
    let path = dir.path().join("shared").join(format!("{QUEST}.json"));
    fs::create_dir(path.with_extension("json.mycelium.tmp")).expect("a folder in its way");
    let tries = || {
        let said = crate::lines::said();
        let tried = said
            .iter()
            .filter(|line| line.contains("isn't written yet"));
        tried.count()
    };
    // The change stays unwritten this long before a hold tries it.
    std::thread::sleep(wait + wait / 10);
    drop(ledgers.hold_to_look(QUEST).expect("held"));
    assert_eq!(
        tries(),
        1,
        "the control: the write was tried once it was due, and failed"
    );
    // Past when a change kept anew is written, short of when a
    // write that failed is tried again.
    std::thread::sleep(wait + wait / 2);
    drop(ledgers.hold_to_look(QUEST).expect("held again"));
    assert_eq!(
        tries(),
        1,
        "a write that failed was tried again as soon as a change kept anew would be written"
    );
}
