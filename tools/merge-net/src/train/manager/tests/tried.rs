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
            within: &WITHIN,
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
// passed. Where that door answers, as it may an asker no fence
// keeps from its own bus once the memory is back, its train is
// started through it and told that asker's temporary folder and git
// configuration, as a fenced asker's is. Both are taken knowingly:
// such a wrapper's other endings for the same want were always a
// refusal and went the same two ways, and a hold with nothing to
// end it is the worse.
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
// and at the start, and each keeps that it was waited out: a try
// that waits finds it has, five seconds on, and one that ends them
// at once finds neither, short of a host that stalls it those five
// seconds between its start of one and its kill. A wait shorter
// than that isn't seen. Tried alone, each is ended by the kill and
// waited on until it has ended: with the wait gone a child was left
// behind, and with both gone the mark was kept only once this case
// had ended, and neither failed a case.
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
        stand_ins.waited_out().is_empty(),
        "a try waited on the program it started until it had hung its time out: {:?}",
        stand_ins.waited_out()
    );
    let ended = stand_ins.with(nothing, |manager| {
        [manager.systemctl, manager.systemd_run].map(tried)
    });
    let signals = ended.each_ref().map(|ended| {
        let ended = ended.as_ref().ok().copied().flatten();
        ended.and_then(|ended| ended.signal())
    });
    assert_eq!(
        signals,
        [Some(KILLED), Some(KILLED)],
        "a try wasn't ended by the kill, or wasn't waited on until it had ended: {ended:?}"
    );
}

// The case above reads only that no mark was kept, which a stand-in
// that keeps none however long it is waited on would pass with the
// kill gone. Each slow stand-in's try is run here to its end, the
// two at once, and each keeps its own mark.
#[test]
fn a_slow_stand_in_tried_to_its_end_keeps_that_it_was_waited_out() {
    let stand_ins = StandIns::new("tried-waited-out", "plain");
    stand_ins.answers_slowly();
    stand_ins.starts_slowly();
    let ended = stand_ins.with(nothing, |manager| {
        [manager.systemctl, manager.systemd_run]
            .map(|program| trial(program).and_then(|mut tried| tried.spawn().ok()))
            .map(|started| started.and_then(|mut started| started.wait().ok()))
            .map(|ended| ended.is_some_and(|ended| ended.success()))
    });
    assert!(
        ended == [true, true] && stand_ins.waited_out() == ["systemctl", "systemd-run"],
        "a slow stand-in tried to its end ended badly, or kept no mark that it was \
         waited out: {ended:?}, {:?}",
        stand_ins.waited_out()
    );
}

// A try is given nothing to read or to write on. What its program
// said would else go out as `ready`'s own words, which a session or
// a pipe reads, and it could read its asker's terminal: with any of
// the three left as the asker's, no case failed. The shell tried
// here ends by which of its streams isn't the null device, and well
// where each is, as it also would for one that is this case's own:
// so the read half proves nothing in a build whose own standard
// input is that device, as the one that gates a merge is, and holds
// only run from a terminal or a pipe, which its name leaves out. It
// ends 2 where it can't tell one file from another at all: where a
// file isn't itself, or is one it isn't.
#[test]
fn a_try_is_given_nothing_to_write_on() {
    let null = "[ /dev/null -ef /dev/null ] || exit 2\n\
                [ / -ef /dev/null ] && exit 2\n\
                [ /dev/stdin -ef /dev/null ] || exit 3\n\
                [ /dev/stdout -ef /dev/null ] || exit 4\n\
                [ /dev/stderr -ef /dev/null ] || exit 5";
    let ended = trial(&["/bin/sh", "-c", null, "tried"])
        .and_then(|mut tried| tried.status().ok())
        .and_then(|ended| ended.code());
    assert_eq!(
        ended,
        Some(0),
        "a try was given its asker's stream to read (3) or to write on (4, 5), or its \
         shell can't tell one file from another (2)"
    );
}

// Over a program named through a file `timeout` ends 126, and
// merge-net's own try of it fails too, for a want that is neither of
// the two that stand: any failed try read as a refusal passed every
// case, and is the first cause again, one fork later, on a machine
// out of memory. It is held, at the ask and at the start, by the
// bound's ending and not in the try's words.
#[test]
fn a_program_neither_the_bound_nor_a_try_could_run_for_a_want_that_may_pass_is_held() {
    let (asked, started) = over(&WITHIN, "/dev/null/systemctl");
    assert!(
        matches!(&asked, Err(Failed::Silent(told)) if told.contains("ended 126"))
            && matches!(&started, Err(Failed::Silent(told)) if told.contains("ended 126")),
        "a program the bound found and merge-net's own try couldn't run, for a want that \
         may pass, wasn't held: {asked:?}, {started:?}"
    );
}

// What the ending and the last line don't tell from the bound, and
// is held as the bound is: a program whose own last line opens as
// the bound's does, as a wrapper says that bounds what it wraps
// with `timeout` itself where that ran nothing, in the words GNU's
// says at each ending, and a program that ended 126 and said
// nothing, as one that ended 125 so is held by an older case. A
// start's words are unread, so every start that ends so is held
// too. Each is told to ask again
// where a program that ran and refused goes on to the machine's
// door, and nothing here cures that: no more is read of an ask than
// its ending and its last line.
#[test]
fn a_program_that_ends_as_the_bound_does_in_the_bounds_words_or_none_is_held() {
    let held = [
        (
            125,
            "shim: asking\ntimeout: fork system call failed: Resource temporarily unavailable\n",
        ),
        (
            126,
            "shim: asking\ntimeout: failed to run command 'systemctl.real': Permission denied\n",
        ),
        (126, ""),
    ];
    for (code, said) in held {
        let read = refusal("systemctl", &ended(code, said));
        assert!(
            matches!(read, Failed::Silent(_)),
            "a program that ended {code} saying {said:?} wasn't held: {read:?}"
        );
    }
}

// A start's try is of the program that starts, and an ask's of the
// program that asks. Every case gave one file as both, or two that
// both start, so a start tried by the asking program failed none:
// on a machine whose shell may run `systemctl` and not `systemd-run`
// that held the start as a silence with nothing to end it, the fault
// the try was written to cure.
#[test]
fn a_try_is_of_the_program_its_bound_couldnt_run_and_of_no_other() {
    let folder = std::env::temp_dir().join(format!(
        "merge-net-manager-tried-which-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir(&folder).unwrap();
    let found = folder.join("unrunnable").display().to_string();
    std::fs::write(&found, "").unwrap();
    let runs = ["/bin/sh", "-c", "exit 0", "runs"];
    let manager = |systemctl, systemd_run| Manager {
        within: &WITHIN,
        stops_within: &[],
        systemctl,
        systemd_run,
        user: None,
        named: nothing,
    };
    let may_not = format!("{found} couldn't be run: ");
    let unrunnable = [found.as_str()];
    let started =
        manager(&runs, &unrunnable).started(&Door::Plain, Path::new("/fenced/net"), &unit());
    let asked = manager(&unrunnable, &runs).reached(&SHOW);
    assert!(
        matches!(&started, Err(Failed::Refused(told)) if told.starts_with(&may_not))
            && matches!(&asked, Err(Failed::Refused(told)) if told.starts_with(&may_not)),
        "a start or an ask its shell may not run wasn't refused by a try of its own \
         program: {started:?}, {asked:?}"
    );
    let _ = std::fs::remove_dir_all(&folder);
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
// bound a refusal, for a stop as for an ask and a start, as a stop's
// ending is read the same way. This holds the words together and no
// more. That GNU's `timeout` opens its 126 line so is held by the
// cases that run it over a file; its 125 line, by a stand-in's echo
// alone.
#[test]
fn the_bounds_own_lines_are_told_by_the_name_it_is_run_by() {
    for bound in [WITHIN, STOPS_WITHIN] {
        assert_eq!(
            BOUND_SAYS,
            format!("{}: ", bound[0]),
            "the bound's own lines aren't told by the name it is run by: {bound:?}"
        );
    }
}
