//! The cases of a count that rises while main stands over its
//! figure, of which head a merge told is named for, and of how often
//! the net says that main stood over before a round's merges.

use super::later::passed_at_ccc;
use super::onward::{counts_told, green_at};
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
    assert_eq!(
        green("ccc"),
        format!("ccc is green{}", over_by(8)),
        "a head before the merge that raised a count names that merge as raising what \
         it counted"
    );
}

/// The heads whose lines [`crossed_again`] gives.
const AFTER_A_FOLD: [&str; 4] = ["ccc", "eeeee", "ffffff", "ggggggg"];

/// What each of [`AFTER_A_FOLD`] says as green where its repeated
/// lines are from a merge named at each head or, with `named` false,
/// at none before the fold, and its VM tests' lines the same.
fn lines_after_a_fold(named: bool) -> [String; 4] {
    let unnamed = "from a merge no search has named at this head";
    let bb = if named { "from bb (#2)" } else { unnamed };
    let end = if named {
        "each figure's keeper is told and nothing is held"
    } else {
        "nothing is held"
    };
    let line = |head: &str, repeated: &str| {
        format!(
            "{head} is green; duplicated-lines is over its figure {FIGURE} by {repeated}, \
             and vm-test-lines is over its figure {VM_FIGURE} by 6, {bb}: {end}"
        )
    };
    let again = "16, from eeeee (#5)";
    [
        line("ccc", &format!("8, {bb} and raised by ccc (#3)")),
        line("eeeee", again),
        line("ffffff", again),
        line("ggggggg", again),
    ]
}

/// Replay a main that stood over in both counts from `bb`, where
/// `ccc` raised the repeated lines, `dddd` folded them under their
/// figure while the check went on failing for the other count, and
/// `eeeee` took them over again: with `bb` told as it crossed or its
/// search not ended, and with the round at `eeeee` ended before its
/// search or after. Whether each step went as it must, what each of
/// [`AFTER_A_FOLD`] then says, and what once `bb` is told last.
fn crossed_again(name: &str, bb_told: bool, round_first: bool) -> (bool, [[String; 4]; 2]) {
    let state = state(name);
    for (commit, repeated) in [("bb", 38421), ("ccc", 38423), ("dddd", 38411)] {
        failed_saying(&state, commit, &run_counting(repeated, 51420, 77));
    }
    for commit in ["eeeee", "ffffff", "ggggggg"] {
        failed_saying(&state, commit, &run_counting(38431, 51420, 77));
    }
    let found = |commit: &str, pr: u64| Bad {
        commit: commit.into(),
        pr: Some(pr),
        ..search_found_bb()
    };
    let tell = |found: &Bad, round: (&str, &str)| {
        over::told_by(&state, found, round, (&|| false, &Vec::new)) == Ok(true)
    };
    let stood = |round: (&str, &str)| over::stood(&state, round, CHECK);
    let lines = || AFTER_A_FOLD.map(|head| green_at(&state, head));
    let mut went = vec![stood(("s", "bb"))];
    if bb_told {
        went.push(tell(&search_found_bb(), ("s", "bb")));
    }
    // `ccc` raised the count before the fold, which is told.
    went.extend([stood(("bb", "ccc")), tell(&found("ccc", 3), ("bb", "ccc"))]);
    let world = broken_after_the_first("eeeee", "a bb ccc dddd eeeee", CHECK);
    let again = || over::told(&world, &state, &found("eeeee", 5), ("ccc", "eeeee")) == Ok(true);
    // The round at `eeeee`, and the one after it, carry what `ccc`
    // kept where they end before the search does.
    let rounds = |went: &mut Vec<bool>| {
        went.extend([("ccc", "eeeee"), ("eeeee", "ffffff")].map(stood));
    };
    if round_first {
        rounds(&mut went);
        went.push(again());
    } else {
        went.push(again());
        rounds(&mut went);
    }
    went.push(stood(("ffffff", "ggggggg")));
    let crossed = json!([{ "name": "duplicated-lines", "count": 38431, "figure": FIGURE }]);
    went.push(counts_told(&state, "eeeee") == Some(crossed));
    if bb_told {
        // `ffffff` counts as `eeeee` does: blamed, it has no count of its own.
        went.push(tell(&found("ffffff", 6), ("eeeee", "ffffff")));
    }
    let then = lines();
    // The search for `bb` settles last, or again.
    went.push(tell(&search_found_bb(), ("s", "bb")));
    let all = went.iter().all(|step| *step);
    assert!(
        all,
        "a step of {name} went wrong, {went:?}: {}",
        said(&state)
    );
    (all, [then, lines()])
}

#[test]
fn a_count_taken_over_again_behind_a_fold_is_from_the_merge_told_at_its_heads() {
    let named = lines_after_a_fold(true);
    let both = [named.clone(), named.clone()];
    assert_eq!(
        crossed_again("over-crossed-again-late", true, true),
        (true, both.clone()),
        "a head whose round ended before the search told the merge that took a count \
         over again, or a head kept after it, names the merge that crossed before the \
         fold or one that raised the count before it; or a merge blamed with no count \
         of its own, or the first merge told again, changed the merge a head names"
    );
    assert_eq!(
        crossed_again("over-crossed-again-early", true, false),
        (true, both),
        "a head whose round ended after the search told the merge that took a count \
         over again names a merge that raised the count before the fold"
    );
    assert_eq!(
        crossed_again("over-crossed-again-unnamed", false, true),
        (true, [lines_after_a_fold(false), named]),
        "a head before the fold that named no merge was given the merge that crossed \
         after it, or a head after the fold kept a merge that raised the count before \
         it; or the first merge, told last, wasn't named at the heads it is from"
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
