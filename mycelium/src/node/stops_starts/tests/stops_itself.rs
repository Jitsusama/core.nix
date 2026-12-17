//! How a node asks for its own machine to be stopped, in cases: which
//! look has it judge, what root's file must say to arm it, what
//! keeps its machine up, that one machine goes at a time, and that
//! an asking keeps its line first and then lays one request, which
//! is all the node does.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::line;
use super::armed::{folder, lay, me, mode};
use super::empties::looks;
use crate::balance::Act;
use crate::facts::{self, Readiness};
use crate::node::Processes;
use crate::node::business::Held;
use crate::node::rests::Seen;
use crate::node::stops_starts::stops_itself::{
    Arms, Asking, Ended, ONE_GOES_IN, Went, arms_as, done, due, judged, kept,
};
use crate::node::tests::holding_skiff;
use crate::node::tests::rests::under_its_limits;
use crate::store::memory::Memory;

/// When the look of [`line`] was made.
const LOOKED: &str = "2026-12-16T09:00:00Z";

/// The file under `dir` that would arm a node to ask for its own
/// machine's stop, in a folder held as root's would be, not yet laid.
fn arming(dir: &Path) -> std::path::PathBuf {
    folder(dir).with_file_name("stops-itself")
}

/// Skiff as it measures itself `ago` seconds before now: taking
/// work, its node holding `holds` programs running, its harness with
/// `running` heavy runs in hand.
fn skiff(holds: Option<u32>, running: u32, ago: i64) -> facts::Machine {
    let mut machine = facts::measure("skiff", &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.holds = holds;
    machine.measured_at = (Timestamp::now() - SignedDuration::from_secs(ago)).to_string();
    under_its_limits(machine, 0, running, false)
}

/// `machine` declaring a taint that refuses as `effect` says.
fn tainted(machine: facts::Machine, effect: &str) -> facts::Machine {
    declaring(machine, &[("key-held", effect)])
}

/// `machine` declaring a taint under each of `keys`, refusing as
/// the word beside it says.
fn declaring(mut machine: facts::Machine, keys: &[(&str, &str)]) -> facts::Machine {
    let taints: Vec<Value> = (keys.iter())
        .map(|(key, effect)| json!({"key": key, "effect": effect, "why": "its own word"}))
        .collect();
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": true, "taints": taints,
    });
    machine.declared = Some(serde_json::from_value(declared).expect("what a machine declares"));
    machine
}

/// `machine` saying a session started there would lack a thing, as
/// one that takes runs and no session says.
fn lacking(mut machine: facts::Machine) -> facts::Machine {
    machine.room.as_mut().expect("a room").lacks = Some(vec!["atoll".to_owned()]);
    machine
}

/// The machine `name` as a look takes it in, taking work or out of
/// reach.
fn seen(name: &str, ready: bool) -> facts::Machine {
    let mut machine = facts::measure(name, &facts::Sources::nowhere());
    machine.state = if ready {
        Readiness::Ready
    } else {
        Readiness::Unreachable
    };
    machine
}

/// Each line of the file `folder` keeps of the day of [`LOOKED`],
/// none where it keeps no such file.
fn lines_kept(folder: &Path) -> Vec<Value> {
    let kept = fs::read_to_string(folder.join("2026-12-16.jsonl")).unwrap_or_default();
    (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect()
}

/// The request under `dir`, the state folder, none where none is
/// laid.
fn request(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join("stops-itself").join("request")).ok()
}

// A look has a node judge its own machine's stop only where its
// watch would stop a machine, not empty it nor start one, and that
// machine is its own: whether it is the one to act among the nodes
// that stop other machines counts for nothing, since it asks of no
// machine but its own.
#[test]
fn only_a_look_that_would_stop_the_nodes_own_machine_has_it_judge() {
    assert!(due(&line(true, Act::Stop, Some("skiff"))), "its own");
    assert!(
        due(&line(false, Act::Stop, Some("skiff"))),
        "its own, where it stands back from stopping others"
    );
    assert!(
        !due(&line(true, Act::Stop, Some("osprey"))),
        "another machine"
    );
    assert!(!due(&line(true, Act::Stop, None)), "no machine named");
    for act in [Act::Empty, Act::Start] {
        assert!(
            !due(&line(true, act, Some("skiff"))),
            "its watch would {act:?}"
        );
    }
}

// Root's file arms a node only where it reads the word on its first
// line and names the node's own machine on a line after: the word
// alone, and a file that names other machines, arm it for nothing,
// no file is off, and anything else is a file not taken.
#[test]
fn roots_file_arms_a_node_only_where_it_names_its_own_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = arming(dir.path());
    assert_eq!(arms_as(&file, me(), "skiff"), Arms::Off, "no file");
    for (said, arms) in [
        ("stops-itself\nskiff\n", Arms::On),
        ("stops-itself\nosprey\nskiff", Arms::On),
        ("stops-itself\nosprey\nkestrel\n", Arms::Other),
        ("stops-itself\n", Arms::Other),
        ("stops-itself", Arms::Other),
    ] {
        lay(&file, said);
        assert_eq!(arms_as(&file, me(), "skiff"), arms, "{said:?}");
    }
    for (said, why) in [
        ("armed\nskiff\n", "another word than stops-itself"),
        ("stops-itself skiff\n", "another word than stops-itself"),
        ("stops-itself\nskiff osprey\n", "could be no machine's name"),
        ("stops-itself\nskiff\n\n", "could be no machine's name"),
        ("stops-itself\n../skiff\n", "could be no machine's name"),
    ] {
        lay(&file, said);
        let read = arms_as(&file, me(), "skiff");
        assert!(
            matches!(&read, Arms::Untaken(untaken) if untaken.contains(why)),
            "{said:?}: {read:?}"
        );
    }
    lay(&file, "stops-itself\nskiff\n");
    mode(&file, 0o664);
    let read = arms_as(&file, me(), "skiff");
    assert!(
        matches!(&read, Arms::Untaken(why) if why.contains("may write it")),
        "a file its group may write: {read:?}"
    );
}

// The node's log is told once as root's file comes, changes and
// goes, and at no look that reads the same; a node no file ever
// armed says nothing of it.
#[test]
fn the_log_is_told_once_as_roots_file_comes_changes_and_goes() {
    let mut never = Asking::default();
    assert_eq!(never.take(Arms::Off), (false, None), "no file, none before");
    let mut asking = Asking::default();
    let (armed, said) = asking.take(Arms::On);
    assert!(armed, "a file that names it arms it");
    let said = said.expect("the log is told");
    assert!(said.contains("root armed it"), "{said}");
    assert_eq!(asking.take(Arms::On), (true, None), "the same at the next");
    let (armed, said) = asking.take(Arms::Other);
    assert!(!armed, "a file that names it no more");
    let said = said.expect("the log is told");
    assert!(said.contains("doesn't name this machine"), "{said}");
    let (armed, said) = asking.take(Arms::Untaken("it isn't a plain file".to_owned()));
    assert!(!armed, "a file not taken");
    let said = said.expect("the log is told");
    assert!(
        said.contains("isn't taken: it isn't a plain file"),
        "{said}"
    );
    let (armed, said) = asking.take(Arms::Off);
    assert!(!armed, "no file");
    let said = said.expect("the log is told");
    assert!(
        said.contains("no file at /etc/mycelium/stops-itself"),
        "{said}"
    );
}

// What is on the node's own machine, or unknown of it, keeps it up,
// weighed as a stop another node asks weighs a machine: a session
// living or parked, a program its node holds or a count it doesn't
// say, a heavy run in hand, a record measured too long ago, and a
// start, a run or a carry of the node's own on its way. So does a
// taint that refuses work for good, which nothing would start the
// machine past again; one that would rather not keeps nothing.
#[test]
fn what_is_on_its_own_machine_or_unknown_of_it_keeps_it_up() {
    let now = Timestamp::now();
    let nothing = Seen::default();
    assert_eq!(
        kept(nothing, &skiff(Some(0), 0, 0), now),
        Vec::<String>::new(),
        "nothing is there"
    );
    assert_eq!(
        kept(nothing, &tainted(skiff(Some(0), 0, 0), "prefer_not"), now),
        Vec::<String>::new(),
        "it would rather not take work"
    );
    let holds = |living, parked| Seen {
        held: Held { living, parked },
        ..nothing
    };
    for (seen, own, keeps) in vec![
        (holds(1, 0), skiff(Some(0), 0, 0), "sessions"),
        (holds(0, 1), skiff(Some(0), 0, 0), "parked"),
        (nothing, skiff(Some(2), 0, 0), "holds"),
        (nothing, skiff(None, 0, 0), "holds"),
        (nothing, skiff(Some(0), 1, 0), "runs"),
        (nothing, skiff(Some(0), 0, 600), "unheard"),
        (
            Seen {
                starting: true,
                ..nothing
            },
            skiff(Some(0), 0, 0),
            "starting",
        ),
        (
            Seen {
                handed: 1,
                ..nothing
            },
            skiff(Some(0), 0, 0),
            "handed",
        ),
        (
            Seen {
                carried: true,
                ..nothing
            },
            skiff(Some(0), 0, 0),
            "carries",
        ),
        (nothing, tainted(skiff(Some(0), 0, 0), "never"), "refuses"),
    ] {
        let kept = kept(seen, &own, now);
        assert!(
            kept.iter().any(|one| one == keeps),
            "it is kept by {keeps}: {kept:?}"
        );
    }
}

// A machine kept for runs refuses every session for good and is
// still one a start brings back as it was: what its own record says
// a session started there would lack, and its own word that it takes
// runs alone, keep no run off and keep it up by nothing. Any other
// taint that says never beside them keeps it up as before, one
// declared under a lack's key among them.
#[test]
fn a_machine_that_takes_runs_alone_is_kept_up_by_no_taint_of_that() {
    let now = Timestamp::now();
    let idle = || skiff(Some(0), 0, 0);
    let alone = [("runs-alone", "never")];
    for (own, how) in [
        (
            lacking(idle()),
            "its record says a session would lack a thing",
        ),
        (declaring(idle(), &alone), "it declares it takes runs alone"),
        (declaring(lacking(idle()), &alone), "it says both"),
    ] {
        assert_eq!(
            kept(Seen::default(), &own, now),
            Vec::<String>::new(),
            "{how}, and nothing is there"
        );
    }
    let held = [("runs-alone", "never"), ("key-held", "never")];
    let named = [("lacks-atoll", "never")];
    for (own, how) in [
        (declaring(lacking(idle()), &held), "it holds a key too"),
        (declaring(idle(), &named), "it declares a lack's key itself"),
    ] {
        assert_eq!(
            kept(Seen::default(), &own, now),
            vec!["refuses".to_owned()],
            "{how}, which refuses for good"
        );
    }
}

// One machine goes at a time: a machine the node saw taking work at
// one look and not at the next went down then, by the node's own
// clock, and for twenty minutes from that look the node asks for no
// stop of its own. Its own machine, and one it never saw taking
// work, went down at no look. What keeps the machine up is said
// before that another went down.
#[test]
fn a_node_asks_for_no_stop_inside_twenty_minutes_of_another_machine_going_down() {
    let began = Instant::now();
    let minute = Duration::from_secs(60);
    let mut went = Went::default();
    let all = [
        seen("kestrel", true),
        seen("osprey", true),
        seen("tern", false),
    ];
    went.see("skiff", &all, began);
    assert_eq!(went.lately(began), None, "none went down at its first look");
    let fewer = [
        seen("kestrel", false),
        seen("osprey", true),
        seen("skiff", false),
    ];
    went.see("skiff", &fewer, began + minute);
    assert_eq!(
        went.lately(began + minute),
        Some("kestrel"),
        "one seen taking work is out of reach at the next look"
    );
    went.see(
        "skiff",
        &[seen("kestrel", true), seen("osprey", true)],
        began + minute * 2,
    );
    assert_eq!(
        went.lately(began + minute + ONE_GOES_IN - Duration::from_secs(1)),
        Some("kestrel"),
        "it counts for twenty minutes, though it came back"
    );
    assert_eq!(
        went.lately(began + minute + ONE_GOES_IN),
        None,
        "and no longer"
    );
    went.see("skiff", &[seen("kestrel", true)], began + minute * 30);
    assert_eq!(
        went.lately(began + minute * 30),
        Some("osprey"),
        "a machine whose record is gone went down too"
    );

    assert_eq!(judged(Vec::new(), None), Ended::Asked);
    assert_eq!(
        judged(Vec::new(), Some("kestrel".to_owned())),
        Ended::Waits("kestrel".to_owned())
    );
    let sessions = vec!["sessions".to_owned()];
    assert_eq!(
        judged(sessions.clone(), Some("kestrel".to_owned())),
        Ended::Kept(sessions)
    );
}

// An asking keeps a line of the day's file and then lays one
// request in a folder of its own in the node's state, made for the
// node's user alone: one line that says the word, the machine, the
// second of the look that decided and why, written beside and put
// in its place whole. A later asking's request takes its place.
#[test]
fn an_asking_keeps_its_line_and_then_lays_one_request() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let looks = looks(dir.path());
    assert_eq!(done(&looks, LOOKED, "skiff", Ended::Asked), Ended::Asked);
    assert_eq!(
        lines_kept(&looks),
        [json!({
            "at": LOOKED, "machine": "skiff", "word": "stops-itself",
            "stops_itself": "asked",
        })],
        "its line"
    );
    let second = LOOKED.parse::<Timestamp>().expect("a time").as_second();
    assert_eq!(
        request(dir.path()),
        Some(format!(
            "stops-itself skiff {second} its look would stop it and nothing is on it\n"
        )),
        "its request"
    );
    let asks = dir.path().join("stops-itself");
    let held = fs::metadata(&asks)
        .expect("the folder")
        .permissions()
        .mode();
    assert_eq!(held & 0o777, 0o700, "its folder is its user's alone");
    let names: Vec<_> = fs::read_dir(&asks)
        .expect("the folder")
        .map(|one| one.expect("a name").file_name())
        .collect();
    assert_eq!(names, ["request"], "nothing lies beside it");

    let later = "2026-12-16T09:20:00Z";
    assert_eq!(done(&looks, later, "skiff", Ended::Asked), Ended::Asked);
    assert_eq!(
        request(dir.path()),
        Some(format!(
            "stops-itself skiff {} its look would stop it and nothing is on it\n",
            second + 1200
        )),
        "a later asking's request takes its place"
    );
    assert_eq!(lines_kept(&looks).len(), 2, "a line an asking");
}

// A machine kept up, and one that waits on another that went down,
// keep their line and lay no request.
#[test]
fn a_machine_left_up_keeps_its_line_and_lays_no_request() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let looks = looks(dir.path());
    let kept = Ended::Kept(vec!["sessions".to_owned(), "runs".to_owned()]);
    assert_eq!(
        done(&looks, LOOKED, "skiff", kept),
        Ended::Kept(vec!["sessions".to_owned(), "runs".to_owned()])
    );
    let waits = Ended::Waits("kestrel".to_owned());
    assert_eq!(
        done(&looks, LOOKED, "skiff", waits),
        Ended::Waits("kestrel".to_owned())
    );
    assert_eq!(
        lines_kept(&looks),
        [
            json!({
                "at": LOOKED, "machine": "skiff", "word": "stops-itself",
                "stops_itself": {"kept": ["sessions", "runs"]},
            }),
            json!({
                "at": LOOKED, "machine": "skiff", "word": "stops-itself",
                "stops_itself": {"waits": "kestrel"},
            }),
        ],
        "their lines"
    );
    assert_eq!(request(dir.path()), None, "no request is laid");
    assert!(
        !dir.path().join("stops-itself").exists(),
        "nor its folder made"
    );
}

// No request is laid where its line can't be kept, nor through a
// link that stands where its folder goes: the asking ends unlaid,
// saying why.
#[test]
fn no_request_is_laid_where_its_line_isnt_kept_or_a_link_stands_for_its_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("stops-and-starts");
    let ended = done(&nowhere, LOOKED, "skiff", Ended::Asked);
    assert!(
        matches!(&ended, Ended::Unlaid(why) if why.contains("isn't kept")),
        "no folder to keep its line in: {ended:?}"
    );
    assert_eq!(request(dir.path()), None, "no request is laid");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let looks = looks(dir.path());
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("a folder");
    std::os::unix::fs::symlink(&elsewhere, dir.path().join("stops-itself")).expect("a link");
    let ended = done(&looks, LOOKED, "skiff", Ended::Asked);
    assert!(matches!(ended, Ended::Unlaid(_)), "a link: {ended:?}");
    assert_eq!(
        fs::read_dir(&elsewhere).expect("the folder").count(),
        0,
        "nothing is laid through the link"
    );
    let lines = lines_kept(&looks);
    assert_eq!(lines.len(), 2, "the asking and its end unlaid: {lines:?}");
    assert!(lines[1]["stops_itself"]["unlaid"].is_string(), "{lines:?}");
}

// A node judges its own machine's stop only where root's file names
// it and its look would stop it, and once in twenty minutes: a
// judging keeps one line, and a look inside twenty minutes of it
// keeps none.
#[tokio::test]
async fn a_node_judges_its_own_stop_where_root_armed_it_and_once_in_twenty_minutes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let looks = looks(dir.path());
    let file = arming(dir.path());
    let stop = line(false, Act::Stop, Some("skiff"));
    let mut asking = Asking::default();

    lay(&file, "stops-itself\nosprey\n");
    skiff
        .stops_itself_as((&file, me()), &stop, None, &mut asking, &looks)
        .await;
    assert_eq!(lines_kept(&looks), [] as [Value; 0], "armed for another");

    lay(&file, "stops-itself\nosprey\nskiff\n");
    let other = line(true, Act::Stop, Some("osprey"));
    skiff
        .stops_itself_as((&file, me()), &other, None, &mut asking, &looks)
        .await;
    assert_eq!(
        lines_kept(&looks),
        [] as [Value; 0],
        "its look would stop another"
    );

    for look in ["the first", "the next"] {
        skiff
            .stops_itself_as((&file, me()), &stop, None, &mut asking, &looks)
            .await;
        let lines = lines_kept(&looks);
        assert_eq!(lines.len(), 1, "one judging, at {look} look: {lines:?}");
        assert_eq!(lines[0]["word"], "stops-itself", "{lines:?}");
        assert_eq!(lines[0]["machine"], "skiff", "{lines:?}");
        assert!(!lines[0]["stops_itself"].is_null(), "{lines:?}");
    }
}
