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
//! session in a pi host has no holder, as one on a node that can't read
//! its hold folder seems to have none. So a machine is empty only where
//! its node holds none and no session a realm lists sits on it either,
//! as mycelium's own placement weighs the two together.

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

/// A machine over its room while another of its realm has room to take
/// work, as their nodes say in `mycelium machines`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crowded {
    pub machine: String,
    /// What it's over, as its node says: `cpu`, `memory`, `io`.
    pub over: Vec<String>,
    /// The machines of its realm over nothing that take builds or VM tests.
    pub roomy: Vec<String>,
    /// How many programs its node says it holds running; none where it
    /// doesn't say so as a whole number, as a node from before `holds`
    /// doesn't.
    pub holds: Option<u64>,
}

impl Crowded {
    /// Whether nothing of Joel's is on it to move: its node holds none
    /// running, and of the machines `with_sessions`, those a session
    /// listed sits on, it is none. With the sessions unread it isn't
    /// taken for empty.
    #[must_use]
    pub fn empty(&self, with_sessions: Option<&BTreeSet<String>>) -> bool {
        self.holds == Some(0) && with_sessions.is_some_and(|on| !on.contains(&self.machine))
    }
}

/// The machines a session sits on, busy or between turns, from each
/// realm's `mycelium sessions` answer beside its name; `None` where no
/// realm was asked or one's answer holds no list of sessions, so a
/// machine isn't taken for empty on a list that went unread; a list
/// read that names none is read, and says no machine has one. A session
/// the node calls ended sits nowhere, having let go what it held, and a
/// node calls a parked one ended (mycelium's `mesh::session`). One out
/// of reach, whose machine may yet run it, or in a state not known
/// here, sits where it says.
#[must_use]
pub fn with_sessions(sessions: &[(String, String)]) -> Option<BTreeSet<String>> {
    if sessions.is_empty() {
        return None;
    }
    let mut on = BTreeSet::new();
    for (_, answer) in sessions {
        let listed = serde_json::Deserializer::from_str(answer)
            .into_iter::<serde_json::Value>()
            .map_while(Result::ok)
            .find_map(|said| said["Ok"]["Sessions"].as_array().cloned())?;
        on.extend(
            listed
                .iter()
                .filter(|session| session["state"].as_str() != Some("ended"))
                .filter_map(|session| session["machine"].as_str())
                .filter(|machine| !machine.is_empty())
                .map(str::to_owned),
        );
    }
    Some(on)
}

/// The machines in a `mycelium machines` answer over their room while
/// another has room; `None` when no document in it names the machines,
/// so an answer that went unread isn't taken for an hour none was crowded.
/// Each is named whatever it holds, a machine with room among them: which
/// are empty is the caller's to say, by [`Crowded::empty`].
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
        .filter(|m| takes(&m["room"]))
        .filter_map(|m| m["name"].as_str().map(str::to_owned))
        .collect();
    if roomy.is_empty() {
        return Some(Vec::new());
    }
    Some(
        machines
            .iter()
            .filter_map(|m| {
                let over = words(&m["room"]["over"]);
                (!over.is_empty()).then(|| Crowded {
                    machine: m["name"].as_str().unwrap_or_default().to_owned(),
                    over,
                    roomy: roomy.clone(),
                    holds: m["holds"].as_u64(),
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

    fn machine(name: &str, over: &str, builds: u32) -> String {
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
                },
                Crowded {
                    machine: "also-over".into(),
                    over: vec!["io".into()],
                    roomy: vec!["mac".into()],
                    holds: None,
                },
            ],
            "a machine over its room beside one with room wasn't named, or one that takes \
             no work was counted as room"
        );
    }

    #[test]
    fn a_machine_over_its_room_with_nowhere_else_to_go_is_not_crowded() {
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
            machine("laptop", r#""cpu""#, 0),
            machine("busy", r#""memory""#, 10),
        );
        assert_eq!(
            crowded(&answer),
            Some(Vec::new()),
            "a machine was named crowded with no other machine having room"
        );
        assert_eq!(
            crowded("not json"),
            None,
            "an answer that doesn't parse was read as one naming machines"
        );
    }

    /// A machine's own record with `holds` put first in it, as its node
    /// says it, or with nothing more where `holds` is empty.
    fn holding(record: &str, holds: &str) -> String {
        record.replacen('{', &format!("{{{holds}"), 1)
    }

    /// On 14 December a cloud machine holding nothing, its processors
    /// busy with the runs laid on it, was named over its room every hour.
    /// What its node holds is read only as a whole number, so each other
    /// shape is unsaid and the machine named as before; and a machine
    /// holding nothing is the commonest one with room, so it still counts
    /// as room.
    #[test]
    fn what_a_crowded_machines_node_holds_is_read_and_one_holding_none_is_still_room() {
        let over = |name: &str, holds: &str| holding(&machine(name, r#""cpu""#, 0), holds);
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{},{},{},{},{}]}}}}"#,
            over("laid-on", r#""holds":0,"#),
            over("held", r#""holds":3,"#),
            over("unsaid", ""),
            over("in-words", r#""holds":"0","#),
            over("in-a-float", r#""holds":0.0,"#),
            over("under-none", r#""holds":-1,"#),
            over("null", r#""holds":null,"#),
            holding(&machine("mac", "", 10), r#""holds":0,"#),
        );
        let read = crowded(&answer).unwrap_or_default();
        assert_eq!(
            read.iter()
                .map(|c| (c.machine.as_str(), c.holds))
                .collect::<Vec<_>>(),
            [
                ("laid-on", Some(0)),
                ("held", Some(3)),
                ("unsaid", None),
                ("in-words", None),
                ("in-a-float", None),
                ("under-none", None),
                ("null", None),
            ],
            "what a machine over its room holds wasn't read as its node says it, or one was \
             left unnamed"
        );
        assert!(
            read.iter().all(|c| c.roomy == ["mac"]),
            "a machine holding nothing, over nothing and taking builds wasn't counted as \
             room: {read:?}"
        );
    }

    /// `holds` counts the programs a node holds running, and a session in
    /// a pi host has no holder, so a machine full of such sessions says it
    /// holds none: only one no listed session sits on either is empty.
    /// The sessions are in the shape a node serves them: a state of busy,
    /// idle, ended or unreachable, a parked one ended with its presence
    /// saying parked. Two realms that both answer are read together.
    #[test]
    fn a_machine_is_empty_only_where_its_node_holds_none_and_no_session_sits_on_it() {
        let realm = |name: &str, listed: &str| {
            let answer = format!(r#"{{"Ok":{{"Sessions":[{listed}]}}}}"#);
            (name.to_owned(), answer)
        };
        let read = vec![
            realm(
                "personal",
                r#"{"machine":"hosted","state":"idle"},{"machine":"working","state":"busy"},
                   {"machine":"left","state":"ended"},
                   {"machine":"asleep","state":"ended","presence":{"state":"parked"}},
                   {"machine":"far","state":"unreachable"},
                   {"machine":"odd","state":"waking"},{"machine":"stateless"},
                   {"machine":"","state":"busy"},{"state":"busy"}"#,
            ),
            realm("work", r#"{"machine":"at-work","state":"idle"}"#),
        ];
        let on = with_sessions(&read);
        assert_eq!(
            on.clone().map(|on| on.into_iter().collect::<Vec<_>>()),
            Some(vec![
                "at-work".to_owned(),
                "far".to_owned(),
                "hosted".to_owned(),
                "odd".to_owned(),
                "stateless".to_owned(),
                "working".to_owned(),
            ]),
            "a session busy, between turns, out of reach or in a state not known here \
             wasn't read as on its machine, in whichever realm lists it, or one ended, \
             parked or naming no machine was"
        );
        let with = |answer: &str| {
            let mut realms = read.clone();
            realms.push(("third".to_owned(), answer.to_owned()));
            with_sessions(&realms).map(|on| on.len())
        };
        assert_eq!(
            [
                with("not json"),
                with(""),
                with(r#"{"Err":"no node"}"#),
                with(r#"{"Ok":{"Machines":[]}}"#),
                with_sessions(&[]).map(|on| on.len()),
            ],
            [None; 5],
            "a realm whose sessions went unread, refused or unsaid, or no realm asked, was \
             read as naming none"
        );
        assert_eq!(
            (
                with(r#"{"Ok":{"Sessions":[]}}"#),
                with_sessions(&[realm("personal", "")]),
            ),
            (Some(6), Some(BTreeSet::new())),
            "a realm read as listing no session was taken for one unread"
        );
        let over = |machine: &str, holds: Option<u64>| Crowded {
            machine: machine.to_owned(),
            over: vec!["cpu".to_owned()],
            roomy: vec!["mac".to_owned()],
            holds,
        };
        assert_eq!(
            [
                over("laid-on", Some(0)).empty(on.as_ref()),
                over("left", Some(0)).empty(on.as_ref()),
                over("asleep", Some(0)).empty(on.as_ref()),
                over("hosted", Some(0)).empty(on.as_ref()),
                over("laid-on", Some(1)).empty(on.as_ref()),
                over("laid-on", None).empty(on.as_ref()),
                over("laid-on", Some(0)).empty(None),
            ],
            [true, true, true, false, false, false, false],
            "a machine was taken for empty with a session on it, with its node holding one \
             or not saying, or with the sessions unread; or one with none wasn't"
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
