//! The cases of a main that stood over a held figure before a
//! round's merges, and of what is held, kept and said where the
//! telling of a merge is cut short or can't be kept.

use super::*;

/// A state whose main crossed the figure at `bb` and whose round at
/// `ccc` passed but for it, with the logs of the check's two failed
/// runs at `dddd`, the next head, each holding `at_dddd`.
pub(super) fn passed_at_ccc(name: &str, at_dddd: &str) -> Scratch {
    let (state, world) = crossed_at_bb(name);
    round(&world, &state, "s").unwrap();
    failed_saying(&state, "dddd", at_dddd);
    state
}

/// How many findings say the check failed before a round's merges,
/// and how many checks were listed as quarantined.
fn listed(world: &Stand, state: &State) -> (usize, usize) {
    let listed = world.put_in_quarantine.lock().unwrap().len();
    (told(state, "failed-before").len(), listed)
}

#[test]
fn a_second_figure_crossed_while_the_first_stays_over_is_told_of_its_own_merge() {
    let state = passed_at_ccc("over-second", &run_counting(38423, 51420, 77));
    let world = on_to_dddd();
    searched(&world, &state, "ccc", "dddd");
    let round = round(&world, &state, "s");
    let log = said(&state);
    let told = told(&state, KIND);
    let second = told.iter().find(|finding| finding["commit"] == "dddd");
    let counts = json!([{ "name": "vm-test-lines", "count": 51420, "figure": VM_FIGURE }]);
    assert_eq!(
        (
            round,
            state.hold(),
            told.len(),
            second.map(|finding| &finding["counts"])
        ),
        (Ok(Round::Passed("dddd".into())), None, 2, Some(&counts)),
        "a merge that took a second count over its figure, while main stood over the \
         first, wasn't told of that count alone, or its round failed or held: {log}"
    );
    let keeper = "vm-test-lines counts 51420, over its figure 51414, from dddd (#4): the \
                  figure's keeper is told and nothing is held";
    let searched = "with vm-test-lines over its figure too, which it didn't at ccc, where it \
                    failed for a count over its figure alone: the merges since are searched \
                    for the one that took it over its figure, and a merge where";
    assert!(
        log.contains(searched),
        "the search past a base that was over didn't say what it looks for: {log}"
    );
    let green = format!(
        "dddd is green: its round passed, and nothing ran behind it; duplicated-lines is \
         over its figure {FIGURE} by 8, from bb (#2), and vm-test-lines is over its \
         figure {VM_FIGURE} by 6, from dddd (#4): each figure's keeper is told and nothing \
         is held"
    );
    assert_eq!(
        (log.matches(keeper).count(), log.contains(&green)),
        (1, true),
        "the second figure's keeper wasn't told in one line, or the head's green doesn't \
         say each count with the merge it is from: {log}"
    );
}

#[test]
fn a_check_that_breaks_another_way_at_a_main_already_over_holds_its_merge() {
    let state = passed_at_ccc("over-then-otherwise", &run_said(38425, 1));
    let world = on_to_dddd();
    let round = round(&world, &state, "s");
    let hold = state.hold().unwrap_or_default();
    assert_eq!(
        (round, &hold["test"], &hold["bad"], listed(&world, &state)),
        (
            Ok(Round::Failed("dddd".into())),
            &json!(CHECK),
            &json!("dddd"),
            (0, 0)
        ),
        "a merge that broke the check another way, at a main that stood over a figure, \
         wasn't held, or the check was listed as one that failed before it: {}",
        said(&state)
    );
    let searched = "are searched for the one that broke it, and a merge where";
    assert_eq!(
        (blamed(&state), said(&state).contains(searched)),
        (names("dddd"), true),
        "the merge that broke the check wasn't the one told as breaking it, or the search \
         didn't say it looks for one that broke it"
    );
}

#[test]
fn a_main_still_over_whose_bases_log_is_gone_is_read_by_what_was_kept_of_it() {
    let state = passed_at_ccc("over-aged", &run_said(38423, 77));
    let gone = |commit: &str| {
        for run in 1..=2 {
            fs::remove_file(state.log(commit, CHECK, run)).unwrap();
        }
    };
    gone("ccc");
    let world = on_to_dddd();
    let kept = (
        round(&world, &state, "s"),
        state.hold(),
        listed(&world, &state),
    );
    assert!(
        !state.log("ccc", CHECK, 2).exists(),
        "a run at the base wrote its log again, so the base was read by its log"
    );
    // And with nothing kept of the base either, which is said.
    gone("dddd");
    fs::remove_file(state.root.join("over.json")).unwrap();
    failed_saying(&state, "eeeee", &run_said(38427, 77));
    let world = broken_after_the_first("eeeee", "a bb ccc dddd eeeee", CHECK);
    round(&world, &state, "s").unwrap();
    let log = said(&state);
    let why = "failed at dddd before it, but what it failed for there can't be read, its \
               log being gone and nothing kept of it";
    assert_eq!(
        (kept, listed(&world, &state).0, log.contains(why)),
        ((Ok(Round::Passed("dddd".into())), None, (0, 0)), 1, true),
        "a main that stayed over a figure past its base's log was listed as red before \
         its merges, though the counts it was over were kept; or one with nothing kept \
         of its base wasn't listed so, saying why: {log}"
    );
}

#[test]
fn a_hold_its_search_makes_while_the_round_goes_fails_the_round() {
    let state = state("over-held-meanwhile").at_once(1);
    failed_saying(&state, "ccc", &run_said(38423, 77));
    // The search for the merge ended in a hold, as one that couldn't
    // read the merge's count does, while the round's other test ran.
    let made = json!({ "test": CHECK, "bad": "bb", "since": "s", "failed_at": "bb" });
    let world = Stand {
        head: "ccc".into(),
        merges: names("a bb ccc"),
        changed: changed(&format!("{CHECK} vm-b")),
        as_it_builds: Some(made_at_the_third_build(&state, &made)),
        ..Stand::default()
    }
    .exits("ccc", CHECK, &[1, 1]);
    let settler = Settler::new(&world, &state);
    let round = round_beside(&world, &state, "s", &settler);
    let log = said(&state);
    assert_eq!(
        (
            round,
            state.hold().map(|hold| hold["fails_at"].clone()),
            log.contains("ccc passed")
        ),
        (Ok(Round::Failed("ccc".into())), Some(json!("ccc")), false),
        "a round whose own search held the check while it went passed all the same, \
         beside the hold, or left the failure at its head out of the hold: {log}"
    );
}

#[test]
fn a_keepers_line_cut_off_after_its_finding_is_said_when_the_search_settles_again() {
    let state = state("over-cut-short");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    // A net stopped with the finding written and the line unsaid.
    let finding = json!({ "kind": KIND, "test": CHECK, "commit": "bb", "owner_pr": 2 });
    state.find(&finding).unwrap();
    let told = [(); 2].map(|()| tell_bb(&state, false));
    let line = "duplicated-lines counts 38421, over its figure 38415, from bb (#2): the \
                figure's keeper is told and nothing is held";
    let log = said(&state);
    assert_eq!(
        (told, log.matches(line).count()),
        ([Ok(true), Ok(true)], 1),
        "the figure's keeper wasn't told, once, by a search that settled again after a \
         net was stopped between the finding and the line: {log}"
    );
}

#[test]
fn status_names_a_head_that_passed_but_for_a_count_with_the_count() {
    let (state, world) = crossed_at_bb("over-status");
    round(&world, &state, "s").unwrap();
    assert_eq!(
        [
            over::in_status(&state, "ccc"),
            over::in_status(&state, "bb")
        ],
        [format!("ccc but {}", &over_by(8)[2..]), "bb".to_owned()],
        "what status names a head by doesn't say the count it passed but for after the \
         head, or says one of a head that passed whole"
    );
}

#[test]
fn a_merge_whose_crossing_cant_be_kept_is_held_as_any_that_broke_a_check() {
    let state = state("over-unkept");
    failed_saying(&state, "bb", &run_said(38421, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    fs::create_dir_all(state.root.join("over.json")).unwrap();
    let stood = over::stood(&state, ("s", "ccc"), CHECK);
    let told = tell_bb(&state, false);
    let log = said(&state);
    let why = "since that it crossed a figure couldn't be kept";
    assert_eq!(
        (
            stood,
            told,
            state.found(KIND, CHECK, "bb"),
            log.contains(why)
        ),
        (false, Ok(false), false, true),
        "with a file that can't be kept, the head's round passed, or its merge was told \
         as crossing a figure, or wasn't left to be held with the reason said: {log}"
    );
}

#[test]
fn a_file_that_doesnt_read_is_said_as_it_is_written_anew() {
    let state = state("over-unread");
    failed_saying(&state, "ccc", &run_said(38423, 77));
    fs::write(state.root.join("over.json"), "not what is kept\n").unwrap();
    let stood = over::stood(&state, ("s", "ccc"), CHECK);
    let log = said(&state);
    assert_eq!(
        (
            stood,
            log.contains("over.json doesn't read as what the net keeps")
        ),
        (true, true),
        "an over.json that doesn't read was written over without a word: {log}"
    );
    // One that holds what isn't text is no file not written yet.
    let state = super::state("over-unread-bytes");
    failed_saying(&state, "ccc", &run_said(38423, 77));
    fs::write(state.root.join("over.json"), [0xff, 0xfe, b'{', b'}']).unwrap();
    let stood = over::stood(&state, ("s", "ccc"), CHECK);
    let log = said(&state);
    assert_eq!(
        (
            stood,
            log.contains("over.json doesn't read as what the net keeps")
        ),
        (true, true),
        "an over.json that holds what isn't text was written over without a word: {log}"
    );
}

#[test]
fn a_quick_look_tells_the_merge_that_crossed_a_figure_and_holds_nothing() {
    let state = state("over-quick");
    state.set_heads("s", "s").unwrap();
    failed_saying(&state, "bb", &run_said(38423, 77));
    failed_saying(&state, "ccc", &run_said(38423, 77));
    let world = broken_after_the_first("ccc", "a bb ccc", CHECK);
    let looked = quick(&world, &state);
    let told = told(&state, KIND);
    assert_eq!(
        (
            looked,
            state.hold(),
            told.len(),
            told.first().map(|finding| &finding["commit"])
        ),
        (Some("ccc".into()), None, 1, Some(&json!("bb"))),
        "a quick look that met a main over a figure didn't tell the merge that crossed \
         it once, or held switches for it: {}",
        said(&state)
    );
}
