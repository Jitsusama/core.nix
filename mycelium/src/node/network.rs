//! The realm's networks as the daemon interface holds them: a record each,
//! made by the very model `mycelium networks` draws (`crate::networks`),
//! from the node's own team, session, machine, receptor and builder
//! records and the networks its ties weave (`woven`), so the map, the
//! command and every other reader read one model rather than each making
//! its own. The node's cells (`cell`) are made by the same.
//!
//! A session's record is mostly what the networks never read, so each is
//! made for them lean, with only that of its presence, and let go once
//! its cell is made, and the cells are let go before the records are
//! made: ten thousand cells build within 32 MB with every session woven
//! in a network of ties, in time that grows with them, as
//! `tests/networks.rs` shows.

use std::borrow::Borrow;
use std::collections::{BTreeMap, HashMap};

use serde_json::{Map, Value};

use super::formed::Formed;
use super::{json_of, millis_at};
use crate::daemon;
use crate::group::Group;
use crate::networks::woven::Woven;
use crate::networks::{self, Mycelium, Shape};
use crate::receptor::Source;
use crate::record::{Doing, Mission, Session, State, Want};
use crate::swarm;
use crate::wire::Maker;

/// The kind of a network's records.
pub const KIND: &str = "network";

/// What the node's records hold: its `teams`, `machines`, `receptors` and
/// `builders` records, by key, its `sessions`, each alone or shared as the
/// node holds it, the machine it runs on, and the tree and files networks
/// `formed`.
pub struct Holding<'a, S = Session> {
    /// The machine the node runs on, whose sessions' standing is its own
    /// judgement rather than their presences' word.
    pub machine: &'a str,
    /// Its teams' records.
    pub teams: &'a BTreeMap<String, Value>,
    /// Its sessions.
    pub sessions: &'a [S],
    /// Its machines' records.
    pub machines: &'a BTreeMap<String, Value>,
    /// Its receptors' records.
    pub receptors: &'a BTreeMap<String, Value>,
    /// Its builders' records.
    pub builders: &'a BTreeMap<String, Value>,
    /// The tree and files networks formed, which each making keeps up
    /// to date.
    pub formed: &'a Formed,
    /// The networks its ties weave.
    pub woven: &'a [Woven],
}

/// How a session stands, by the word the daemon interface says it with,
/// such as `running`, or none for one passed over.
pub type Standing<'a> = dyn Fn(&Session) -> Option<&'static str> + 'a;

/// Every network the node's records make, by key, each session standing
/// as `standing` says. Each record carries the fields of the network the
/// networks view makes, and is heard when the latest of its cells was, or
/// its team where its cells say nothing.
pub fn records(
    held: &Holding<'_, impl Borrow<Session>>,
    standing: &Standing<'_>,
) -> BTreeMap<String, daemon::Record> {
    let Made {
        mut mycelium,
        heard,
        ..
    } = made(held, standing);
    // Only its networks are made records, so its cells are let go before
    // they are, never held beside them.
    let networks = std::mem::take(&mut mycelium.networks);
    drop(mycelium);
    of_networks(networks, &heard)
}

/// The records of the networks `made` holds, which it is left without:
/// for one making that gives the cells' records too
/// ([`super::cell::records_of`]), which are made first, so the cells
/// are let go by the time these are made.
pub(super) fn records_of(made: &mut Made) -> BTreeMap<String, daemon::Record> {
    of_networks(std::mem::take(&mut made.mycelium.networks), &made.heard)
}

/// The names each network `made` still holds is heard by, by its
/// record's key: its cells' and its own, the latest heard of which is
/// when it was ([`heard_again`]).
pub(super) fn heard_by(made: &Made) -> Vec<(String, Vec<String>)> {
    let networks = made.mycelium.networks.iter();
    networks
        .map(|network| {
            let names = network.cells.iter().chain([&network.name]);
            (daemon::key(KIND, &network.name), names.cloned().collect())
        })
        .collect()
}

/// Says each of the networks' records `networks` heard when `heard`
/// says the latest of the names it is heard by (`by`) was, as a making
/// of the same would: one heard then already is left the very record
/// it was.
pub(super) fn heard_again(
    networks: &mut BTreeMap<String, daemon::Record>,
    by: &[(String, Vec<String>)],
    heard: &HashMap<String, i64>,
) {
    for (key, names) in by {
        let latest = names.iter().filter_map(|name| heard.get(name)).max();
        if let Some(record) = networks.get_mut(key) {
            heard_at(record, latest.copied().unwrap_or_default());
        }
    }
}

/// Says `record` heard at `heard`, where it says another time: the
/// record a making would give of the same fields heard then, since a
/// record's bytes are its fields in order and its numbers are read
/// back as they were written.
pub(super) fn heard_at(record: &mut daemon::Record, heard: i64) {
    if record.heard() == heard {
        return;
    }
    let mut said = record.value();
    if let Some(fields) = said.as_object_mut() {
        fields.insert("heard".to_owned(), heard.into());
        *record = daemon::Record::from(said);
    }
}

/// Each of `networks` as its record, by key, heard when the latest of
/// its cells was by `heard`, or its team where its cells say nothing.
fn of_networks(
    networks: Vec<networks::Network>,
    heard: &HashMap<String, i64>,
) -> BTreeMap<String, daemon::Record> {
    networks
        .into_iter()
        .map(|network| {
            let latest = network
                .cells
                .iter()
                .chain([&network.name])
                .filter_map(|name| heard.get(name))
                .max()
                .copied()
                .unwrap_or_default();
            (
                daemon::key(KIND, &network.name),
                record(KIND, &network.name, latest, &network),
            )
        })
        .collect()
}

/// The realm's mycelium as the node's records make it, and when each
/// cell and each orchestration was last heard, by name.
pub(super) struct Made {
    /// The mycelium, as `mycelium networks` draws it.
    pub mycelium: Mycelium,
    /// When each cell and each orchestration's team was last heard, in
    /// milliseconds since the epoch, by name.
    pub heard: HashMap<String, i64>,
    /// How many cells hold each tree's and each folder's network now,
    /// as the networks formed were told.
    pub holding: BTreeMap<String, usize>,
}

/// The mycelium `held` makes, each session standing as `standing` says,
/// made as `mycelium networks` makes it (`Mycelium::of_records`), with
/// the tree and files networks formed told how many cells hold each now.
pub(super) fn made(held: &Holding<'_, impl Borrow<Session>>, standing: &Standing<'_>) -> Made {
    let heard = heard_of(held.teams, held.machines, held.receptors, held.sessions);
    let teams: Vec<Value> = held.teams.values().cloned().collect();
    let machines: Vec<Value> = held.machines.values().cloned().collect();
    let receptors: Vec<Value> = held.receptors.values().cloned().collect();
    let builders: Vec<Value> = held.builders.values().cloned().collect();
    let each = (held.sessions.iter().map(Borrow::borrow))
        .map(|session: &Session| lean(session, held.machine, standing(session)));
    // The realm names none of its networks' or cells' fields.
    let now = jiff::Timestamp::now().as_millisecond();
    let formed = held.formed.names(now);
    let mycelium =
        Mycelium::of_records("", &teams, each, &machines, &receptors, &builders, &formed)
            .with_ties(held.woven);
    let holding: BTreeMap<String, usize> = mycelium
        .networks
        .iter()
        .filter(|network| matches!(network.shape, Shape::Tree | Shape::Files))
        .map(|network| (network.name.clone(), network.cells.len()))
        .collect();
    held.formed.saw(&holding, now);
    Made {
        mycelium,
        heard,
        holding,
    }
}

/// When each cell and each orchestration's team was last heard, in
/// milliseconds since the epoch, by name, as the `teams`', the
/// `machines`' and the `receptors`' records and the `sessions` say: all
/// a record's time is read of, so what is heard again is stamped by
/// the same reading a making is.
pub(super) fn heard_of(
    teams: &BTreeMap<String, Value>,
    machines: &BTreeMap<String, Value>,
    receptors: &BTreeMap<String, Value>,
    sessions: &[impl Borrow<Session>],
) -> HashMap<String, i64> {
    let mut heard: HashMap<String, i64> = HashMap::new();
    let mut hear = |name: String, at: Option<i64>| {
        if let Some(at) = at {
            let latest = heard.entry(name).or_insert(at);
            *latest = (*latest).max(at);
        }
    };
    for team in teams.values() {
        let name = format!("orchestration.{}", swarm::address(team).to_lowercase());
        hear(name, team["heard"].as_i64());
    }
    for machine in machines.values() {
        let name = machine["name"].as_str().unwrap_or_default().to_owned();
        hear(name, machine["heard"].as_i64());
    }
    for receptor in receptors.values() {
        let source = receptor["source"].as_str().and_then(Source::of);
        if let (Some(source), Some(machine)) = (source, receptor["machine"].as_str()) {
            hear(
                format!("{}@{machine}", source.name()),
                receptor["heard"].as_i64(),
            );
        }
    }
    for session in sessions.iter().map(Borrow::borrow) {
        let session: &Session = session;
        hear(session.address.clone(), Some(millis_at(&session.at)));
    }
    heard
}

/// The record of `kind` keyed `name`, heard at `heard`, holding `made`'s
/// fields as the networks view says them, as its bytes. Its own `kind` is
/// the interface's, so is said once, not kept again under `source` as
/// another's would be.
pub(super) fn record(
    kind: &str,
    name: &str,
    heard: i64,
    made: &impl serde::Serialize,
) -> daemon::Record {
    let mut fields = json_of(made);
    if let Some(fields) = fields.as_object_mut() {
        fields.remove("kind");
    }
    daemon::Record::from(daemon::record(kind, name, heard, fields))
}

/// `session`'s record as the networks read it, `standing` as it does on
/// the node running on `machine`: only the fields they read, as a client
/// listing sessions for them asks for, and its presence only what they
/// read of it, with whether it runs `here`, as the node's own session
/// records say. Made from the fields themselves rather than the record
/// whole, which at thousands of cells took most of the build.
pub(super) fn lean(session: &Session, machine: &str, standing: Option<&str>) -> Value {
    #[cfg(test)]
    super::LEANS_MADE.set(super::LEANS_MADE.get() + 1);
    let Read {
        id,
        address,
        machine: on,
        title,
        working_on,
        groups,
        state,
        step,
        quest,
        started_by,
        made_by,
        asked_by,
        joined,
        unjoined_since,
        orchestrated_by,
        wants,
        doing,
        mission,
        presence: Presence(presence),
    } = Read::of(session);
    let mut fields = Map::new();
    let mut put = |key: &str, value: Value| {
        if !value.is_null() {
            fields.insert(key.to_owned(), value);
        }
    };
    put("id", id.into());
    put("address", address.into());
    put("machine", on.into());
    put("title", title.into());
    put("working_on", working_on.into());
    put("groups", json_of(&groups));
    put("state", json_of(state));
    put("step", step.into());
    put("quest", quest.into());
    put("started_by", started_by.into());
    put("made_by", json_of(made_by));
    put("asked_by", json_of(asked_by));
    put("joined", joined.into());
    put("unjoined_since", unjoined_since.into());
    put("orchestrated_by", orchestrated_by.into());
    put("wants", json_of(wants));
    put("doing", json_of(doing));
    put("mission", json_of(mission));
    put("presence", networks::kept_presence(presence));
    put("standing", standing.into());
    put("here", (on == machine).into());
    Value::Object(fields)
}

/// Whether the networks read the same of `one` as of `other`: every
/// field [`lean`] gives them of a session. When it was heard and what
/// else its presence says are not among them, so a presence written
/// again that says the same to the networks is the same here.
pub(super) fn reads_the_same(one: &Session, other: &Session) -> bool {
    Read::of(one) == Read::of(other)
}

/// Whether the networks read the same of `one` as of `other` but for
/// the words only a session's own cell reads: its step, and its
/// presence's footer and what it has used ([`super::cell::said_again`]).
pub(super) fn reads_the_same_but_own(one: &Session, other: &Session) -> bool {
    let none = std::sync::Arc::new(Value::Null);
    let but = |session| Read {
        step: None,
        presence: Presence(&none),
        ..Read::of(session)
    };
    let kept = |session: &Session| {
        let mut kept = networks::kept_presence(&session.presence);
        if let Some(kept) = kept.as_object_mut() {
            kept.retain(|word, _| word != "footer" && word != "usage");
        }
        kept
    };
    but(one) == but(other) && kept(one) == kept(other)
}

/// What the networks read of a session, but for how it stands and
/// whether it runs here, which the node judges. [`lean`] makes its
/// record of every field here and [`reads_the_same`] compares every
/// one, so neither reads a field the other doesn't.
#[derive(PartialEq)]
struct Read<'a> {
    /// Its id.
    id: &'a str,
    /// Its address.
    address: &'a str,
    /// The machine it runs on.
    machine: &'a str,
    /// Its window's title.
    title: Option<&'a str>,
    /// The line it tells its peers about its work.
    working_on: Option<&'a str>,
    /// The groups it hears.
    groups: &'a [Group],
    /// How it stands by its presence.
    state: &'a State,
    /// What it is doing now.
    step: Option<&'a str>,
    /// The quest it works on.
    quest: Option<&'a str>,
    /// The cell booked as starting it.
    started_by: Option<&'a str>,
    /// Who its start's asker said asked for its cell.
    made_by: &'a Option<Box<Maker>>,
    /// Who the node that counted its start found asking it.
    asked_by: &'a Option<Box<Maker>>,
    /// How many terminals its holder counts joined to it.
    joined: Option<u32>,
    /// Since when none is.
    unjoined_since: Option<&'a str>,
    /// The orchestrator it answers to.
    orchestrated_by: Option<&'a str>,
    /// What it waits on its person for.
    wants: &'a Option<Want>,
    /// What its plan does next.
    doing: &'a Option<Doing>,
    /// Why it exists and what ends it.
    mission: &'a Option<Box<Mission>>,
    /// Its presence, as the networks read it.
    presence: Presence<'a>,
}

impl<'a> Read<'a> {
    /// What the networks read of `session`.
    fn of(session: &'a Session) -> Self {
        Self {
            id: &session.id,
            address: &session.address,
            machine: &session.machine,
            title: session.title.as_deref(),
            working_on: session.working_on.as_deref(),
            groups: &session.groups,
            state: &session.state,
            step: session.step.as_deref(),
            quest: session.quest.as_deref(),
            started_by: session.started_by.as_deref(),
            made_by: &session.made_by,
            asked_by: &session.asked_by,
            joined: session.joined,
            unjoined_since: session.unjoined_since.as_deref(),
            orchestrated_by: session.orchestrated_by.as_deref(),
            wants: &session.wants,
            doing: &session.doing,
            mission: &session.mission,
            presence: Presence(&session.presence),
        }
    }
}

/// A session's presence, the same as another where the networks read
/// the same of both ([`networks::kept_presence`]).
struct Presence<'a>(&'a std::sync::Arc<Value>);

impl PartialEq for Presence<'_> {
    fn eq(&self, other: &Self) -> bool {
        // The very presence says the same, with none of it read.
        std::sync::Arc::ptr_eq(self.0, other.0)
            || networks::kept_presence(self.0) == networks::kept_presence(other.0)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_session_as_the_networks_read_it_keeps_what_it_is_doing() {
        let doing = json!({"plan": "PLAN-20261115-8CYRTK", "item": 9,
                           "next": "Serve the events", "at": "2026-11-15T15:50:00Z"});
        let session: Session = serde_json::from_value(json!({
            "id": "019a0000-0000-7000-8000-000000000000",
            "address": "REEF01",
            "machine": "kestrel",
            "groups": [],
            "state": "busy",
            "doing": doing,
            "at": "2026-11-15T15:50:00Z",
        }))
        .expect("a session");
        // A cell's plan is what its session is doing, so a session read
        // without it makes a cell with no plan.
        assert_eq!(
            lean(&session, "kestrel", Some("running"))["doing"],
            doing,
            "the node's session keeps its plan as the command's does"
        );
    }

    // The council on the cell's maker (6 December 2026): the networks
    // read a session made lean for them, and the lean one left out who
    // asked, so no cell the node made ever said it.
    #[test]
    fn the_nodes_cell_says_who_asked_for_it_as_its_sessions_record_names_them() {
        let asked = |address: &str, made_by: Value| -> Session {
            serde_json::from_value(json!({
                "id": format!("019a0000-0000-7000-8000-0000000000{}", &address[4..]),
                "address": address,
                "machine": "kestrel",
                "groups": [],
                "state": "busy",
                "started_by": "HAND09",
                "made_by": made_by,
                "at": "2026-11-15T15:50:00Z",
            }))
            .expect("a session")
        };
        let sessions = [
            asked("CELL01", json!({"cell": "OAR002"})),
            asked("PERS03", json!("person")),
            asked("NONE04", Value::Null),
        ];
        let none = BTreeMap::new();
        let dir = tempfile::tempdir().expect("a folder");
        let formed = Formed::at(dir.path().join("formed.json"));
        let held = Holding {
            machine: "kestrel",
            teams: &none,
            sessions: &sessions,
            machines: &none,
            receptors: &none,
            builders: &none,
            formed: &formed,
            woven: &[],
        };
        let made = made(&held, &|_: &Session| Some("running"));
        let said = |address: &str| {
            let cell = (made.mycelium.cells.iter())
                .find(|cell| cell.name == address)
                .expect("its cell");
            json_of(cell)
        };
        assert_eq!(
            (&said("CELL01")["made_by"], &said("CELL01")["started_by"]),
            (&json!({"cell": "OAR002"}), &json!("HAND09")),
            "the cell that asked, apart from the hand that ran its start"
        );
        assert_eq!(said("PERS03")["made_by"], json!("person"), "the person");
        assert_eq!(
            said("NONE04").get("made_by"),
            None,
            "none where none is named"
        );
    }

    // For the map again (9 December 2026): a start names who asked
    // for its cell only where its asker chose to, so of 411 live cells
    // two named one. The node that counted a start knows who it found
    // asking, and its session's record says so; the lean session
    // carries that to the node's cell, which says it apart from the
    // asker's own word, under the address it was named by, and of no
    // cell that it asked for itself.
    #[test]
    fn the_nodes_cell_says_who_its_node_found_asking_its_start() {
        let found = |address: &str, asked_by: Value| -> Session {
            serde_json::from_value(json!({
                "id": format!("019a0000-0000-7000-8000-0000000000{}", &address[4..]),
                "address": address,
                "machine": "kestrel",
                "groups": [],
                "state": "busy",
                "made_by": {"cell": "OAR002"},
                "asked_by": asked_by,
                "at": "2026-11-15T15:50:00Z",
            }))
            .expect("a session")
        };
        let sessions = [
            found("CELL01", json!({"cell": "hand09"})),
            found("PERS03", json!("person")),
            found("NONE04", Value::Null),
            found("SELF05", json!({"cell": "self05"})),
        ];
        let none = BTreeMap::new();
        let dir = tempfile::tempdir().expect("a folder");
        let formed = Formed::at(dir.path().join("formed.json"));
        let held = Holding {
            machine: "kestrel",
            teams: &none,
            sessions: &sessions,
            machines: &none,
            receptors: &none,
            builders: &none,
            formed: &formed,
            woven: &[],
        };
        let made = made(&held, &|_: &Session| Some("running"));
        let said = |address: &str| {
            let cell = (made.mycelium.cells.iter())
                .find(|cell| cell.name == address)
                .expect("its cell");
            json_of(cell)
        };
        assert_eq!(
            (&said("CELL01")["asked_by"], &said("CELL01")["made_by"]),
            (&json!({"cell": "HAND09"}), &json!({"cell": "OAR002"})),
            "the cell its node found asking, beside the one its asker named"
        );
        assert_eq!(said("PERS03")["asked_by"], json!("person"), "the person");
        assert_eq!(
            (
                said("NONE04").get("asked_by"),
                said("SELF05").get("asked_by")
            ),
            (None, None),
            "none where none was found, and no cell asked for itself"
        );
    }

    /// Sessions that between them make a cell read each field the
    /// networks read of one. A field stands in another's way, as a
    /// title does in what a session works on, a want in its step and a
    /// book's starter in its orchestrator, so each such pair is said
    /// apart: by REEF01, which says the first of each, REEF03 the
    /// second, REEF04 a quest's title, a pause and a maker it goes by
    /// itself, and REEF06 a park said only by its presence elsewhere.
    /// REEF03 is held, and says what its holder counts joined (Joel, 9
    /// December 2026: sessions that lost their windows were marked by
    /// nothing).
    fn reefs() -> Vec<Session> {
        let reef = |address: &str, more: Value| -> Session {
            let mut said = json!({
                "id": format!("019a0000-0000-7000-8000-0000000000{}", &address[4..]),
                "address": address, "machine": "kestrel", "groups": ["reef"],
                "state": "busy", "since": "2026-11-15T15:40:00Z",
                "quest": "QEST-20261115-REEF01", "at": "2026-11-15T15:50:00Z",
            });
            let fields = said.as_object_mut().expect("an object");
            fields.extend(more.as_object().expect("an object").clone());
            serde_json::from_value(said).expect("a session")
        };
        vec![
            reef(
                "REEF01",
                json!({
                    "title": "Reads the reef", "working_on": "the reef's edge",
                    "groups": ["reef", "quest-reef01"], "step": "reading",
                    "orchestrated_by": "OAR003",
                    "wants": {"kind": "question", "since": "2026-11-15T15:45:00Z",
                              "said": "Which reef?", "asked": "Which reef?\n\nThe near one."},
                    "doing": {"plan": "PLAN-20261115-8CYRTK", "item": 9,
                              "next": "Serve the events", "at": "2026-11-15T15:50:00Z"},
                    "started_by": "HAND09", "made_by": {"cell": "OAR002"},
                    "presence": {
                        "addresses": ["REEF01", "REEF02"], "repo": "skiff",
                        "cwd": "/home/someone/src/skiff", "subjects": ["the reef"],
                        "usage": {"turns": {"today": 12}},
                    },
                }),
            ),
            reef(
                "REEF03",
                json!({
                    "working_on": "the far reef", "step": "sounding",
                    "orchestrated_by": "OAR003", "asked_by": "person",
                    "held": "5e551011", "joined": 0,
                    "unjoined_since": "2026-12-09T03:30:00Z",
                    "presence": {
                        "addresses": ["REEF03"],
                        "shares": [{"key": "quest:QEST-20261115-REEF01", "for": "The reef",
                                    "folder": "/shared/reef"}],
                        "usage": {"context": {"used": 80_000, "limit": 1_000_000},
                                  "pi.cost.usd": {"today": 1.5},
                                  "turns": {"today": 3, "last": {"at": "2026-11-15T15:49:00Z"}}},
                    },
                }),
            ),
            reef(
                "REEF04",
                json!({
                    "title": "a window's name", "step": "charting",
                    "made_by": {"cell": "REEF05"},
                    "presence": {
                        "addresses": ["REEF04", "REEF05"], "paused": true,
                        "questInfo": {"short": "far reef", "title": "Chart the far reef"},
                    },
                }),
            ),
            reef(
                "REEF06",
                json!({
                    "machine": "skiff", "state": "idle", "presence": {"state": "parked"},
                }),
            ),
        ]
    }

    // The council on the node's cell (6 December 2026): the lean
    // session is a second list of what the networks read, kept by hand
    // beside the fields a client asks for, and nothing held it to the
    // whole record, so a field one list gained went missing from the
    // node's cells alone. The sessions here are a third list by hand:
    // a field all three lack is held by nothing, which the last
    // assertion narrows by asking that each field said here shows.
    #[test]
    fn the_nodes_cell_is_the_cell_its_sessions_whole_record_makes() {
        let none = BTreeMap::new();
        let dir = tempfile::tempdir().expect("a folder");
        let formed = Formed::at(dir.path().join("formed.json"));
        let sessions = reefs();
        let held = Holding {
            machine: "kestrel",
            teams: &none,
            sessions: &sessions,
            machines: &none,
            receptors: &none,
            builders: &none,
            formed: &formed,
            woven: &[],
        };
        let made = made(&held, &|_: &Session| Some("running"));
        let whole: Vec<Value> = (sessions.iter())
            .map(|session| {
                let mut whole = json_of(session);
                whole["standing"] = json!("running");
                whole["here"] = json!(session.machine == "kestrel");
                whole
            })
            .collect();
        let read = Mycelium::of("", &[], &whole, &[]);
        let cells = |mycelium: &Mycelium| -> BTreeMap<String, Value> {
            (mycelium.cells.iter())
                .filter(|cell| cell.name.starts_with("REEF"))
                .map(|cell| (cell.name.clone(), json_of(cell)))
                .collect()
        };
        let (lean, read) = (cells(&made.mycelium), cells(&read));
        assert_eq!(
            lean, read,
            "each field the networks read of a session reaches the node's cell"
        );
        assert_eq!(
            read.keys().collect::<Vec<_>>(),
            ["REEF01", "REEF03", "REEF04", "REEF06"],
            "and the records make a cell each to hold it to"
        );
        assert_eq!(
            (&read["REEF01"]["made_by"], &read["REEF01"]["started_by"]),
            (&json!({"cell": "OAR002"}), &json!("HAND09")),
            "one says what its book names"
        );
        assert_eq!(
            (&read["REEF03"]["started_by"], &read["REEF04"]["made_by"]),
            (&json!("OAR003"), &Value::Null),
            "one its orchestrator, and one no maker it goes by itself"
        );
        // Each word a session says that no other stands in the way of.
        let shown = |cell: &str, word: &str| read[cell].to_string().contains(word);
        let unshown = [
            ("REEF01", "Reads the reef"),
            ("REEF01", "Which reef?"),
            ("REEF01", "PLAN-20261115-8CYRTK"),
            ("REEF01", "the reef"),
            ("REEF03", "the far reef"),
            ("REEF03", "sounding"),
            ("REEF03", "/shared/reef"),
            ("REEF03", "1000000"),
            ("REEF03", "2026-11-15T15:49:00Z"),
            ("REEF03", "2026-12-09T03:30:00Z"),
            ("REEF04", "Chart the far reef"),
            ("REEF04", "paused"),
        ]
        .into_iter()
        .filter(|(cell, word)| !shown(cell, word))
        .collect::<Vec<_>>();
        assert!(
            unshown.is_empty(),
            "each shows its word: {unshown:?} of {read:?}"
        );
        assert_ne!(
            read["REEF06"]["standing"], read["REEF03"]["standing"],
            "and one parked elsewhere stands as its presence says"
        );
    }

    #[test]
    fn the_node_draws_a_session_here_dormant_on_its_own_word_and_one_elsewhere_on_its_presences() {
        let ended = |address: &str, machine: &str| -> Session {
            serde_json::from_value(json!({
                "id": format!("019a0000-0000-7000-8000-0000000000{}", &address[4..]),
                "address": address,
                "machine": machine,
                "groups": [],
                "state": "ended",
                "presence": {"state": "parked"},
                "at": "2026-11-15T15:50:00Z",
            }))
            .expect("a session")
        };
        let sessions = [
            ended("WAKE01", "kestrel"),
            ended("DEAD02", "kestrel"),
            ended("AWAY03", "osprey"),
        ];
        let none = BTreeMap::new();
        let dir = tempfile::tempdir().expect("a folder");
        let formed = Formed::at(dir.path().join("formed.json"));
        let held = Holding {
            machine: "kestrel",
            teams: &none,
            sessions: &sessions,
            machines: &none,
            receptors: &none,
            builders: &none,
            formed: &formed,
            woven: &[],
        };
        // Only the first is parked as this node judges it.
        let standing = |session: &Session| (session.address == "WAKE01").then_some("parked");
        let made = made(&held, &standing);
        let mut cells: Vec<(&str, Option<&str>)> = made
            .mycelium
            .cells
            .iter()
            .map(|cell| (cell.name.as_str(), cell.standing))
            .collect();
        cells.sort_unstable();
        assert_eq!(
            cells,
            [("AWAY03", Some("dormant")), ("WAKE01", Some("dormant"))],
            "the one here nothing can wake has ended, and the one elsewhere is as it says"
        );
    }
}
