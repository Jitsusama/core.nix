//! Rounds made whole against a stand-in mycelium, a stand-in door and a
//! folder of messages: what each keeps, records and hands the door.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::*;
use crate::common::executable;

/// 16 December 2026 at 04:30:00 UTC, in milliseconds.
const NOW: u64 = 1_797_395_400_000;

/// A minute, in milliseconds.
const MINUTE: u64 = 60_000;

/// A mycelium whose node lists the sessions in `sessions.json` beside
/// it, and gives no answer where that file is gone. It keeps beside it
/// a line for each time it was asked.
const MYCELIUM: &str = r#"#!/bin/sh
[ "$1 $3 $4 $5" = "--realm sessions --output json" ] || exit 64
echo asked >> "$0.asked"
cat "$(dirname "$0")/sessions.json" 2>/dev/null || {
    echo "mycelium: no node answers at /run/$2.sock: refused" >&2
    exit 1
}
"#;

/// A door that keeps each need it was handed beside it, a line each,
/// and then answers as `door.answers`, a script beside it, says.
const DOOR: &str = r#"#!/bin/sh
cat >> "$0.handed"
. "$0.answers"
"#;

/// A machine named kestrel in a folder of the test's own: its node's
/// stand-in, its mesh's messages, its door and the reader's state.
struct Machine {
    folder: tempfile::TempDir,
    written: u32,
}

impl Machine {
    /// One whose node lists HARBOR and SKIFF1 here, both live, and
    /// OSPREY on another machine, and whose door starts TERN01.
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let machine = Self { folder, written: 0 };
        for (name, script) in [("mycelium", MYCELIUM), ("door", DOOR)] {
            executable(&machine.at(name), script);
        }
        for made in ["messages", "state"] {
            fs::create_dir(machine.at(made)).expect("a folder of its own");
        }
        machine.lists(&["HARBOR", "SKIFF1"]);
        machine.door_answers(r#"echo '{"need": "strain@kestrel/n1", "started": "TERN01"}'"#);
        machine
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// Has the node list `here` as this machine's live cells.
    fn lists(&self, here: &[&str]) {
        let mut sessions: Vec<Value> = here
            .iter()
            .map(|address| {
                json!({"address": address, "machine": "kestrel", "state": "busy",
                       "presence": {"addresses": [address], "subjects": ["tern:src/link"]}})
            })
            .collect();
        sessions.push(json!({"address": "OSPREY", "machine": "osprey", "state": "busy"}));
        fs::write(
            self.at("sessions.json"),
            json!({"Ok": {"Sessions": sessions}}).to_string(),
        )
        .expect("the sessions are listed");
    }

    fn door_answers(&self, script: &str) {
        fs::write(self.at("door.answers"), script).expect("the door's answer is written");
    }

    /// Puts `count` messages to `address`, each sent `ago` milliseconds
    /// before [`NOW`].
    fn sends(&mut self, address: &str, count: u32, ago: u64) {
        for _ in 0..count {
            self.written += 1;
            let name = format!("{}-SENDER-1-{:08x}.json", NOW - ago, self.written);
            fs::write(
                self.at("messages").join(name),
                json!({"to": [format!("@{address}")], "text": "words"}).to_string(),
            )
            .expect("the message is written");
        }
    }

    /// An hour in which HARBOR and OSPREY are each sent 66 and six
    /// other cells a few.
    fn strained() -> Self {
        let mut machine = Self::new();
        machine.sends("HARBOR", 66, MINUTE);
        machine.sends("OSPREY", 66, MINUTE);
        for quiet in ["SKIFF1", "QUIET1", "QUIET2", "QUIET3", "QUIET4", "QUIET5"] {
            machine.sends(quiet, 5, MINUTE);
        }
        machine
    }

    /// A round made `later` milliseconds past [`NOW`], through the door
    /// where `door` says, with what it said to its journal.
    fn round(&self, later: u64, door: bool) -> (Result<Outcome, Short>, String) {
        let (messages, mycelium, state) =
            (self.at("messages"), self.at("mycelium"), self.at("state"));
        let door = door.then(|| self.at("door"));
        let mut journal = Vec::new();
        let outcome = Round {
            messages: &messages,
            mycelium: &mycelium,
            realm: "home",
            machine: "kestrel",
            state: &state,
            door: door.as_deref(),
            bars: Bars::default(),
            now_ms: NOW + later,
            patience: Patience {
                asking: Duration::from_secs(600),
                tries: 3,
                between: Duration::ZERO,
                door: Duration::from_secs(600),
            },
        }
        .make(&mut journal);
        (outcome, String::from_utf8_lossy(&journal).into_owned())
    }

    /// What each line of the day's record says moved, with its strain.
    fn recorded(&self) -> Vec<(String, String)> {
        lines(&self.at("state/record/2026-12-16.jsonl"))
            .iter()
            .map(|line| {
                let said = |field: &str| line[field].as_str().unwrap_or_default().to_owned();
                (said("strain"), said("moved"))
            })
            .collect()
    }

    /// Each need the door was handed.
    fn handed(&self) -> Vec<Value> {
        lines(&self.at("door.handed"))
    }
}

/// Each JSON line of `file`, none where it isn't there.
fn lines(file: &Path) -> Vec<Value> {
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of the file is JSON"))
        .collect()
}

fn moved(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|&(strain, moved)| (strain.to_owned(), moved.to_owned()))
        .collect()
}

const HARBOR: &str = "strain/overloaded/HARBOR";

#[test]
fn an_overloaded_cell_of_this_machine_is_recorded_and_its_need_put_once() {
    let machine = Machine::strained();
    let (first, journal) = machine.round(0, true);
    assert_eq!(
        first,
        Ok(Outcome {
            stand: 1,
            newly: 1,
            eased: 0,
            put: 1
        }),
        "{journal}"
    );
    assert_eq!(
        journal,
        "strain-reader: 1 of this machine's 2 cells stand overloaded: HARBOR 66; 1 newly, 0 \
         eased, 1 needs put; the median cell was sent 5; 162 messages read, 0 unread, 0 left\n"
    );
    assert_eq!(
        machine.recorded(),
        moved(&[(HARBOR, "stands"), (HARBOR, "needed")])
    );
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(
        record[1],
        json!({"at": "2026-12-16T04:30:00Z", "strain": HARBOR, "moved": "needed",
               "need": "strain@kestrel/n1", "took": null, "started": "TERN01"})
    );
    let handed = machine.handed();
    assert_eq!(handed.len(), 1, "the door was handed {handed:?}");
    assert_eq!(handed[0]["about"], json!(["tern:src/link"]));
    assert_eq!(handed[0]["passOver"], json!(["HARBOR"]));

    // A minute on it still stands: nothing more is recorded or put.
    let (second, journal) = machine.round(MINUTE, true);
    assert_eq!(
        second,
        Ok(Outcome {
            stand: 1,
            newly: 0,
            eased: 0,
            put: 0
        }),
        "{journal}"
    );
    assert_eq!(machine.recorded().len(), 2, "nothing was recorded twice");
    assert_eq!(machine.handed().len(), 1, "the door was asked once");
}

#[test]
fn a_cell_sent_as_much_on_another_machine_is_no_strain_here() {
    let machine = Machine::strained();
    let (outcome, _) = machine.round(0, true);
    assert_eq!(outcome.map(|outcome| outcome.stand), Ok(1));
    let stands = Standing::read(&machine.at("state")).0;
    let units: Vec<&String> = stands.strains.keys().collect();
    assert_eq!(units, [HARBOR], "OSPREY is another machine's to judge");
}

#[test]
fn a_strain_eases_once_the_hour_holds_under_half_the_floor_and_is_recorded_once() {
    let machine = Machine::strained();
    machine.round(0, true).0.expect("the first round is made");
    // An hour and a half on, the messages are out of the hour.
    let later = 90 * MINUTE;
    let (eased, journal) = machine.round(later, true);
    assert_eq!(
        eased,
        Ok(Outcome {
            stand: 0,
            newly: 0,
            eased: 1,
            put: 0
        }),
        "{journal}"
    );
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(
        record[2],
        json!({"at": "2026-12-16T06:00:00Z", "strain": HARBOR, "moved": "eased",
               "heard": 0, "stood": 5400, "why": "fell"})
    );
    assert_eq!(Standing::read(&machine.at("state")).0, Standing::default());
    machine
        .round(later + MINUTE, true)
        .0
        .expect("a round is made");
    assert_eq!(machine.recorded().len(), 3, "it eased once");
}

#[test]
fn a_cell_that_leaves_this_machine_eases_here_as_gone() {
    let machine = Machine::strained();
    machine.round(0, true).0.expect("the first round is made");
    machine.lists(&["SKIFF1"]);
    let (outcome, journal) = machine.round(MINUTE, true);
    assert_eq!(outcome.map(|outcome| outcome.eased), Ok(1), "{journal}");
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(record[2]["why"], "gone");
    assert_eq!(record[2]["heard"], 66);
}

#[test]
fn a_reader_told_no_door_records_the_strain_and_puts_its_need_once_told_one() {
    let machine = Machine::strained();
    let (doorless, _) = machine.round(0, false);
    assert_eq!(
        doorless.map(|outcome| (outcome.stand, outcome.put)),
        Ok((1, 0))
    );
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(record[1]["moved"], "unneeded");
    assert_eq!(record[1]["why"], "the reader is told no door");
    machine.round(MINUTE, false).0.expect("a round is made");
    assert_eq!(
        machine.recorded().len(),
        2,
        "it is said once that no need was put"
    );
    let (told, _) = machine.round(2 * MINUTE, true);
    assert_eq!(told.map(|outcome| outcome.put), Ok(1));
    assert_eq!(
        machine.recorded(),
        moved(&[(HARBOR, "stands"), (HARBOR, "unneeded"), (HARBOR, "needed")])
    );
}

#[test]
fn a_door_that_says_later_is_asked_again_and_one_that_refuses_is_not() {
    let machine = Machine::strained();
    machine.door_answers("echo 'the start book is full' >&2; exit 75");
    let (later, _) = machine.round(0, true);
    assert_eq!(later.map(|outcome| outcome.put), Ok(0));
    assert_eq!(machine.recorded(), moved(&[(HARBOR, "stands")]));
    assert_eq!(
        Standing::read(&machine.at("state")).0.strains[HARBOR].need,
        Need::Waits(1)
    );
    machine.door_answers("echo 'strain@kestrel may start nothing' >&2; exit 77");
    machine.round(MINUTE, true).0.expect("a round is made");
    machine.round(2 * MINUTE, true).0.expect("a round is made");
    assert_eq!(machine.handed().len(), 2, "asked once more, then no more");
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(
        record[1]["why"],
        "the door refused it: it ended 77: strain@kestrel may start nothing"
    );
}

#[test]
fn a_door_that_says_later_for_an_hour_of_rounds_is_given_up_on() {
    let machine = Machine::strained();
    machine.door_answers("exit 75");
    machine.round(0, true).0.expect("the first round is made");
    let mut standing = Standing::read(&machine.at("state")).0;
    if let Some(strain) = standing.strains.get_mut(HARBOR) {
        strain.need = Need::Waits(MOST_LATER - 1);
    }
    standing.write(&machine.at("state")).expect("it is kept");
    machine.round(MINUTE, true).0.expect("a round is made");
    let record = lines(&machine.at("state/record/2026-12-16.jsonl"));
    assert_eq!(
        record[1]["why"],
        "the door said later 60 times: it ended 75"
    );
    assert_eq!(
        Standing::read(&machine.at("state")).0.strains[HARBOR].need,
        Need::None
    );
}

#[test]
fn a_round_whose_node_gives_no_list_judges_nothing_and_eases_nothing() {
    let machine = Machine::strained();
    machine.round(0, true).0.expect("the first round is made");
    fs::remove_file(machine.at("sessions.json")).expect("the node stops answering");
    let (silent, journal) = machine.round(90 * MINUTE, true);
    assert_eq!(
        silent,
        Err(Short::NoNode(
            "home: it ended 1: mycelium: no node answers at /run/home.sock: refused".to_owned()
        )),
        "{journal}"
    );
    assert_eq!(
        machine.recorded().len(),
        2,
        "nothing eased for want of a list"
    );
    assert!(
        Standing::read(&machine.at("state"))
            .0
            .strains
            .contains_key(HARBOR),
        "what stood still stands"
    );
    let asks = fs::read_to_string(machine.at("mycelium.asked")).unwrap_or_default();
    assert_eq!(
        asks.lines().count(),
        1 + 3,
        "once answered, then its three tries"
    );
}

#[test]
fn a_node_that_answers_on_a_later_try_is_taken_at_its_word() {
    let machine = Machine::strained();
    let sessions = fs::read_to_string(machine.at("sessions.json")).expect("it is there");
    fs::remove_file(machine.at("sessions.json")).expect("the node stops answering");
    // A mycelium that puts the node's list back as it is first asked,
    // so the ask after it is answered.
    let starting = MYCELIUM.replace(
        "echo asked >> \"$0.asked\"",
        "[ -f \"$0.asked\" ] && cp \"$0.later\" \"$(dirname \"$0\")/sessions.json\"\n\
         echo asked >> \"$0.asked\"",
    );
    fs::write(machine.at("mycelium.later"), sessions).expect("the list is kept aside");
    executable(&machine.at("mycelium"), &starting);
    let (outcome, journal) = machine.round(0, true);
    assert_eq!(outcome.map(|outcome| outcome.stand), Ok(1), "{journal}");
}

#[test]
fn a_round_that_cant_list_the_messages_judges_nothing() {
    let machine = Machine::strained();
    machine.round(0, true).0.expect("the first round is made");
    fs::remove_dir_all(machine.at("messages")).expect("the folder goes");
    let (outcome, _) = machine.round(MINUTE, true);
    assert!(
        matches!(&outcome, Err(Short::NoMessages(why)) if why.contains("messages")),
        "{outcome:?}"
    );
    assert_eq!(
        machine.recorded().len(),
        2,
        "nothing eased for want of messages"
    );
}

#[test]
fn no_more_than_a_round_s_bound_of_needs_is_put_at_once() {
    let mut machine = Machine::new();
    let cells: Vec<String> = (0..6).map(|each| format!("CELL{each:02}")).collect();
    let names: Vec<&str> = cells.iter().map(String::as_str).collect();
    machine.lists(&names);
    for cell in &names {
        machine.sends(cell, 70, MINUTE);
    }
    for each in 0..12 {
        machine.sends(&format!("QUIET{each:02}"), 3, MINUTE);
    }
    let (first, journal) = machine.round(0, true);
    assert_eq!(
        first.map(|outcome| (outcome.stand, outcome.put)),
        Ok((6, MOST_A_ROUND)),
        "{journal}"
    );
    let (second, _) = machine.round(MINUTE, true);
    assert_eq!(
        second.map(|outcome| outcome.put),
        Ok(2),
        "the rest, a round on"
    );
    assert_eq!(machine.handed().len(), 6, "each need was put once");
}
