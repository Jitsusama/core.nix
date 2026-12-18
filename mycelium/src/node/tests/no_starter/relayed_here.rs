//! The starter a carry's line keeps of a lane whose start another
//! machine relayed here.
//!
//! A cell that sprouts a lane on the machine beside its own is
//! counted where it asked, so the book of the machine the lane runs
//! on names no starter of it and keeps the cell only as asking the
//! start it took. A carry's line read the book's starters alone, so
//! such a lane left with no starter and nowhere it landed knew whose
//! it was. These hold the node to keeping, on the line of a carry
//! from that hold, the cell its book keeps as asking a start relayed
//! over a link a key proved, and nobody of one no key proved or of a
//! hold two sessions claim.

use super::super::super::worker::tests::presence;
use super::super::carries_itself::{listed, skiff_worker_machine};
use super::super::*;

/// The hold the lane's session runs in on skiff.
const HELD: &str = "5e551011";

/// Has skiff's book keep, alone, the start of [`HELD`] as one tern
/// relayed for the cell `OAR001`, whose session there asked it, over
/// a link a key proved where `proven`.
fn relayed_by_tern(skiff: &mut Shared<Memory>, dir: &Path, proven: bool) {
    let asked = json!({"by": {"cell": "OAR001"}, "at": 1, "words": "0a".repeat(32),
                       "asker": "s-oar"});
    let relayed = json!({"at": 1, "by": {"Agent": "fence"}, "started_by": null,
                         "machine": "skiff", "held": HELD, "relayed_from": "tern",
                         "relay_proven": proven, "asked": asked});
    let book = dir.join("starts.jsonl");
    fs::write(&book, format!("{relayed}\n")).expect("its book is written");
    skiff.starts = Arc::new(starts::Starts::at(book));
}

/// The starter the line of a carry of the lane's session from skiff
/// to tern keeps, as skiff's node judges that carry now: null where
/// it keeps none.
async fn starter_kept(skiff: &Shared<Memory>) -> Value {
    let lane = Session {
        held: Some(HELD.to_owned()),
        ..listed(skiff, "01b2")
    };
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "to spread load"});
    let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
    let judged = skiff.carry_judged_from_here(&lane, "7WRKR1", &said, by, json!({}));
    let kept = judged.await.expect("the carry is judged").2;
    kept.get("starter").cloned().unwrap_or(Value::Null)
}

// A cell sprouted a lane on the machine beside its own, that machine
// was emptied and the lane's session carried on: the carry's line
// kept no starter, since the book there names none of a start it
// only took, so the machine the lane landed on booked it as nobody's
// and its starter could end it nowhere. The line keeps the cell the
// book keeps as asking the start, where a link's key proved the
// relay, and the arrival says it as it says any starter.
#[tokio::test]
async fn a_carrys_line_keeps_the_cell_that_asked_a_start_relayed_here_over_a_proved_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    skiff.read_sessions();

    relayed_by_tern(&mut skiff, dir.path(), false);
    assert_eq!(
        starter_kept(&skiff).await,
        Value::Null,
        "a relay no key proved names nobody, whatever its line says asked it"
    );

    relayed_by_tern(&mut skiff, dir.path(), true);
    assert_eq!(
        starter_kept(&skiff).await,
        json!("OAR001"),
        "the cell tern's node said asked the start it relayed"
    );

    // Two sessions come to claim the hold, so the book can't say
    // which of them that cell started, and the line names nobody.
    for twin in ["s-twin-1", "s-twin-2"] {
        let mut claims = presence(twin, &twin.to_ascii_uppercase());
        claims["wake"] = json!(dir.path().join("held").join(format!("{HELD}.wake")));
        store.start_here(twin, claims, true);
    }
    skiff.read_sessions();
    assert_eq!(
        starter_kept(&skiff).await,
        Value::Null,
        "a hold two sessions claim leaves with no starter kept"
    );
}
