//! What a stop does ahead of all it asks of mycelium: agents' timers
//! and work here are written down, then stopped and frozen, before any
//! node is asked a thing, so one that never answers holds none of that
//! up by its wait. And what a stop does once that is done and its record
//! can't be written again: it holds here, asks only what it could keep,
//! and says what that leaves.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Runs, Took};
use serde_json::{Value, json};

use super::{FROZEN, Machine, asked_with, machine, plan, resumed, scratch, tend};

/// The fake machine, keeping beside each thing asked of it what the
/// stop's record held as it was asked, or nothing where none was yet.
/// As it is asked what holds `blocked_at`, a folder is put in the way
/// of the record, so nothing written after that ask lands, until it is
/// asked what holds `cleared_at`, where a case names that.
struct Peeking {
    machine: Machine,
    record: PathBuf,
    held: Vec<Value>,
    blocked_at: Option<&'static str>,
    cleared_at: Option<&'static str>,
}

impl Runs for Peeking {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = format!("{} {}", program.to_string_lossy(), args.join(" "));
        let way = self.record.with_extension("new");
        if self.blocked_at.is_some_and(|at| asked.contains(at)) {
            fs::create_dir_all(&way).expect("a folder in the record's way");
        }
        if self.cleared_at.is_some_and(|at| asked.contains(at)) {
            // Asked twice, it finds the way clear the second time.
            let _ = fs::remove_dir(&way);
        }
        let held = fs::read_to_string(&self.record).ok();
        let held = held.and_then(|held| serde_json::from_str(&held).ok());
        self.held.push(held.unwrap_or_default());
        self.machine.run(program, args)
    }
}

/// A stop said under `state` on `machine`, its record blocked from and
/// until the asks `blocked` names: the machine after it, with the record
/// as each thing was asked, and how the stop was taken here.
fn stopped(
    state: &Path,
    machine: Machine,
    blocked: (Option<&'static str>, Option<&'static str>),
) -> (Peeking, Took) {
    let mut here = Peeking {
        machine,
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: blocked.0,
        cleared_at: blocked.1,
    };
    let mut took = pause::stop(&plan(), state, "stop-all-1", "here", 1, &mut here)
        .expect("a stop that wrote down what it pauses here stops");
    (here, took.remove(0))
}

#[test]
fn a_stop_stops_and_freezes_what_runs_here_ahead_of_all_it_asks_of_mycelium() {
    for (name, refusing) in [("ahead", None), ("ahead-refused", Some("mycelium"))] {
        let state = scratch(name);
        let (here, _) = stopped(
            &state,
            Machine {
                refusing,
                ..machine()
            },
            (None, None),
        );
        let (asked, held) = (&here.machine.asked, &here.held);
        let first = |words: &str| asked.iter().position(|asked| asked.starts_with(words));
        let (timers, freeze, node) = (
            first("systemctl --user stop "),
            first("systemctl --user freeze "),
            first("mycelium "),
        );
        assert!(
            timers.is_some() && freeze.is_some() && timers < node && freeze < node,
            "{name}: agents' timers are stopped and their work frozen before \
             anything is asked of mycelium, which may never answer: {asked:?}"
        );
        let at = timers.min(freeze).unwrap_or_default();
        let froze: Vec<&str> = FROZEN.split(' ').collect();
        assert_eq!(
            (
                &held[at]["timers"],
                &held[at]["froze"],
                &held[at]["unlisted"]
            ),
            (
                &json!(["cadence.timer", "cadence-day.timer"]),
                &json!(froze),
                &Value::Null
            ),
            "{name}: and both are written down as listed before either is done, so \
             a stop cut off there is still undone whole: {}",
            held[at]
        );
        assert_eq!(
            asked_with(&here.machine, " freeze ").len(),
            1,
            "{name}: the work is asked frozen once, not again after the asks: {asked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn what_a_stop_couldnt_do_here_is_told_ahead_of_what_mycelium_refused() {
    let state = scratch("ahead-told");
    let (_, took) = stopped(
        &state,
        Machine {
            refusing: Some("mycelium"),
            stuck: vec!["work-1-2.scope"],
            ..machine()
        },
        (None, None),
    );
    let opens: Vec<&str> = took
        .failed
        .iter()
        .map(|why| why.split(':').next().unwrap_or_default())
        .collect();
    assert_eq!(
        opens,
        [
            "couldn't freeze work-1-2.scope",
            "couldn't list the sessions",
            "couldn't refuse agents' starts"
        ],
        "work systemd wouldn't freeze is told first, as it is done first: {:?}",
        took.failed
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_cant_write_down_what_it_pauses_here_fails_with_none_of_it_done() {
    let state = scratch("ahead-unwritten");
    let mut here = Peeking {
        machine: machine(),
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: Some("list-units"),
        cleared_at: None,
    };
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let done = |words: &str| asked_with(&here.machine, words);
    assert_eq!(
        (
            stop.is_err(),
            done("--user stop "),
            done(" freeze "),
            done("mycelium ")
        ),
        (true, Vec::new(), Vec::new(), Vec::new()),
        "a stop whose record can't name what it pauses here fails before it stops, \
         freezes or asks a thing: {stop:?}, {:?}",
        here.machine.asked
    );
    let _ = fs::remove_dir_all(&state);
}

/// What a stop whose record couldn't be written from one ask of
/// mycelium to another, or on, is held to: what it says of that, whether
/// agents' starts were asked refused and the Mac asked to stop, and the
/// machines and starts the record names after.
struct Unkept {
    name: &'static str,
    blocked: (&'static str, Option<&'static str>),
    said: &'static [&'static str],
    refused: bool,
    reached: bool,
    machines: usize,
    starts: usize,
}

const UNKEPT: [Unkept; 5] = [
    Unkept {
        name: "unkept-machines-alone",
        blocked: ("mycelium sessions", Some("mycelium starts list")),
        said: &["couldn't note which machines it asks, so no other machine was asked to stop"],
        refused: true,
        reached: false,
        machines: 0,
        starts: 1,
    },
    Unkept {
        name: "unkept-starts-alone",
        blocked: ("mycelium starts list", Some("machine=mac")),
        said: &["couldn't note whose starts it refuses, so agents' starts weren't refused"],
        refused: false,
        reached: true,
        machines: 1,
        starts: 0,
    },
    Unkept {
        name: "unkept-machines",
        blocked: ("mycelium sessions", None),
        said: &[
            "couldn't note which machines it asks, so no other machine was asked to stop",
            "couldn't note whose starts it refuses, so agents' starts weren't refused",
        ],
        refused: false,
        reached: false,
        machines: 0,
        starts: 0,
    },
    Unkept {
        name: "unkept-starts",
        blocked: ("mycelium starts list", None),
        said: &[
            "couldn't note whose starts it refuses, so agents' starts weren't refused",
            "couldn't note which machines it reached, so each is resumed until it can be",
        ],
        refused: false,
        reached: true,
        machines: 1,
        starts: 0,
    },
    Unkept {
        name: "unkept-refused",
        blocked: ("mycelium starts stop", None),
        said: &[
            "couldn't note which starts it refused, so a resume lets each it asked start",
            "couldn't note which machines it reached, so each is resumed until it can be",
        ],
        refused: true,
        reached: true,
        machines: 1,
        starts: 1,
    },
];

#[test]
fn a_stop_whose_record_cant_be_written_once_it_froze_holds_here_and_says_what_it_left() {
    for row in UNKEPT {
        let name = row.name;
        let state = scratch(name);
        let (mut here, took) = stopped(
            &state,
            Machine {
                stuck: vec!["work-1-2.scope"],
                ..machine()
            },
            (Some(row.blocked.0), row.blocked.1),
        );
        let opens: Vec<&str> = took
            .failed
            .iter()
            .map(|why| why.split(':').next().unwrap_or_default())
            .collect();
        let mut said = vec!["couldn't freeze work-1-2.scope"];
        said.extend(row.said);
        assert_eq!(
            (opens, took.recorded),
            (said, true),
            "{name}: the stop isn't failed: it stands, and says after what it couldn't \
             freeze what it left unasked for want of a record: {:?}",
            took.failed
        );
        assert_eq!(
            (
                !asked_with(&here.machine, "mycelium starts stop").is_empty(),
                !asked_with(&here.machine, "machine=mac").is_empty(),
                asked_with(&here.machine, " freeze ").is_empty(),
            ),
            (row.refused, row.reached, false),
            "{name}: only what the record names is asked, and the work is frozen all \
             the same: {:?}",
            here.machine.asked
        );
        let kept = super::json(&here.record);
        let froze: Vec<&str> = FROZEN.split(' ').collect();
        assert_eq!(
            (
                &kept["froze"],
                kept["machines"].as_array().map(Vec::len),
                kept["starts"].as_array().map(Vec::len),
                pause::stands(&state).as_deref(),
            ),
            (
                &json!(froze),
                Some(row.machines),
                Some(row.starts),
                Some("stop-all-1")
            ),
            "{name}: the record in place names the work frozen and no less than was \
             asked, and the stop stands: {kept}"
        );
        let _ = fs::remove_dir(here.record.with_extension("new"));
        here.blocked_at = None;
        here.machine.asked.clear();
        here.machine.stuck.clear();
        resumed(&state, 2);
        tend(&state, 3, &mut here.machine);
        assert_eq!(
            (
                asked_with(&here.machine, " thaw "),
                asked_with(&here.machine, "--user start ").len(),
                !asked_with(&here.machine, "mycelium starts resume").is_empty(),
                !asked_with(&here.machine, "machine=mac").is_empty(),
            ),
            (
                vec![format!("systemctl --user thaw -- {FROZEN}")],
                1,
                row.starts > 0,
                row.reached
            ),
            "{name}: and a resume undoes all that was done and nothing that wasn't: {:?}",
            here.machine.asked
        );
        let _ = fs::remove_dir_all(&state);
    }
}
