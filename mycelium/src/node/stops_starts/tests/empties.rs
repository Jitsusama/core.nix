//! How an armed node empties a machine it cordons, in cases: what
//! root's file must say of the program, where a machine's sessions
//! land, what the program's end makes of the machine, that a
//! machine emptied is stopped only once nothing is there and
//! nothing that may be needed stayed, and that its cordon comes off
//! at its stop and at no end before it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::{osprey, skiff_beside_osprey, skiff_that_made_osprey};
use super::armed::{folder, lay, me, mode};
use crate::balance::{Load, Pack, Reading, moves};
use crate::declared::Effect;
use crate::facts;
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::empties::{
    Asked, EMPTIED_WITHIN, Emptied, Emptying, Hands, Looked, SETTLED_AFTER, STOPPED_WITHIN, With,
    emptying_as, landings, stayed,
};
use crate::placement::CORDONED;

/// The file under `dir` that would say how a node empties, in a
/// folder held as root's would be.
fn empties_at(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("empties")
}

/// A program under `dir` that keeps what it was asked in `emptied`,
/// a word a line, and ends as `ends` says; and the folder of
/// arrivals it is run with.
pub(super) fn program(dir: &Path, ends: &str) -> With {
    let program = dir.join("empties-a-machine");
    crate::stand_in::program(
        &program,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{asked}'\n{ends}\n",
            asked = dir.join("emptied").display()
        ),
    );
    With {
        program,
        arrivals: dir.join("arrivals"),
    }
}

/// What the program under `dir` was asked, a word a line, none where
/// it wasn't run.
pub(super) fn emptied_with(dir: &Path) -> Option<Vec<String>> {
    let asked = fs::read_to_string(dir.join("emptied")).ok()?;
    Some(asked.lines().map(str::to_owned).collect())
}

/// The folder under `dir` a node's looks are kept in.
pub(super) fn looks(dir: &Path) -> PathBuf {
    let folder = dir.join("stops-and-starts");
    fs::create_dir(&folder).expect("the folder");
    folder
}

/// Each line of the day's file in `folder`, the first kept first.
pub(super) fn kept_lines(folder: &Path) -> Vec<Value> {
    let day = Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC).date();
    let kept = fs::read_to_string(folder.join(format!("{day}.jsonl"))).expect("the day's file");
    (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect()
}

/// The last line of the day's file in `folder`.
fn kept_line(folder: &Path) -> Value {
    kept_lines(folder).pop().expect("one line at the least")
}

/// The one line of the day's file in `folder`, for an act that keeps
/// its end alone: a line beside it is a red, where the last line
/// read by itself would pass over it.
pub(super) fn only_kept_line(folder: &Path) -> Value {
    let mut lines = kept_lines(folder);
    assert_eq!(lines.len(), 1, "one line and no other: {lines:?}");
    lines.remove(0)
}

/// Whether `skiff`'s node turns new work from osprey by a cordon of
/// its own, one that only prefers not: a cordon that refused would
/// take osprey out of the pack its watch holds a verdict of.
pub(super) fn cordoned(skiff: &crate::node::Shared<crate::store::memory::Memory>) -> bool {
    (skiff.demand.tainted().get("osprey")).is_some_and(|taints| {
        (taints.iter()).any(|one| one.key == CORDONED && one.effect == Effect::PreferNot)
    })
}

/// What is asked of an emptying of osprey with `with`, its sessions
/// to land on tern.
fn asked(with: With) -> Asked {
    Asked {
        machine: "osprey".to_owned(),
        with,
        to: Some("tern".to_owned()),
    }
}

// No file is off, and so is a node armed to stop: emptying is said
// by a file of its own, root's as the arming file is, that reads the
// word and then the program, a whole path. Anything else is not
// taken.
#[test]
fn only_roots_file_of_a_program_has_a_node_empty() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = empties_at(dir.path());
    assert_eq!(emptying_as(&file, me()), Emptying::Off, "no file");
    lay(&file, "empties\n/run/empties-a-machine\n");
    let program = PathBuf::from("/run/empties-a-machine");
    assert_eq!(emptying_as(&file, me()), Emptying::On(program.clone()));
    lay(&file, "empties\n/run/empties-a-machine");
    assert_eq!(
        emptying_as(&file, me()),
        Emptying::On(program),
        "its last line not ended"
    );
    for said in [
        "",
        "empties\n",
        "empties\n/run/empties-a-machine\nmore\n",
        "empties\n/run/empties-a-machine\n\n",
        "armed\n/run/empties-a-machine\n",
        "empties\nempties-a-machine\n",
        "empties\n/run/empties\ta-machine\n",
    ] {
        lay(&file, said);
        assert!(
            matches!(emptying_as(&file, me()), Emptying::Untaken(_)),
            "the file {said:?} isn't taken"
        );
    }
    lay(&file, "empties\n/run/empties-a-machine\n");
    mode(&file, 0o664);
    assert!(
        matches!(emptying_as(&file, me()), Emptying::Untaken(why) if why.contains("may write it")),
        "a file its group may write isn't taken"
    );
    assert!(
        matches!(emptying_as(&file, me() + 1), Emptying::Untaken(why) if why.contains("owns")),
        "nor one another user owns"
    );
}

// Root's file names the program alone: the arrivals are read back
// from the folder the node itself keeps each quest's scratch in. A
// node that shares no quests has none, so it empties nothing, and
// its log is told why once, and again only as the reason changes.
#[test]
fn a_node_empties_by_roots_program_and_its_own_scratch_or_says_why_not_once() {
    let mut hands = Hands::default();
    let program = PathBuf::from("/run/empties-a-machine");
    let on = || Emptying::On(PathBuf::from("/run/empties-a-machine"));
    let scratch = Path::new("/home/skiff/scratch");
    assert_eq!(hands.with(Emptying::Off, Some(scratch)), (None, None));
    let with = With {
        program,
        arrivals: scratch.to_owned(),
    };
    assert_eq!(hands.with(on(), Some(scratch)), (Some(with), None));
    let (with, said) = hands.with(on(), None);
    assert_eq!(with, None, "a node that shares no hyphae empties nothing");
    let said = said.expect("its log is told why");
    assert!(said.contains("shares no hyphae"), "{said}");
    assert_eq!(hands.with(on(), None), (None, None), "told once");
    let untaken = || Emptying::Untaken("another user owns it".to_owned());
    let (with, said) = hands.with(untaken(), Some(scratch));
    assert_eq!(with, None, "a file not taken empties nothing");
    let said = said.expect("its log is told the new reason");
    assert!(said.contains("another user owns it"), "{said}");
    assert_eq!(hands.with(untaken(), Some(scratch)), (None, None));
    assert!(hands.with(on(), None).1.is_some(), "and the old one anew");
}

/// The row of `name` in a reading: a machine that takes work and
/// has space for more, its facts said now, spending `spent` of its
/// processors.
fn row(name: &str, spent: f64) -> Load {
    moves::row(name, spent, true)
}

// A machine's sessions land on a machine weighed in the pack that
// takes work, has space for more and is at work on half its
// processors at the most, the least loaded first, and last on one
// the watch would itself let go: never on one over, cordoned,
// refusing, not ready, full, with facts gone old, outside the pack
// or that doesn't say what it spends.
#[test]
fn sessions_land_on_the_least_loaded_machine_that_fits() {
    let mut reading: Reading = super::read(None, 0);
    assert_eq!(landings(&reading), Vec::<String>::new(), "no pack");
    let unfit = [
        Load {
            over: true,
            ..row("over", 0.1)
        },
        Load {
            cordoned: Some("resting".to_owned()),
            ..row("cordoned", 0.1)
        },
        Load {
            refuses: Some("it lacks a kit".to_owned()),
            ..row("refusing", 0.1)
        },
        Load {
            ready: false,
            ..row("unready", 0.1)
        },
        moves::row("full", 0.1, false),
        Load {
            age: Some(900),
            ..row("stale", 0.1)
        },
        Load {
            processor: None,
            ..row("unsaid", 0.1)
        },
        row("busy", 0.51),
        row("outside", 0.1),
    ];
    let fit = [row("tern", 0.4), row("kestrel", 0.2), row("osprey", 0.05)];
    reading.machines = unfit.iter().chain(&fit).cloned().collect();
    let weighed = (reading.machines.iter())
        .map(|one| one.machine.clone())
        .filter(|name| name != "outside")
        .collect();
    reading.pack = Some(Box::new(Pack {
        weighed,
        emptiest_first: vec!["osprey".to_owned(), "kestrel".to_owned()],
        fewer: Some(1),
        ..Pack::default()
    }));
    assert_eq!(
        landings(&reading),
        ["kestrel", "tern", "osprey"],
        "the least loaded that fits first, the one that would go last"
    );
}

// A path the program says stayed on a machine and may be needed
// stands until a later row of the same machine, session and path
// says it was laid or isn't needed: it is counted of that machine
// alone, no file says none, and a row that doesn't read is no
// count at all.
#[test]
fn a_path_that_stayed_stands_until_a_later_row_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(stayed(dir.path(), "osprey").ok(), Some(0), "no file");
    let state = dir.path().join("empties");
    fs::create_dir(&state).expect("the state folder");
    let file = state.join("stayed-needed.tsv");
    let row = |machine: &str, address: &str, path: &str, why: &str| {
        format!("2026-12-16T09:00:00Z\t{machine}\t{address}\tQEST-1\t{path}\t{why}\n")
    };
    let rows = [
        row("osprey", "TERN01", "target/", "stayed: too large"),
        row(
            "osprey",
            "TERN02",
            "all of it",
            "not told: no file says it came",
        ),
        row("kestrel", "TERN03", "target/", "stayed: too large"),
        row("osprey", "TERN01", "target/", "laid: by a later carry"),
        row("osprey", "TERN01", "runs/", "stayed: laid: by nobody"),
    ];
    fs::write(&file, rows.concat()).expect("the file");
    assert_eq!(
        stayed(dir.path(), "osprey").ok(),
        Some(2),
        "one ended, two stand; a why that only holds the word ends nothing"
    );
    assert_eq!(stayed(dir.path(), "kestrel").ok(), Some(1));
    assert_eq!(stayed(dir.path(), "tern").ok(), Some(0));
    let ended = row(
        "osprey",
        "TERN02",
        "all of it",
        "not needed: its holder said so",
    );
    fs::write(&file, rows.concat() + &ended + "half a row\n").expect("the file");
    assert!(
        stayed(dir.path(), "osprey").is_err(),
        "a row that doesn't read may be one that stayed"
    );
}

// The machines a node emptied wait to be stopped while the arming
// file names them, from two minutes after their emptying, so each
// has said itself since, and an hour and a half at the most: one the file
// names no more, every one of a node armed no more, and one emptied
// that long ago are let go, to have their cordons lifted.
#[test]
fn a_machine_emptied_waits_to_be_stopped_while_armed_and_not_for_long() {
    let may = |names: &[&str]| -> May { names.iter().map(|&one| (one.to_owned(), None)).collect() };
    let began = Instant::now();
    let emptied = Emptied::default();
    emptied.add("osprey", began);
    emptied.add("kestrel", began + Duration::from_secs(600));
    let both = may(&["kestrel", "osprey", "tern"]);
    let settled = began + Duration::from_secs(600) + SETTLED_AFTER;
    assert_eq!(emptied.waiting(&both, settled), ["kestrel", "osprey"]);
    assert_eq!(
        emptied.waiting(&both, settled - Duration::from_secs(1)),
        ["osprey"],
        "one emptied under two minutes ago isn't asked stopped yet"
    );
    assert_eq!(emptied.waiting(&may(&["osprey"]), settled), ["osprey"]);
    let soon = began + STOPPED_WITHIN - Duration::from_secs(1);
    assert_eq!(emptied.lapsed(Some(&both), soon), Vec::<String>::new());
    assert_eq!(
        emptied.lapsed(Some(&both), began + STOPPED_WITHIN),
        ["osprey"],
        "one emptied an hour and a half ago is given up"
    );
    assert_eq!(
        emptied.waiting(&both, settled),
        ["kestrel"],
        "and waits no more"
    );
    emptied.add("osprey", began);
    assert_eq!(
        emptied.lapsed(Some(&may(&["osprey"])), began),
        ["kestrel"],
        "one the file names no more is let go"
    );
    assert_eq!(
        emptied.lapsed(None, began),
        ["osprey"],
        "and every one of a node armed no more"
    );
    assert!(!emptied.forget("osprey"), "none is kept");
    assert!(
        EMPTIED_WITHIN > Duration::from_secs(90 * 60),
        "the program is given longer than its own longest run"
    );
}

// An emptying runs the program with the machine left, the machine
// to land on, every session, the node's realm, a reason, the folder
// of arrivals and a state folder of the node's own. A program that
// ends well leaves the machine cordoned as it was and waiting to be
// stopped, its end kept as a line, and lets the next emptying
// begin.
#[tokio::test]
async fn an_emptying_runs_the_program_over_the_sessions_of_a_machine_cordoned() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    skiff.demand.cordon("osprey", "cordoned at an earlier look");
    let folder = looks(dir.path());
    let (emptying, emptied) = (Acting::default(), Emptied::default());
    assert!(emptying.begin("osprey", Instant::now()), "it begins");
    let with = program(dir.path(), "exit 0");
    (skiff.clone())
        .asks_empty(
            asked(with.clone()),
            (emptying.clone(), emptied.clone()),
            Looked::default(),
            folder.clone(),
        )
        .await;
    let ran = emptied_with(dir.path()).expect("the program ran");
    let state = folder.join("empties").display().to_string();
    let arrivals = with.arrivals.display().to_string();
    assert_eq!(
        ran[..7],
        [
            "--from", "osprey", "--to", "tern", "--all", "--realm", "work"
        ],
        "which machine, where to, every session, in which realm: {ran:?}"
    );
    assert_eq!(ran[7], "--why", "a reason: {ran:?}");
    assert_eq!(
        ran[9..],
        ["--arrivals", arrivals.as_str(), "--state", state.as_str()],
        "the folder of arrivals and its own state folder: {ran:?}"
    );
    assert!(cordoned(&skiff), "new work is turned from it still");
    let may: May = [("osprey".to_owned(), None)].into();
    assert_eq!(
        emptied.waiting(&may, Instant::now() + SETTLED_AFTER),
        ["osprey"],
        "it waits to be stopped"
    );
    let line = kept_line(&folder);
    assert_eq!(
        (
            &line["machine"],
            &line["word"],
            &line["empty"],
            &line["to"],
            &line["ended"]
        ),
        (
            &json!("skiff"),
            &json!("armed"),
            &json!("osprey"),
            &json!("tern"),
            &json!("emptied")
        ),
        "the line says whose node emptied which machine onto which: {line}"
    );
    let lines = kept_lines(&folder);
    assert_eq!(lines.len(), 2, "a line as it begins and one as it ends");
    let began = &lines[0];
    assert_eq!(
        (
            &began["machine"],
            &began["word"],
            &began["empty"],
            &began["to"],
            &began["began"],
            &began["ended"]
        ),
        (
            &json!("skiff"),
            &json!("armed"),
            &json!("osprey"),
            &json!("tern"),
            &json!(true),
            &Value::Null
        ),
        "the first says the emptying began, and no end: {began}"
    );
    assert!(
        emptying.begin("kestrel", Instant::now()),
        "the next emptying may begin"
    );
    assert_eq!(
        super::acts::asked(dir.path()),
        None,
        "its provider is asked nothing by an emptying"
    );
}

// A program that ends any other way emptied nothing the node can
// tell: the machine waits for no stop, and the line keeps the code
// it ended with and its last words, so a carry not read back is
// read by whoever keeps the program. Its cordon stays: lifted, the
// machine took work again and was emptied of it twenty minutes on.
#[tokio::test]
async fn a_program_that_ends_badly_leaves_the_cordon_and_says_its_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    skiff.demand.cordon("osprey", "cordoned at an earlier look");
    let folder = looks(dir.path());
    let (emptying, emptied) = (Acting::default(), Emptied::default());
    let with = program(
        dir.path(),
        "echo 'TERN01 was not read back whole' >&2\nexit 1",
    );
    (skiff.clone())
        .asks_empty(
            asked(with),
            (emptying, emptied.clone()),
            Looked::default(),
            folder.clone(),
        )
        .await;
    assert!(cordoned(&skiff), "the cordon stays");
    let may: May = [("osprey".to_owned(), None)].into();
    let later = Instant::now() + SETTLED_AFTER;
    assert_eq!(emptied.waiting(&may, later), Vec::<String>::new());
    let line = kept_line(&folder);
    let lines = kept_lines(&folder);
    assert_eq!(lines.len(), 2, "a line as it begins and one as it ends");
    assert_eq!(lines[0]["began"], json!(true), "a line as it began");
    assert_eq!(line["ended"]["unemptied"]["code"], json!(1), "{line}");
    assert!(
        (line["ended"]["unemptied"]["said"].as_str())
            .is_some_and(|said| said.contains("TERN01 was not read back whole")),
        "its last words are kept: {line}"
    );
}

// Nothing is moved off a machine that keeps copies, which is no
// node's to stop or to empty, nor off one with nowhere for its
// sessions to land: the program isn't run and no work is kept off
// the machine.
#[tokio::test]
async fn a_machine_not_the_nodes_to_stop_or_with_no_landing_is_not_emptied() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    skiff.store.tell_copies(Some("osprey"));
    let folder = looks(dir.path());
    let held = || (Acting::default(), Emptied::default());
    let with = program(dir.path(), "exit 0");
    (skiff.clone())
        .asks_empty(
            asked(with.clone()),
            held(),
            Looked::default(),
            folder.clone(),
        )
        .await;
    let line = kept_line(&folder);
    assert!(
        line["ended"]["not_ours"].is_string(),
        "it keeps copies of the hyphae skiff shares: {line}"
    );
    assert_eq!(
        kept_lines(&folder).len(),
        1,
        "an emptying that never began keeps no line that it did"
    );
    fs::remove_dir_all(&folder).expect("the folder goes");
    let folder = looks(dir.path());
    let nowhere = Asked {
        to: None,
        ..asked(with)
    };
    skiff.store.tell_copies(None);
    skiff
        .clone()
        .asks_empty(nowhere, held(), Looked::default(), folder.clone())
        .await;
    assert_eq!(kept_line(&folder)["ended"], json!("no_landing"));
    assert_eq!(
        kept_lines(&folder).len(),
        1,
        "nor does one with nowhere to land"
    );
    assert_eq!(emptied_with(dir.path()), None, "the program isn't run");
    assert!(!cordoned(&skiff), "no work is kept off the machine");
}

// A machine the program emptied is stopped as any is, once nothing
// is there: its provider stops it, it waits no more and its cordon
// is lifted. One a session stayed on is left up and waits for no
// stop; one kept only by what passes of itself, as a machine not
// heard of late whose record was said too long ago, waits on. Each
// of those two stays cordoned: the stop was refused, and a cordon
// lifted at a refused stop gave the machine work to be moved off it
// again.
#[tokio::test]
async fn a_machine_emptied_stays_cordoned_until_it_is_stopped() {
    let may: May = [("osprey".to_owned(), None)].into();
    for (said, ends, waits, stays) in [
        (osprey(Some(0), 0, 0), json!("stopped"), false, false),
        (
            osprey(Some(2), 0, 0),
            json!({"kept": ["holds"]}),
            false,
            true,
        ),
        (
            osprey(Some(0), 0, 300),
            json!({"kept": ["unheard", "old"]}),
            true,
            true,
        ),
    ] {
        // It says something of itself, as a machine made for
        // agents does: one that says nothing reads out of reach
        // while work is kept off it.
        let said = facts::Machine {
            declared: Some(crate::declared::Declared::default()),
            ..said
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_that_made_osprey(dir.path(), &said, "exit 0");
        let folder = looks(dir.path());
        let (acting, emptied) = (Acting::default(), Emptied::default());
        emptied.add("osprey", Instant::now());
        skiff.demand.cordon("osprey", "emptied in a test");
        (skiff.clone())
            .stops_emptied(
                ("osprey".to_owned(), None),
                (acting, emptied.clone()),
                folder.clone(),
            )
            .await;
        let line = only_kept_line(&folder);
        assert_eq!(
            (&line["stop"], &line["ended"]),
            (&json!("osprey"), &ends),
            "{line}"
        );
        let later = Instant::now() + SETTLED_AFTER;
        assert_eq!(
            emptied.waiting(&may, later).len(),
            usize::from(waits),
            "{ends}"
        );
        assert_eq!(cordoned(&skiff), stays, "its cordon, where it ended {ends}");
    }
}

// A machine a path stayed on that may be needed is never stopped,
// emptied by this look or not: it is kept by that, its provider
// unasked, until a later row ends the path's.
#[tokio::test]
async fn a_machine_a_needed_path_stayed_on_is_left_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let state = folder.join("empties");
    fs::create_dir(&state).expect("the state folder");
    let row = "2026-12-16T09:00:00Z\tosprey\tTERN01\tQEST-1\ttarget/\tstayed: too large\n";
    fs::write(state.join("stayed-needed.tsv"), row).expect("the file");
    let acting = Acting::default();
    (skiff.clone())
        .asks_stop(("osprey".to_owned(), None), acting, folder.clone())
        .await;
    assert_eq!(
        only_kept_line(&folder)["ended"],
        json!({"kept": ["stayed"]})
    );
    assert_eq!(
        super::acts::asked(dir.path()),
        None,
        "its provider is asked nothing"
    );
}

// A node that empties a machine it holds no way to stop leaves the
// stop to the node that does. Its own asking ends as not its to
// stop, and the machine waits on, cordoned: let go, its cordon
// came off and it took work again before the other node's look
// stopped it.
#[tokio::test]
async fn a_machine_emptied_that_another_node_stops_waits_cordoned_for_that_stop() {
    let said = facts::Machine {
        declared: Some(crate::declared::Declared::default()),
        ..osprey(Some(0), 0, 0)
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
    let folder = looks(dir.path());
    let (acting, emptied) = (Acting::default(), Emptied::default());
    emptied.add("osprey", Instant::now());
    skiff.demand.cordon("osprey", "emptied in a test");
    (skiff.clone())
        .stops_emptied(
            ("osprey".to_owned(), None),
            (acting, emptied.clone()),
            folder.clone(),
        )
        .await;
    let line = only_kept_line(&folder);
    assert!(
        line["ended"]["not_ours"].is_string(),
        "the control: its book holds no make of osprey, so the stop isn't its to ask: {line}"
    );
    let may: May = [("osprey".to_owned(), None)].into();
    assert_eq!(
        emptied.waiting(&may, Instant::now() + SETTLED_AFTER),
        ["osprey"],
        "wanted osprey to wait on for the stop another node asks"
    );
    assert!(cordoned(&skiff), "wanted its cordon to stay meanwhile");
}
