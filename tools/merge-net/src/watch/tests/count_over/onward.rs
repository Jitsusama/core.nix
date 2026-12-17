//! The cases of a round or a look that holds more than one merge to
//! tell: a search names one merge, and goes on from it for what the
//! head counts past it.

use super::later::passed_at_ccc;
use super::*;

/// The counts the finding that tells `commit` names, where one does.
pub(super) fn counts_told(state: &State, commit: &str) -> Option<Value> {
    let told = told(state, KIND);
    let of = told.iter().find(|finding| finding["commit"] == commit);
    of.map(|finding| finding["counts"].clone())
}

/// What a line that says `head` is green goes on to say.
pub(super) fn green_at(state: &State, head: &str) -> String {
    over::beside(state, head, format!("{head} is green"))
}

#[test]
fn two_merges_of_one_round_that_each_take_a_count_over_are_each_told() {
    let state = state("over-two-crossed");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38421, 77));
    failed_saying(&state, "dddd", &run_counting(38421, 51420, 77));
    let round = round(&on_to_dddd(), &state, "s");
    let log = said(&state);
    let first = json!([{ "name": "duplicated-lines", "count": 38421, "figure": FIGURE }]);
    let second = json!([{ "name": "vm-test-lines", "count": 51420, "figure": VM_FIGURE }]);
    assert_eq!(
        (
            round,
            state.hold(),
            told(&state, KIND).len(),
            counts_told(&state, "bb"),
            counts_told(&state, "dddd")
        ),
        (
            Ok(Round::Passed("dddd".into())),
            None,
            2,
            Some(first),
            Some(second)
        ),
        "of two merges of one round that each took a count over its figure, one wasn't \
         told, or was told of the other's count, or the round failed or held: {log}"
    );
    let searched = "with vm-test-lines over its figure too, which it didn't at bb, where it \
                    failed for a count over its figure alone: the merges since are searched";
    let green = format!(
        "dddd is green; duplicated-lines is over its figure {FIGURE} by 6, from bb (#2), \
         and vm-test-lines is over its figure {VM_FIGURE} by 6, from dddd (#4): each \
         figure's keeper is told and nothing is held"
    );
    assert_eq!(
        (log.matches(searched).count(), green_at(&state, "dddd")),
        (1, green),
        "the search didn't say, once, that it goes on from the merge it told, or the \
         head's line doesn't name each count's own merge: {log}"
    );
}

#[test]
fn a_merge_that_raises_a_count_in_the_round_that_took_it_over_is_told_of_the_rise() {
    let state = state("over-crossed-then-raised");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38431, 77));
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let round = round(&world, &state, "s");
    let log = said(&state);
    let raised = json!([{
        "name": "duplicated-lines", "count": 38431, "figure": FIGURE, "up_from": 38421,
    }]);
    assert_eq!(
        (
            round,
            state.hold(),
            told(&state, KIND).len(),
            counts_told(&state, "ccc")
        ),
        (Ok(Round::Passed("ccc".into())), None, 2, Some(raised)),
        "a merge that raised a count, in the round whose earlier merge took it over its \
         figure, wasn't told of its rise, or the round failed or held: {log}"
    );
    let keeper = "duplicated-lines counts 38431, over its figure 38415 and up from 38421, \
                  from ccc (#3): the figure's keeper is told and nothing is held";
    let green = format!(
        "ccc is green; duplicated-lines is over its figure {FIGURE} by 16, from bb (#2) \
         and raised by ccc (#3): the figure's keeper is told and nothing is held"
    );
    assert_eq!(
        (log.matches(keeper).count(), green_at(&state, "ccc")),
        (1, green),
        "the figure's keeper wasn't told of the rise in one line, or the head's line \
         lays the whole count on the merge that crossed: {log}"
    );
}

#[test]
fn two_merges_under_one_look_that_each_raise_a_count_are_each_told_of_their_own_rise() {
    let state = passed_at_ccc("over-two-raised", &run_said(38427, 77));
    failed_saying(&state, "eeeee", &run_said(38431, 77));
    let world = broken_after_the_first("eeeee", "a bb ccc dddd eeeee", CHECK);
    let looked = quick(&world, &state);
    let rise = |count: u64, was: u64| {
        Some(json!([{
            "name": "duplicated-lines", "count": count, "figure": FIGURE, "up_from": was,
        }]))
    };
    assert_eq!(
        (
            looked,
            state.hold(),
            told(&state, KIND).len(),
            counts_told(&state, "dddd"),
            counts_told(&state, "eeeee")
        ),
        (
            Some("eeeee".into()),
            None,
            3,
            rise(38427, 38423),
            rise(38431, 38427)
        ),
        "of two merges under one look that each raised a count main stood over, one \
         wasn't told, or was told of a rise from another count than main stood at \
         before it, or the look held: {}",
        said(&state)
    );
}

#[test]
fn a_merge_that_raises_a_count_behind_a_fold_is_told_its_rise_from_the_fold() {
    // Main stood at 38423 at the round's base, a merge folded four
    // of them and the next added eight.
    let state = passed_at_ccc("over-raised-behind-a-fold", &run_said(38419, 77));
    failed_saying(&state, "eeeee", &run_said(38427, 77));
    let world = broken_after_the_first("eeeee", "a bb ccc dddd eeeee", CHECK);
    let round = round(&world, &state, "s");
    let log = said(&state);
    let raised = json!([{
        "name": "duplicated-lines", "count": 38427, "figure": FIGURE, "up_from": 38419,
    }]);
    let keeper = "duplicated-lines counts 38427, over its figure 38415 and up from 38419, \
                  from eeeee (#5): the figure's keeper is told and nothing is held";
    assert_eq!(
        (
            round,
            counts_told(&state, "eeeee"),
            log.matches(keeper).count()
        ),
        (Ok(Round::Passed("eeeee".into())), Some(raised), 1),
        "a merge that raised a count behind one that folded it was told a rise from \
         what its round's base counted, less than its own, or its round failed: {log}"
    );
}

#[test]
fn a_head_that_counts_as_the_merge_told_does_is_searched_no_further() {
    let (state, world) = crossed_at_bb("over-no-further");
    let round = round(&world, &state, "s");
    let log = said(&state);
    assert_eq!(
        (
            round,
            told(&state, KIND).len(),
            log.contains("the merges since are searched")
        ),
        (Ok(Round::Passed("ccc".into())), 1, false),
        "a head that counts what the merge told does was searched on from that merge, \
         or a second merge was told: {log}"
    );
}
