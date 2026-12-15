//! How a realm's network stands, as `mycelium health` prints it for a
//! daily read: one JSON line saying each link, how often it dropped in
//! the last day and, while it is down, for how long, the sessions on
//! each machine, the presences written in the last day that still say
//! they run with their process gone, how long the node took to answer,
//! what each link up has sent by the kind of frame, how much of that
//! this machine only passed on, how much went from one worker to
//! another and the quests most of it was shared of, and all of them
//! together, and, while this machine's node refuses its kit, why.
//!
//! Long because its tests, two thirds of it, each say a realm's links
//! and what they kept, and read the line whole.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Value, json};

use crate::facts::{Machine, Readiness};
use crate::link::tally::{self, Count, Shared, Tally};
use crate::record::{Session, State};

/// What one read of a node found.
pub struct Read<'a> {
    /// The realm read.
    pub realm: &'a str,
    /// When, in seconds since the epoch.
    pub at: i64,
    /// This machine, whose node was read, which is no link of its own.
    pub here: &'a str,
    /// Every machine of the realm, as the node holds them.
    pub machines: &'a [Machine],
    /// Every session the node knows of.
    pub sessions: &'a [Session],
    /// The slowest of the node's answers to this read.
    pub slowest: Duration,
}

/// What the store kept of each link, by the machine at its other end.
pub struct Kept<Ended, Refused, Linked, Tallied> {
    /// How many times the link dropped in the last day.
    pub ended: Ended,
    /// Why its last was refused, if none was admitted since.
    pub refused: Refused,
    /// Until when it last stood, in milliseconds since the epoch, if it
    /// ever did: the link's mark ([`crate::store::Store::linked_until`]),
    /// which a link moves only once it has stood a minute past its
    /// catch-up, never when it is merely let in.
    pub linked: Linked,
    /// What its last link sent, by the kind of frame, as that link last
    /// kept it ([`crate::store::Store::tally`]).
    pub tallied: Tallied,
}

/// The line `read` makes, with what `kept` says of each link. A link not
/// up says for how long, in whole seconds, as `downFor`: since it last
/// stood, or null for a machine never linked. So a link down a minute
/// for a restart reads apart from one down all night, and one the other
/// end keeps turning away, or that drops each time before it stands,
/// reads as down since it last stood, not since its last try.
///
/// A link up says what it has sent since it began as `sent`, where it
/// kept a tally, and the line says all those links' tallies summed as its
/// own `sent`; a link down sends nothing, so what its last one sent is
/// left out of both. Each `sent` says, where there is any, what this
/// machine only passed on as `passedOn`, and the [`QUESTS_SAID`] quests
/// most was shared of as `quests`, the most first, each with what of it
/// was passed on as its own `passedOn`, and the rest counted together as
/// `otherQuests`. A share that names every quest an end shares is
/// counted under no quest, so `quests` and `otherQuests` together fall
/// short of the `Share` in `kinds` by those lines. A link names only
/// the 64 quests most was shared of over it, so the line's figure for a
/// quest is short by what any link that doesn't name it shared of it,
/// which the line counts in its `otherQuests`. What is said as passed
/// on is the least that was: a file a worker sent home is said as this
/// machine's own from then on, whoever writes it after, since this
/// machine puts a change of its own in the version of each. A link to
/// a worker says as `betweenWorkers` what of its `sent` another worker
/// wrote, none where it counted none: the sessions living on one, the
/// messages said on one, and each file one ever changed, whoever wrote
/// it last. That is about what a link between the workers themselves
/// would take off this machine, counted apart from `passedOn`, and it
/// errs both ways: a file a worker once changed counts each time it
/// goes to another, this machine's own rewrites of it too, one a
/// worker left for a gate never does, and nothing counts that went
/// before this node heard the other machine was a worker, as after
/// it restarts, so a figure compares with another only within one
/// run of the node. A link to a peer leaves it out, machines made for
/// the person among them. And a link still run by a build from before
/// any of these was counted leaves it out until it is dialled again,
/// so the sums are short by what it sent.
#[must_use]
pub fn line<Ended, Refused, Linked, Tallied>(
    read: &Read<'_>,
    kept: &Kept<Ended, Refused, Linked, Tallied>,
) -> Value
where
    Ended: Fn(&str) -> usize,
    Refused: Fn(&str) -> Option<String>,
    Linked: Fn(&str) -> Option<i64>,
    Tallied: Fn(&str) -> Option<Tally>,
{
    let mut summed = Tally::default();
    let links: Vec<Value> = others(read)
        .map(|machine| {
            let ended = (kept.ended)(&machine.name);
            match machine.state {
                Readiness::Ready => {
                    let mut link =
                        json!({"machine": machine.name, "state": "up", "ended24h": ended});
                    if let Some(tally) = (kept.tallied)(&machine.name) {
                        summed.add(&tally);
                        link["sent"] = sent(&tally, Some(tally.since));
                    }
                    return link;
                }
                // Stopped on purpose, it is said so, since when and why,
                // rather than as a link down that wants a look.
                Readiness::Stopped => {
                    let (since, by) = stopped(machine);
                    return json!({
                        "machine": machine.name, "state": "stopped",
                        "since": since, "by": by, "ended24h": ended,
                    });
                }
                Readiness::Unreachable => {}
            }
            // A mark ahead of the read, as a clock stepped back leaves
            // it, reads as down no time rather than a time to come.
            let down =
                (kept.linked)(&machine.name).map(|at| (read.at - at.div_euclid(1000)).max(0));
            // A machine refused, as for speaking another version, says
            // why, so it isn't read as one that is only asleep.
            match (kept.refused)(&machine.name) {
                Some(why) => json!({
                    "machine": machine.name, "state": "refused", "why": why,
                    "ended24h": ended, "downFor": down,
                }),
                None => json!({
                    "machine": machine.name, "state": "unreachable",
                    "ended24h": ended, "downFor": down,
                }),
            }
        })
        .collect();
    whole(read, links, &summed)
}

/// The machines of `read` a link reaches or would: each but its own.
fn others<'a>(read: &'a Read<'_>) -> impl Iterator<Item = &'a Machine> {
    read.machines
        .iter()
        .filter(|machine| machine.name != read.here)
}

/// Since when `machine` is stopped and on whose word, where it says.
fn stopped(machine: &Machine) -> (Option<i64>, Option<&str>) {
    machine
        .stopped
        .as_ref()
        .map(|stopped| (stopped.since, stopped.by.as_str()))
        .unzip()
}

/// The line of `read` whose links are `links`, by their machines' names,
/// which sent `summed` between them.
fn whole(read: &Read<'_>, mut links: Vec<Value>, summed: &Tally) -> Value {
    links.sort_by(|a, b| a["machine"].as_str().cmp(&b["machine"].as_str()));
    let mut sessions: BTreeMap<&str, BTreeMap<&str, u64>> = BTreeMap::new();
    for session in read.sessions {
        let counts = sessions.entry(&session.machine).or_insert_with(|| {
            ["busy", "idle", "parked", "ended", "unreachable"]
                .into_iter()
                .map(|state| (state, 0))
                .collect()
        });
        *counts.entry(counted(session)).or_default() += 1;
    }
    let dead = read
        .sessions
        .iter()
        .filter(|one| dead(one) && lately(one, read.at))
        .count();
    // Whole seconds, as the day's other figures are, rounded so a 7.9 s
    // answer reads as the 8 it nearly was.
    let slowest = (read.slowest.as_millis() + 500) / 1000;
    let mut line = json!({
        "realm": read.realm,
        "at": read.at,
        "links": links,
        "sessions": sessions,
        "deadPresences": dead,
        "slowestAsk": u64::try_from(slowest).unwrap_or(u64::MAX),
    });
    if !summed.kinds.is_empty() {
        line["sent"] = sent(summed, None);
    }
    // A kit this machine's node refused stays off every path until the
    // node starts again, so the read says why while it lasts, escaped as
    // the node's start-up line says it, since a planted file's name can be
    // in it.
    if let Some(why) = read
        .machines
        .iter()
        .find(|machine| machine.name == read.here)
        .and_then(|machine| machine.kit.as_ref()?.refused.as_ref())
    {
        line["kitRefused"] = json!(crate::declared::controls_escaped(why));
    }
    line
}

/// The line `read` makes of what its node alone answered, where the
/// store that keeps each link's history is not the reader's to read,
/// as it isn't a session's on a worker, whose account is another than
/// its node's. It says `"kept": false` and each link only as the node
/// holds its machine: `up`, `stopped` with since when and on whose
/// word, or `down`, which is one out of reach or one refused, since
/// the store alone tells those apart. No `ended24h`, `downFor` or
/// `sent` is said, of a link or of them all: a store that kept
/// nothing would say a link never dropped and never stood.
#[must_use]
pub fn line_unkept(read: &Read<'_>) -> Value {
    let links = others(read)
        .map(|machine| match machine.state {
            Readiness::Ready => json!({"machine": machine.name, "state": "up"}),
            Readiness::Stopped => {
                let (since, by) = stopped(machine);
                json!({
                    "machine": machine.name, "state": "stopped", "since": since, "by": by,
                })
            }
            Readiness::Unreachable => json!({"machine": machine.name, "state": "down"}),
        })
        .collect();
    let mut line = whole(read, links, &Tally::default());
    line["kept"] = json!(false);
    line
}

/// How many quests a `sent` names: enough to say where a link's bytes
/// went, in a line read daily.
const QUESTS_SAID: usize = 10;

/// What `tally` says went: each kind's frames and bytes and all of them
/// together, what of them was only passed on, what of them went from
/// one worker to another, the quests most was shared of, and since
/// when, in milliseconds since the epoch, where that is one link's.
fn sent(tally: &Tally, since: Option<i64>) -> Value {
    let whole = tally.whole();
    let mut sent = json!({"frames": whole.frames, "bytes": whole.bytes, "kinds": tally.kinds});
    if !tally.passed.is_empty() {
        let passed = tally::whole(&tally.passed);
        sent["passedOn"] =
            json!({"frames": passed.frames, "bytes": passed.bytes, "kinds": tally.passed});
    }
    if tally.worker || !tally.between.is_empty() {
        let between = tally::whole(&tally.between);
        sent["betweenWorkers"] =
            json!({"frames": between.frames, "bytes": between.bytes, "kinds": tally.between});
    }
    // The most first, and of those that tie the first by name, so two
    // reads of the same tallies say the same quests.
    let mut quests: Vec<(&String, &Shared)> = tally.quests.iter().collect();
    quests.sort_by_key(|(_, shared)| Reverse(shared.all.bytes));
    let said = quests.len().min(QUESTS_SAID);
    let (named, rest) = quests.split_at(said);
    if !named.is_empty() {
        sent["quests"] = named
            .iter()
            .map(|(quest, shared)| {
                let Count { frames, bytes } = shared.all;
                let mut said = json!({"quest": quest, "frames": frames, "bytes": bytes});
                if shared.passed != Count::default() {
                    said["passedOn"] = json!(shared.passed);
                }
                said
            })
            .collect();
    }
    let others = rest
        .iter()
        .fold(tally.others, |all, (_, shared)| all.and(shared.all));
    if others != Count::default() {
        sent["otherQuests"] = json!(others);
    }
    if let Some(since) = since {
        sent["since"] = json!(since);
    }
    sent
}

/// How long a presence left saying it runs is counted: a day, as the
/// links' endings are, since a daily read wants what is new, and the
/// node keeps an ended session's record long after.
const DEAD_FOR: i64 = 24 * 60 * 60;

/// Whether `session`'s presence was last written within [`DEAD_FOR`] of
/// `at`, in seconds since the epoch. One whose time can't be read counts,
/// so a record gone wrong is seen rather than hidden.
fn lately(session: &Session, at: i64) -> bool {
    session
        .at
        .parse::<jiff::Timestamp>()
        .ok()
        .is_none_or(|written| at - written.as_second() < DEAD_FOR)
}

/// A session's state, as the line counts it: one ended whose presence
/// last said it parked is `parked`, apart from those that closed, as the
/// machines page tells them apart and a parked one may be woken.
fn counted(session: &Session) -> &'static str {
    match session.state {
        State::Busy => "busy",
        State::Idle => "idle",
        State::Ended if session.presence["state"].as_str() == Some("parked") => "parked",
        State::Ended => "ended",
        State::Unreachable => "unreachable",
    }
}

/// Whether `session` ended with its presence still saying it runs: its
/// process went without its session saying so, as a parked or closed one
/// does.
fn dead(session: &Session) -> bool {
    session.state == State::Ended
        && (session.presence["busy"] == Value::Bool(true)
            || matches!(
                session.presence["state"].as_str(),
                Some("busy" | "listening")
            ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(name: &str, state: Readiness) -> Machine {
        serde_json::from_value(json!({
            "name": name,
            "measured_at": "2026-11-12T09:00:00Z",
            "state": state,
            "arch": "x86_64",
            "cpu": {},
        }))
        .expect("a machine reads")
    }

    fn session(id: &str, machine: &str, state: &str, presence: &Value) -> Session {
        serde_json::from_value(json!({
            "id": id,
            "address": id.to_uppercase(),
            "machine": machine,
            "groups": [],
            "state": state,
            "at": "2026-11-12T09:00:00Z",
            "presence": presence,
        }))
        .expect("a session reads")
    }

    /// A reader of what a store kept of a link, by its machine.
    type Reads<T> = fn(&str) -> T;

    /// What a store kept of links, each part read by a plain function.
    type KeptBy =
        Kept<Reads<usize>, Reads<Option<String>>, Reads<Option<i64>>, Reads<Option<Tally>>>;

    /// What a store kept of links that never dropped, were never refused,
    /// never stood and sent nothing.
    fn nothing_kept() -> KeptBy {
        Kept {
            ended: |_: &str| 0,
            refused: |_: &str| None,
            linked: |_: &str| None,
            tallied: |_: &str| None,
        }
    }

    #[test]
    fn a_read_says_each_link_its_drops_and_each_machines_sessions() {
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("tern", Readiness::Ready),
            machine("osprey", Readiness::Unreachable),
        ];
        let busy = json!({"state": "busy", "busy": true});
        let listening = json!({"state": "listening"});
        let parked = json!({"state": "parked"});
        let sessions = [
            session("a", "skiff", "busy", &busy),
            session("b", "skiff", "idle", &listening),
            session("c", "skiff", "ended", &parked),
            session("d", "skiff", "ended", &listening),
            session("e", "skiff", "ended", &busy),
            session("f", "osprey", "unreachable", &listening),
        ];
        let read = Read {
            realm: "personal",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &sessions,
            slowest: Duration::from_millis(7_900),
        };
        let line = line(
            &read,
            &Kept {
                ended: |machine: &str| usize::from(machine == "osprey") * 1_410,
                refused: |_: &str| None,
                linked: |_: &str| Some((1_794_470_400 - 7 * 60) * 1000),
                tallied: |_: &str| None,
            },
        );
        assert_eq!(
            line,
            json!({
                "realm": "personal",
                "at": 1_794_470_400,
                "links": [
                    {
                        "machine": "osprey", "state": "unreachable", "ended24h": 1_410,
                        "downFor": 420,
                    },
                    {"machine": "tern", "state": "up", "ended24h": 0},
                ],
                "sessions": {
                    "osprey": {
                        "busy": 0, "idle": 0, "parked": 0, "ended": 0, "unreachable": 1,
                    },
                    "skiff": {"busy": 1, "idle": 1, "parked": 1, "ended": 2, "unreachable": 0},
                },
                "deadPresences": 2,
                "slowestAsk": 8,
            }),
            "this machine is no link, a parked one is counted apart from those ended, and only \
             an ended one still saying it runs is dead"
        );
    }

    /// A machine its way in said is stopped is down on purpose, so its
    /// link says so, since when and on whose word, and is never read as
    /// one out of reach, which would tell the person it is lost.
    #[test]
    fn a_stopped_link_says_since_when_and_why_rather_than_out_of_reach() {
        let mut osprey = machine("osprey", Readiness::Stopped);
        osprey.stopped = Some(crate::facts::Stopped {
            since: 1_794_470_000,
            said: 1_794_470_000,
            by: "TERMINATED".to_owned(),
        });
        let machines = [machine("skiff", Readiness::Ready), osprey];
        let read = Read {
            realm: "personal",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let line = line(
            &read,
            &Kept {
                ended: |_: &str| 3,
                refused: |_: &str| None,
                linked: |_: &str| Some(1_794_470_000 * 1000),
                tallied: |_: &str| None,
            },
        );
        assert_eq!(
            line["links"],
            json!([{
                "machine": "osprey", "state": "stopped", "since": 1_794_470_000,
                "by": "TERMINATED", "ended24h": 3,
            }]),
            "a stopped machine's link says it is stopped"
        );
    }

    #[test]
    fn a_link_refused_says_why_until_it_is_up() {
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("tern", Readiness::Ready),
            machine("osprey", Readiness::Unreachable),
        ];
        let read = Read {
            realm: "personal",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let why = "osprey speaks link version 2 and skiff 1, so they link again once \
                   skiff's mycelium is as new as osprey's";
        let line = line(
            &read,
            &Kept {
                ended: |_: &str| 0,
                refused: |_: &str| Some(why.to_owned()),
                linked: |_: &str| None,
                tallied: |_: &str| None,
            },
        );
        assert_eq!(
            line["links"],
            json!([
                {
                    "machine": "osprey", "state": "refused", "why": why, "ended24h": 0,
                    "downFor": null,
                },
                {"machine": "tern", "state": "up", "ended24h": 0},
            ]),
            "a refusal says why while no link reaches the machine, and a link up outranks it"
        );
    }

    #[test]
    fn each_link_up_says_what_it_sent_by_kind_and_the_line_sums_them() {
        // Proves health says each link up's frames and bytes by kind, and
        // their sum over the links up, leaving out what a link down last
        // sent.
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("tern", Readiness::Ready),
            machine("osprey", Readiness::Ready),
            machine("wren", Readiness::Unreachable),
        ];
        let read = Read {
            realm: "personal",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let tallied = |machine: &str| {
            let mut tally = Tally::since(1_794_470_000_000);
            match machine {
                "tern" => {
                    tally.count("Presence", 400);
                    tally.count("Presence", 600);
                    tally.count("Message", 60_000);
                }
                "osprey" => tally.count("Presence", 500),
                "wren" => tally.count("Share", 9_000_000),
                _ => {}
            }
            Some(tally)
        };
        let line = line(
            &read,
            &Kept {
                ended: |_: &str| 0,
                refused: |_: &str| None,
                linked: |_: &str| None,
                tallied,
            },
        );
        assert_eq!(
            line["links"][1]["sent"],
            json!({
                "since": 1_794_470_000_000_i64, "frames": 3, "bytes": 61_000,
                "kinds": {
                    "Message": {"frames": 1, "bytes": 60_000},
                    "Presence": {"frames": 2, "bytes": 1_000},
                },
            }),
            "tern's link says each kind it sent: {line}"
        );
        assert_eq!(
            line["sent"],
            json!({
                "frames": 4, "bytes": 61_500,
                "kinds": {
                    "Message": {"frames": 1, "bytes": 60_000},
                    "Presence": {"frames": 3, "bytes": 1_500},
                },
            }),
            "the line sums the links up, leaving out wren's, which is down: {line}"
        );
        assert!(
            line["links"][2].get("sent").is_none(),
            "a link down says nothing sent: {line}"
        );
    }

    /// The `nth` of the quests the links below shared.
    fn quest(nth: u64) -> String {
        format!("QEST-20261117-{nth:06}")
    }

    /// What the link to `machine` kept: tern's passed some on and shared
    /// eleven quests, as much of the first as of the second and all of
    /// the last passed on, having dropped the names of others; osprey's
    /// passed on all it sent, of the first of those quests; and any
    /// other's neither passed on nor shared.
    fn passing(machine: &str) -> Tally {
        let kept = match machine {
            "tern" => json!({
                "since": 5,
                "kinds": {
                    "Share": {"frames": 13, "bytes": 9_000},
                    "Presence": {"frames": 2, "bytes": 1_000},
                },
                "passed": {
                    "Share": {"frames": 4, "bytes": 4_000},
                    "Presence": {"frames": 1, "bytes": 400},
                },
                "quests": (1..=11)
                    .map(|nth| {
                        let mut shared = json!({"frames": 1, "bytes": nth.max(2) * 100});
                        if nth == 11 {
                            shared["passed"] = json!({"frames": 1, "bytes": 1_100});
                        }
                        (quest(nth), shared)
                    })
                    .collect::<serde_json::Map<_, _>>(),
                "others": {"frames": 2, "bytes": 30},
            }),
            "osprey" => json!({
                "since": 5,
                "kinds": {"Share": {"frames": 1, "bytes": 5_000}},
                "passed": {"Share": {"frames": 1, "bytes": 5_000}},
                // The one quest tern's link leaves out of its ten.
                "quests": {quest(2): {
                    "frames": 1, "bytes": 5_000,
                    "passed": {"frames": 1, "bytes": 5_000},
                }},
            }),
            _ => json!({"since": 5, "kinds": {"Presence": {"frames": 1, "bytes": 300}}}),
        };
        serde_json::from_value(kept).expect("a tally reads")
    }

    #[test]
    fn each_link_says_what_it_passed_on_and_the_quests_most_was_shared_of() {
        // Proves health says, of what a link sent, how much this machine
        // only passed on, by kind, and the ten quests most was shared of
        // with the rest counted together, for each link and summed, so a
        // read names the quest a link's bytes went on, and beside each
        // quest what of it was passed on; of two quests as much was
        // shared of, the first by name is the one named; a link that
        // passed nothing on and shared nothing says neither.
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("tern", Readiness::Ready),
            machine("osprey", Readiness::Ready),
            machine("wren", Readiness::Ready),
        ];
        let read = Read {
            realm: "work",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let line = line(
            &read,
            &Kept {
                ended: |_: &str| 0,
                refused: |_: &str| None,
                linked: |_: &str| None,
                tallied: |machine: &str| Some(passing(machine)),
            },
        );
        // The nine quests most was shared of over tern's link, the most
        // first, and the tenth, which ties the eleventh.
        let mut most: Vec<Value> = (3..=11)
            .rev()
            .map(|nth| json!({"quest": quest(nth), "frames": 1, "bytes": nth * 100}))
            .collect();
        most[0]["passedOn"] = json!({"frames": 1, "bytes": 1_100});
        let tenth = json!({"quest": quest(1), "frames": 1, "bytes": 200});
        let tern = &line["links"][1]["sent"];
        assert_eq!(
            tern["passedOn"],
            json!({
                "frames": 5, "bytes": 4_400,
                "kinds": {
                    "Presence": {"frames": 1, "bytes": 400},
                    "Share": {"frames": 4, "bytes": 4_000},
                },
            }),
            "tern's link says what it passed on, by kind: {line}"
        );
        assert_eq!(
            tern["quests"],
            Value::Array(most.iter().cloned().chain([tenth]).collect()),
            "the ten quests most was shared of, the most first, with what of each \
             was passed on: {line}"
        );
        assert_eq!(
            tern["otherQuests"],
            json!({"frames": 3, "bytes": 230}),
            "the eleventh is counted with those the link no longer names: {line}"
        );
        let wren = &line["links"][2]["sent"];
        assert_eq!(wren["frames"], 1, "{line}");
        assert!(
            ["passedOn", "quests", "otherQuests"]
                .iter()
                .all(|key| wren.get(key).is_none()),
            "a link that passed nothing on and shared nothing says neither: {line}"
        );
        assert_eq!(
            line["sent"]["passedOn"],
            json!({
                "frames": 6, "bytes": 9_400,
                "kinds": {
                    "Presence": {"frames": 1, "bytes": 400},
                    "Share": {"frames": 5, "bytes": 9_000},
                },
            }),
            "the line sums what the links passed on: {line}"
        );
        let mut summed = vec![json!({
            "quest": quest(2), "frames": 2, "bytes": 5_200,
            "passedOn": {"frames": 1, "bytes": 5_000},
        })];
        summed.extend(most);
        assert_eq!(
            line["sent"]["quests"],
            Value::Array(summed),
            "the line sums each quest over the links before it takes the ten, so the \
             quest tern's link left out of its ten is whole here and tern's tenth gives \
             way to it: {line}"
        );
        assert_eq!(
            line["sent"]["otherQuests"],
            json!({"frames": 3, "bytes": 230}),
            "and counts the rest together: {line}"
        );
    }

    // On 5 December 2026 the person asked why a home machine's line
    // still carried what two rooms said to each other, and no figure
    // said how much of it that was: what a link passed on told nothing
    // of where it went.
    #[test]
    fn a_link_says_what_it_sent_between_workers() {
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("kestrel", Readiness::Ready),
            machine("wren", Readiness::Ready),
            machine("osprey", Readiness::Ready),
            machine("tern", Readiness::Ready),
        ];
        let read = Read {
            realm: "work",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        // Kestrel, wren and osprey are workers, and osprey was sent
        // nothing another worker wrote; tern is a peer, or a link whose
        // tally an earlier build kept, which says nothing of workers.
        let kept = |machine: &str| -> Tally {
            let mut tally = json!({
                "since": 5,
                "kinds": {
                    "Presence": {"frames": 3, "bytes": 900},
                    "Share": {"frames": 2, "bytes": 8_000},
                },
            });
            match machine {
                "kestrel" => {
                    tally["between"] = json!({
                        "Presence": {"frames": 2, "bytes": 600},
                        "Share": {"frames": 1, "bytes": 4_000},
                    });
                }
                "wren" => {
                    tally["between"] = json!({"Presence": {"frames": 1, "bytes": 300}});
                }
                _ => {}
            }
            if machine != "tern" {
                tally["worker"] = json!(true);
            }
            serde_json::from_value(tally).expect("a tally")
        };
        let line = line(
            &read,
            &Kept {
                ended: |_: &str| 0,
                refused: |_: &str| None,
                linked: |_: &str| None,
                tallied: |machine: &str| Some(kept(machine)),
            },
        );
        let named: Vec<&str> = line["links"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|link| link["machine"].as_str())
            .collect();
        assert_eq!(
            named,
            ["kestrel", "osprey", "tern", "wren"],
            "links by name"
        );
        assert_eq!(
            line["links"][0]["sent"]["betweenWorkers"],
            json!({
                "frames": 3, "bytes": 4_600,
                "kinds": {
                    "Presence": {"frames": 2, "bytes": 600},
                    "Share": {"frames": 1, "bytes": 4_000},
                },
            }),
            "kestrel's link says what it sent on from another worker, by kind: {line}"
        );
        assert_eq!(
            line["links"][1]["sent"]["betweenWorkers"],
            json!({"frames": 0, "bytes": 0, "kinds": {}}),
            "a worker's link that counted nothing of another worker's says none: {line}"
        );
        assert_eq!(
            line["links"][2]["sent"].get("betweenWorkers"),
            None,
            "and a link that never counted it, a peer's or an earlier build's, leaves \
             it out: {line}"
        );
        assert_eq!(
            line["sent"]["betweenWorkers"],
            json!({
                "frames": 4, "bytes": 4_900,
                "kinds": {
                    "Presence": {"frames": 3, "bytes": 900},
                    "Share": {"frames": 1, "bytes": 4_000},
                },
            }),
            "the line sums what the links sent between workers: {line}"
        );
    }

    // Round judge-20261205T045916367-000050 (F1): nothing read the
    // line's own sum where a worker's link had counted none.
    #[test]
    fn a_line_sums_a_workers_link_that_counted_nothing_between_workers_as_none() {
        let machines = ["skiff", "osprey", "tern"].map(|name| machine(name, Readiness::Ready));
        let read = Read {
            realm: "work",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let kept = |worker: bool| -> Tally {
            let shares = json!({"Share": {"frames": 2, "bytes": 8_000}});
            serde_json::from_value(json!({"since": 5, "kinds": shares, "worker": worker}))
                .expect("a tally")
        };
        // What the line sums as sent between workers where `workers`
        // are the links whose far end is one.
        let summed = |workers: &[&str]| {
            let line = line(
                &read,
                &Kept {
                    ended: |_: &str| 0,
                    refused: |_: &str| None,
                    linked: |_: &str| None,
                    tallied: |machine: &str| Some(kept(workers.contains(&machine))),
                },
            );
            line["sent"].get("betweenWorkers").cloned()
        };
        assert_eq!(
            summed(&["osprey"]),
            Some(json!({"frames": 0, "bytes": 0, "kinds": {}})),
            "a worker's link that counted none and a peer's sum to none counted"
        );
        assert_eq!(summed(&[]), None, "and peers' links alone to nothing said");
    }

    #[test]
    fn a_link_down_says_since_it_last_stood_and_one_never_linked_says_null() {
        let machines = [
            machine("skiff", Readiness::Ready),
            machine("tern", Readiness::Unreachable),
            machine("osprey", Readiness::Unreachable),
            machine("wren", Readiness::Unreachable),
        ];
        let at = 1_794_470_400;
        let read = Read {
            realm: "personal",
            at,
            here: "skiff",
            machines: &machines,
            sessions: &[],
            slowest: Duration::ZERO,
        };
        let line = line(
            &read,
            &Kept {
                linked: |machine: &str| match machine {
                    // Part of a second on, which counts no whole second.
                    "tern" => Some((at - 9 * 60 * 60) * 1000 + 999),
                    // As a clock stepped back leaves a mark.
                    "wren" => Some((at + 30) * 1000),
                    _ => None,
                },
                ended: |_: &str| 0,
                refused: |_: &str| None,
                tallied: |_: &str| None,
            },
        );
        let down: Vec<(&str, &Value)> = line["links"]
            .as_array()
            .expect("links")
            .iter()
            .map(|link| (link["machine"].as_str().expect("named"), &link["downFor"]))
            .collect();
        assert_eq!(
            down,
            [
                ("osprey", &Value::Null),
                ("tern", &json!(32_400)),
                ("wren", &json!(0)),
            ],
            "down all night reads apart from never linked, and a mark ahead reads as no time"
        );
    }

    // A session on a room asks its node's worker socket, and its own
    // account keeps nothing of a link. Read as a store that kept
    // nothing, a link that dropped all day said it never dropped, one
    // refused read as only out of reach, and one down as never having
    // stood (council 000039, F1). A read with no store says it kept
    // none and each link only as the node holds its machine.
    #[test]
    fn a_read_with_no_store_says_so_and_each_link_only_as_its_node_holds_it() {
        let mut wren = machine("wren", Readiness::Stopped);
        wren.stopped = Some(crate::facts::Stopped {
            since: 1_794_470_000,
            said: 1_794_470_000,
            by: "TERMINATED".to_owned(),
        });
        let mut skiff = machine("skiff", Readiness::Ready);
        skiff.kit = Some(crate::facts::Kit {
            path: "/home/someone/kit".to_owned(),
            tools: Vec::new(),
            refused: Some("its bin may be written by others".to_owned()),
            made: None,
        });
        let machines = [
            skiff,
            machine("tern", Readiness::Ready),
            machine("osprey", Readiness::Unreachable),
            wren,
        ];
        let busy = json!({"state": "busy", "busy": true});
        let sessions = [
            session("a", "skiff", "busy", &busy),
            session("e", "tern", "ended", &busy),
        ];
        let read = Read {
            realm: "work",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &sessions,
            slowest: Duration::from_millis(7_900),
        };
        assert_eq!(
            line_unkept(&read),
            json!({
                "realm": "work",
                "at": 1_794_470_400,
                "kept": false,
                "links": [
                    {"machine": "osprey", "state": "down"},
                    {"machine": "tern", "state": "up"},
                    {
                        "machine": "wren", "state": "stopped", "since": 1_794_470_000,
                        "by": "TERMINATED",
                    },
                ],
                "sessions": {
                    "skiff": {"busy": 1, "idle": 0, "parked": 0, "ended": 0, "unreachable": 0},
                    "tern": {"busy": 0, "idle": 0, "parked": 0, "ended": 1, "unreachable": 0},
                },
                "deadPresences": 1,
                "slowestAsk": 8,
                "kitRefused": "its bin may be written by others",
            }),
            "no drops, time down or bytes sent, which a store alone keeps; what the node \
             said of its machines and sessions, whole"
        );
    }

    #[test]
    fn a_kit_this_machine_refused_says_why() {
        let why = "its bin may be written by others";
        let kitted = |name: &str, refused: Option<&str>| {
            let mut one = machine(name, Readiness::Ready);
            one.kit = Some(crate::facts::Kit {
                path: "/home/someone/kit".to_owned(),
                tools: Vec::new(),
                refused: refused.map(str::to_owned),
                made: None,
            });
            one
        };
        let read = |machines: &[Machine]| {
            line(
                &Read {
                    realm: "personal",
                    at: 1_794_470_400,
                    here: "skiff",
                    machines,
                    sessions: &[],
                    slowest: Duration::ZERO,
                },
                &nothing_kept(),
            )
        };
        assert_eq!(
            read(&[kitted("skiff", Some(why))])["kitRefused"],
            json!(why),
            "a kit this machine's node refused says why"
        );
        let others = read(&[kitted("tern", Some(why)), kitted("skiff", None)]);
        assert!(
            others.get("kitRefused").is_none(),
            "a kit carried here, or refused on another machine, says nothing: {others}"
        );
        assert_eq!(
            read(&[kitted("skiff", Some("its bin holds \"x\nkit ok\""))])["kitRefused"],
            json!("its bin holds \"x\\nkit ok\""),
            "a name in why can't start a line of its own"
        );
    }

    #[test]
    fn a_presence_left_saying_it_runs_is_counted_for_a_day() {
        let machines = [machine("skiff", Readiness::Ready)];
        let busy = json!({"state": "busy", "busy": true});
        let written = |id: &str, at: &str| {
            let mut one = session(id, "skiff", "ended", &busy);
            at.clone_into(&mut one.at);
            one
        };
        let sessions = [
            written("lately", "2026-11-12T07:00:00Z"),
            written("at-the-edge", "2026-11-11T08:00:01Z"),
            written("yesterday", "2026-11-11T07:59:59Z"),
            written("last-week", "2026-11-05T08:00:00Z"),
            written("unreadable", "sometime"),
        ];
        let read = Read {
            realm: "personal",
            at: 1_794_470_400,
            here: "skiff",
            machines: &machines,
            sessions: &sessions,
            slowest: Duration::ZERO,
        };
        let line = line(&read, &nothing_kept());
        assert_eq!(
            line["deadPresences"], 3,
            "a presence last written within the day is counted, and one whose time can't be \
             read too, so it is seen rather than hidden; one older than a day is not"
        );
    }
}
