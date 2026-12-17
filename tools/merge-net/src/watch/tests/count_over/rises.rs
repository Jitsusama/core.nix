//! The cases of a count that rises while main stands over its
//! figure, of which head a merge told is named for, and of how often
//! the net says that main stood over before a round's merges.

use super::later::passed_at_ccc;
use super::*;

/// A round at `head`, the last of `merges`, on a main that fails the
/// check at every merge after its first.
fn round_at(state: &State, head: &str, merges: &str) -> Result<Round, String> {
    round(&broken_after_the_first(head, merges, CHECK), state, "s")
}

#[test]
fn a_merge_that_raises_a_count_main_is_already_over_is_told_of_the_rise() {
    let state = passed_at_ccc("over-raised", &run_said(38431, 77));
    let world = on_to_dddd();
    searched(&world, &state, "ccc", "dddd");
    let round = round(&world, &state, "s");
    let log = said(&state);
    let told = told(&state, KIND);
    let raised = told.iter().find(|finding| finding["commit"] == "dddd");
    let counts = json!([{
        "name": "duplicated-lines", "count": 38431, "figure": FIGURE, "up_from": 38423,
    }]);
    assert_eq!(
        (
            round,
            state.hold(),
            told.len(),
            raised.map(|finding| &finding["counts"])
        ),
        (Ok(Round::Passed("dddd".into())), None, 2, Some(&counts)),
        "a merge that raised a count main stood over already wasn't told of its rise, \
         or its round failed or held: {log}"
    );
    let searched = "with duplicated-lines up from 38423 to 38431, which it didn't at ccc, \
                    where it failed for a count over its figure alone: the merges since are \
                    searched for the one that raised it, and a merge where";
    let keeper = "duplicated-lines counts 38431, over its figure 38415 and up from 38423, \
                  from dddd (#4): the figure's keeper is told and nothing is held";
    let green = format!(
        "dddd is green: its round passed, and nothing ran behind it; duplicated-lines is \
         over its figure {FIGURE} by 16, from bb (#2) and raised by dddd (#4): the figure's \
         keeper is told and nothing is held"
    );
    assert_eq!(
        (
            log.contains(searched),
            log.matches(keeper).count(),
            log.contains(&green)
        ),
        (true, 1, true),
        "the search didn't say it looks for a merge that raised the count, the figure's \
         keeper wasn't told of the rise in one line, or the head's green lays the whole \
         count on the merge that crossed: {log}"
    );
}

#[test]
fn a_count_that_falls_while_main_stays_over_tells_nothing() {
    let state = passed_at_ccc("over-fell", &run_said(38419, 77));
    let round = round(&on_to_dddd(), &state, "s");
    assert_eq!(
        (round, state.hold(), told(&state, KIND).len()),
        (Ok(Round::Passed("dddd".into())), None, 1),
        "a head that counts lower than its base, and still over, was searched for a \
         merge that raised it, failed its round or held: {}",
        said(&state)
    );
}

#[test]
fn that_main_stood_over_before_a_rounds_merges_is_said_once_from_each_telling() {
    let state = passed_at_ccc("over-said-once", &run_said(38423, 77));
    failed_saying(&state, "eeeee", &run_said(38423, 77));
    failed_saying(&state, "ffffff", &run_said(38431, 77));
    failed_saying(&state, "ggggggg", &run_said(38431, 77));
    let line = "main stood over the figure before this round's merges";
    let said_so = || said(&state).matches(line).count();
    round_at(&state, "dddd", "a bb ccc dddd").unwrap();
    round_at(&state, "eeeee", "a bb ccc dddd eeeee").unwrap();
    let quiet = said_so();
    // A merge that raises the count is told, which begins a stretch.
    round_at(&state, "ffffff", "a bb ccc dddd eeeee ffffff").unwrap();
    let raised = said_so();
    round_at(&state, "ggggggg", "a bb ccc dddd eeeee ffffff ggggggg").unwrap();
    assert_eq!(
        (quiet, raised, said_so(), told(&state, KIND).len()),
        (1, 1, 2, 2),
        "the line that main stood over a figure before a round's merges wasn't said once \
         for the heads after a telling, and once more after the next: {}",
        said(&state)
    );
}

#[test]
fn a_merge_told_of_a_rise_late_is_named_for_the_heads_whose_rounds_ended_meanwhile() {
    let state = passed_at_ccc("over-raised-late", &run_said(38431, 77));
    failed_saying(&state, "eeeee", &run_said(38431, 77));
    failed_saying(&state, "ffffff", &run_said(38431, 77));
    let green = |head: &str| over::beside(&state, head, format!("{head} is green"));
    // The rounds at `dddd` and at `eeeee` ended before the search
    // for the merge that raised the count at `dddd` did.
    let before =
        [("ccc", "dddd"), ("dddd", "eeeee")].map(|round| over::stood(&state, round, CHECK));
    let found = Bad {
        commit: "dddd".into(),
        pr: Some(4),
        ..search_found_bb()
    };
    let told = over::told_by(&state, &found, ("ccc", "dddd"), (&|| false, &Vec::new));
    let after = over::stood(&state, ("eeeee", "ffffff"), CHECK);
    let raised = format!(
        "; duplicated-lines is over its figure {FIGURE} by 16, from bb (#2) and raised by \
         dddd (#4): the figure's keeper is told and nothing is held"
    );
    assert_eq!(
        (before, told, after, ["dddd", "eeeee", "ffffff"].map(green)),
        (
            [true, true],
            Ok(true),
            true,
            ["dddd", "eeeee", "ffffff"].map(|head| format!("{head} is green{raised}"))
        ),
        "a head whose round ended after the head a search ran for, and before the search \
         told the merge that raised a count, lays the whole count on the merge that \
         crossed, or a head after it does"
    );
}

#[test]
fn a_telling_takes_the_heads_it_names_a_merge_for_from_mains_own_merges() {
    let state = state("over-heads-from-main");
    for commit in ["bb", "ccc", "dddd", "eeeee"] {
        failed_saying(&state, commit, &run_said(38423, 77));
    }
    // A look's search ran for `eeeee`, and the round at `dddd` ended
    // after it.
    let world = broken_after_the_first("eeeee", "a bb ccc dddd eeeee", CHECK);
    let told = over::told(&world, &state, &search_found_bb(), ("s", "eeeee"));
    let stood = over::stood(&state, ("s", "dddd"), CHECK);
    assert_eq!(
        (
            told,
            stood,
            over::beside(&state, "dddd", "dddd is green".to_owned())
        ),
        (Ok(true), true, format!("dddd is green{}", over_by(8))),
        "a head among main's own merges, from the merge told to the head its search ran \
         for, doesn't name that merge"
    );
}

#[test]
fn a_head_among_the_merges_a_looks_search_ran_over_names_the_merge_it_told() {
    let state = state("over-look-first");
    for commit in ["bb", "ccc", "dddd", "eeeee", "ffffff"] {
        failed_saying(&state, commit, &run_said(38423, 77));
    }
    let green = |head: &str| over::beside(&state, head, format!("{head} is green"));
    // A look's search, at `eeeee`, stood in the place of each round's:
    // the round at `ccc` ended before it, the one at `dddd` after, and
    // the one at `ffffff` is past the head it ran for.
    let before = over::stood(&state, ("s", "ccc"), CHECK);
    let since = || names("ccc dddd eeeee");
    let told = over::told_by(
        &state,
        &search_found_bb(),
        ("s", "eeeee"),
        (&|| false, &since),
    );
    let after = ["dddd", "ffffff"].map(|head| over::stood(&state, ("s", head), CHECK));
    assert_eq!(
        (before, told, after, ["ccc", "dddd", "ffffff"].map(green)),
        (
            true,
            Ok(true),
            [true, true],
            [
                format!("ccc is green{}", over_by(8)),
                format!("dddd is green{}", over_by(8)),
                format!("ffffff is green{}", over_unnamed_by(8)),
            ]
        ),
        "a head among main's merges from the merge told to its search's head doesn't \
         name that merge, whichever of its round and the search ended first; or a head \
         past the search's names it"
    );
}
