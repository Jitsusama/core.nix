//! What is read of an ask that ended as its bound does when it ran
//! nothing, and the try of a program its bound found and couldn't
//! run.

use super::*;

// `timeout` ends 125 or 126 where it ran nothing, and a program may
// end so itself: one that wraps another, as a fenced shell's
// `systemctl` may, ends 126 where it couldn't invoke what it wraps.
// Read by its ending alone, that was a silence at every ask: told to
// ask again, with nothing to end it, in words untrue of a program
// that ran, and the machine's door, which would have answered, was
// never asked. `timeout` opens each line of its own with its name,
// in whatever language its shell speaks, so an ask whose last line
// doesn't open so ended in its program's words: its refusal, as any
// other ending of it is, and the ask goes on to the machine's door.
#[test]
fn an_ask_that_ended_125_or_126_in_its_programs_own_words_is_refused_and_goes_on() {
    for code in [125, 126] {
        let wraps = format!(
            "case \"$*\" in *--machine=*) exit 0 ;; esac\n\
             echo 'shim: what it wraps is not invocable' >&2; exit {code}"
        );
        let manager = Manager {
            within: &["timeout", "-k", "1", "3"],
            stops_within: &[],
            systemctl: &["/bin/sh", "-c", &wraps, "systemctl"],
            systemd_run: &SYSTEMD_RUN,
            user: Some("1001".to_owned()),
            named: nothing,
        };
        assert_eq!(
            Door::Plain.asked_with(manager.within, manager.systemctl, &SHOW),
            Err(Failed::Refused(
                "shim: what it wraps is not invocable".to_owned()
            )),
            "an ask its program ended {code} in its own words wasn't that program's refusal"
        );
        assert_eq!(
            manager.reached(&SHOW),
            Ok((Door::Machine("1001".to_owned()), String::new())),
            "an ask its program ended {code} itself didn't go on to the machine's door"
        );
    }
}

// A wrapper ends 126 in its own words for every start of what it
// wraps that failed, one for no memory among them, which passes.
// Held when it was read by its ending alone, it is now the refusal
// its words make it, and its asker goes on to the machine's door and
// may be told to ask from another shell for a want that would have
// passed. That is taken knowingly: such a wrapper's other endings
// for the same want were always a refusal, and a hold with nothing
// to end it is the worse of the two.
#[test]
fn a_wrappers_own_126_for_a_want_that_passes_is_knowingly_its_refusal() {
    let no_memory = "env: 'bash': Cannot allocate memory";
    assert_eq!(
        refusal("systemctl", &ended(126, &format!("{no_memory}\n"))),
        Failed::Refused(no_memory.to_owned()),
        "a wrapper that ended 126 in its own words, for a want that passes, was held"
    );
}

// The try of a program its bound found and couldn't run is the one
// thing run under no bound, on the path `ready` waits on. It is
// ended at once and never waited on: with the kill gone, a program
// that hangs when asked its version held its asker for as long as it
// ran, and failed no case. The stand-ins hang so here, at the ask
// and at the start, and keep that they were waited out: a try that
// waits finds each has, five seconds on, and one that ends them at
// once finds neither, whatever the clock says on a busy host.
#[test]
fn a_program_that_hangs_when_tried_holds_no_asker() {
    let stand_ins = StandIns::new("tried-hangs", "plain");
    stand_ins.answers_slowly();
    stand_ins.starts_slowly();
    let no_memory = "echo 'timeout: failed to run command: Cannot allocate memory' >&2; exit 126";
    let (asked, started) = stand_ins.within(
        &["/bin/sh", "-c", no_memory, "timeout"],
        nothing,
        |manager| {
            (
                manager.reached(&SHOW),
                manager.started(&Door::Plain, Path::new("/fenced/net"), &unit()),
            )
        },
    );
    assert!(
        matches!(&asked, Err(Failed::Silent(_))) && matches!(&started, Err(Failed::Silent(_))),
        "a program that starts wasn't held as the bound's ending said: {asked:?}, {started:?}"
    );
    assert!(
        !stand_ins.waited_out(),
        "a try waited on the program it started until it had hung its time out"
    );
}

// A try asks a program its version and no more: none of a door's
// words, so no manager is asked anything by it. The stand-ins keep
// nothing of such an ask, so a try that outran its kill is counted
// as no ask and no start by a case that counts them, and switches
// nothing that waits on a start tried. Each stand-in's try is run
// here to its end, where the kill of a real one nearly always lands
// before a stand-in keeps anything, and showed nothing either way.
#[test]
fn a_try_asks_its_program_its_version_alone_and_the_stand_ins_keep_nothing_of_it() {
    let stand_ins = StandIns::new("tried-kept", "plain");
    let ended = stand_ins.with(nothing, |manager| {
        [manager.systemctl, manager.systemd_run]
            .map(|program| trial(program).and_then(|mut tried| tried.status().ok()))
            .map(|ended| ended.is_some_and(|ended| ended.success()))
    });
    assert!(
        ended == [true, true]
            && stand_ins.asked().is_empty()
            && stand_ins.order().is_empty()
            && stand_ins.heard().is_empty(),
        "a try run to its end ended badly, or was kept as an ask or a start: {ended:?}, \
         {:?}, {:?}",
        stand_ins.order(),
        stand_ins.heard()
    );
    let asked = trial(&["systemctl", "--user"]).map(|asked| {
        let words: Vec<_> = asked.get_args().map(OsString::from).collect();
        (asked.get_program().to_owned(), words)
    });
    assert_eq!(
        asked,
        Some((
            "systemctl".into(),
            vec!["--user".into(), "--version".into()]
        )),
        "a try asked its program more than its version, or another program"
    );
}

// What tells the bound's own lines is held to the name the bound is
// run by: run by a path or as another program, each line it says of
// itself would read as the program's own, and every failure of the
// bound a refusal. This holds two words together and no more. That
// GNU's `timeout` opens its 126 line so is held by the cases that
// run it over a file; its 125 line, by a stand-in's echo alone.
#[test]
fn the_bounds_own_lines_are_told_by_the_name_it_is_run_by() {
    assert_eq!(
        BOUND_SAYS,
        format!("{}: ", WITHIN[0]),
        "the bound's own lines aren't told by the name it is run by"
    );
}
