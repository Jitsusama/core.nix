use std::path::Path;
use std::process::ExitStatus;

use super::stand_ins::{REFUSED, STOPPED, StandIns, fenced, nothing};
use super::*;

/// An ask such as `ready` makes of the train's unit.
const SHOW: [&str; 3] = ["show", "merge-net-train.service", "--property=ActiveState"];

// The refusal a fenced command gets: the same ask is made again through
// the machine's door, as the user merge-net runs as, and its answer is
// taken.
#[test]
fn a_manager_that_refuses_the_plain_door_is_asked_through_the_machines() {
    let stand_ins = StandIns::new("refused", "machine");
    assert_eq!(
        stand_ins.with(nothing, |manager| manager.reached(&SHOW)),
        Ok((Door::Machine("1001".to_owned()), STOPPED.to_owned())),
        "a manager that answers through the machine's door alone wasn't reached"
    );
    assert_eq!(
        stand_ins.asked(),
        [
            "--user show merge-net-train.service --property=ActiveState",
            "--user --machine=1001@.host show merge-net-train.service --property=ActiveState",
        ],
        "the plain door wasn't asked first, or the machine's wasn't asked the same"
    );
}

// Outside a fence nothing changes: one ask, by the session's own bus. A
// fenced shell whose own `systemctl` goes by the machine answers so too,
// and is sent there no second time.
#[test]
fn a_manager_that_answers_the_plain_door_is_asked_through_no_other() {
    let stand_ins = StandIns::new("answered", "plain");
    assert_eq!(
        stand_ins.with(nothing, |manager| manager.reached(&SHOW)),
        Ok((Door::Plain, STOPPED.to_owned())),
        "a manager that answers the plain door wasn't reached through it"
    );
    assert_eq!(
        stand_ins.asked(),
        ["--user show merge-net-train.service --property=ActiveState"],
        "a manager that answered was asked again"
    );
}

// No manager, no user to ask for, or no systemctl: nothing is reached,
// and what the last door asked said is kept for the asker, as a
// refusal and not a silence, since asking again from that shell never
// ends it. A run again is then left to its asker, a rider stays
// aboard and a change beside the train is held, each told to ask from
// a shell that does reach the manager (`going.rs`, `rerun.rs`).
#[test]
fn a_manager_no_door_reaches_gives_the_last_refusals_own_words() {
    let stand_ins = StandIns::new("unreached", "neither");
    assert_eq!(
        stand_ins.with(nothing, |manager| manager.reached(&SHOW)),
        Err(Failed::Refused(REFUSED.to_owned())),
        "a manager neither door reaches wasn't said to refuse, in systemd's words"
    );
    assert_eq!(
        stand_ins.asked().len(),
        2,
        "both doors weren't each asked once: {:?}",
        stand_ins.asked()
    );
    let machines_alone = StandIns::new("unreached-no-user", "machine");
    let no_user = machines_alone.with(nothing, |manager| {
        let of_no_user = Manager {
            within: manager.within,
            stops_within: manager.stops_within,
            systemctl: manager.systemctl,
            systemd_run: manager.systemd_run,
            user: None,
            named: manager.named,
        };
        of_no_user.reached(&SHOW)
    });
    assert_eq!(
        (no_user, machines_alone.asked().len()),
        (Err(Failed::Refused(REFUSED.to_owned())), 1),
        "the machine's door was asked for no user's manager"
    );
    let absent = Manager {
        within: &[],
        stops_within: &[],
        systemctl: &["/nonexistent/systemctl"],
        systemd_run: &["/nonexistent/systemd-run"],
        user: Some("1001".to_owned()),
        named: nothing,
    };
    let said = absent.reached(&SHOW).unwrap_err().to_string();
    assert!(
        said.contains("/nonexistent/systemctl"),
        "a systemctl that isn't there wasn't named as what couldn't be asked: {said}"
    );
}

// An ask that hangs, as one of a manager too busy to answer does, would
// hang `ready` and every gate behind it: it is stopped at its bound and
// said to have given no answer, which is kept apart from a refusal.
#[test]
fn a_manager_that_gives_no_answer_in_time_is_stopped_and_said() {
    let stand_ins = StandIns::new("slow", "plain");
    stand_ins.answers_slowly();
    let began = std::time::Instant::now();
    let failed = stand_ins
        .within(&["timeout", "-k", "1", "1"], nothing, |manager| {
            manager.reached(&SHOW)
        })
        .unwrap_err();
    let Failed::Silent(said) = failed else {
        panic!("an ask stopped at its bound was read as refused: {failed:?}");
    };
    assert!(
        said.contains("gave no answer in time"),
        "an ask stopped at its bound wasn't said to be: {said}"
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(4),
        "the ask wasn't stopped at its bound: {:?}",
        began.elapsed()
    );
}

// The machine's door is for an asker fenced off from its own bus, and
// a unit started through it is told its asker's temporary folder and
// git configuration. A plain door that gave no answer in time is
// there, and slow: an unfenced asker behind it is sent to no other
// door, though the machine's would answer, and starts nothing.
#[test]
fn a_plain_door_that_gives_no_answer_sends_the_ask_to_no_other() {
    let stand_ins = StandIns::new("slow-plain", "plain");
    stand_ins.plain_answers_slowly();
    let reached = stand_ins.within(&["timeout", "-k", "1", "3"], nothing, |manager| {
        manager.reached(&SHOW)
    });
    assert!(
        matches!(reached, Err(Failed::Silent(_))),
        "a plain door that gave no answer wasn't kept apart as silent: {reached:?}"
    );
    assert_eq!(
        stand_ins.asked().len(),
        1,
        "a plain door that was only slow sent its asker through the machine's: {:?}",
        stand_ins.asked()
    );
}

// A start is run under the bound an ask is, and one stopped there was
// refused nothing: the manager may take it yet, so it is told apart
// from a start systemd refused.
#[test]
fn a_start_that_gives_no_answer_in_time_is_told_apart_from_one_refused() {
    let stand_ins = StandIns::new("slow-start", "plain");
    let started = || {
        stand_ins.within(&["timeout", "-k", "1", "2"], nothing, |manager| {
            manager.started(&Door::Plain, Path::new("/fenced/net"), &unit())
        })
    };
    stand_ins.refuses_starts();
    assert!(
        matches!(started(), Err(Failed::Refused(_))),
        "a start systemd refused wasn't said to be refused"
    );
    stand_ins.starts_slowly();
    let began = std::time::Instant::now();
    let silent = started();
    assert!(
        matches!(&silent, Err(Failed::Silent(said)) if said.contains("gave no answer in time")),
        "a start stopped at its bound wasn't kept apart as silent: {silent:?}"
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(4),
        "the start wasn't stopped at its bound: {:?}",
        began.elapsed()
    );
}

// A manager that heeds no signal it can ignore is killed, and `timeout`
// with it, which then ends by that signal and with no code: that is no
// answer in time too, and not an ask that ended badly saying nothing.
#[test]
fn a_manager_that_had_to_be_killed_gave_no_answer_in_time_either() {
    let stand_ins = StandIns::new("deaf", "plain");
    stand_ins.answers_deaf();
    let said = stand_ins
        .within(&["timeout", "-k", "0.3", "0.3"], nothing, |manager| {
            manager.asked(&Door::Plain, &SHOW);
            manager.reached(&SHOW)
        })
        .unwrap_err();
    assert!(
        matches!(&said, Failed::Silent(said) if said.contains("gave no answer in time")),
        "an ask killed past its bound wasn't said to have given no answer: {said}"
    );
}

// The bound is the one the machine's own manager is asked within, held
// here in the words that ship: only the programs differ in a case,
// where they are ones that aren't there, so no case asks, starts or
// stops a unit of the machine's. A stop is given longer than an ask,
// past the ten seconds a run again's ender gives its shell.
#[test]
fn the_users_own_manager_is_asked_and_started_within_a_bound_and_by_no_case() {
    let manager = Manager::of_the_user();
    assert_eq!(
        (manager.within, manager.stops_within),
        (
            &["timeout", "-k", "2", "5"][..],
            &["timeout", "-k", "2", "30"][..]
        ),
        "an ask or a start of the user's manager has no bound, or a stop no longer one"
    );
    assert_eq!(
        (manager.systemctl, manager.systemd_run),
        (
            &["/nonexistent/systemctl"][..],
            &["/nonexistent/systemd-run"][..]
        ),
        "a case can reach the machine's own manager"
    );
}

// A stop waits on the unit's own processes, so it is given its own
// bound: one that takes longer than an ask may is waited out, and one
// that outlasts even that is said.
#[test]
fn a_stop_is_waited_on_longer_than_an_ask() {
    let stand_ins = StandIns::new("stops", "plain");
    stand_ins.stops_slowly();
    let ask = ["timeout", "-k", "1", "2"];
    let stopped = |stop: &[&str]| {
        stand_ins.bounded(&ask, stop, nothing, |manager| {
            manager.stopped(&Door::Plain, "u.service")
        })
    };
    assert_eq!(
        stopped(&["timeout", "-k", "1", "12"]),
        Ok(()),
        "a stop that took longer than an ask may was cut off"
    );
    let said = stopped(&ask).unwrap_err();
    assert!(
        said.contains("gave no answer in time"),
        "a stop that outlasted its own bound wasn't said to: {said}"
    );
    assert_eq!(
        stand_ins.asked(),
        ["--user stop u.service", "--user stop u.service"],
        "the unit wasn't stopped through the door given"
    );
}

/// What an ask that ended `code` said on its standard error.
fn ended(code: i32, stderr: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
    }
}

// A refusal is another program's words, read by a session told to act:
// its last line that says anything, without control characters, cut
// short, and in fixed words where it said nothing.
#[test]
fn a_refusal_is_its_last_line_cleaned_and_cut_short() {
    let said = |stderr: &str| refusal("systemctl", &ended(1, stderr)).to_string();
    assert_eq!(
        said("first\nthe last\n \n\n"),
        "the last",
        "a refusal wasn't its last line that says anything"
    );
    assert_eq!(
        said("\u{1b}[31mred\u{7} words\r\n"),
        "[31mred words",
        "a refusal kept its control characters"
    );
    assert_eq!(
        said(&"x".repeat(400)),
        "x".repeat(300),
        "a refusal wasn't cut at three hundred characters"
    );
    assert_eq!(
        said(""),
        "systemctl ended badly and said nothing",
        "an ask that ended badly in silence wasn't said to"
    );
    assert_eq!(
        refusal("systemctl", &ended(124, "cut off\n")),
        Failed::Silent("systemctl gave no answer in time and was stopped".to_owned()),
        "an ask stopped at its bound was said as what it printed"
    );
    assert_eq!(
        (
            refusal("systemctl", &ended(125, "")),
            refusal("systemctl", &ended(126, "timeout: \u{1b}[31mred\n")),
        ),
        (
            Failed::Silent("systemctl ended 125, its program never run".to_owned()),
            Failed::Silent(
                "systemctl ended 126, its program never run: timeout: [31mred".to_owned()
            ),
        ),
        "a bound that ran nothing wasn't said so, before its own last line, cleaned"
    );
    assert_eq!(
        (
            refusal("systemctl", &ended(125, "shim: no such target\n")),
            refusal(
                "systemctl",
                &ended(126, "timeout: x\nshim: not invocable\n")
            ),
        ),
        (
            Failed::Refused("shim: no such target".to_owned()),
            Failed::Refused("shim: not invocable".to_owned()),
        ),
        "an ask whose program said the last word itself was read as one never run"
    );
}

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

// The machine's door is asked only from a shell that names a runtime
// folder holding the user's own bus, where systemd was seen to go
// straight to that bus. From any other it may go by the system's
// manager, which a machine's policy may put to its person at every
// ask: there the door is left untried.
#[test]
fn the_machines_door_is_tried_only_where_the_users_own_bus_is_named() {
    let runtime = std::env::temp_dir().join(format!("merge-net-runtime-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&runtime);
    std::fs::create_dir_all(&runtime).unwrap();
    let user = || Some("1001".to_owned());
    let named = Some(runtime.clone().into_os_string());
    assert_eq!(
        (
            by_its_own_bus(user(), None),
            by_its_own_bus(user(), Some(OsString::new())),
            by_its_own_bus(user(), named.clone()),
        ),
        (None, None, None),
        "the machine's door was to be tried from a shell naming no bus of the user's"
    );
    std::fs::write(runtime.join("bus"), "").unwrap();
    assert_eq!(
        (
            by_its_own_bus(user(), named.clone()),
            by_its_own_bus(None, named)
        ),
        (user(), None),
        "the machine's door wasn't to be tried where the user's own bus is named, or was \
         for no user"
    );
    std::fs::remove_dir_all(&runtime).unwrap();
}

/// The words of a unit's start, after what it is told.
fn unit() -> [String; 3] {
    ["--unit=u.service", "/bin/merge-net", "ride"].map(str::to_owned)
}

// A unit goes through the door it is started through, told its asker's
// state folder through either and, through the machine's, what else its
// asker's environment names, before its own options, and a start
// systemd refuses is said to be one. The state folder told is the one
// the asker resolved, not what its environment names from where it
// stands.
#[test]
fn a_unit_is_started_through_its_door_told_its_askers_own() {
    let stand_ins = StandIns::new("started", "machine");
    let state = Path::new("/fenced/net");
    let started =
        |door: &Door| stand_ins.with(fenced, |manager| manager.started(door, state, &unit()));
    assert_eq!(
        started(&Door::Machine("1001".to_owned())),
        Ok(()),
        "a unit systemd took wasn't said to be started"
    );
    assert_eq!(
        started(&Door::Plain),
        Ok(()),
        "a unit systemd took by the plain door wasn't said to be started"
    );
    stand_ins.refuses_starts();
    assert!(
        matches!(started(&Door::Plain), Err(Failed::Refused(_))),
        "a unit systemd refused was said to be started"
    );
    let heard = stand_ins.heard();
    assert_eq!(
        heard[0],
        [
            "--user",
            "--machine=1001@.host",
            "--setenv=MERGE_NET_STATE=/fenced/net",
            "--setenv=NIX_REMOTE=unix:///run/fenced.sock",
            "--setenv=GIT_CONFIG_GLOBAL=/fenced/gitconfig",
            "--setenv=TMPDIR=/fenced/tmp",
            "--unit=u.service",
            "/bin/merge-net",
            "ride",
        ],
        "the unit wasn't started through the machine's door, told its asker's own"
    );
    assert_eq!(
        heard[1],
        [
            "--user",
            "--setenv=MERGE_NET_STATE=/fenced/net",
            "--unit=u.service",
            "/bin/merge-net",
            "ride",
        ],
        "the plain door's start wasn't told the asker's state folder, and that alone"
    );
}

// A unit holds its manager's environment, and reads its state folder
// from it: one told a folder named from where its asker stood would ride
// another. What else the asker doesn't name, or names as nothing, is
// left to the manager's own.
#[test]
fn a_unit_is_told_its_state_folder_whole_and_only_what_else_its_asker_names() {
    let stand_ins = StandIns::new("told", "machine");
    let partly = |name: &str| match name {
        "NIX_REMOTE" => Some(String::new()),
        "GIT_CONFIG_GLOBAL" => Some("/fenced/gitconfig".to_owned()),
        _ => None,
    };
    let door = Door::Machine("1001".to_owned());
    let started = stand_ins.with(partly, |manager| {
        manager.started(&door, Path::new("net"), &unit())
    });
    assert_eq!(started, Ok(()), "the unit wasn't started");
    let whole = std::env::current_dir().unwrap().join("net");
    assert_eq!(
        stand_ins.heard()[0][2..],
        [
            format!("--setenv=MERGE_NET_STATE={}", whole.display()),
            "--setenv=GIT_CONFIG_GLOBAL=/fenced/gitconfig".to_owned(),
            "--unit=u.service".to_owned(),
            "/bin/merge-net".to_owned(),
            "ride".to_owned(),
        ],
        "a unit wasn't told its state folder whole, or was told of what its asker names \
         as nothing, or doesn't name"
    );
}

// The machine's door is asked for the manager of the user merge-net runs
// as, the one the plain door would have reached. The user is read from
// /proc, which only Linux has: on a Mac the development shell builds
// merge-net too, and this case would fail it there, where no user is
// read and the machine's door, which a Mac hasn't, is never asked.
#[cfg(target_os = "linux")]
#[test]
fn the_user_asked_for_is_the_one_merge_net_runs_as() {
    let id = Command::new("id").arg("-u").output().unwrap();
    assert_eq!(
        user().as_deref(),
        Some(String::from_utf8_lossy(&id.stdout).trim()),
        "the machine's door would be asked for another user's manager"
    );
}

// A program that couldn't be run asked nothing of any door, so it is
// no door's refusal. One kept from running by a want that passes, as
// a fork that fails on a loaded machine is, was told as its shell's
// standing state: a head behind main was sent to rebase for it and a
// rider to another shell, where asking again would have ended it. It
// is silent, and asking again is its step. A program that isn't
// there, or that the asker may not run, stands for as long as that
// shell is the one asking, and is the refusal it was.
#[test]
fn a_program_kept_from_running_by_a_want_that_passes_is_silent_and_not_a_refusal() {
    use std::io::{Error, ErrorKind};
    for passes in [
        ErrorKind::WouldBlock,
        ErrorKind::OutOfMemory,
        ErrorKind::Interrupted,
    ] {
        let failed = unrun("timeout systemctl", &Error::from(passes));
        assert!(
            matches!(&failed, Failed::Silent(said)
                if said.starts_with("timeout systemctl couldn't be run: ")),
            "a program a passing want kept from running was told as a refusal: {failed:?}"
        );
        assert_eq!(
            (failed.of_the_manager(), failed.step()),
            (UNHEARD, "ask merge-net ready again"),
            "its asker wasn't told to ask again"
        );
    }
    for stands in [ErrorKind::NotFound, ErrorKind::PermissionDenied] {
        let failed = unrun("timeout systemctl", &Error::from(stands));
        assert!(
            matches!(failed, Failed::Refused(_)),
            "a program its shell can't run was told as a silence: {failed:?}"
        );
    }
    let absent = Manager {
        within: &["/nonexistent/timeout"],
        stops_within: &[],
        systemctl: &["systemctl"],
        systemd_run: &["systemd-run"],
        user: Some("1001".to_owned()),
        named: nothing,
    };
    let (asked, started) = (
        absent.reached(&SHOW),
        absent.started(&Door::Plain, Path::new("/fenced/net"), &unit()),
    );
    assert!(
        matches!(&asked, Err(Failed::Refused(said)) if said.contains("/nonexistent/timeout"))
            && matches!(&started, Err(Failed::Refused(said))
                if said.contains("/nonexistent/timeout")),
        "a bound that isn't there wasn't a refusal of the ask and of the start: \
         {asked:?}, {started:?}"
    );
}

// The silence of a program kept from running is shown of `unrun`
// above, and of neither path `ready` takes: an ask or a start that
// went back to telling it as a refusal failed no case. A bound named
// through a file can't be run, for a reason that is neither that it
// isn't there nor that its asker may not run it, on any machine. An
// ask so kept is silent at the first door and goes on to no other,
// and a start so kept is silent too. That reason stands, and is held
// all the same: only what is known to stand is told as a refusal.
#[test]
fn an_ask_and_a_start_whose_program_couldnt_be_run_are_silent_as_they_are_told() {
    let through_a_file = Manager {
        within: &["/dev/null/timeout"],
        stops_within: &[],
        systemctl: &["systemctl"],
        systemd_run: &["systemd-run"],
        user: Some("1001".to_owned()),
        named: nothing,
    };
    let (asked, started) = (
        through_a_file.reached(&SHOW),
        through_a_file.started(&Door::Plain, Path::new("/fenced/net"), &unit()),
    );
    assert!(
        matches!(&asked, Err(Failed::Silent(said)) if said.contains("/dev/null/timeout"))
            && matches!(&started, Err(Failed::Silent(said))
                if said.contains("/dev/null/timeout")),
        "a bound that couldn't be run wasn't a silence of the ask and of the start: \
         {asked:?}, {started:?}"
    );
}

// Each ask and each start is two forks: merge-net's of `timeout`, and
// `timeout`'s of the program. On a machine out of processes the
// second fails as often as the first, and `timeout` then ends by a
// code of its own, the program never run. Read as every door's
// refusal, a start so ended took a rider off its train and let a
// change merge alone beside the right of way, and an ask so ended
// sent a head behind main to rebase. Each is a silence. What GNU
// timeout 9.12 said and how it ended, on 6 December, is what the
// stand-in bound says and ends by: 125 under a limit of one process,
// 126 given a program it found and couldn't run, 127 for one not
// there. A program that isn't there stands, and stays a refusal. One
// found and not run is held where merge-net can start it itself, as
// it can the stand-in here: what kept `timeout` from running it has
// passed, or may. Its words are said on after merge-net's own, so an
// asker held reads why. The stand-in bound answers the machine's
// door well, so an ask that went on to it after a silence would be
// answered, and one refused is.
#[test]
fn a_bound_that_ended_125_or_126_over_a_program_that_runs_is_silent_and_127_a_refusal() {
    let stand_ins = StandIns::new("unforked", "plain");
    let ended = |code: i32, said: &str| {
        let script = format!(
            "case \"$*\" in *--machine=*) exit 0 ;; esac\n\
             echo \"timeout: {said}\" >&2; exit {code}"
        );
        let bound = ["/bin/sh", "-c", &script, "timeout"];
        stand_ins.within(&bound, nothing, |manager| {
            (
                manager.reached(&SHOW),
                manager.started(&Door::Plain, Path::new("/fenced/net"), &unit()),
            )
        })
    };
    let passes = [
        (
            125,
            "fork system call failed: Resource temporarily unavailable",
        ),
        (
            126,
            "failed to run command 'systemctl': Cannot allocate memory",
        ),
    ];
    for (code, said) in passes {
        let (asked, started) = ended(code, said);
        let never_run = format!("ended {code}, its program never run");
        let its_words = format!("{never_run}: timeout: {said}");
        assert!(
            matches!(&asked, Err(Failed::Silent(told)) if told.ends_with(&its_words))
                && matches!(&started, Err(Failed::Silent(told)) if told.ends_with(&never_run)),
            "a bound that ended {code}, its program never run, wasn't a silence of the ask, \
             with its own words, and of the start: {asked:?}, {started:?}"
        );
    }
    let absent = "failed to run command 'systemctl': No such file or directory";
    let (asked, started) = ended(127, absent);
    assert!(
        asked == Ok((Door::Machine("1001".to_owned()), String::new()))
            && matches!(&started, Err(Failed::Refused(told)) if told.ends_with("was refused")),
        "a program that isn't there wasn't a refusal of the ask, which goes on to the \
         machine's door, and of the start: {asked:?}, {started:?}"
    );
}

// What decides a hold against a refusal is how the `timeout` on the
// path ends and whether merge-net may start the program itself, so
// both are run as they are. Over a file with no execute bit `timeout`
// ends 126, at once and at every ask, and merge-net's own try of the
// file is refused as its asker's, which stands. Held as a silence,
// such a shell was told to ask again at every ask, with nothing to
// end it, and to start no run of its own meanwhile, where it has
// always run its own. It is the refusal the same want is one fork
// up, at the ask through both doors and at the start, word for word
// what it is under no bound. Over a program that isn't there
// `timeout` ends 127, the refusal it was. Over one named through a
// file it ends 126 and merge-net's own try fails too, for a want
// that is neither of the two that stand: any failed try read as a
// refusal passed every case, and is the first cause again, one fork
// later, on a machine out of memory. It is held. A bound whose own
// fork failed found no program, so none is tried: it says nothing of
// the file, and stays a silence over it.
#[test]
fn a_program_its_shell_may_not_run_is_a_refusal_under_the_real_bound_as_without_one() {
    let folder = std::env::temp_dir().join(format!(
        "merge-net-manager-may-not-run-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let found = folder.join("systemctl").display().to_string();
    std::fs::write(&found, "").unwrap();
    let over = |within: &[&str], program: &str| {
        let manager = Manager {
            within,
            stops_within: &[],
            systemctl: &[program],
            systemd_run: &[program],
            user: Some("1001".to_owned()),
            named: nothing,
        };
        (
            manager.reached(&SHOW),
            manager.started(&Door::Plain, Path::new("/fenced/net"), &unit()),
        )
    };
    let real = ["timeout", "-k", "1", "3"];
    let (asked, started) = over(&real, &found);
    let may_not = format!("{found} couldn't be run: ");
    assert!(
        matches!(&asked, Err(Failed::Refused(told)) if told.starts_with(&may_not))
            && matches!(&started, Err(Failed::Refused(told)) if told.starts_with(&may_not)),
        "a program its shell may not run wasn't a refusal of the ask and of the start, in \
         merge-net's own words: {asked:?}, {started:?}"
    );
    assert_eq!(
        (asked, started),
        over(&[], &found),
        "a program its shell may not run was told otherwise under the bound than under none"
    );
    let (asked, started) = over(&real, "/nonexistent/systemctl");
    assert!(
        matches!(&asked, Err(Failed::Refused(_)))
            && matches!(&started, Err(Failed::Refused(told)) if told.ends_with("was refused")),
        "a program that isn't there wasn't a refusal under the real bound: \
         {asked:?}, {started:?}"
    );
    let (asked, started) = over(&real, "/dev/null/systemctl");
    assert!(
        matches!(&asked, Err(Failed::Silent(told)) if told.contains("ended 126"))
            && matches!(&started, Err(Failed::Silent(told)) if told.contains("ended 126")),
        "a program the bound found and merge-net's own try couldn't run, for a want that \
         may pass, wasn't held: {asked:?}, {started:?}"
    );
    let (asked, started) = over(&["/bin/sh", "-c", "exit 125", "timeout"], &found);
    assert!(
        matches!(&asked, Err(Failed::Silent(_))) && matches!(&started, Err(Failed::Silent(_))),
        "a bound whose own fork failed was read as a refusal of a program it never \
         found: {asked:?}, {started:?}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
