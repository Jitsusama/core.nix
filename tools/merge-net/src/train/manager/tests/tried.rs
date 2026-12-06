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

// The try of a program its bound found and couldn't run is the one
// thing run under no bound, on the path `ready` waits on. It is
// ended at once and never waited on: with the kill gone, a program
// that hangs when asked its version held its asker for as long as it
// ran, and failed no case. The stand-ins hang so here, at the ask
// and at the start, and each is back well inside their five seconds.
// What a try asks keeps nothing in them, so none is counted as an
// ask or a start.
#[test]
fn a_program_that_hangs_when_tried_holds_no_asker_and_is_kept_as_no_ask() {
    let stand_ins = StandIns::new("tried-hangs", "plain");
    stand_ins.answers_slowly();
    stand_ins.starts_slowly();
    let no_memory = "echo 'timeout: failed to run command: Cannot allocate memory' >&2; exit 126";
    let began = std::time::Instant::now();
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
        began.elapsed() < std::time::Duration::from_secs(4),
        "a try waited on the program it started: {:?}",
        began.elapsed()
    );
    assert!(
        stand_ins.order().is_empty() && stand_ins.heard().is_empty(),
        "a try was kept as an ask or a start: {:?}, {:?}",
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
    assert_eq!(
        BOUND_SAYS,
        format!("{}: ", WITHIN[0]),
        "the bound's own lines aren't told by the name it is run by"
    );
}
