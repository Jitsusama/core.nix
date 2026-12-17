//! The cases of what is read and how: a round's own run from the
//! byte it began at, a count kept of a base whose log is gone, an
//! `over.json` of an older make or with a part that doesn't read,
//! and main's merges outside the file's turn.

use std::cell::Cell;

use super::later::passed_at_ccc;
use super::onward::{counts_told, green_at};
use super::*;

/// What a search that blames `commit`, the merge of pull `pr`, for
/// the check's failure found.
pub(super) fn search_found(commit: &str, pr: u64) -> Bad {
    Bad {
        commit: commit.into(),
        pr: Some(pr),
        ..search_found_bb()
    }
}

/// What a line of a head goes on to say where main counts 16 past
/// the figure since `bb`, raised by `merge`.
fn raised_by(merge: &str) -> String {
    format!(
        "; duplicated-lines is over its figure {FIGURE} by 16, from bb (#2) and raised by \
         {merge}: the figure's keeper is told and nothing is held"
    )
}

#[test]
fn a_rounds_own_run_of_the_check_is_read_from_the_byte_it_began_at() {
    let state = state("over-round-began");
    // An earlier run at the head counted over. This round's wrote on
    // after it, and ended before nix came to build the check.
    failed_saying(&state, "bb", &run_said(38423, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    runs_saying(&state, "ccc", "error: some evaluation failed\n");
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let round = round(&world, &state, "s");
    let hold = state.hold().unwrap_or_default();
    assert_eq!(
        (round, &hold["test"]),
        (Ok(Round::Failed("ccc".into())), &json!(CHECK)),
        "a round whose run of the check wrote on after one that counted over, and never \
         built the check, read the earlier run's count as its own and held nothing: {}",
        said(&state)
    );
}

#[test]
fn a_rise_past_a_base_whose_log_is_gone_is_read_from_the_count_kept_of_it() {
    let state = passed_at_ccc("over-aged-then-raised", &run_said(38431, 77));
    for run in 1..=2 {
        fs::remove_file(state.log("ccc", CHECK, run)).unwrap();
    }
    let round = round(&on_to_dddd(), &state, "s");
    let raised = json!([{
        "name": "duplicated-lines", "count": 38431, "figure": FIGURE, "up_from": 38423,
    }]);
    let gone = !state.log("ccc", CHECK, 2).exists();
    assert_eq!(
        (round, state.hold(), counts_told(&state, "dddd"), gone),
        (Ok(Round::Passed("dddd".into())), None, Some(raised), true),
        "a merge that raised a count past a base whose log is gone wasn't told of its \
         rise from the count kept of that base, its round failed or held, or a run at \
         the base wrote its log again: {}",
        said(&state)
    );
}

#[test]
fn a_merge_that_takes_one_count_over_and_raises_another_is_told_of_both() {
    let state = passed_at_ccc("over-second-and-raised", &run_counting(38431, 51420, 77));
    let round = round(&on_to_dddd(), &state, "s");
    let both = json!([
        { "name": "duplicated-lines", "count": 38431, "figure": FIGURE, "up_from": 38423 },
        { "name": "vm-test-lines", "count": 51420, "figure": VM_FIGURE },
    ]);
    assert_eq!(
        (round, state.hold(), counts_told(&state, "dddd")),
        (Ok(Round::Passed("dddd".into())), None, Some(both)),
        "a merge that took a second count over its figure and raised the first wasn't \
         told of both, each as its own, or its round failed or held: {}",
        said(&state)
    );
    let green = format!(
        "dddd is green; duplicated-lines is over its figure {FIGURE} by 16, from bb (#2) \
         and raised by dddd (#4), and vm-test-lines is over its figure {VM_FIGURE} by 6, \
         from dddd (#4): each figure's keeper is told and nothing is held"
    );
    assert_eq!(
        green_at(&state, "dddd"),
        green,
        "the head's line doesn't say the count raised with the merge that raised it and \
         the count taken over with the merge it is from"
    );
}

#[test]
fn an_over_json_of_an_older_make_is_read_and_written_on() {
    let state = state("over-older-make");
    for (commit, counted) in [("dddd", 38423), ("eeeee", 38431)] {
        failed_saying(&state, commit, &run_said(counted, 77));
    }
    // As the net wrote it before a rise was told: no merge that raised
    // a count, no count beside a name seen, no heads a merge is named
    // for, no start of a run and no word of the line said once. The
    // log of the commit seen is gone, so what is kept of it is read.
    let older = json!({
        "told": { "duplicated-lines": { "merge": "bb", "pr": 2, "at": "ccc", "said": true } },
        "heads": [{ "head": "ccc", "counts": [{
            "name": "duplicated-lines", "count": 38423, "figure": FIGURE, "since": "ccc",
            "from": { "merge": "bb", "pr": 2 },
        }] }],
        "seen": [{ "commit": "ccc", "names": ["duplicated-lines"] }],
    });
    fs::write(state.root.join("over.json"), older.to_string()).unwrap();
    let carried = over::stood(&state, ("ccc", "dddd"), CHECK);
    let went_on = over::goes_on(&state, ("ccc", "dddd"), CHECK);
    let told = over::told_by(
        &state,
        &search_found("eeeee", 5),
        ("dddd", "eeeee"),
        (&|| false, &Vec::new),
    );
    let raised = over::stood(&state, ("dddd", "eeeee"), CHECK);
    assert_eq!(
        (carried, went_on, told, raised),
        (true, true, Ok(true), true),
        "a file kept before a rise was told wasn't read, or a rise wasn't told over it: {}",
        said(&state)
    );
    assert_eq!(
        ["dddd", "eeeee"].map(|head| green_at(&state, head)),
        [
            format!("dddd is green{}", over_by(8)),
            format!("eeeee is green{}", raised_by("eeeee (#5)")),
        ],
        "a head's line over a file of an older make doesn't name the merge kept there, \
         or the merge that raised the count since"
    );
    let as_before = |aim: &str| {
        let aimed = std::collections::BTreeSet::from([aim.to_owned()]);
        over::as_before(&state, "ccc", CHECK, &aimed)
    };
    assert_eq!(
        [
            as_before("duplicated-lines above 38423"),
            as_before("vm-test-lines")
        ],
        [false, true],
        "a count kept with no number was read as standing no higher than a search aims \
         past, or as a count main wasn't over there"
    );
    assert!(
        !said(&state).contains("written anew"),
        "a part a file of an older make doesn't hold was said to be written anew: {}",
        said(&state)
    );
}

#[test]
fn an_over_json_whose_raisers_dont_read_is_written_on_all_the_same() {
    let state = state("over-raisers-unread");
    failed_saying(&state, "ccc", &run_said(38423, 77));
    failed_saying(&state, "dddd", &run_said(38431, 77));
    fs::write(
        state.root.join("over.json"),
        r#"{"told": {}, "rose": ["dddd"]}"#,
    )
    .unwrap();
    let told = over::told_by(
        &state,
        &search_found("dddd", 4),
        ("ccc", "dddd"),
        (&|| false, &Vec::new),
    );
    let raised = json!([{
        "name": "duplicated-lines", "count": 38431, "figure": FIGURE, "up_from": 38423,
    }]);
    let log = said(&state);
    let anew = "what over.json keeps under rose doesn't read as the merges told for each \
                count, so it is written anew";
    assert_eq!(
        (told, counts_told(&state, "dddd"), log.matches(anew).count()),
        (Ok(true), Some(raised), 1),
        "a merge that raised a count wasn't told over a file whose merges that raised \
         one aren't kept as the net keeps them, or that they are written anew wasn't \
         said once: {log}"
    );
    // The same of each other part, kept as nothing the net keeps there.
    let state = super::state("over-parts-unread");
    for commit in ["bb", "ccc"] {
        failed_saying(&state, commit, &run_said(38423, 77));
    }
    fs::write(
        state.root.join("over.json"),
        r#"{"told": ["bb"], "rose": {}, "heads": {}, "seen": 3, "began": "x"}"#,
    )
    .unwrap();
    // A run's start is kept first, which touches the starts alone: the
    // heads and the counts seen are lists after it only as each was
    // written anew, and no change after it says a part again.
    let begins = || over::began(&state, "ccc", (CHECK, 2), 0);
    begins();
    let told = tell_bb(&state, false);
    begins();
    let log = said(&state);
    let anew = |part: &str, kept_as: &str, cost: &str| {
        let line = format!(
            "what over.json keeps under {part} doesn't read as {kept_as}, so it is \
             written anew: {cost}"
        );
        log.matches(&line).count()
    };
    let merges = "the merges told for each count";
    let again = "a merge it held may be told to the figure's keeper once more, and a head \
                 to come names it only where a head before it did";
    let lists = [
        (
            "heads",
            "the lines of the heads it held name no count or merge",
        ),
        (
            "seen",
            "a head whose base's log is gone is taken as failing before its round's merges",
        ),
        (
            "began",
            "a log whose run's start it held is read from its last line that says nix \
             builds the check",
        ),
    ];
    assert_eq!(
        (
            told,
            anew("told", merges, again),
            anew("rose", merges, again),
            lists.map(|(part, cost)| anew(part, "a list", cost)),
            counts_told(&state, "bb").is_some(),
        ),
        (Ok(true), 1, 0, [1, 1, 1], true),
        "a merge that crossed a figure wasn't told over a file none of whose parts is \
         kept as the net keeps it, or each part written anew wasn't said once with what \
         goes with it, over every change, or one that reads was said: {log}"
    );
}

#[test]
fn mains_merges_are_read_before_the_turn_to_write_over_json_is_taken() {
    let state = state("over-since-outside");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    // Git is asked for them, with no limit of time, and each end of
    // the check's second run waits for the same turn.
    let free = Cell::new(false);
    let since = || {
        free.set(over::free());
        Vec::new()
    };
    let told = over::told_by(
        &state,
        &search_found_bb(),
        ("s", "ccc"),
        (&|| false, &since),
    );
    assert_eq!(
        (told, free.get()),
        (Ok(true), true),
        "main's merges since the one told were asked for inside the turn to write \
         over.json, which a run's end waits for"
    );
}
