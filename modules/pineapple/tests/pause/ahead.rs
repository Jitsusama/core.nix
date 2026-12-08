//! What a stop does ahead of all it asks of mycelium: agents' timers
//! and work here are written down, then stopped and frozen, before any
//! node is asked a thing, so one that never answers holds none of that
//! up by its wait.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Runs};
use serde_json::{Value, json};

use super::{FROZEN, Machine, machine, plan, scratch};

/// The fake machine, keeping beside each thing asked of it what the
/// stop's record held as it was asked, or nothing where none was yet.
struct Peeking {
    machine: Machine,
    record: PathBuf,
    held: Vec<Value>,
}

impl Runs for Peeking {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let held = fs::read_to_string(&self.record).ok();
        let held = held.and_then(|held| serde_json::from_str(&held).ok());
        self.held.push(held.unwrap_or_default());
        self.machine.run(program, args)
    }
}

/// A stop said on a machine whose mycelium answers `refusing` with a
/// refusal: each thing it asked, and the record as each was asked.
fn stopped(name: &str, refusing: Option<&'static str>) -> (Vec<String>, Vec<Value>) {
    let state = scratch(name);
    let mut here = Peeking {
        machine: Machine {
            refusing,
            ..machine()
        },
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let _ = fs::remove_dir_all(&state);
    (here.machine.asked, here.held)
}

#[test]
fn a_stop_stops_and_freezes_what_runs_here_ahead_of_all_it_asks_of_mycelium() {
    for (name, refusing) in [("ahead", None), ("ahead-refused", Some("mycelium"))] {
        let (asked, held) = stopped(name, refusing);
        let first = |words: &str| asked.iter().position(|asked| asked.starts_with(words));
        let (timers, freeze, node) = (
            first("systemctl --user stop "),
            first("systemctl --user freeze "),
            first("mycelium "),
        );
        assert!(
            timers.is_some() && timers < freeze && freeze < node,
            "{name}: agents' timers are stopped and their work frozen before \
             anything is asked of mycelium, which may never answer: {asked:?}"
        );
        let at = timers.unwrap_or_default();
        let froze: Vec<&str> = FROZEN.split(' ').collect();
        assert_eq!(
            (&held[at]["timers"], &held[at]["froze"]),
            (
                &json!(["cadence.timer", "cadence-day.timer"]),
                &json!(froze)
            ),
            "{name}: and both are written down before either is done, so a stop \
             cut off there is still undone whole: {}",
            held[at]
        );
        assert_eq!(
            asked
                .iter()
                .filter(|asked| asked.contains(" freeze "))
                .count(),
            1,
            "{name}: the work is asked frozen once, not again after the asks: {asked:?}"
        );
    }
}
