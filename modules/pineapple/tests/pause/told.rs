//! What a stop tells as soon as it holds here: once agents' timers and
//! work on this machine are stopped and frozen, and before anything is
//! asked of mycelium, it hands whoever said it each step this machine
//! couldn't take, so Joel's terminal says his agents here are held
//! without waiting on a node that may never answer.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs};

use super::{Machine, machine, plan, scratch};

/// The fake machine, keeping apart what was asked of it once `told`
/// was set, as the stop's telling sets it.
struct Marked<'a> {
    machine: Machine,
    told: &'a Cell<bool>,
    after: Vec<String>,
}

impl Runs for Marked<'_> {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if self.told.get() {
            let asked = format!("{} {}", program.to_string_lossy(), args.join(" "));
            self.after.push(asked);
        }
        self.machine.run(program, args)
    }
}

/// The machine with one unit of agents' work that systemd can't freeze.
fn stuck() -> Machine {
    Machine {
        stuck: vec!["work-1-2.scope"],
        ..machine()
    }
}

/// The machine whose mycelium refuses each thing asked of it.
fn refusing() -> Machine {
    Machine {
        refusing: Some("mycelium"),
        ..machine()
    }
}

#[test]
fn a_stop_tells_what_it_did_here_once_and_before_it_asks_mycelium_a_thing() {
    let rows = [
        ("told", machine as fn() -> Machine, 0, 0),
        // What systemd couldn't freeze is told then, and nothing after.
        ("told-unfrozen", stuck, 1, 1),
        // What mycelium refuses after is no part of what is told then.
        ("told-refused", refusing, 0, 1),
    ];
    for (name, machine, then, all) in rows {
        let state = scratch(name);
        let told = Cell::new(false);
        let mut here = Marked {
            machine: machine(),
            told: &told,
            after: Vec::new(),
        };
        let mut heard: Vec<Vec<String>> = Vec::new();
        let mut tell = |failed: &[String]| {
            told.set(true);
            heard.push(failed.to_vec());
        };
        let took = pause::stop_told(
            &plan(),
            &state,
            "stop-all-1",
            "here",
            1,
            &mut here,
            &mut tell,
        )
        .expect("stops");
        let asked = &here.machine.asked;
        let before = &asked[..asked.len() - here.after.len()];
        let any = |asked: &[String], words: &str| asked.iter().any(|one| one.starts_with(words));
        assert!(
            any(before, "systemctl --user stop ")
                && any(before, "systemctl --user freeze ")
                && !any(before, "mycelium "),
            "{name}: a stop tells once agents' timers are stopped and their work frozen, \
             with nothing asked of mycelium yet: {before:?}"
        );
        assert!(
            !here.after.is_empty() && here.after.iter().all(|one| one.starts_with("mycelium ")),
            "{name}: all it asks after it has told is asked of mycelium: {:?}",
            here.after
        );
        assert_eq!(heard.len(), 1, "{name}: it tells once: {heard:?}");
        let failed = &took[0].failed;
        assert_eq!(
            (heard[0].len(), heard[0].as_slice(), failed.len() >= all),
            (then, &failed[..then], true),
            "{name}: it tells each step this machine couldn't take by then, as the stop's \
             own answer says them first, and nothing of what mycelium refused after: \
             {failed:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn the_line_said_as_a_stop_holds_here_says_whether_all_was_stopped_and_frozen() {
    let asks = "asking mycelium to refuse agents' starts and stop the other machines\n";
    assert_eq!(
        pause::here_first(&plan(), "here", &[]),
        Some(format!(
            "agents' timers and work on here are stopped and frozen; {asks}"
        )),
        "where each step here was taken, the line says agents' timers and work are held"
    );
    let failed = ["couldn't freeze work-1-2.scope: refused".to_owned()];
    assert_eq!(
        pause::here_first(&plan(), "he\u{1b}[2Jre\nnow", &failed),
        Some(format!(
            "not all of agents' timers and work on he [2Jre now could be stopped and frozen; \
             {asks}"
        )),
        "where a step here failed the line doesn't say they are held, and a machine's \
         name moves no terminal and breaks no line"
    );
    let alone = Plan {
        mycelium: None,
        systemctl: PathBuf::from("systemctl"),
        ..Plan::default()
    };
    assert_eq!(
        pause::here_first(&alone, "here", &[]),
        None,
        "where the plan names no mycelium nothing is asked after, so the stop's own line \
         follows at once and no line is said ahead of it"
    );
}
