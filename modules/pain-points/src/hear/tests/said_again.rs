//! How the hour counts the pains he had to say again.

use super::standing::pain;
use super::*;

pub(super) const WRONG: &str = "the record page looks wrong on the wide screen";
pub(super) const WRONG_AGAIN: &str = "record page looks wrong on the wide screen btw";
const KEEP_SAYING: &str = "why do we keep running into this. i keep saying we need cloud \
    machines able to build";

/// A pain said `ago` before the hour and sent to `to`.
pub(super) fn said(entry: &str, words: &str, ago: i64, to: &str) -> Heard {
    let mut heard = pain(entry, words, 1);
    heard.at = AT - ago;
    heard.to = Some(to.into());
    heard
}

/// One said `ago` before the hour, sent to `fix001`, that a landing was
/// seen to close `closed_ago` before the hour.
pub(super) fn closed(entry: &str, words: &str, ago: i64, closed_ago: i64) -> Heard {
    let mut heard = said(entry, words, ago, "fix001");
    heard.closed_by = Some("255494bb414c".into());
    heard.closed_at = Some(AT - closed_ago);
    heard
}

/// The pains of `kept` he had to say again in the week to [`AT`], the
/// run withholding none.
fn again_in(kept: &[Heard]) -> again::Again {
    again::again(kept, AT, &|_| true)
}

fn cells(counted: &[(&str, usize)]) -> BTreeMap<String, usize> {
    counted
        .iter()
        .map(|&(cell, n)| (cell.to_owned(), n))
        .collect()
}

#[test]
fn a_pain_saying_the_same_as_one_told_closed_before_it_is_said_again() {
    let kept = [
        closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS),
        said("b", WRONG_AGAIN, HOUR_MS, "abc123"),
    ];
    let again = again_in(&kept);
    assert_eq!(
        (again.day, again.week),
        (1, 1),
        "a thing told closed two days ago that he said again within the hour wasn't \
         counted once in the day and the week: {again:?}"
    );
    assert_eq!(
        again.latest.as_deref(),
        Some(WRONG_AGAIN),
        "the latest said again wasn't given in his words"
    );
    assert_eq!(
        again.of,
        cells(&[("FIX001", 1)]),
        "the cell whose closing didn't hold wasn't the one named, in capitals"
    );
}

#[test]
fn only_a_pain_closed_before_he_said_it_again_makes_it_said_again() {
    let later = || said("b", WRONG_AGAIN, HOUR_MS, "abc123");
    let open = said("a", WRONG, 3 * DAY_MS, "fix001");
    assert_eq!(
        again_in(&[open, later()]).week,
        0,
        "a pain alike to one still open is a hit, not a closing that didn't hold"
    );
    let closed_since = closed("a", WRONG, 3 * DAY_MS, HOUR_MS / 2);
    assert_eq!(
        again_in(&[closed_since, later()]).week,
        0,
        "a pain closed after he said it again was read as closed before"
    );
    let mut by_word = said("a", WRONG, 3 * DAY_MS, "fix001");
    by_word.fixed = Some("the page was redrawn".into());
    assert_eq!(
        again_in(&[by_word, later()]).week,
        1,
        "one its owner said was mended, seen closed by no run, counts from when it was said"
    );
}

// An owner's word that a pain was none, or the keeper's that set it
// aside, is no fix: a thing said again after it is no closing that
// didn't hold, and the cell that said none isn't named for one. And it
// is the one way to take back a pain counted wrongly: one said none
// itself counts in none, for the day and the week (round 000574).
#[test]
fn a_pain_said_to_be_none_closes_no_fix_and_is_itself_not_said_again() {
    let later = || said("b", WRONG_AGAIN, HOUR_MS, "abc123");
    let mut said_none = said("a", WRONG, 3 * DAY_MS, "fix001");
    said_none.none = Some("he was describing the page".into());
    said_none.closed_at = Some(AT - 2 * DAY_MS);
    assert_eq!(
        again_in(&[said_none, later()]),
        again::Again::default(),
        "a pain its owner said was none was read as a fix that didn't hold"
    );
    let mut misheard = later();
    misheard.none = Some("no pain, he was quoting a log".into());
    misheard.closed_at = Some(AT - HOUR_MS / 2);
    let mut marked = said("c", KEEP_SAYING, HOUR_MS, "abc123");
    marked.none = Some("said of the linter".into());
    marked.closed_at = Some(AT - HOUR_MS / 2);
    let earlier = closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS);
    assert_eq!(
        again_in(&[earlier, misheard, marked]),
        again::Again::default(),
        "a pain its owner said was none still counted as said again, by a closing or by \
         its own words"
    );
}

// The mark of a cell kept apart lags: a pain said while the node didn't
// name its session carries none, nor does a void one sent to such a
// cell. The run knows which it withholds from the keeper's ledger, and
// what it withholds is neither counted nor quoted, nor is its cell
// named for a closing (round 000574, F6, F19, F31).
#[test]
fn a_pain_the_run_withholds_from_the_keeper_counts_in_none_and_names_no_cell() {
    let told = |h: &Heard| h.to.as_deref() != Some("sec001");
    let kept = [
        closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS),
        said("b", KEEP_SAYING, HOUR_MS, "sec001"),
    ];
    assert_eq!(
        again::again(&kept, AT, &told),
        again::Again::default(),
        "his words in a pain the run withholds were counted, and would be quoted"
    );
    let mut hidden = closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS);
    hidden.to = Some("sec001".into());
    let kept = [hidden, said("b", WRONG_AGAIN, HOUR_MS, "abc123")];
    assert_eq!(
        again::again(&kept, AT, &told),
        again::Again::default(),
        "a closing the run withholds was counted, which would name its cell"
    );
}

// Where a thing was closed twice, the closing that didn't hold is the
// later one, neither first nor last among those kept (round 000574,
// F12).
#[test]
fn of_two_closings_the_later_is_the_one_that_did_not_hold() {
    // Each was said before any was closed, so none says another again.
    let mut newer = closed("b", WRONG, 5 * DAY_MS, 2 * DAY_MS);
    newer.to = Some("fix002".into());
    let kept = [
        closed("a", WRONG, 6 * DAY_MS, 3 * DAY_MS),
        newer,
        closed("d", WRONG, 7 * DAY_MS, 4 * DAY_MS),
        said("c", WRONG_AGAIN, HOUR_MS, "abc123"),
    ];
    assert_eq!(
        again_in(&kept).of,
        cells(&[("FIX002", 1)]),
        "the cell named wasn't the one whose closing was the later of two"
    );
}

#[test]
fn a_status_ask_or_a_curse_the_same_as_one_closed_by_a_word_or_two_is_not_said_again() {
    let kept = [
        closed("a", "where are we at?", 3 * DAY_MS, 2 * DAY_MS),
        said("b", "where are we at overall?", HOUR_MS, "abc123"),
        closed("c", "fuck, that is horrible.", 3 * DAY_MS, 2 * DAY_MS),
        said("d", "fuck that.", HOUR_MS, "abc123"),
        closed("e", "launcher slow today", 3 * DAY_MS, 2 * DAY_MS),
        said("f", "launcher slow today", HOUR_MS, "abc123"),
    ];
    let again = again_in(&kept);
    assert_eq!(
        again,
        again::Again::default(),
        "pains the same by under four words of meaning were counted as said again, as 26 \
         of 27 were at home on 15 December"
    );
}

#[test]
fn his_own_word_that_he_has_said_it_before_counts_with_nothing_closed() {
    let kept = [
        said("a", KEEP_SAYING, HOUR_MS, "abc123"),
        said("b", "it broke yet again, every time", HOUR_MS, "abc123"),
    ];
    let again = again_in(&kept);
    assert_eq!(
        (again.day, again.latest.as_deref()),
        (1, Some(KEEP_SAYING)),
        "his «i keep saying» wasn't the one pain counted, or a fault said to happen again \
         was: {again:?}"
    );
    assert_eq!(
        again.of,
        cells(&[("ABC123", 1)]),
        "with nothing closed, the cell it went to wasn't the one named"
    );
}

#[test]
fn the_void_a_stall_and_a_cell_kept_apart_count_in_none() {
    let earlier = || closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS);
    let later = || said("b", WRONG_AGAIN, HOUR_MS, "abc123");
    let mut void = later();
    void.void = true;
    let mut stall = later();
    stall.kinds = vec![stalled::KIND.into()];
    let mut apart = later();
    apart.apart_at = Some(AT - HOUR_MS);
    for (name, pain) in [
        ("the void", void),
        ("a stall", stall),
        ("kept apart", apart),
    ] {
        assert_eq!(
            again_in(&[earlier(), pain]),
            again::Again::default(),
            "a pain of {name} was counted as said again"
        );
    }
    let mut closed_apart = earlier();
    closed_apart.apart_at = Some(AT - 2 * DAY_MS);
    assert_eq!(
        again_in(&[closed_apart, later()]),
        again::Again::default(),
        "a closing in a cell kept apart was counted, which would name its cell"
    );
}

#[test]
fn the_day_and_the_week_are_counted_apart_and_the_latest_is_the_newest() {
    let newest = "i keep saying the record page looks wrong";
    let kept = [
        closed("a", WRONG, 13 * DAY_MS, 12 * DAY_MS),
        said("b", WRONG_AGAIN, 8 * DAY_MS, "old001"),
        // The newest stands before an older one, as logs read out of
        // time order leave them (round 000574, F11).
        said("d", newest, 2 * HOUR_MS, "abc123"),
        said("c", WRONG_AGAIN, 3 * DAY_MS, "abc123"),
    ];
    let again = again_in(&kept);
    assert_eq!(
        (again.day, again.week),
        (1, 2),
        "one said again eight days ago counted, or one of three days ago counted in the \
         day, or the day's didn't count in the week: {again:?}"
    );
    assert_eq!(
        again.latest.as_deref(),
        Some(newest),
        "the latest wasn't the newest said"
    );
    assert_eq!(
        again.of,
        cells(&[("FIX001", 2)]),
        "one that both says the same as a closed pain and says he keeps saying it wasn't \
         laid on the cell whose closing didn't hold"
    );
}

#[test]
fn the_hour_says_them_and_names_each_cell_by_the_address_it_has_now() {
    let kept = [
        closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS),
        said("b", WRONG_AGAIN, HOUR_MS, "abc123"),
    ];
    let renamed = BTreeMap::from([("FIX001".to_owned(), "new001".to_owned())]);
    let hour = counted::at_addresses_now(hour_of(&kept, AT, &|_| true), &renamed);
    assert_eq!(
        (hour.again, hour.again_week, hour.again_latest.as_deref()),
        (1, 1, Some(WRONG_AGAIN)),
        "the hour didn't carry the count of pains said again: {hour:?}"
    );
    assert_eq!(
        hour.again_of,
        cells(&[("NEW001", 1)]),
        "a cell was named by an address it has no longer"
    );
    let written = serde_json::to_value(&hour).expect("an hour");
    assert_eq!(
        (&written["again"], &written["again_week"]),
        (&json!(1), &json!(1)),
        "hour.json doesn't say the counts under the keys cadence reads: {written}"
    );
    assert_eq!(
        (&written["again_latest"], &written["again_of"]),
        (&json!(WRONG_AGAIN), &json!({"NEW001": 1})),
        "hour.json doesn't say the latest and its cells under the keys cadence reads"
    );
    let quiet = serde_json::to_value(hour_of(&[], AT, &|_| true)).expect("an hour");
    assert_eq!(
        (
            &quiet["again"],
            quiet.get("again_latest"),
            quiet.get("again_of")
        ),
        (&json!(0), None, None),
        "a quiet hour doesn't say nought, or writes a latest and cells it hasn't: {quiet}"
    );
}
