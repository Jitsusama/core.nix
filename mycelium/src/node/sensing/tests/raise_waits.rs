//! A cell whose fence rises while senses it newly says wait for room
//! is held to the fence it rose to, each a case of `super`.
//!
//! Until there is room a cell holds only what it both sensed and
//! senses. Held so at the fence it was judged at the gathering
//! before, a cell judged stricter since would be asked of its maker
//! at the fence it left, and told what its maker answers there, for
//! as long as its senses wait: what that machine keeps to looser
//! cells. So each case here has an unfenced cell's sense taken, the
//! machine's room spent by its line, and the cell judged strictly
//! fenced as it says one sense more.

use super::*;

/// A change of tern, open to every cell under [`open`]'s table.
const TWELVE: &str = "changes/git.example/jsama/tern/12";

/// Another, which the cell comes to say while there is no room.
const THIRTEEN: &str = "changes/git.example/jsama/tern/13";

/// A node whose machine's cells may say one line a second, so a
/// sense said within a second of another waits for room.
fn crowded() -> Sensing {
    let pace = Pace {
        all: 1,
        within: 1_000,
        ..Pace::default()
    };
    Sensing::paced(None, pace)
}

/// Keeps on `sensing`, as gathered at `now`, the cell AAAAAA held as
/// `fence` and saying a sense of each of `said`: the lines it says.
fn kept(sensing: &Sensing, said: &[&str], fence: Kind, now: i64) -> Vec<String> {
    let cell = taken("AAAAAA", said, fence);
    sensing.keep(BTreeMap::from([("aaaaaa".to_owned(), cell)]), now)
}

/// Has `sensing` hold AAAAAA as an unfenced cell that senses
/// [`TWELVE`], and then as a strictly fenced one that says
/// [`THIRTEEN`] too, with no room for that sense to be taken.
fn risen_while_it_waits(sensing: &Sensing) {
    assert_eq!(
        kept(sensing, &[TWELVE], Kind::None, 1),
        [format!("mycelium: AAAAAA senses {TWELVE} (sense@0)")],
        "its one sense is taken, and said in the machine's one line"
    );
    assert_eq!(
        kept(sensing, &[TWELVE, THIRTEEN], Kind::Strict, 500),
        [machine_waits("1 sense of 1 cell")],
        "the sense it says since waits for room, its cell judged strictly fenced by then"
    );
}

#[test]
fn a_cell_whose_fence_rises_while_its_raise_waits_is_asked_of_at_the_fence_it_rose_to() {
    let sensing = crowded();
    risen_while_it_waits(&sensing);
    let asked = sensing.asked_of_maker().remove("changes");
    let asked = asked.expect("its maker is asked of changes");
    assert_eq!(
        asked.fences,
        BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]),
        "the change it senses still is asked of its maker at the fence the cell is held \
         to as it waits, and never at the looser one it left"
    );
}

#[test]
fn a_cell_whose_fence_rises_while_its_raise_waits_is_told_no_line_asked_for_the_fence_it_left() {
    let sensing = crowded();
    let unfenced = BTreeMap::from([(TWELVE.to_owned(), Kind::None)]);
    let says = |draft: &str, now: i64| {
        let line = json!({"unit": TWELVE, "fields": {"draft": draft}});
        let found = sensing
            .tray
            .told_by_maker("changes", &[line], now, &unfenced);
        found.map(|found| found.moved)
    };
    let drafts = || -> Vec<Value> {
        let records = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        assert_eq!(
            records.len(),
            1,
            "the cell reads its one sense: {records:?}"
        );
        let told = records[0]["told"].as_array().expect("what it is told");
        told.iter()
            .map(|told| told["fields"]["draft"].clone())
            .collect()
    };
    risen_while_it_waits(&sensing);
    assert_eq!(
        says("yes", 600),
        Ok(1),
        "its maker's answer to the ask made for an unfenced cell is taken"
    );
    assert_eq!(
        drafts(),
        [json!(null); 0],
        "and the cell, strictly fenced as it waits, is told nothing of what its maker \
         answered for an unfenced one"
    );
}
