//! What a resume's line says a machine's steps wait on where its plan
//! names no mycelium: the plan a try reads naming one, said of the
//! steps that want leaves and of no step beside them, and only after
//! any wait a stop's record sets, which holds every look back.

use std::fs;

use pineapple::pause::{self, Plan, Took};

use super::super::{machine, plan, resumed, scratch};

/// The step of starts left for want of a mycelium, and of a machine.
const STARTS: &str = "this machine names no mycelium to let agents start";
const THERE: &str = "this machine names no mycelium to reach it";

/// What ends such a wait, after the words that open it.
const NAMED: &str = " until the plan it reads names one that is there: a resume typed here \
     reads the plan anew, the daemon only as it starts";

/// The wait as a line says it again, once it has said that plan.
const SUCH: &str = " until such a plan is read";

const MINUTE: &str = ", tried again each minute";
const UNLISTED: &str =
    "its stop's record wasn't listed and reads as standing, so it holds again once listed";
const LISTS: &str = ", and no look tries again until the stops' folder lists";

/// The undo of `stop` here, left at each step of `failed`.
fn left(stop: &str, failed: &[&str]) -> Took {
    Took {
        machine: "here".to_owned(),
        failed: failed.iter().map(|step| (*step).to_owned()).collect(),
        recorded: false,
        reached: true,
        realm: None,
        stop: stop.to_owned(),
    }
}

#[test]
fn a_want_of_a_mycelium_is_the_wait_said_only_of_the_steps_it_leaves() {
    let alone = format!(", and no try finds one{NAMED}");
    let beside = format!("{MINUTE}, and no try finds a mycelium{NAMED}");
    let in_work = format!("{STARTS} in work");
    let unread = "couldn't read its stop's record, which holds again if it reads as standing: why";
    // Words a node or a machine answered, which open with what
    // couldn't be done, and two that only open as a step does.
    let answered = format!("couldn't let agents start: {STARTS}");
    let there = format!("couldn't resume there: {THERE}");
    let longer = format!("{STARTS} inside");
    let further = format!("{THERE} in work");
    let rows: [(&[&str], &str); 11] = [
        (&[STARTS], &alone),
        (&[&in_work], &alone),
        (&[THERE], &alone),
        (&[STARTS, &in_work], &alone),
        (&["couldn't thaw a.scope: why", STARTS], &beside),
        (&[STARTS, UNLISTED], LISTS),
        (
            &[STARTS, unread],
            ", and no look tries again until that record reads as resumed, or is taken away, \
             which undoes what it holds here",
        ),
        (&[&answered], MINUTE),
        (&[&there], MINUTE),
        (&[&longer], MINUTE),
        (&[&further], MINUTE),
    ];
    for (failed, so) in rows {
        let line = pause::said("resuming", &[left("s1", failed)], None);
        assert_eq!(
            line,
            format!("resuming nothing fully; here {}{so}", failed.join(", ")),
            "a machine's steps are said with the one wait that is so of them: a stop's \
             record that may stand first, then the plan naming a mycelium where each \
             step wants one, and beside the minute's try where only some do; a step \
             that says another's answer waits on no plan"
        );
    }
    let held = [left("s1", &[UNLISTED]), left("s2", &[STARTS])];
    assert_eq!(
        pause::said("resuming", &held, None),
        format!(
            "resuming nothing fully; here {UNLISTED}{LISTS}; here {STARTS}, and no look \
             tries again while a stop's record here is unread or reads as standing"
        ),
        "and another stop's record that holds every undo back is the wait said of it"
    );
    for (act, step, so) in [
        ("stopping", THERE, ", so its agents may run on"),
        ("thawing", STARTS, ""),
    ] {
        assert_eq!(
            pause::said(act, &[left("s1", &[step])], None),
            format!("{act} nothing fully; here {step}{so}"),
            "and only a resume's line says the plan's wait: a stop's or a thaw's \
             ends as it did"
        );
    }
}

#[test]
fn a_resume_under_a_plan_naming_no_mycelium_says_one_wait_of_starts_and_machines() {
    let state = scratch("unnamed-whole");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    // The plan read at the resume names no mycelium, as one changed
    // since the stop, which reached the Mac and refused starts by one.
    let bare = Plan {
        mycelium: None,
        ..plan()
    };
    let took = pause::settle(&bare, &state, "here", 2, &mut here).expect("settles");
    let line = pause::said("resuming", &took, None);
    let wait = format!(", and no try finds one{NAMED}");
    assert!(
        line.ends_with(&format!(
            "; here {STARTS}{wait}; mac {THERE}, and no try finds one{SUCH}"
        )),
        "the starts here and the machine the stop reached are left for the one cause, \
         and each is said to wait on the plan, neither as mended by a try each \
         minute; the plan is said whole once: {line}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_step_that_opens_with_this_machines_own_words_says_them_once() {
    let named = |machine: &str| Took {
        machine: machine.to_owned(),
        ..left("s1", &[STARTS])
    };
    let alone = format!(", and no try finds one{NAMED}");
    assert_eq!(
        pause::said("resuming", &[named(pause::THIS_MACHINE)], None),
        format!("resuming nothing fully; {STARTS}{alone}"),
        "a machine whose name can't be read goes by pineapple's own words, and a step \
         that opens with them isn't said after them as well"
    );
    assert_eq!(
        pause::said(
            "resuming",
            &[named("here"), named(pause::THIS_MACHINE)],
            None
        ),
        format!(
            "resuming nothing fully; here {STARTS}{alone}; 'this machine' {STARTS}, and \
             no try finds one{SUCH}"
        ),
        "a machine with a name is said ahead of the step, as is one beyond it that \
         chose those words for its name, in quotes"
    );
    let beyond = Took {
        machine: pause::THIS_MACHINE.to_owned(),
        ..left("s1", &[THERE])
    };
    assert_eq!(
        pause::said("resuming", &[named(pause::THIS_MACHINE), beyond], None),
        format!(
            "resuming nothing fully; {STARTS}{alone}; this machine {THERE}, and no try \
             finds one{SUCH}"
        ),
        "where this machine's name can't be read, one beyond it that goes by the same \
         words is said ahead of its step still: that step's words are of this \
         machine, and without the name before them nothing on the line would say \
         a second machine is owed its resume"
    );
    // The step as a realm's starts make it, and with another after it.
    let in_work = format!("{STARTS} in work");
    for steps in [&[in_work.as_str()][..], &[STARTS, UNLISTED][..]] {
        let nameless = Took {
            machine: pause::THIS_MACHINE.to_owned(),
            ..left("s1", steps)
        };
        assert_eq!(
            pause::said("resuming", &[nameless], None),
            pause::said("resuming", &[left("s1", steps)], None).replacen("; here ", "; ", 1),
            "the words are said once wherever that step comes first, whatever follows \
             it: {steps:?}"
        );
    }
}

#[test]
fn a_line_cut_where_it_said_the_plan_whole_says_it_whole_of_each_machine() {
    let long = format!("couldn't thaw {}.scope: why", "a".repeat(8_000));
    let thaw = "couldn't thaw a.scope: why";
    let took = [
        left("s1", &[&long, STARTS]),
        left("s1", &[THERE]),
        left("s1", &[thaw]),
    ];
    let line = pause::said("resuming", &took[..2], None);
    assert!(
        !line.contains("such a plan") && line.ends_with(&NAMED[NAMED.len() - 90..]),
        "a cut that takes the first machine's saying of the plan leaves no few \
         words pointing back to it: the last machine says the plan whole, as far \
         as the cut keeps a line's end: {line}"
    );
    // A machine left for another cause after them, so the line's kept
    // end opens inside the second machine's saying of the plan.
    let line = pause::said("resuming", &took, None);
    let end = format!("{}; here {thaw}{MINUTE}", &NAMED[NAMED.len() - 30..]);
    assert!(
        !line.contains("such a plan") && line.ends_with(&end),
        "and so where the cut's kept end opens part-way into a later machine's \
         saying of it: {line}"
    );
}

#[test]
fn the_plan_a_try_must_read_is_said_whole_once_in_a_line_of_many_machines() {
    let thaw = "couldn't thaw a.scope: why";
    let alone = format!(", and no try finds one{NAMED}");
    let beside = format!("{MINUTE}, and no try finds a mycelium{NAMED}");
    let rows: [(&[&[&str]], String); 3] = [
        (
            &[&[THERE], &[thaw, STARTS], &[THERE]],
            format!(
                "here {THERE}{alone}; here {thaw}, {STARTS}{MINUTE}, and no try finds a \
                 mycelium{SUCH}; here {THERE}, and no try finds one{SUCH}"
            ),
        ),
        (
            &[&[thaw, STARTS], &[thaw], &[THERE]],
            format!(
                "here {thaw}, {STARTS}{beside}; here {thaw}{MINUTE}; here {THERE}, and no \
                 try finds one{SUCH}"
            ),
        ),
        (
            &[&[thaw], &[THERE]],
            format!("here {thaw}{MINUTE}; here {THERE}{alone}"),
        ),
    ];
    for (machines, parts) in rows {
        let took: Vec<Took> = machines.iter().map(|failed| left("s1", failed)).collect();
        assert_eq!(
            pause::said("resuming", &took, None),
            format!("resuming nothing fully; {parts}"),
            "the want of a mycelium is one cause for each machine the plan leaves, so \
             the plan a try must read is said whole after the first of them and by \
             a few words after the rest, and a machine left for another cause says \
             its own wait between them"
        );
    }
}
