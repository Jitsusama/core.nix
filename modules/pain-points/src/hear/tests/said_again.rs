//! How the hour counts the pains he had to say again.

use super::standing::pain;
use super::*;

const WRONG: &str = "the record page looks wrong on the wide screen";
const WRONG_AGAIN: &str = "record page looks wrong on the wide screen btw";
const KEEP_SAYING: &str = "why do we keep running into this. i keep saying we need cloud \
    machines able to build";

/// A pain said `ago` before the hour and sent to `to`.
fn said(entry: &str, words: &str, ago: i64, to: &str) -> Heard {
    let mut heard = pain(entry, words, 1);
    heard.at = AT - ago;
    heard.to = Some(to.into());
    heard
}

/// One said `ago` before the hour, sent to `fix001`, that a landing was
/// seen to close `closed_ago` before the hour.
fn closed(entry: &str, words: &str, ago: i64, closed_ago: i64) -> Heard {
    let mut heard = said(entry, words, ago, "fix001");
    heard.closed_by = Some("255494bb414c".into());
    heard.closed_at = Some(AT - closed_ago);
    heard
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
    let again = again::again(&kept, AT);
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
        again::again(&[open, later()], AT).week,
        0,
        "a pain alike to one still open is a hit, not a closing that didn't hold"
    );
    let closed_since = closed("a", WRONG, 3 * DAY_MS, HOUR_MS / 2);
    assert_eq!(
        again::again(&[closed_since, later()], AT).week,
        0,
        "a pain closed after he said it again was read as closed before"
    );
    let mut by_word = said("a", WRONG, 3 * DAY_MS, "fix001");
    by_word.fixed = Some("the page was redrawn".into());
    assert_eq!(
        again::again(&[by_word, later()], AT).week,
        1,
        "one its owner said was mended, seen closed by no run, counts from when it was said"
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
    let again = again::again(&kept, AT);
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
    let again = again::again(&kept, AT);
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
            again::again(&[earlier(), pain], AT),
            again::Again::default(),
            "a pain of {name} was counted as said again"
        );
    }
    let mut closed_apart = earlier();
    closed_apart.apart_at = Some(AT - 2 * DAY_MS);
    assert_eq!(
        again::again(&[closed_apart, later()], AT),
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
        said("c", WRONG_AGAIN, 3 * DAY_MS, "abc123"),
        said("d", newest, 2 * HOUR_MS, "abc123"),
    ];
    let again = again::again(&kept, AT);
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
    let hour = counted::at_addresses_now(hour_of(&kept, AT), &renamed);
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
    let quiet = serde_json::to_value(hour_of(&[], AT)).expect("an hour");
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
