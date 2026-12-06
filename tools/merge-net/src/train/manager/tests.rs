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
// so `ready` runs the change again alone as it did, and what the last
// door asked said is kept for the asker, who otherwise reads only that
// the change runs alone.
#[test]
fn a_manager_no_door_reaches_gives_the_last_refusals_own_words() {
    let stand_ins = StandIns::new("unreached", "neither");
    assert_eq!(
        stand_ins.with(nothing, |manager| manager.reached(&SHOW)),
        Err(REFUSED.to_owned()),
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
        (Err(REFUSED.to_owned()), 1),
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
    let said = absent.reached(&SHOW).unwrap_err();
    assert!(
        said.contains("/nonexistent/systemctl"),
        "a systemctl that isn't there wasn't named as what couldn't be asked: {said}"
    );
}

// An ask that hangs, as one of a manager too busy to answer does, would
// hang `ready` and every gate behind it: it is stopped at its bound and
// said to have given no answer, and so is the next door's.
#[test]
fn a_manager_that_gives_no_answer_in_time_is_stopped_and_said() {
    let stand_ins = StandIns::new("slow", "plain");
    stand_ins.answers_slowly();
    let began = std::time::Instant::now();
    let said = stand_ins
        .within(&["timeout", "-k", "1", "0.3"], nothing, |manager| {
            manager.reached(&SHOW)
        })
        .unwrap_err();
    assert!(
        said.contains("gave no answer in time"),
        "an ask stopped at its bound wasn't said to be: {said}"
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(4),
        "the asks weren't stopped at their bound: {:?}",
        began.elapsed()
    );
    assert_eq!(
        stand_ins.asked().len(),
        2,
        "the next door wasn't asked once the first gave no answer: {:?}",
        stand_ins.asked()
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
        said.contains("gave no answer in time"),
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
    let ask = ["timeout", "-k", "1", "0.3"];
    let stopped = |stop: &[&str]| {
        stand_ins.bounded(&ask, stop, nothing, |manager| {
            manager.stopped(&Door::Plain, "u.service")
        })
    };
    assert_eq!(
        stopped(&["timeout", "-k", "1", "4"]),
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
    let said = |stderr: &str| refusal("systemctl", &ended(1, stderr));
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
        "systemctl gave no answer in time and was stopped",
        "an ask stopped at its bound was said as what it printed"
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
    assert!(
        started(&Door::Machine("1001".to_owned())),
        "a unit systemd took wasn't said to be started"
    );
    assert!(
        started(&Door::Plain),
        "a unit systemd took by the plain door wasn't said to be started"
    );
    stand_ins.refuses_starts();
    assert!(
        !started(&Door::Plain),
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
    stand_ins.with(partly, |manager| {
        manager.started(&door, Path::new("net"), &unit())
    });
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
