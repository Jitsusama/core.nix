//! The cases of a head judged by its own rise: which rise fits which
//! room, what each is told, what is read of a count no line names,
//! and what is built and asked before any of it is believed.

use std::cell::RefCell;
use std::cmp::Ordering;

use super::*;

/// Origin's main as it stands, in these cases.
const MAIN: &str = "ad3649035f74fd962da73d9bbfdcc1b64741c785";

/// The main the head's gate was joined on.
const JOIN: &str = "0df854d3adcda4a6acc3747fc9783c35b88fc1e6";

/// The main the other gate of a head of two gates was joined on.
const OTHER: &str = "c1f196e2d5f5870baa904460c7ffa752caa1196d";

/// What the head lands on origin's main as.
const LANDS: &str = "60bcdfc33512588ff95c36c96918debd1482a63a";

/// The figure repeated lines are held at, as on 17 December.
const FIGURE: u64 = 38415;

/// The count these cases move.
const REPEATED: &str = "duplicated-lines";

/// What nix says of the check built alone at a merge that counts
/// `repeated` lines, its builder ending with `code`.
fn nix_said(repeated: u64, code: u32) -> String {
    format!(
        "exit status: 1, saying:\nerror: Cannot build \
         '/nix/store/a-no-change-raises-a-held-count.drv'.\n       Reason: builder failed \
         with exit code {code}.\n       Last 4 log lines:\n       > {REPEATED}: {repeated} \
         now, held at {FIGURE}. Fold what this change adds to it.\n       > vm-test-lines: \
         50983 now, under its held 51414.\n       > \u{2715} a count is above the figure \
         it's held at\n       >   each is named above"
    )
}

/// The check's log at a commit that counts `repeated` lines: a line
/// of them under the figure or over it, and none at it.
fn log(repeated: u64) -> String {
    let line = match repeated.cmp(&FIGURE) {
        Ordering::Less => format!("{REPEATED}: {repeated} now, under its held {FIGURE}.\n"),
        Ordering::Equal => String::new(),
        Ordering::Greater => format!("{REPEATED}: {repeated} now, held at {FIGURE}.\n"),
    };
    format!("{line}vm-test-lines: 50983 now, under its held 51414.\n")
}

/// The figure the trees of these cases hold repeated lines at:
/// origin's main's and those of the mains a gate was joined on, and
/// no other commit's, so a figure asked of another commit is none.
fn figures(at: &str, name: &str) -> Option<u64> {
    (name == REPEATED && [MAIN, JOIN, OTHER].contains(&at)).then_some(FIGURE)
}

/// A head whose rise wasn't weighed for what the check said at `at`,
/// which is `which` commit, of the count the merge holds at `figure`.
fn unread(which: &str, at: &str, figure: u64) -> Judged {
    Judged::Unread(format!(
        "what the check of held counts said at {}, {which}, gives no count of \
         duplicated-lines held at {figure}, the figure the merge holds it at",
        &at[..12]
    ))
}

/// What the main a head's gate was joined on is called.
const ITS: &str = "the main its gate was joined on";

/// What the check said at the commit `at`.
fn there<'a>(at: &'a str, said: &'a str) -> There<'a> {
    There { at, said }
}

/// How a head stands whose merge counts `merged` repeated lines,
/// where origin's main counts `mains` and the main its gate was
/// joined on counted `joined`.
fn stands(merged: u64, mains: u64, joined: u64) -> Judged {
    let (at_main, at_join) = (log(mains), log(joined));
    let (main, join) = (there(MAIN, &at_main), there(JOIN, &at_join));
    judged(&nix_said(merged, 77), &main, &[join], &figures)
}

/// A rise told as today, against the room origin's main has.
fn told(rise: &str, room: &str) -> Judged {
    Judged::Short(format!(
        "{REPEATED} rises by {rise} at the merge, and {room}"
    ))
}

// As on the night of 16 December: main stood two under the figure, and
// heads whose rise of eight or nine fitted the room when their gate
// was joined were refused, other merges having taken it meanwhile.
#[test]
fn a_rise_that_fitted_at_its_gates_main_merges_though_other_merges_took_the_room() {
    assert_eq!(
        stands(38421, 38413, 38406),
        Judged::Fits(
            "duplicated-lines rises by 8 with this head, from 38413 at origin's main to \
             38421 at the merge, 6 over the figure 38415, and merges all the same: its \
             rise fits the room of 9 at 0df854d3adcd, the main its gate was joined on, \
             the figure less the 38406 counted there. Main counts over a figure from \
             this merge until a fold or the figure's keeper brings it back under, and \
             the fold of what this head adds is its writer's to cut: put it up as a \
             change after this merge"
                .to_owned()
        ),
        "a head whose rise of 8 fitted the room of 9 at its gate's main was held to the \
         room of 2 origin's main has now, or wasn't told so, or wasn't told that the \
         fold that brings main back under is its own writer's"
    );
}

#[test]
fn a_head_on_a_main_already_over_merges_only_where_its_rise_fitted_at_its_join() {
    assert!(
        matches!(stands(38428, 38420, 38406), Judged::Fits(_)),
        "a rise of 8 that fitted the room of 9 at its gate's main was refused behind a \
         main other heads' rises took over the figure"
    );
    assert!(
        matches!(stands(38429, 38420, 38406), Judged::Fits(told) if told.contains(
            "rises by 9 with this head"
        ) && told.contains("fits the room of 9 at 0df854d3adcd")),
        "a rise of 9 that filled the room of 9 at its gate's main was refused"
    );
    assert_eq!(
        stands(38430, 38420, 38406),
        Judged::Short(
            "duplicated-lines rises by 10 with this head, from 38420 at origin's main to \
             38430 at the merge, and the room was 9 at 0df854d3adcd, the main its gate \
             was joined on, the figure 38415 less the 38406 counted there: fold 1 of \
             what it adds, or more"
                .to_owned()
        ),
        "a rise of 10 past the room of 9 at its gate's main merged, or wasn't told \
         that room and what to fold"
    );
    assert_eq!(
        stands(38428, 38420, 38416),
        told(
            "8 with this head, from 38420 at origin's main to 38428",
            "there is no room, main's count being at the figure 38415 or over it: fold \
             all 8"
        ),
        "a head whose gate was joined on a main already over had room"
    );
}

#[test]
fn a_rise_that_fits_neither_room_is_told_the_larger_of_the_two() {
    assert_eq!(
        stands(38419, 38410, 38413),
        told(
            "9 with this head, from 38410 at origin's main to 38419",
            "the room is 5, the figure 38415 less main's count: fold 4 of what it adds, \
             or more"
        ),
        "a head whose gate's main had less room than origin's main has now wasn't told \
         the room it can fold to"
    );
}

// The check says nothing of a count that stands at its figure, and on
// a night main hovers at one it stands there one ask in ten.
#[test]
fn a_count_no_line_names_stands_at_the_figure_its_tree_holds_it_at() {
    assert!(
        matches!(stands(38423, 38415, 38406), Judged::Fits(told) if told.contains(
            "rises by 8 with this head, from 38415 at origin's main to 38423"
        )),
        "a main that stands at its figure wasn't read as counting it"
    );
    assert_eq!(
        stands(38420, 38412, 38415),
        told(
            "8 with this head, from 38412 at origin's main to 38420",
            "the room is 3, the figure 38415 less main's count: fold 5 of what it adds, \
             or more"
        ),
        "a gate's main that stood at its figure wasn't read as having no room"
    );
    let (at_main, at_join) = (log(38415), log(38406));
    let (main, join) = (there(MAIN, &at_main), there(JOIN, &at_join));
    assert_eq!(
        judged(&nix_said(38423, 77), &main, &[join], &|_, _| None),
        unread("origin's main", MAIN, FIGURE),
        "a count no line names was read at a commit whose tree holds it at no figure"
    );
}

#[test]
fn a_head_of_two_gates_is_held_to_the_lesser_of_their_rooms() {
    let (at_main, roomy, tight) = (log(38413), log(38406), log(38412));
    let joins = [there(JOIN, &roomy), there(OTHER, &tight)];
    assert_eq!(
        judged(
            &nix_said(38421, 77),
            &there(MAIN, &at_main),
            &joins,
            &figures
        ),
        Judged::Short(
            "duplicated-lines rises by 8 with this head, from 38413 at origin's main to \
             38421 at the merge, and the room was 3 at c1f196e2d5f5, the main its gate \
             was joined on, the figure 38415 less the 38412 counted there: fold 5 of \
             what it adds, or more"
                .to_owned()
        ),
        "a head joined on two mains was given the larger of their rooms"
    );
}

#[test]
fn a_head_that_cant_be_read_against_its_gates_main_is_judged_as_it_was() {
    let moved = log(38406).replace("38415", "38115");
    let over_both = nix_said(38421, 77).replace(
        "vm-test-lines: 50983 now, under its held",
        "vm-test-lines: 51500 now, held at",
    );
    let lowered = nix_said(38421, 77).replace("held at 38415", "held at 38400");
    let why_not = |why: &str| Judged::Unread(why.to_owned());
    for (why, at_merge, mains, joined, stands) in [
        (
            "whose gate's main holds another figure",
            nix_said(38421, 77),
            log(38413),
            Some(moved),
            unread(ITS, JOIN, FIGURE),
        ),
        (
            "whose gate's main's log counts nothing",
            nix_said(38421, 77),
            log(38413),
            Some("built\n".to_owned()),
            unread(ITS, JOIN, FIGURE),
        ),
        (
            "behind an origin's main whose log counts nothing",
            nix_said(38421, 77),
            "built\n".to_owned(),
            Some(log(38406)),
            unread("origin's main", MAIN, FIGURE),
        ),
        (
            "with no main its gate was joined on",
            nix_said(38421, 77),
            log(38413),
            None,
            why_not("no main was read as the main its gate was joined on"),
        ),
        (
            "that raises nothing",
            nix_said(38420, 77),
            log(38420),
            Some(log(38406)),
            why_not("it raises no count that is over its figure at the merge"),
        ),
        // The head puts the figure back to what its gate's main held
        // it at, after main moved it: its merge and its gate's main
        // agree, and only origin's main says otherwise.
        (
            "that moved the figure back to its gate's main's",
            lowered,
            log(38413),
            Some(log(38390).replace("38415", "38400")),
            unread("origin's main", MAIN, 38400),
        ),
        (
            "that puts a second count over, past any room",
            over_both,
            log(38413),
            Some(log(38406)),
            Judged::Short(
                "vm-test-lines rises by 517 with this head, from 50983 at origin's main \
                 to 51500 at the merge, and the room is 431, the figure 51414 less \
                 main's count: fold 86 of what it adds, or more"
                    .to_owned(),
            ),
        ),
    ] {
        let joins: Vec<There> = joined.iter().map(|said| there(JOIN, said)).collect();
        let main = there(MAIN, &mains);
        assert_eq!(
            judged(&at_merge, &main, &joins, &figures),
            stands,
            "a head {why} merged over a figure, or wasn't told what kept its rise from \
             being weighed"
        );
    }
}

#[test]
fn only_a_builder_that_ends_as_code_health_does_for_a_count_failed_for_one() {
    let older = "error: builder for '/nix/store/a-b.drv' failed with exit code 77;\n";
    for (said, over) in [
        (nix_said(38421, 77), true),
        (older.to_owned(), true),
        (nix_said(38421, 1), false),
        (nix_said(38421, 770), false),
        (
            "       > Reason: builder failed with exit code 77.\n".to_owned(),
            false,
        ),
    ] {
        assert_eq!(
            ended_over(&said),
            over,
            "a build was read as failing for a count over, or as not, wrongly: {said}"
        );
    }
}

#[test]
fn a_figure_is_read_from_the_first_line_of_the_trees_file_that_holds_it() {
    let text = "# duplicated-lines = 5;\n{\n  held = {\n    duplicated-lines = 38415;\n    \
                suppressions = 695;\n  };\n  setOn = {\n    duplicated-lines = \
                \"2026-12-18\";\n  };\n}\n";
    assert_eq!(
        [REPEATED, "suppressions", "vm-test-lines", "duplicated"].map(|name| figure_in(text, name)),
        [Some(38415), Some(695), None, None],
        "a figure wasn't read from its line, or one was read from a comment, a day or \
         another count's line"
    );
}

/// What a machine answers a weighing of a head's own rise.
struct Machine {
    /// What building the other checks at the merge comes to.
    rest: Result<(), Unbuilt>,
    /// What building the check of held counts alone there comes to.
    alone: Result<(), Unbuilt>,
    /// The mains the head's gates were joined on, or why none is read.
    joined: Result<Vec<String>, String>,
    /// What the main its gate was joined on counted, where nix says.
    counted: Option<u64>,
}

/// A build that failed saying `said`, a builder having failed.
fn failed(said: String) -> Result<(), Unbuilt> {
    Err(Unbuilt {
        said,
        ended: Ended::Builder(1),
    })
}

/// A machine where a head's rise of 8 fits the room of 9 at the main
/// its gate was joined on, and origin's main has room for 2.
fn fitting() -> Machine {
    Machine {
        rest: Ok(()),
        alone: failed(nix_said(38421, 77)),
        joined: Ok(vec![JOIN.to_owned()]),
        counted: Some(38406),
    }
}

/// What stands among the lines said for a no marked as learning
/// nothing of its head.
const UNJUDGED: &str = "(marked as a no that learnt nothing of the head)";

/// A refusal that quotes what nix said of a merge counting 38421.
fn refusal() -> String {
    format!(
        "the checks that judge the whole tree weren't built at what aaaaaaaaaaaa merged \
         into origin's main, bbbbbbbbbbbb, lands as: {}\naaaaaaaaaaaa can't merge as it \
         stands: where one of the checks failed, take origin/main in, mend it there and \
         ask again",
        nix_said(38421, 77)
    )
}

/// The refusal as it ended before a gate's main was read.
fn as_it_was() -> String {
    format!(
        "{}; duplicated-lines rises by 8 with this head, from 38413 at origin's main to \
         38421 at the merge, and the room is 2, the figure 38415 less main's count: fold \
         6 of what it adds, or more",
        refusal()
    )
}

/// What `fitted_by` answers `refused` on `machine`, with each build
/// it asked for and each line it said, the last of them `UNJUDGED`
/// where the no was marked as learning nothing of the head.
fn weighed(refused: String, machine: &Machine) -> (Result<(), String>, Vec<String>, Vec<String>) {
    let (built, said) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let asks = Asks {
        build: &|at, checks| {
            built
                .borrow_mut()
                .push(format!("{at} {}", checks.join(" ")));
            if checks == [CHECK] {
                machine.alone.clone()
            } else {
                machine.rest.clone()
            }
        },
        // A count is read at the commit it was asked of, and no other.
        logged: &|at| match at {
            MAIN => Some(log(38413)),
            JOIN => machine.counted.map(log),
            OTHER => Some(log(38412)),
            _ => None,
        },
        held: &figures,
        joined: &|| machine.joined.clone(),
        say: &|line| said.borrow_mut().push(line.to_owned()),
        unjudged: &|| said.borrow_mut().push(UNJUDGED.to_owned()),
    };
    let answer = fitted_by(refused, (LANDS, MAIN), &["a", CHECK, "b"], &asks);
    (answer, built.into_inner(), said.into_inner())
}

#[test]
fn a_merge_that_fails_for_a_count_alone_is_weighed_by_the_heads_own_rise() {
    let (answer, built, said) = weighed(refusal(), &fitting());
    assert_eq!(
        (answer, built),
        (
            Ok(()),
            vec![
                format!("{LANDS} a b"),
                format!("{LANDS} no-change-raises-a-held-count")
            ]
        ),
        "a head whose rise fitted at its gate's main was refused, or the other checks \
         weren't built without the count's, and it alone, at what the head lands as"
    );
    let [before, beside] = said.as_slice() else {
        panic!("a line before the builds and one beside the yes weren't said: {said:?}");
    };
    assert!(
        before.starts_with("the merge fails for a held count, so it is built there twice")
            && beside.starts_with("duplicated-lines rises by 8 with this head")
            && beside.contains("fits the room of 9 at 0df854d3adcd"),
        "what is built and why, or the rise and its room, wasn't said: {said:?}"
    );
}

#[test]
fn a_rise_past_the_room_at_its_gates_main_ends_the_refusal_with_that_room() {
    let tight = Machine {
        counted: Some(38410),
        ..fitting()
    };
    let (answer, _, _) = weighed(refusal(), &tight);
    assert_eq!(
        answer,
        Err(format!(
            "{}; duplicated-lines rises by 8 with this head, from 38413 at origin's main \
             to 38421 at the merge, and the room was 5 at 0df854d3adcd, the main its gate \
             was joined on, the figure 38415 less the 38410 counted there: fold 3 of what \
             it adds, or more",
            refusal()
        )),
        "a head whose rise of 8 fitted neither the room of 5 at its gate's main nor the \
         2 origin's main has merged, or wasn't told the larger room"
    );
    // Each gate's main is read by its own log: the second has room
    // for 3, and the first's 9 is no room of the second's.
    let two = Machine {
        joined: Ok(vec![JOIN.to_owned(), OTHER.to_owned()]),
        ..fitting()
    };
    let (answer, _, _) = weighed(refusal(), &two);
    assert_eq!(
        answer,
        Err(format!(
            "{}; duplicated-lines rises by 8 with this head, from 38413 at origin's main \
             to 38421 at the merge, and the room was 3 at c1f196e2d5f5, the main its gate \
             was joined on, the figure 38415 less the 38412 counted there: fold 5 of what \
             it adds, or more",
            refusal()
        )),
        "a head of two gates merged by the roomier main's room, or one gate's main was \
         read by the other's log"
    );
}

/// Why a rise wasn't weighed, as `said` holds it: each line but the
/// one said before the builds, without how such a line opens.
fn whys(said: &[String]) -> Vec<&str> {
    let opens = "this head's own rise wasn't weighed against the room at the main its gate \
                 was joined on: ";
    said.iter()
        .filter(|line| !line.starts_with("the merge fails for a held count"))
        .map(|line| line.strip_prefix(opens).unwrap_or(line))
        .collect()
}

/// A build that ended as `ended`, saying nothing of its checks.
fn cut(ended: Ended) -> Result<(), Unbuilt> {
    Err(Unbuilt {
        said: "nothing".to_owned(),
        ended,
    })
}

/// Holds each of `rows` to a refusal as it was: a machine, with why
/// it is one, how many builds it takes to know, and what is said of
/// why the head's own rise wasn't weighed.
fn refused_as_it_was(rows: Vec<(&str, Machine, usize, Vec<&str>)>) {
    for (why, machine, builds, said) in rows {
        let (answer, built, lines) = weighed(refusal(), &machine);
        assert_eq!(
            (answer, built.len(), whys(&lines)),
            (Err(as_it_was()), builds, said),
            "a head {why} merged, wasn't told the room origin's main has, was built for \
             more or less than it takes to know, or wasn't told why its own rise wasn't \
             weighed, and marked where nothing was learnt of it"
        );
    }
}

// A build stopped at its limit says nothing of a head, and a no that
// says the room and what to fold reads as a rise that fitted none.
#[test]
fn a_weighing_that_couldnt_be_finished_says_so_and_is_marked_as_learning_nothing() {
    refused_as_it_was(vec![
        (
            "whose other checks' build was stopped",
            Machine {
                rest: cut(Ended::Stopped),
                ..fitting()
            },
            1,
            vec![
                UNJUDGED,
                "the build of the other checks at the merge was stopped at its limit",
            ],
        ),
        (
            "whose check of counts was killed as it built alone",
            Machine {
                alone: cut(Ended::Killed),
                ..fitting()
            },
            2,
            vec![
                UNJUDGED,
                "the build of the check of held counts alone at the merge was ended by a \
                 signal",
            ],
        ),
        (
            "whose check of counts nix never began alone",
            Machine {
                alone: cut(Ended::Unrun),
                ..fitting()
            },
            2,
            vec![
                UNJUDGED,
                "the build of the check of held counts alone at the merge wasn't begun, \
                 nix not having run here",
            ],
        ),
        (
            "whose gate's main nix says no log of",
            Machine {
                counted: None,
                ..fitting()
            },
            2,
            vec![
                UNJUDGED,
                "nix said nothing of the check of held counts at 0df854d3adcd, the main \
                 its gate was joined on, by its kept log or by building it there",
            ],
        ),
    ]);
}

#[test]
fn a_merge_that_fails_any_other_way_is_refused_as_it_was() {
    let itself = Err(Unbuilt {
        said: nix_said(38421, 77),
        ended: Ended::Itself,
    });
    let unnamed = "it moves mycelium/, and WRITERS_GATE_OUT names no folder its gate left";
    let another_way = "the build of the check of held counts alone at the merge failed \
                       another way than for a count over its figure";
    refused_as_it_was(vec![
        (
            "that fails another check too",
            Machine {
                rest: failed("a test failed".to_owned()),
                ..fitting()
            },
            1,
            vec![
                "the build of the other checks at the merge failed, so a count isn't all \
                 it fails for",
            ],
        ),
        (
            "whose check of counts ends another way",
            Machine {
                alone: failed(nix_said(38421, 1)),
                ..fitting()
            },
            2,
            vec![another_way],
        ),
        (
            "whose check of counts passes alone",
            Machine {
                alone: Ok(()),
                ..fitting()
            },
            2,
            vec!["the build of the check of held counts alone at the merge passed"],
        ),
        (
            "where nix names no builder that failed",
            Machine {
                alone: itself,
                ..fitting()
            },
            2,
            vec![another_way],
        ),
        (
            "with no main its gate was joined on",
            Machine {
                joined: Err(unnamed.to_owned()),
                ..fitting()
            },
            0,
            vec![unnamed],
        ),
        (
            "whose gate was joined on origin's main as it stands",
            Machine {
                joined: Ok(vec![MAIN.to_owned()]),
                ..fitting()
            },
            0,
            Vec::new(),
        ),
    ]);
    let plain = "git couldn't merge aaaaaaaaaaaa into origin's main".to_owned();
    let (answer, built, said) = weighed(plain.clone(), &fitting());
    assert_eq!(
        (answer, built, said),
        (Err(plain), Vec::new(), Vec::new()),
        "a refusal that names no count was added to, built for or spoken of"
    );
}
