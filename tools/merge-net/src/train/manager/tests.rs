use std::fs;
use std::path::{Path, PathBuf};

use super::*;

/// What systemd 262 said of each plain ask from inside a fence, on 6
/// December.
const REFUSED: &str = "Failed to connect to user scope bus via local transport: No data available";

/// The ask `ready` makes of the train's unit.
const SHOW: [&str; 3] = ["show", "merge-net-train.service", "--property=ActiveState"];

/// A folder of a case's own, empty.
fn folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-manager-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// A stand-in for `systemctl` in `folder`, read by sh rather than run
/// itself, so no test writing a program of its own can leave it busy as
/// it starts. It keeps each ask's words in `asked`, and answers as a
/// manager with no such unit does through the doors `answering` names:
/// `plain` for both, as outside a fence, `machine` for the machine's
/// alone, as inside one, and anything else for neither.
fn systemctl(folder: &Path, answering: &str) -> String {
    let script = format!(
        "printf '%s\\n' \"$*\" >> '{0}/asked'\n\
         case \"{answering}:$*\" in\n\
         plain:* | machine:*--machine=*) echo ActiveState=inactive; exit 0 ;;\n\
         esac\n\
         echo '{REFUSED}' >&2\n\
         exit 1\n",
        folder.display()
    );
    let stand_in = folder.join("systemctl");
    fs::write(&stand_in, script).unwrap();
    stand_in.to_string_lossy().into_owned()
}

/// The asks the stand-in in `folder` was made, a line each.
fn asked(folder: &Path) -> Vec<String> {
    fs::read_to_string(folder.join("asked"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// The refusal a fenced lane gets: the same ask is made again through the
// machine's door, as the user merge-net runs as, and its answer is taken.
#[test]
fn a_manager_that_refuses_the_plain_door_is_asked_through_the_machines() {
    let folder = folder("refused");
    let stand_in = systemctl(&folder, "machine");
    let reached = reached_with(&["/bin/sh", &stand_in], Some("1001"), &SHOW);
    assert_eq!(
        reached,
        Some((
            Door::Machine("1001".to_owned()),
            "ActiveState=inactive\n".to_owned()
        )),
        "a manager that answers through the machine's door alone wasn't reached"
    );
    assert_eq!(
        asked(&folder),
        [
            "--user show merge-net-train.service --property=ActiveState",
            "--user --machine=1001@.host show merge-net-train.service --property=ActiveState",
        ],
        "the plain door wasn't asked first, or the machine's wasn't asked the same"
    );
    fs::remove_dir_all(&folder).unwrap();
}

// Outside a fence nothing changes: one ask, by the session's own bus.
#[test]
fn a_manager_that_answers_the_plain_door_is_asked_through_no_other() {
    let folder = folder("answered");
    let stand_in = systemctl(&folder, "plain");
    let reached = reached_with(&["/bin/sh", &stand_in], Some("1001"), &SHOW);
    assert_eq!(
        reached,
        Some((Door::Plain, "ActiveState=inactive\n".to_owned())),
        "a manager that answers the plain door wasn't reached through it"
    );
    assert_eq!(
        asked(&folder),
        ["--user show merge-net-train.service --property=ActiveState"],
        "a manager that answered was asked again"
    );
    fs::remove_dir_all(&folder).unwrap();
}

// No manager, no user to ask for, or no systemctl: nothing is reached,
// so `ready` runs the change again alone as it did.
#[test]
fn a_manager_no_door_reaches_gives_nothing() {
    let folder = folder("unreached");
    let stand_in = systemctl(&folder, "neither");
    let read_by = ["/bin/sh", stand_in.as_str()];
    assert_eq!(
        reached_with(&read_by, Some("1001"), &SHOW),
        None,
        "a manager neither door reaches was said to answer"
    );
    assert_eq!(
        asked(&folder).len(),
        2,
        "both doors weren't each asked once: {:?}",
        asked(&folder)
    );
    let machines_alone = systemctl(&folder, "machine");
    assert_eq!(
        reached_with(&["/bin/sh", &machines_alone], None, &SHOW),
        None,
        "the machine's door was asked for no user's manager"
    );
    assert_eq!(
        reached_with(&["/nonexistent/systemctl"], Some("1001"), &SHOW),
        None,
        "a systemctl that isn't there was said to answer"
    );
    fs::remove_dir_all(&folder).unwrap();
}

/// A lane's shell, as a fenced one names where its work is, beside two
/// names no unit is told.
fn lane(name: &str) -> Option<String> {
    let named = match name {
        "MERGE_NET_STATE" => "/lane/net",
        "NIX_REMOTE" => "unix:///run/lane.sock",
        "GIT_CONFIG_GLOBAL" => "/lane/gitconfig",
        "TMPDIR" => "/lane/tmp",
        "GH_TOKEN" | "PATH" => "not told",
        _ => return None,
    };
    Some(named.to_owned())
}

// A unit goes through the door that answered, told what its asker's
// environment names before its own options where that is the machine's
// door and nothing where it is the plain one, and a start systemd
// refuses is said to be one.
#[test]
fn a_unit_is_started_through_the_door_that_answered_told_its_askers_own() {
    let folder = folder("started");
    let starter = folder.join("systemd-run");
    let script = format!(
        "printf '%s\\n' \"$@\" > '{0}/heard'\n[ ! -e '{0}/refuses' ]\n",
        folder.display()
    );
    fs::write(&starter, script).unwrap();
    let stand_in = starter.to_string_lossy();
    let read_by = ["/bin/sh", &*stand_in];
    let words = ["--unit=u.service", "/bin/merge-net", "ride"].map(str::to_owned);
    let heard = || fs::read_to_string(folder.join("heard")).unwrap_or_default();
    assert!(
        Door::Machine("1001".to_owned()).started_with(&read_by, lane, &words),
        "a unit systemd took wasn't said to be started"
    );
    assert_eq!(
        heard().lines().collect::<Vec<_>>(),
        [
            "--user",
            "--machine=1001@.host",
            "--setenv=MERGE_NET_STATE=/lane/net",
            "--setenv=NIX_REMOTE=unix:///run/lane.sock",
            "--setenv=GIT_CONFIG_GLOBAL=/lane/gitconfig",
            "--setenv=TMPDIR=/lane/tmp",
            "--unit=u.service",
            "/bin/merge-net",
            "ride",
        ],
        "the unit wasn't started through the machine's door, told its asker's own"
    );
    assert!(
        Door::Plain.started_with(&read_by, lane, &words),
        "a unit systemd took by the plain door wasn't said to be started"
    );
    assert_eq!(
        heard().lines().collect::<Vec<_>>(),
        ["--user", "--unit=u.service", "/bin/merge-net", "ride"],
        "the plain door's start was given more than it was before"
    );
    fs::write(folder.join("refuses"), "").unwrap();
    assert!(
        !Door::Plain.started_with(&read_by, lane, &words),
        "a unit systemd refused was said to be started"
    );
    fs::remove_dir_all(&folder).unwrap();
}

// A unit holds its manager's environment: without the state folder a
// train started from a fenced lane rides another than its asker boarded
// in. What the asker doesn't name, or names as nothing, is left to the
// manager's own.
#[test]
fn a_unit_started_through_the_machines_door_is_told_only_what_its_asker_names() {
    let partly = |name: &str| match name {
        "NIX_REMOTE" => Some(String::new()),
        "GIT_CONFIG_GLOBAL" => Some("/lane/gitconfig".to_owned()),
        _ => None,
    };
    assert_eq!(
        Door::Machine("1001".to_owned()).told(partly),
        ["--setenv=GIT_CONFIG_GLOBAL=/lane/gitconfig"],
        "a unit was told of what its asker names as nothing, or doesn't name"
    );
    assert_eq!(
        Door::Plain.told(lane),
        Vec::<String>::new(),
        "a unit started by the plain door was told more than it was before"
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
