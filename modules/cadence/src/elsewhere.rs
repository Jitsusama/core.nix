//! Other machines' updates, read from the node that keeps each realm
//! (`mycelium machines`), so cadence says one failing elsewhere as it
//! says its own. On 15 November the work Mac's updates failed on one test
//! for hours and nothing said so, since cadence watched only this machine.
//!
//! Each machine's node also says its room: the pressure on it, what it's
//! over, and what work it takes. At 14:01 the same day Joel asked why the
//! other machines weren't used more, with this laptop over its room on
//! processor and memory under 115 sessions while the Mac had none of
//! either and 46 GB free, so the hour names a machine crowded so.
//!
//! A machine with no session on it isn't counted: on 14 December a cloud
//! machine with none, its processors busy with the runs laid on it, was
//! named every hour, and there was nothing of his to move off it. Its
//! node's `holds` alone doesn't say so. That counts the programs the
//! node holds running (`mycelium/src/hold/mod.rs`, `running`), and a
//! session in a pi host has no holder. So a machine is empty only where
//! its node holds none and no session a realm lists sits on it either,
//! as mycelium's own placement weighs the two together.
//!
//! Empty is a reading and not a measured fact, and every doubt in it
//! counts the machine. A row of now (`state` is `ready`) says what it
//! holds now. One whose link rests or dropped keeps the room and the
//! count its link last carried, and the sessions told of it since are
//! answered only to `mycelium shown` (`mycelium/src/link/shown.rs`),
//! which this doesn't read. It is judged by what it last said all the
//! same ([`Crowded::lost`]), as every row was before a row's state was
//! read: its machine may run on, and the hour a machine is most crowded
//! is a likely one for its link to drop. Only a machine that is off
//! isn't judged at all ([`Crowded::away`]): it has nothing to move.
//! Every realm's list of sessions must have been read, and every
//! session in it not ended must name its machine. Two things it can't
//! see: a node that can't search its hold folder says it holds none
//! (`hold::running`), and a fenced pi on a worker has no presence, so
//! such a worker reads empty with sessions on it; and a session's state
//! is its own word, so one that says it ended while it runs is not
//! counted on its machine.

use std::collections::BTreeSet;

/// Another machine of the realm whose newest update failed, as its node
/// says in `mycelium machines`.
#[derive(Debug, Clone, PartialEq)]
pub struct Failing {
    pub machine: String,
    /// When its newest update ended, in seconds since the epoch.
    pub at: i64,
    /// The first error its update gave, else the reason its node says.
    pub error: String,
    /// Where a test it built panicked, when one did.
    pub panicked: Option<String>,
}

/// Each realm's other machines whose newest update failed, as the node
/// keeping it says in `machines`, each realm's answer by its name; none
/// from a realm whose node doesn't answer.
#[must_use]
pub fn failing_in(machines: &std::collections::BTreeMap<String, String>) -> Vec<Failing> {
    // Read as the kit reads it, so it matches mycelium's names as the
    // other tools' readings do.
    let this = terminal_kit::environment::machine();
    machines
        .values()
        .flat_map(|answer| failing_elsewhere(answer, &this))
        .collect()
}

/// The machines in a `mycelium machines` answer, but `this`, whose newest
/// update failed; none when the answer doesn't parse.
#[must_use]
pub fn failing_elsewhere(answer: &str, this: &str) -> Vec<Failing> {
    machines(answer)
        .unwrap_or_default()
        .iter()
        .filter(|m| m["name"].as_str().is_some_and(|name| name != this))
        .filter_map(|m| {
            let updated = &m["updated"];
            if updated["step"].as_str() != Some("failed") {
                return None;
            }
            let at = updated["at"].as_str()?.parse::<jiff::Timestamp>().ok()?;
            let lines: Vec<&str> = updated["lines"]
                .as_array()
                .map(|lines| lines.iter().filter_map(serde_json::Value::as_str).collect())
                .unwrap_or_default();
            let error = lines
                .iter()
                .map(|line| line.trim())
                .find(|line| line.starts_with("error:"))
                .or_else(|| updated["why"].as_str())?;
            let panicked = lines
                .iter()
                .find_map(|line| line.find("panicked at ").map(|from| &line[from..]))
                .map(|p| p.trim_end_matches(':').to_owned());
            Some(Failing {
                machine: m["name"].as_str()?.to_owned(),
                at: at.as_second(),
                error: error.to_owned(),
                panicked,
            })
        })
        .collect()
}

/// A machine's row as the crowded measure weighs it, as its node says
/// it in `mycelium machines`: one over its room, which crowds while
/// another of its realm has room to take work ([`Crowded::crowds`]),
/// or one of a machine that is off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crowded {
    pub machine: String,
    /// What it's over, as its node says: `cpu`, `memory`, `io`.
    pub over: Vec<String>,
    /// The machines of its realm over nothing that take builds or VM
    /// tests, but one that is off, which is no room.
    pub roomy: Vec<String>,
    /// How many programs its node says it holds running; none where it
    /// doesn't say so as a whole number, as a node from before `holds`
    /// doesn't.
    pub holds: Option<u64>,
    /// Whether its row is of now: its node answers for it, or a link
    /// carries what it says (its `state` is `ready`).
    pub ready: bool,
    /// Whether its machine is off: its `state` is `stopped`, as
    /// mycelium's `Readiness` says it, on a word other than the two
    /// mycelium says of a machine that runs still (`RUNS_STILL`): its
    /// provider's, or whoever else a node takes a stop from. Nothing
    /// of now can be said of it, and nothing is on it to move.
    pub away: bool,
    /// Whether its row is what a link last carried of a machine that
    /// may run on: its `state` is `unreachable`, or `stopped` while it
    /// runs still or with no word by whom. A row saying no state, or
    /// one not known here, is none of the three: over as it says, and
    /// holding nothing by no word of its.
    pub lost: bool,
    /// When its row was measured, in seconds since the epoch, as its
    /// `measured_at` says; none where it says no time. A row a link
    /// last carried is as old as this.
    pub measured: Option<i64>,
    /// When its way in last said its machine stopped, in seconds since
    /// the epoch, as its stop's record says it (`stopped.said`,
    /// mycelium's `facts::Stopped`); none where it says none as a
    /// whole number past the epoch: the epoch is how `mycelium
    /// machines` prints a stop said with no time, which may be a
    /// moment old. A link known to have
    /// carried the machine well after this carried one that ran after
    /// the stop was last said (the crowded measure's bound). A stop that
    /// says none is handed on as every stop is: how it stands beside
    /// a carry is the measure's to say, which knows the hour. Of a
    /// machine held off or whose link rests it would be when the node
    /// answered, but such a row is none that is off.
    pub stop_said: Option<i64>,
}

impl Crowded {
    /// Whether its node says it holds nothing running, of now or as a
    /// link last carried it. Nothing of Joel's is on it to move where
    /// it says so and no session listed sits on it either
    /// ([`with_sessions`]), which the hour's measure asks.
    #[must_use]
    pub fn bare(&self) -> bool {
        (self.ready || self.lost) && self.holds == Some(0)
    }

    /// Whether it is over its room while another of its realm has
    /// room. A row named may not be: one of a machine that is off is
    /// named whatever it is over, so its stop is weighed beside
    /// another realm's row of its machine, and one over its room is
    /// named whoever has room, for what its node holds ([`crowded`]).
    #[must_use]
    pub fn crowds(&self) -> bool {
        !self.over.is_empty() && !self.roomy.is_empty()
    }
}

/// What ends the words a machine is said stopped by while it runs
/// still: it holds the node off for a while
/// (`mycelium/src/link/membership/held_off.rs`, `HOLD_OFF`), or the
/// node let its link rest (`mycelium/src/link/at_rest.rs`, `SAID`), as
/// mycelium's own `facts::Stopped::runs_still` reads them. Cadence
/// builds against none of mycelium, so `runs-still.sh` holds this line
/// to those two and to how they are read there.
const RUNS_STILL: [&str; 2] = ["(mycelium hold-off)", "its link is let rest"];

/// Whether a machine's row says it is off, and whether it is what a
/// link last carried of one that may run on.
fn not_of_now(machine: &serde_json::Value) -> (bool, bool) {
    let state = machine["state"].as_str();
    let by = machine["stopped"]["by"].as_str().map(str::trim);
    let off = state == Some("stopped")
        && by.is_some_and(|by| {
            !by.is_empty() && !RUNS_STILL.iter().any(|still| by.ends_with(still))
        });
    (
        off,
        !off && matches!(state, Some("stopped" | "unreachable")),
    )
}

/// The machines a session sits on, busy or between turns, from each
/// realm's `mycelium sessions` answer beside its name; else why they
/// can't be said, so no machine is taken for empty on a doubt: no realm
/// was asked, a realm's answer isn't a list of sessions, or a session
/// not ended names no machine and may sit on any. An answer is read as
/// the hour's other readers of it read one (`measures::cells_since`,
/// `carried`): whole, as one document. A list read that names none is
/// read, and says no machine has one. A session the node calls ended
/// sits nowhere, having let go what it held, and a node calls a parked
/// one ended (mycelium's `mesh::session`). One out of reach, whose
/// machine may yet run it, or in a state not known here, sits where it
/// says.
pub fn with_sessions(sessions: &[(String, String)]) -> Result<BTreeSet<String>, String> {
    if sessions.is_empty() {
        return Err("no realm's sessions read".to_owned());
    }
    let mut on = BTreeSet::new();
    for (realm, answer) in sessions {
        let read: serde_json::Value = serde_json::from_str(answer).unwrap_or_default();
        let listed = read["Ok"]["Sessions"]
            .as_array()
            .ok_or_else(|| format!("{realm}'s sessions unread"))?;
        for session in listed {
            if session["state"].as_str() == Some("ended") {
                continue;
            }
            let machine = session["machine"].as_str().unwrap_or_default();
            if machine.is_empty() {
                return Err(format!("a session of {realm} names no machine"));
            }
            on.insert(machine.to_owned());
        }
    }
    Ok(on)
}

/// The machines in a `mycelium machines` answer over their room, each
/// saying whether another has room ([`Crowded::crowds`]); `None` when
/// no document in it names the machines, so an answer that went
/// unread isn't taken for an hour none was crowded. Each is named
/// whatever it holds, a machine with room among them: which are empty
/// is the caller's to say, by [`Crowded::bare`] and the machines
/// sessions sit on ([`with_sessions`]). One over its room where no
/// machine of its realm has room is named too: another realm may
/// list it beside one with room, and what this realm's node holds on
/// it counts there (round 000484, F20).
///
/// A machine its row says is off is named too, whatever the row is
/// over and whether any machine has room: its stop stands over what
/// another realm's link last carried of it, which only the caller,
/// reading every realm, can weigh. Left out here where its record's
/// room was over nothing, as one idle when it was stopped, or where
/// its realm had no machine with room, the stop was never weighed
/// and the machine was counted on the other realm's row (round
/// 000461, F6, F12). Such a row doesn't crowd ([`Crowded::crowds`]).
/// A stop that says no time that reads is named as every stop is,
/// and nothing of it is decided here: this reads one realm and
/// knows no hour, so which stop stands over which carry is the
/// caller's to say (round 000484, F1, F22).
///
/// A machine that is off is no room for another, whatever room its
/// record kept from when it was last heard and whatever its stop
/// says of when (round 000475, F21).
#[must_use]
pub fn crowded(answer: &str) -> Option<Vec<Crowded>> {
    let machines = machines(answer)?;
    let words = |list: &serde_json::Value| -> Vec<String> {
        list.as_array()
            .map(|list| {
                list.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let takes = |room: &serde_json::Value| {
        ["builds", "vm_tests"]
            .iter()
            .any(|work| room["takes"][work].as_u64().is_some_and(|n| n > 0))
    };
    let roomy: Vec<String> = machines
        .iter()
        .filter(|m| m["room"]["over"].is_array() && words(&m["room"]["over"]).is_empty())
        .filter(|m| takes(&m["room"]) && !not_of_now(m).0)
        .filter_map(|m| m["name"].as_str().map(str::to_owned))
        .collect();
    Some(
        machines
            .iter()
            .filter_map(|m| {
                let over = words(&m["room"]["over"]);
                let (away, lost) = not_of_now(m);
                let stop_said = m["stopped"]["said"].as_i64().filter(|said| *said > 0);
                (!over.is_empty() || away).then(|| Crowded {
                    machine: m["name"].as_str().unwrap_or_default().to_owned(),
                    over,
                    roomy: roomy.clone(),
                    holds: m["holds"].as_u64(),
                    ready: m["state"].as_str() == Some("ready"),
                    away,
                    lost,
                    measured: m["measured_at"]
                        .as_str()
                        .and_then(|at| at.parse::<jiff::Timestamp>().ok())
                        .map(jiff::Timestamp::as_second),
                    stop_said,
                })
            })
            .collect(),
    )
}

/// The machines a `mycelium machines` answer names; `None` when no document
/// in it does. The answer is a document a line, the builders' following the
/// machines' once a machine names builders (16 November), so each document
/// is read until one holds the machines.
pub(crate) fn machines(answer: &str) -> Option<Vec<serde_json::Value>> {
    serde_json::Deserializer::from_str(answer)
        .into_iter::<serde_json::Value>()
        .map_while(Result::ok)
        .find_map(|said| said["Ok"]["Machines"].as_array().cloned())
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn machine(name: &str, over: &str, builds: u32) -> String {
        format!(
            r#"{{"name":"{name}","room":{{"over":[{over}],
               "takes":{{"builds":{builds},"vm_tests":0}}}}}}"#
        )
    }

    #[test]
    fn a_machine_over_its_room_while_another_has_room_is_crowded() {
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{}]}}}}"#,
            machine("laptop", r#""memory","cpu""#, 0),
            machine("mac", "", 10),
            machine("takes-nothing", "", 0),
            machine("also-over", r#""io""#, 4),
        );
        assert_eq!(
            crowded(&answer).unwrap_or_default(),
            [
                Crowded {
                    machine: "laptop".into(),
                    over: vec!["memory".into(), "cpu".into()],
                    roomy: vec!["mac".into()],
                    holds: None,
                    ready: false,
                    away: false,
                    lost: false,
                    measured: None,
                    stop_said: None,
                },
                Crowded {
                    machine: "also-over".into(),
                    over: vec!["io".into()],
                    roomy: vec!["mac".into()],
                    holds: None,
                    ready: false,
                    away: false,
                    lost: false,
                    measured: None,
                    stop_said: None,
                },
            ],
            "a machine over its room beside one with room wasn't named, or one that takes \
             no work was counted as room"
        );
    }

    /// A machine with room whose row says no name that reads is room
    /// still, as one over its room with no such name is named still:
    /// left out, a realm whose only room it was read as one with none,
    /// and a machine over its room there was said to crowd nothing
    /// (round 000513, F1, F6, F12, F18).
    #[test]
    fn a_machine_with_room_that_says_no_name_is_room_still() {
        let read = |name: &str| {
            let answer = format!(
                r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
                machine("laptop", r#""cpu""#, 0),
                machine("x", "", 4).replace(r#""name":"x""#, name),
            );
            let rows = crowded(&answer).unwrap_or_default();
            rows.iter()
                .map(|row| (row.crowds(), row.roomy.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            [r#""name":null"#, r#""name":7"#, r#""nome":"x""#].map(read),
            [(); 3].map(|()| vec![(true, vec![String::new()])]),
            "a machine with room whose name is null, a number or not said wasn't \
             counted as room, so the one over its room beside it crowded nothing"
        );
    }

    /// A machine over its room in a realm where none has room doesn't
    /// crowd, and is named all the same: another realm may list it
    /// beside a machine with room, and what this realm's node holds
    /// on it counts there. Left out, a laptop two sessions of this
    /// realm sat on read as holding nothing by the other realm's row
    /// alone, and was set aside (round 000484, F20).
    #[test]
    fn a_machine_over_its_room_with_nowhere_else_to_go_is_named_and_does_not_crowd() {
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{}]}}}}"#,
            machine("laptop", r#""cpu""#, 0),
            machine("busy", r#""memory""#, 10),
            machine("takes-nothing", "", 0),
        );
        let named = crowded(&answer).unwrap_or_default();
        assert_eq!(
            named
                .iter()
                .map(|c| (c.machine.as_str(), c.crowds(), c.roomy.len()))
                .collect::<Vec<_>>(),
            [("laptop", false, 0), ("busy", false, 0)],
            "a machine over its room with no other machine having room wasn't named \
             for what it holds, or was said to crowd, or one over nothing was named"
        );
        assert_eq!(
            crowded("not json"),
            None,
            "an answer that doesn't parse was read as one naming machines"
        );
    }

    /// A machine's own record with `holds` put first in it, as its node
    /// says it, or with nothing more where `holds` is empty.
    pub(super) fn holding(record: &str, holds: &str) -> String {
        record.replacen('{', &format!("{{{holds}"), 1)
    }

    /// On 14 December a cloud machine holding nothing, its processors
    /// busy with the runs laid on it, was named over its room every hour.
    /// What its node holds is read only as a whole number, so each other
    /// shape is unsaid and the machine named as before; and a machine
    /// holding nothing is the commonest one with room, so it still counts
    /// as room. A row saying no state says nothing of when it is of,
    /// and is bare of nothing.
    #[test]
    fn what_a_crowded_machines_node_holds_is_read_and_one_holding_none_is_still_room() {
        let over = |name: &str, holds: &str| holding(&machine(name, r#""cpu""#, 0), holds);
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{},{},{},{},{}]}}}}"#,
            over("laid-on", r#""holds":0,"state":"ready","#),
            over("held", r#""holds":3,"state":"ready","#),
            over("unsaid", r#""state":"ready","#),
            over("in-words", r#""holds":"0","state":"ready","#),
            over("in-a-float", r#""holds":0.0,"state":"ready","#),
            over("under-none", r#""holds":-1,"state":"ready","#),
            over("null", r#""holds":null,"state":"ready","#),
            holding(&machine("mac", "", 10), r#""holds":0,"#),
        );
        let read = crowded(&answer).unwrap_or_default();
        assert_eq!(
            read.first().map(|c| c.roomy.clone()),
            Some(vec!["mac".to_owned()]),
            "a machine holding nothing, over nothing and taking builds wasn't counted as \
             room: {read:?}"
        );
        assert_eq!(
            read.iter()
                .map(|c| (c.machine.as_str(), c.holds, c.bare()))
                .collect::<Vec<_>>(),
            [
                ("laid-on", Some(0), true),
                ("held", Some(3), false),
                ("unsaid", None, false),
                ("in-words", None, false),
                ("in-a-float", None, false),
                ("under-none", None, false),
                ("null", None, false),
            ],
            "what a machine over its room holds wasn't read as its node says it, or one \
             was left unnamed"
        );
        let stateless = crowded(&format!(
            r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
            over("old-node", r#""holds":0,"#),
            machine("mac", "", 10),
        ));
        assert_eq!(
            stateless.map(|read| {
                read.iter()
                    .map(|c| (c.bare(), c.away, c.lost))
                    .collect::<Vec<_>>()
            }),
            Some(vec![(false, false, false)]),
            "a row that says no state was read as of now, or as one its node says isn't"
        );
    }

    /// A row not of now says what a link last carried. One out of
    /// reach, or stopped while its machine runs still, by either word
    /// mycelium ends such a stop's with, or stopped with no word by
    /// whom, an empty one among them, is judged by it all the same,
    /// since its machine may run on. Only one stopped on another word
    /// is off, and only while its state says stopped: a record of a
    /// stop left on a row of another state says nothing.
    #[test]
    fn a_row_not_of_now_is_off_only_on_a_word_that_is_no_running_machines() {
        let row = |name: &str, more: &str| holding(&machine(name, r#""cpu""#, 0), more);
        let stopped = |by: &str| {
            let record = format!(r#""stopped":{{"since":1,"said":1,"by":{by}}},"#);
            format!(r#""holds":0,"state":"stopped",{record}"#)
        };
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{},{},{},{},{},{},{},{},{}]}}}}"#,
            row("by-none", &stopped(r#""""#)),
            row("by-blanks", &stopped(r#""  ""#)),
            row(
                "back",
                &stopped(r#""back is TERMINATED""#).replace("stopped\",", "ready\","),
            ),
            row("dropped", r#""holds":0,"state":"unreachable","#),
            row("dropped-held", r#""holds":3,"state":"unreachable","#),
            row(
                "held-off",
                &stopped(r#""refused until 19:10 (mycelium hold-off)""#)
            ),
            row("resting", &stopped(r#""its link is let rest""#)),
            row("unsaid-why", r#""holds":0,"state":"stopped","#),
            row("by-no-words", &stopped("7")),
            row("halted", &stopped(r#""halted is TERMINATED""#)),
            row("said-inside", &stopped(r#""its link is let rest no more""#)),
            machine("mac", "", 10),
        );
        let read = crowded(&answer).unwrap_or_default();
        let (lost, off) = ((false, true), (true, false));
        assert_eq!(
            read.iter()
                .map(|c| (c.machine.as_str(), (c.away, c.lost), c.bare()))
                .collect::<Vec<_>>(),
            [
                ("by-none", lost, true),
                ("by-blanks", lost, true),
                ("back", (false, false), true),
                ("dropped", lost, true),
                ("dropped-held", lost, false),
                ("held-off", lost, true),
                ("resting", lost, true),
                ("unsaid-why", lost, true),
                ("by-no-words", lost, true),
                ("halted", off, false),
                ("said-inside", off, false),
            ],
            "a row out of reach, or stopped while its machine runs still or by no word, \
             wasn't read as what a link last carried, or one stopped on another word \
             wasn't read as off and bare of nothing"
        );
    }

    /// When a stop was last said is read as its record says it, a
    /// whole number of seconds: one that says none, or says it another
    /// way, says no time, which the hour's measure weighs by.
    /// One at the epoch or before it says no time either: `0` is how
    /// `mycelium machines` prints a stop its node said with none,
    /// since its reader takes none as the epoch and writes that, and
    /// read as a time it lay under every carry (round 000455, F11).
    #[test]
    fn when_a_stop_was_last_said_is_read_only_as_a_whole_number() {
        let row = |name: &str, said: &str| {
            let record = format!(r#""stopped":{{"since":1,{said}"by":"X"}},"#);
            let stopped = format!(r#""state":"stopped",{record}"#);
            holding(&machine(name, r#""cpu""#, 0), &stopped)
        };
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{},{},{},{},{},{}]}}}}"#,
            row("said", r#""said":1794700000,"#),
            row("at-one", r#""said":1,"#),
            row("at-the-epoch", r#""said":0,"#),
            row("before-it", r#""said":-1794700000,"#),
            row("null", r#""said":null,"#),
            row("unsaid", ""),
            row("in-words", r#""said":"1794700000","#),
            row("in-a-float", r#""said":1794700000.5,"#),
            machine("mac", "", 10),
        );
        let read = crowded(&answer).unwrap_or_default();
        assert_eq!(
            read.iter()
                .map(|c| (c.machine.as_str(), c.stop_said))
                .collect::<Vec<_>>(),
            [
                ("said", Some(1_794_700_000)),
                ("at-one", Some(1)),
                ("at-the-epoch", None),
                ("before-it", None),
                ("null", None),
                ("unsaid", None),
                ("in-words", None),
                ("in-a-float", None),
            ],
            "when a stop was last said wasn't read as its record says it, or one that \
             says no whole number, or the epoch or a time before it, was given a time"
        );
    }

    /// A machine its row says is off is named whatever the row is over
    /// and whether any machine of its realm has room: a stop stands
    /// over what another realm's link last carried, so the hour's
    /// measure must be handed it to weigh. A stopped record keeps the
    /// room its node last heard, so one idle as it was stopped is over
    /// nothing, and such a row was dropped here, as was every row of a
    /// realm where none has room (round 000461, F6, F12). It says
    /// whether it crowds, so the measure names no stop that nothing
    /// crowded is beside. A row not off is named only where it is over
    /// its room, and crowds only while another has room.
    #[test]
    fn a_machine_said_off_is_named_whatever_it_is_over_and_whoever_has_room() {
        let stop = r#""holds":0,"state":"stopped","stopped":{"since":1,"said":7,"by":"X"},"#;
        let resting = stop.replace(r#""X""#, r#""its link is let rest""#);
        let rows = |mac: &str| {
            format!(
                r#"{{"Ok":{{"Machines":[{},{},{},{}{mac}]}}}}"#,
                holding(&machine("off-idle", "", 0), stop),
                holding(&machine("off-over", r#""cpu""#, 0), stop),
                holding(&machine("resting-idle", "", 0), &resting),
                holding(&machine("resting-over", r#""cpu""#, 0), &resting),
            )
        };
        let read = |answer: &str| {
            let named = crowded(answer).unwrap_or_default();
            let said = |c: &Crowded| (c.machine.clone(), c.crowds(), c.away, c.stop_said);
            named.iter().map(said).collect::<Vec<_>>()
        };
        let off = |name: &str, crowds: bool| (name.to_owned(), crowds, true, Some(7));
        assert_eq!(
            read(&rows(&format!(",{}", machine("mac", "", 10)))),
            [
                off("off-idle", false),
                off("off-over", true),
                ("resting-over".to_owned(), true, false, Some(7)),
            ],
            "beside a machine with room, a row said off and over nothing wasn't named, \
             or one not off and over nothing was"
        );
        assert_eq!(
            read(&rows("")),
            [
                off("off-idle", false),
                off("off-over", false),
                ("resting-over".to_owned(), false, false, Some(7)),
            ],
            "with no machine having room, a row said off wasn't named, or one not off \
             and over nothing was, or one was said to crowd"
        );
    }

    /// A realm's `mycelium sessions` answer listing `listed`, by its name.
    fn realm(name: &str, listed: &str) -> (String, String) {
        let answer = format!(r#"{{"Ok":{{"Sessions":[{listed}]}}}}"#);
        (name.to_owned(), answer)
    }

    /// Two realms that both answer, their sessions in the shape a node
    /// serves them: a state of busy, idle, ended or unreachable, a parked
    /// one ended with its presence saying parked. An ended one that names
    /// no machine sits nowhere, as any ended one.
    fn two_realms() -> Vec<(String, String)> {
        vec![
            realm(
                "personal",
                r#"{"machine":"hosted","state":"idle"},{"machine":"working","state":"busy"},
                   {"machine":"left","state":"ended"},
                   {"machine":"asleep","state":"ended","presence":{"state":"parked"}},
                   {"machine":"far","state":"unreachable"},
                   {"machine":"odd","state":"waking"},{"machine":"stateless"},
                   {"machine":"","state":"ended"},{"state":"ended"}"#,
            ),
            realm("work", r#"{"machine":"at-work","state":"idle"}"#),
        ]
    }

    /// The machines sessions sit on are said only where every realm's
    /// list was read and every session not ended names its machine: each
    /// doubt says why, so no machine is taken for empty on it. An answer
    /// holding more than its one document is unread, as the hour's other
    /// readers of the same answer take it.
    #[test]
    fn the_machines_sessions_sit_on_are_said_or_why_they_cannot_be() {
        let sat_on = with_sessions(&two_realms()).map(|on| on.into_iter().collect::<Vec<_>>());
        let names = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
        assert_eq!(
            sat_on,
            Ok(names(&[
                "at-work",
                "far",
                "hosted",
                "odd",
                "stateless",
                "working"
            ])),
            "a session busy, between turns, out of reach or in a state not known here \
             wasn't read as on its machine, in whichever realm lists it, or one ended or \
             parked was"
        );
        let with = |answer: &str| {
            let mut realms = two_realms();
            realms.push(("third".to_owned(), answer.to_owned()));
            with_sessions(&realms).map(|on| on.len())
        };
        let unread = || Err("third's sessions unread".to_owned());
        assert_eq!(
            [
                with("not json"),
                with(""),
                with(r#"{"Err":"no node"}"#),
                with(r#"{"Ok":{"Machines":[]}}"#),
                with("{\"Ok\":{\"Sessions\":[]}}\n{\"Ok\":{\"Builders\":[]}}"),
                with_sessions(&[]).map(|on| on.len()),
            ],
            [
                unread(),
                unread(),
                unread(),
                unread(),
                unread(),
                Err("no realm's sessions read".to_owned())
            ],
            "a realm whose sessions went unread, refused or unsaid, or no realm asked, was \
             read as naming none, or didn't say which realm"
        );
        let nameless = |session: &str| with(&realm("third", session).1);
        assert_eq!(
            [
                nameless(r#"{"state":"busy"}"#),
                nameless(r#"{"machine":"","state":"idle"}"#),
                nameless(r#"{"machine":7,"state":"unreachable"}"#),
            ]
            .map(Result::err),
            [(); 3].map(|()| Some("a session of third names no machine".to_owned())),
            "a session not ended that names no machine, and may sit on any, left the \
             machines sessions sit on said"
        );
        assert_eq!(
            (
                with(r#"{"Ok":{"Sessions":[]}}"#),
                with_sessions(&[realm("personal", "")]),
            ),
            (Ok(6), Ok(BTreeSet::new())),
            "a realm read as listing no session was taken for one unread"
        );
    }

    #[test]
    fn another_machines_failed_update_is_read_from_its_node() {
        let answer = r#"{"Ok":{"Machines":[
            {"name":"here","updated":{"at":"2026-11-15T04:17:03Z","step":"failed",
             "why":"this machine's own, which the follower says"}},
            {"name":"fine","updated":{"at":"2026-11-15T04:00:00Z","step":"done"}},
            {"name":"unsaid"},
            {"name":"mac","updated":{"at":"2026-11-15T04:14:23Z","step":"failed",
             "why":"building the system failed (exit status: 1)",
             "lines":["error: Cannot build '/nix/store/ys2n-mycelium-0.1.0.drv'.",
               "       Reason: builder failed with exit code 101.",
               "       > thread 'a_holder' (11811942) panicked at tests/held.rs:118:5:"]}},
            {"name":"fetching","updated":{"at":"2026-11-15T03:00:00Z","step":"failed",
             "why":"fetching the input failed"}}
        ]}}"#;
        assert_eq!(
            failing_elsewhere(answer, "here"),
            [
                Failing {
                    machine: "mac".into(),
                    at: 1_794_716_063,
                    error: "error: Cannot build '/nix/store/ys2n-mycelium-0.1.0.drv'.".into(),
                    panicked: Some("panicked at tests/held.rs:118:5".into()),
                },
                Failing {
                    machine: "fetching".into(),
                    at: 1_794_711_600,
                    error: "fetching the input failed".into(),
                    panicked: None,
                },
            ]
        );
        assert_eq!(failing_elsewhere("not json", "here"), []);
        assert_eq!(failing_elsewhere(r#"{"Err":"no node"}"#, "here"), []);
    }

    #[test]
    fn the_machines_are_read_past_the_builders_line_after_them() {
        let machines = format!(
            r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
            machine("laptop", r#""cpu""#, 0),
            machine("mac", "", 10),
        );
        let builders = r#"{"Ok":{"Builders":[{"name":"lent"}]}}"#;
        let answer = format!("{machines}\n{builders}\n");
        assert_eq!(
            crowded(&answer).map(|c| c.len()),
            Some(1),
            "the builders' line after the machines' made the whole answer unreadable"
        );
        assert_eq!(
            crowded(&format!("{builders}\n{machines}")).map(|c| c.len()),
            Some(1),
            "a builders' line before the machines' hid them"
        );
        let failed = answer.replace(
            r#""name":"mac","#,
            r#""name":"mac","updated":{"at":"2026-11-15T04:14:23Z","step":"failed","why":"x"},"#,
        );
        assert_eq!(
            failing_elsewhere(&failed, "laptop").len(),
            1,
            "the builders' line hid another machine's failed update"
        );
    }
}

#[cfg(test)]
mod stop_tests;
