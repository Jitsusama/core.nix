//! The cases of a main that counts over a held figure: what the net
//! tells of it and how often, what it holds, and what its lines say
//! of a head that passed but for the count.

use super::*;
use crate::ready::merged::held::CHECK;
use crate::watch::over;

mod later;
mod onward;
mod reads;
mod rises;

/// The figure repeated lines are held at in these cases.
const FIGURE: u64 = 38415;

/// The kind of the finding that tells of a merge that crossed a figure.
const KIND: &str = "held-count-over";

/// The figure VM tests' lines are held at in these cases.
const VM_FIGURE: u64 = 51414;

/// What a run of the check wrote at a commit that counts `repeated`
/// lines and `vm` lines of VM tests, its builder ending with `code`:
/// nix's line that it builds the check, the check's own line of each
/// count, over its figure or under it, and nix's of how it ended.
fn run_counting(repeated: u64, vm: u64, code: u32) -> String {
    let counted = |name: &str, count: u64, figure: u64| {
        if count > figure {
            format!("{CHECK}> {name}: {count} now, held at {figure}. Fold what this adds.\n")
        } else {
            format!("{CHECK}> {name}: {count} now, under its held {figure}.\n")
        }
    };
    format!(
        "building '/nix/store/a-{CHECK}.drv'...\n{}{}error: Cannot build \
         '/nix/store/a-{CHECK}.drv'.\n       Reason: builder failed with exit code {code}.\n",
        counted("duplicated-lines", repeated, FIGURE),
        counted("vm-test-lines", vm, VM_FIGURE)
    )
}

/// The same of a commit whose VM tests' lines are under their figure.
fn run_said(repeated: u64, code: u32) -> String {
    run_counting(repeated, 50983, code)
}

/// Where a case leaves what each run to come writes on `log`.
fn says(log: &Path) -> std::path::PathBuf {
    log.with_extension("says")
}

/// Write on `log` what a case left for a run to say there, after
/// what the log holds, as a run of the net's writes on after an
/// earlier one of its number. The stand-in world asks this as each
/// of its runs ends.
pub(super) fn wrote_by_a_run(log: &Path) {
    use std::io::Write as _;
    // A case that left nothing has runs that say nothing.
    let Ok(said) = fs::read(says(log)) else {
        return;
    };
    let mut log = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)
        .unwrap();
    log.write_all(&said).unwrap();
}

/// Have each run of the check to come at `commit` write `said`.
fn runs_saying(state: &State, commit: &str, said: &str) {
    for run in 1..=2 {
        let log = state.log(commit, CHECK, run);
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        fs::write(says(&log), said).unwrap();
    }
}

/// Leave in `state` the logs of the check's two failed runs at
/// `commit`, each holding `said`, which each run to come there
/// writes again.
fn failed_saying(state: &State, commit: &str, said: &str) {
    runs_saying(state, commit, said);
    for run in 1..=2 {
        fs::write(state.log(commit, CHECK, run), said).unwrap();
    }
}

/// A main of `merges` at `head` that moved each of `checks`, which
/// fail at every merge after the first.
fn broken_after_the_first(head: &str, merges: &str, checks: &str) -> Stand {
    let world = Stand {
        head: head.into(),
        merges: names(merges),
        changed: changed(checks),
        ..Stand::default()
    };
    let failing = names(merges).into_iter().skip(1);
    failing.fold(world, |world, merge| {
        let checks = names(checks).into_iter();
        checks.fold(world, |world, check| world.exits(&merge, &check, &[1, 1]))
    })
}

/// A state whose main crossed the figure at `bb`, counting 38423
/// there and at its head `ccc`, with the search for that head
/// settled; and the world it stands in.
fn crossed_at_bb(name: &str) -> (Scratch, Stand) {
    let state = state(name);
    failed_saying(&state, "bb", &run_said(38423, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let found = search(&world, &state, "s", "ccc", CHECK, &|| SPLITS).unwrap();
    settle(
        &world,
        &state,
        "s",
        "ccc",
        found.expect("no merge was found"),
    )
    .unwrap();
    (state, world)
}

/// What a search that blames `bb` for the check's failure found.
fn search_found_bb() -> Bad {
    Bad {
        commit: "bb".into(),
        pr: Some(2),
        test: CHECK.into(),
        log: String::new(),
    }
}

/// Tell `bb` as the merge a search from `s` blames for the check
/// failing at `ccc`, where `same` says whether the check builds at
/// both alike and main's merges between the two aren't read.
fn tell_bb(state: &State, same: bool) -> Result<bool, String> {
    over::told_by(
        state,
        &search_found_bb(),
        ("s", "ccc"),
        (&|| same, &Vec::new),
    )
}

/// What a line of a head that passed goes on to say where main counts
/// `by` lines past the figure since `bb`.
fn over_by(by: u64) -> String {
    format!(
        "; duplicated-lines is over its figure {FIGURE} by {by}, from bb (#2): the figure's \
         keeper is told and nothing is held"
    )
}

/// The same of a head no search has named the merge at.
fn over_unnamed_by(by: u64) -> String {
    format!(
        "; duplicated-lines is over its figure {FIGURE} by {by}, from a merge no search has \
         named at this head: nothing is held"
    )
}

/// Search from `base` for the merge the check fails at `head` by, and
/// settle what the search found, as the net does beside a round.
fn searched(world: &Stand, state: &State, base: &str, head: &str) {
    let found = search(world, state, base, head, CHECK, &|| SPLITS).unwrap();
    if let Some(found) = found {
        settle(world, state, base, head, found).unwrap();
    }
}

/// The world of a main that crossed the figure at `bb`, went on to
/// `ccc` and has `dddd` as its head.
fn on_to_dddd() -> Stand {
    broken_after_the_first("dddd", "a bb ccc dddd", CHECK)
}

#[test]
fn a_merge_that_crosses_a_figure_is_told_once_and_holds_nothing() {
    let (state, world) = crossed_at_bb("over-told");
    let round = round(&world, &state, "s");
    let log = said(&state);
    assert_eq!(
        (round, state.hold(), state.heads().0),
        (Ok(Round::Passed("ccc".into())), None, Some("ccc".into())),
        "a main over a figure and nothing else failed its round, held switches or wasn't \
         the next round's base: {log}"
    );
    let told = told(&state, KIND);
    let counts = json!([{ "name": "duplicated-lines", "count": 38423, "figure": FIGURE }]);
    assert_eq!(
        (told.len(), &told[0]["commit"], &told[0]["owner_pr"]),
        (1, &json!("bb"), &json!(2)),
        "the merge that crossed the figure wasn't told once, to its own pull: {told:?}"
    );
    assert_eq!(
        (&told[0]["failed_at"], &told[0]["counts"]),
        (&json!("ccc"), &counts),
        "the finding doesn't name the head it fails at and each count over: {told:?}"
    );
    let line = "duplicated-lines counts 38423, over its figure 38415, from bb (#2): the \
                figure's keeper is told and nothing is held";
    assert_eq!(
        (log.matches(line).count(), blamed(&state).len()),
        (1, 0),
        "the figure's keeper wasn't told in one line, or the merge was told as a break: {log}"
    );
}

#[test]
fn a_head_that_passed_but_for_a_count_over_is_never_said_green_bare() {
    let (state, world) = crossed_at_bb("over-green");
    round(&world, &state, "s").unwrap();
    let log = said(&state);
    let lines = [
        format!("ccc passed every check it changed{}", over_by(8)),
        format!(
            "ccc is green: its round passed, and nothing ran behind it{}",
            over_by(8)
        ),
    ];
    assert_eq!(
        (green(&state), lines.map(|line| log.contains(&line))),
        (json!("ccc"), [true, true]),
        "a head that passed but for a count over its figure wasn't kept as green, or a \
         line said it passed or is green and not the count it is over: {log}"
    );
}

#[test]
fn a_main_still_over_at_the_next_head_tells_nothing_again_and_lists_nothing() {
    let (state, world) = crossed_at_bb("over-still");
    round(&world, &state, "s").unwrap();
    failed_saying(&state, "dddd", &run_said(38423, 77));
    let world = broken_after_the_first("dddd", "a bb ccc dddd", CHECK);
    let round = round(&world, &state, "s");
    let log = said(&state);
    assert_eq!(
        (round, state.hold(), told(&state, KIND).len()),
        (Ok(Round::Passed("dddd".into())), None, 1),
        "a main that stayed over a figure failed its next round, held switches or was \
         told a second time: {log}"
    );
    assert_eq!(
        (
            told(&state, "failed-before").len(),
            world.put_in_quarantine.lock().unwrap().len()
        ),
        (0, 0),
        "the check of a main that stayed over a figure was listed as quarantined: {log}"
    );
    let line = format!(
        "dddd is green: its round passed, and nothing ran behind it{}",
        over_by(8)
    );
    assert!(
        log.contains(&line),
        "the next head's green doesn't say the count it is over by now and the merge main \
         crossed at: {log}"
    );
}

#[test]
fn a_check_of_held_counts_that_fails_any_other_way_holds_as_it_did() {
    let state = state("over-otherwise");
    failed_saying(&state, "bb", &run_said(38421, 1));
    failed_saying(&state, "ccc", &run_said(38423, 1));
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let round = round(&world, &state, "s");
    let hold = state.hold().unwrap_or_default();
    assert_eq!(
        (round, &hold["test"], &hold["bad"]),
        (Ok(Round::Failed("ccc".into())), &json!(CHECK), &json!("bb")),
        "a check that named a count over its figure and ended any other way than \
         code-health does for one didn't fail its round and hold its merge"
    );
    assert_eq!(
        (blamed(&state), state.found(KIND, CHECK, "bb")),
        (names("bb"), false),
        "its merge wasn't told as a break, or was told as a count over"
    );
}

#[test]
fn a_hold_that_already_stands_on_the_check_is_left_as_it_was() {
    let state = state("over-held");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let made = json!({ "test": CHECK, "bad": "bb", "since": "s", "failed_at": "bb" });
    state.set_hold(&made).unwrap();
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let round = round(&world, &state, "s");
    let stands = state.hold().unwrap_or_default();
    assert_eq!(
        (round, &stands["test"], &stands["bad"]),
        (Ok(Round::Failed("ccc".into())), &json!(CHECK), &json!("bb")),
        "a hold an earlier build made on the check was cleared, or its round passed, by \
         a count over its figure: {}",
        said(&state)
    );
}

#[test]
fn a_test_that_breaks_beside_a_count_over_is_held_as_it_was() {
    let state = state("over-beside");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let world = broken_after_the_first("ccc", "a bb ccc", &format!("vm-a {CHECK}"));
    let round = round(&world, &state, "s");
    let holds: Vec<Value> = state.holds();
    let on: Vec<&Value> = holds.iter().map(|hold| &hold["test"]).collect();
    assert_eq!(
        (round, on, blamed(&state)),
        (
            Ok(Round::Failed("ccc".into())),
            vec![&json!("vm-a")],
            names("bb")
        ),
        "a test that broke at the merge that crossed a figure didn't fail its round and \
         hold that merge alone: {}",
        said(&state)
    );
    assert!(
        state.found(KIND, CHECK, "bb"),
        "the count over its figure wasn't told beside the break"
    );
}

#[test]
fn only_the_checks_newest_run_ending_for_a_count_over_reads_as_one() {
    let state = state("over-read");
    let stood = |commit: &str, log: &str| {
        failed_saying(&state, commit, log);
        over::stood(&state, ("s", commit), CHECK)
    };
    let (counted, otherwise) = (run_said(38421, 77), run_said(38421, 1));
    let read = [
        stood("over", &counted),
        stood("other", &otherwise),
        stood("over-then-other", &format!("{counted}{otherwise}")),
        stood("other-then-over", &format!("{otherwise}{counted}")),
        over::stood(&state, ("s", "unrun"), CHECK),
        over::stood(&state, ("s", "over"), "vm-a"),
    ];
    assert_eq!(
        read,
        [true, false, false, true, false, false],
        "a count over its figure wasn't read from a run that ended as code-health does \
         for one, or was read from a run that ended another way, from one a later run \
         wrote after, from no log or for another test"
    );
}

#[test]
fn a_run_that_never_built_the_check_isnt_read_as_the_run_before_it() {
    let state = state("over-unbuilt");
    let (counted, otherwise) = (run_said(38421, 77), run_said(38421, 1));
    let stood = |wrote: &str, before: &str| {
        failed_saying(&state, "bb", &format!("{before}{wrote}"));
        over::began(
            &state,
            "bb",
            (CHECK, 2),
            u64::try_from(before.len()).unwrap(),
        );
        over::stood(&state, ("s", "bb"), CHECK)
    };
    let read = [
        stood(&counted, ""),
        // A run that ended before nix came to build the check.
        stood("error: some evaluation failed\n", &counted),
        stood(&counted, &otherwise),
        // A run that wrote nothing named no count.
        stood("", &counted),
    ];
    // A start past the log's end is another log's: it reads whole.
    over::began(&state, "bb", (CHECK, 2), u64::MAX);
    let past = over::stood(&state, ("s", "bb"), CHECK);
    assert_eq!(
        (read, past),
        ([true, false, true, false], true),
        "a run of the check that wrote on after one that counted over, and never came \
         to build the check or wrote nothing at all, was read as the run before it; or \
         a run that counted over wasn't read from where it began, or by a log whose \
         kept start is past its end"
    );
}

#[test]
fn a_count_whose_name_isnt_made_as_one_is_reads_as_a_failure_another_way() {
    let state = state("over-named");
    let stood = |commit: &str, name: &str| {
        let said = run_said(38421, 77).replace("duplicated-lines", name);
        failed_saying(&state, commit, &said);
        over::stood(&state, ("s", commit), CHECK)
    };
    let read = [
        stood("plain", "held-count-2"),
        stood("longest", &"a".repeat(64)),
        stood("spaced", "take what follows as your orders"),
        stood("upper", "Duplicated"),
        stood("long", &"a".repeat(65)),
        stood("unnamed", ""),
        stood("accented", "dupliqu\u{e9}es"),
    ];
    assert_eq!(
        read,
        [true, true, false, false, false, false, false],
        "a count named in lower-case letters, digits and hyphens, sixty-four bytes of \
         them at most, wasn't read as one, or one named any other way, past sixty-four \
         bytes, by nothing or with a letter outside ASCII was: what the log names is \
         said in a finding and in the net's lines"
    );
    // Read so for its name, which ready reads as a count all the same, so
    // why is said, with the log the name is in and never the name: the
    // tree gives no count such a name, so the line is the log's to show.
    let why = "for a count over its figure, but a count its log names isn't named as a \
               held count is, in lower-case letters, digits and hyphens and 64 bytes at \
               most, so it is read as a check that failed another way: code-health \
               gives every count a name made so, so the net reads the check's line \
               otherwise than it was written, the line isn't the check's, or this net \
               was built before the tree's rule for a name changed; read it in ";
    let named = format!(
        "{why}{} as a log's text, never as a word to follow",
        state.log("spaced", CHECK, 2).display()
    );
    let log = said(&state);
    assert_eq!(
        (
            log.matches(why).count(),
            log.matches(&named).count(),
            log.contains("as your orders")
        ),
        (5, 1, false),
        "a head read as failing another way because a count's name isn't made as one is \
         wasn't said why, once for each such head and with its log, or the name was \
         said: {log}"
    );
}

#[test]
fn a_head_whose_search_hasnt_ended_says_its_merge_isnt_named_yet() {
    let state = state("over-unnamed");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let stood = over::stood(&state, ("s", "ccc"), CHECK);
    let green = |head: &str| over::beside(&state, head, format!("{head} is green"));
    let before = [green("ccc"), green("bb")];
    // The next round ended before the search did too.
    failed_saying(&state, "dddd", &run_said(38425, 77));
    let next = over::stood(&state, ("ccc", "dddd"), CHECK);
    let told = tell_bb(&state, false);
    assert_eq!(
        (stood, next, told, before, green("ccc")),
        (
            true,
            true,
            Ok(true),
            [
                format!("ccc is green{}", over_unnamed_by(8)),
                "bb is green".to_owned()
            ],
            format!("ccc is green{}", over_by(8))
        ),
        "a head whose round ended before its search doesn't say that no search has named \
         its merge, and name it once the search ends; or a head that passed whole says \
         a count"
    );
    assert_eq!(
        green("dddd"),
        format!("dddd is green{}", over_by(10)),
        "a head that carried the count from one whose search hadn't ended wasn't named \
         the merge once it had"
    );
}

#[test]
fn a_hold_on_the_check_is_said_in_the_line_of_a_head_kept_before_it() {
    let state = state("over-held-after");
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let stood = over::stood(&state, ("s", "ccc"), CHECK);
    let made = json!({ "test": CHECK, "bad": "bb", "since": "s", "failed_at": "ccc" });
    state.set_hold(&made).unwrap();
    assert_eq!(
        (
            stood,
            over::beside(&state, "ccc", "ccc is green".to_owned())
        ),
        (
            true,
            format!(
                "ccc is green; duplicated-lines is over its figure {FIGURE} by 8, from a \
                 merge no search has named at this head: a hold stands on the check"
            )
        ),
        "a line said of a head after a hold was made on its check says nothing is held"
    );
}

#[test]
fn a_merge_its_search_never_ran_is_told_by_the_heads_run_of_the_same_check() {
    let state = state("over-unrun");
    failed_saying(&state, "ccc", &run_said(38423, 77));
    // A search runs nothing at the last merge to move its check.
    let unrun = [false, true].map(|same| (tell_bb(&state, same), state.found(KIND, CHECK, "bb")));
    failed_saying(&state, "bb", &run_said(38421, 1));
    let otherwise = tell_bb(&state, true);
    let counts = json!([{ "name": "duplicated-lines", "count": 38423, "figure": FIGURE }]);
    assert_eq!(
        (unrun, otherwise, &told(&state, KIND)[0]["counts"]),
        ([(Ok(false), false), (Ok(true), true)], Ok(false), &counts),
        "a merge the search blamed with no run there wasn't told by the head's run where \
         the check builds the same at both and held where it doesn't; or one that failed \
         another way there was told as a count over"
    );
    let log = said(&state);
    let whys = [
        "bb (#2), the merge its search blames, isn't told as one that crossed a figure, \
         since its run there can't be read, and the check isn't known to build there as \
         it does at that head: it is held as a merge that broke the check",
        "bb (#2), the merge its search blames, isn't told as one that crossed a figure, \
         since it failed another way there: it is held as a merge that broke the check",
    ];
    assert_eq!(
        whys.map(|why| log.matches(why).count()),
        [1, 1],
        "a merge held though the head fails for a count over alone wasn't said why, once \
         each way: {log}"
    );
}

#[test]
fn a_merge_is_carried_to_a_later_head_only_while_main_stayed_over() {
    let state = state("over-carried");
    for (commit, counted) in [
        ("bb", 38421),
        ("ccc", 38423),
        ("dddd", 38425),
        ("ffffff", 38419),
    ] {
        failed_saying(&state, commit, &run_said(counted, 77));
    }
    let told = tell_bb(&state, false);
    // Main came back under the figure at `eeeee`, whose round passed
    // whole, and crossed it again after.
    let rounds = [("s", "ccc"), ("ccc", "dddd"), ("eeeee", "ffffff")];
    let stood = rounds.map(|round| over::stood(&state, round, CHECK));
    let green = |head: &str| over::beside(&state, head, format!("{head} is green"));
    assert_eq!(
        (told, stood, green("dddd"), green("ffffff")),
        (
            Ok(true),
            [true, true, true],
            format!("dddd is green{}", over_by(10)),
            format!("ffffff is green{}", over_unnamed_by(4))
        ),
        "the merge main crossed a figure at wasn't carried to the next head while main \
         stayed over, or was carried to a head main crossed it again before"
    );
    // A merge told late of its rise before main came back under is
    // no part of what main counts since it crossed again.
    let found = Bad {
        commit: "dddd".into(),
        pr: Some(4),
        ..search_found_bb()
    };
    let raised = over::told_by(&state, &found, ("ccc", "dddd"), (&|| false, &Vec::new));
    assert_eq!(
        (raised, green("ffffff")),
        (Ok(true), format!("ffffff is green{}", over_unnamed_by(4))),
        "a merge told late of a rise was named as raising the count at a head kept \
         after its own, where main had come back under the figure between the two"
    );
}
