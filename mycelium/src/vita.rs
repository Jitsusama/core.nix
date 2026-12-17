//! The swarm's health as one count, read from a node's own records: how
//! many cells are alive and how each stands, which ended in the last day
//! and how, the questions unanswered, what the cells sent, the receptors
//! feeding and silent, what is for the person and what landed, for the
//! realm and for each web of cells the node says is woven.
//!
//! Every number is counted from what the node holds, never from what a
//! cell says of itself, and is said with when it was read. One the node
//! holds no record for is null with why, never zero, so a reader can't
//! take «not read» for «none». The swarm is well only where nothing that
//! can be wrong is and all of that was read. A cell that went out of
//! reach in the last three minutes is counted so and isn't wrong yet: a
//! node that begins again holds every far cell so until its links stand.
//!
//! One group is read from no node: how the realm's sessions ended in
//! the last day in the mycelium's own words, from the lines each
//! machine's necromass leaves in the humus ([`humus`]), since a node's
//! record of an end is its own machine's and says only what became of
//! a process.
//!
//! The node is asked once: every kind on one connection, each narrowed
//! to the fields the count reads, so a realm of thousands of cells
//! answers in kilobytes. A follower keeps each minute's count for a node
//! to serve ([`follow`]), and a day of them is counted in turn ([`day`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};

mod day;
mod drawn;
mod followed;
mod humus;

pub use day::{BOUND_MS, DAY_SCHEMA, day, drawn_day};
pub use drawn::drawn;
pub use followed::{DAYS_KEPT, KIND, NOW_FILE, follow, forget, served, unanswered};

/// The count's shape, as its `schema` says it.
pub const SCHEMA: &str = "mycelium.vita/1";

/// Each kind the count reads, with the fields of it that are read.
const READ: [(&str, &[&str]); 10] = [
    (
        "cell",
        &[
            "type",
            "name",
            "id",
            "standing",
            "unreachable_since",
            "machine",
            "woven",
        ],
    ),
    ("session", &["stuck"]),
    ("machine", &["name", "here"]),
    ("woven", &["name", "title"]),
    ("end", &["since", "how", "code"]),
    ("unanswered", &["intent", "since"]),
    ("receptor", &["source", "machine", "state"]),
    ("tie", &["hour", "today"]),
    ("waiting", &["ready"]),
    ("landing", &["at"]),
];

/// Why no need is counted: a need is written only where the session
/// that put it runs, and nothing writes that one was taken.
const NEEDS_UNREAD: &str = "the node holds no record of a need";

/// Why no cell is counted overloaded: a node counts what a cell sent
/// and nothing of what reached it.
const OVERLOADED_UNREAD: &str = "no record says what a cell heard";

/// How far back an end or a landing is counted.
const DAY: i64 = 24;

/// How long a cell out of reach is only lately so, and nothing wrong
/// yet: a node that begins again holds every other machine's cells out
/// of reach until its links stand, and a link that drops is as a rule
/// back within the minute. Three minutes: the one a mark may be dated
/// before its drop, since a link says once a minute that its sessions
/// stand, and the two a link and then a session's presence are given to
/// come back before the session is told as gone.
const LATELY: SignedDuration = SignedDuration::from_mins(3);

/// Whether `cell`, which stands out of reach, went so less than
/// [`LATELY`] before `now`, by the time its record says it went. One
/// that says no time is taken as long gone: knowing less never reads
/// better.
fn lately_gone(cell: &Value, now: Timestamp) -> bool {
    let since = cell["unreachable_since"].as_str();
    since
        .and_then(|since| since.parse::<Timestamp>().ok())
        .is_some_and(|since| now.duration_since(since) < LATELY)
}

/// What a node gave of each kind: its records, or why it gave none.
pub struct Read(BTreeMap<&'static str, Result<Vec<Value>, String>>);

impl Read {
    /// The records of `kind`, or why there are none to count.
    fn of(&self, kind: &str) -> Result<&[Value], String> {
        match self.0.get(kind) {
            Some(Ok(records)) => Ok(records),
            Some(Err(why)) => Err(why.clone()),
            None => Err(format!("its {kind} records weren't asked for")),
        }
    }
}

/// The count of the realm `realm` as the node at `socket` holds it now,
/// giving up on any read or write taking longer than `within`.
///
/// # Errors
///
/// When no node answers, or it answers in a way it shouldn't. A kind the
/// node doesn't hold is no error: its numbers are unread, with its why.
pub fn read(socket: &Path, realm: &str, within: Duration) -> io::Result<Value> {
    let asks: Vec<Value> = READ
        .iter()
        .map(|(kind, fields)| json!({"ask": "list", "kind": kind, "fields": fields}))
        .collect();
    // A node too busy to answer in time is said so, where the socket's
    // own words for it tell a person nothing.
    let mut answers = crate::swarm::asked(socket, within, &asks).map_err(|error| {
        if matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
        ) {
            let within = within.as_secs();
            return io::Error::other(format!("the node didn't answer within {within} s"));
        }
        error
    })?;
    let read = (1_u64..)
        .zip(READ)
        .map(|(id, (kind, _))| (kind, given(answers.remove(&id).unwrap_or_default())))
        .collect();
    Ok(count(realm, Timestamp::now(), &Read(read)))
}

/// Writes into `count` how the realm's sessions ended in the day before
/// it was read, as the humus at `humus` says (`necromass`): asked after
/// the node is, and apart, so what a count took of the node is timed
/// without it. A count that says no time it was read is left as it is.
pub fn ends_said(count: &mut Value, humus: &Path) {
    let Some(at) = count["at"].as_str().map(str::to_owned) else {
        return;
    };
    if let Ok(now) = at.parse() {
        count["necromass"] = humus::ended(humus, now, &at);
    }
}

/// The records `answer` lists, or the node's words for why it lists none.
fn given(mut answer: Value) -> Result<Vec<Value>, String> {
    if let Some(error) = answer.get("error") {
        let why = error["message"].as_str().unwrap_or("the node refused it");
        return Err(why.to_owned());
    }
    match answer["records"].take() {
        Value::Array(records) => Ok(records),
        _ => Err("the node answered with no records".to_owned()),
    }
}

/// The count of `realm` from what was `read` at `now`.
#[must_use]
pub fn count(realm: &str, now: Timestamp, read: &Read) -> Value {
    let at = now.strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
    let cells = Cells::of(read, now);
    let receptors = Receptors::of(read);
    let ills = [
        ("stuck", cells.stuck()),
        (
            "out_of_reach",
            cells.whole.as_ref().ok().map(|all| all.out_of_reach),
        ),
        ("receptors_failing", receptors.failing),
    ];
    let wrong: Vec<Value> = ills
        .iter()
        .filter_map(|(what, n)| n.filter(|n| *n > 0).map(|n| json!({"what": what, "n": n})))
        .collect();
    // Knowing less never reads better: well is said only once each
    // thing that could be wrong was read and none of them is.
    let well = if !wrong.is_empty() {
        Some(false)
    } else if ills.iter().all(|(_, n)| n.is_some()) {
        Some(true)
    } else {
        None
    };
    let elsewhere = Elsewhere::of(read, &cells);
    json!({
        "schema": SCHEMA,
        "realm": realm,
        "at": at,
        "well": well,
        "wrong": wrong,
        "cells": group(&at, cells.unread(), cells.numbers()),
        "ended": ended(read, now, &at, &elsewhere),
        "questions": questions(read, &at),
        "needs": group(&at, Some(NEEDS_UNREAD.to_owned()), json!({
            "put": null, "fit": null, "unfit": null, "taken": null,
        })),
        "overloaded": group(&at, Some(OVERLOADED_UNREAD.to_owned()), json!({"n": null})),
        "talk": talk(read, &at, &cells),
        "receptors": group(&at, receptors.unread.clone(), receptors.numbers()),
        "for_you": for_you(read, &at, &cells),
        "landed": landed(read, now, &at, &elsewhere),
        "woven": cells.woven(read),
    })
}

/// A group of the count: when it was read, why any number of it isn't
/// where one isn't, and its `numbers`.
fn group(at: &str, unread: Option<String>, numbers: Value) -> Value {
    let mut group = Map::new();
    group.insert("at".to_owned(), at.into());
    group.insert("unread".to_owned(), unread.into());
    if let Value::Object(numbers) = numbers {
        group.extend(numbers);
    }
    group.into()
}

/// How many cells stand each way.
#[derive(Default, Clone)]
struct Stood {
    alive: u64,
    moving: u64,
    quiet: u64,
    dormant: u64,
    paused: u64,
    needs_you: u64,
    /// Those out of reach for [`LATELY`] or longer, which is wrong.
    out_of_reach: u64,
    /// Those out of reach for less, which isn't yet.
    lately_out_of_reach: u64,
    stuck: u64,
    /// Those standing in a way this count has no row for.
    unknown: u64,
}

impl Stood {
    /// Counts a cell standing as `standing`, `stuck` where the node says
    /// it is: a stuck cell is counted stuck and not as it stood, so the
    /// rows sum to the cells alive. One out of reach is counted as
    /// `lately` so where it is.
    fn add(&mut self, standing: &str, stuck: bool, lately: bool) {
        self.alive += 1;
        let row = match (stuck, standing) {
            (true, _) | (_, "stuck") => &mut self.stuck,
            (_, "moving") => &mut self.moving,
            (_, "quiet") => &mut self.quiet,
            (_, "dormant") => &mut self.dormant,
            (_, "paused") => &mut self.paused,
            (_, "needs-you") => &mut self.needs_you,
            (_, "unreachable") if lately => &mut self.lately_out_of_reach,
            (_, "unreachable") => &mut self.out_of_reach,
            _ => &mut self.unknown,
        };
        *row += 1;
    }

    /// The rows, `stuck` null where the node's word on it wasn't read.
    fn numbers(&self, stuck_read: bool) -> Value {
        json!({
            "alive": self.alive, "moving": self.moving, "quiet": self.quiet,
            "dormant": self.dormant, "paused": self.paused, "needs_you": self.needs_you,
            "out_of_reach": self.out_of_reach,
            "lately_out_of_reach": self.lately_out_of_reach,
            "stuck": stuck_read.then_some(self.stuck),
        })
    }

    /// How much is wrong among them, then how many want the person, then
    /// how many there are: what a web is set before another by.
    const fn worst(&self) -> (u64, u64, u64) {
        (self.stuck + self.out_of_reach, self.needs_you, self.alive)
    }
}

/// The realm's session cells as they stand, whole and by web.
struct Cells {
    /// All of them, or why the node's cells weren't read.
    whole: Result<Stood, String>,
    /// Those of each web by its name, and under no name those woven into
    /// none.
    webs: BTreeMap<Option<String>, Stood>,
    /// Why the node's word on which are stuck wasn't read, where it
    /// wasn't.
    stuck_unread: Option<String>,
    /// The name of each.
    names: BTreeSet<String>,
    /// The machine each is on.
    machines: BTreeSet<String>,
    /// How many stand needing the person, stuck or not.
    need_you: u64,
}

impl Cells {
    /// The session cells `read` holds, each stuck where its session's
    /// record says the node judged it so, and each out of reach lately
    /// so where it went less than [`LATELY`] before `now`.
    fn of(read: &Read, now: Timestamp) -> Self {
        let (stuck, stuck_unread) = match read.of("session") {
            Ok(sessions) => (stuck_sessions(sessions), None),
            Err(why) => (BTreeSet::new(), Some(why)),
        };
        let mut cells = Self {
            whole: Ok(Stood::default()),
            webs: BTreeMap::new(),
            stuck_unread,
            names: BTreeSet::new(),
            machines: BTreeSet::new(),
            need_you: 0,
        };
        let records = match read.of("cell") {
            Ok(records) => records,
            Err(why) => {
                cells.whole = Err(why);
                return cells;
            }
        };
        let mut whole = Stood::default();
        for cell in records.iter().filter(|cell| cell["type"] == "session") {
            let standing = cell["standing"].as_str().unwrap_or_default();
            let is_stuck = cell["id"].as_str().is_some_and(|id| stuck.contains(id));
            let lately = standing == "unreachable" && lately_gone(cell, now);
            whole.add(standing, is_stuck, lately);
            let web = cell["woven"].as_str().map(str::to_owned);
            let woven = cells.webs.entry(web).or_default();
            woven.add(standing, is_stuck, lately);
            cells.need_you += u64::from(standing == "needs-you");
            if let Some(name) = cell["name"].as_str() {
                cells.names.insert(name.to_owned());
            }
            if let Some(machine) = cell["machine"].as_str() {
                cells.machines.insert(machine.to_owned());
            }
        }
        cells.whole = Ok(whole);
        cells
    }

    /// How many are stuck, where both the cells and the node's word on
    /// which are stuck were read.
    fn stuck(&self) -> Option<u64> {
        let whole = self.whole.as_ref().ok()?;
        self.stuck_unread.is_none().then_some(whole.stuck)
    }

    /// Why a number of the cells isn't read, where one isn't.
    fn unread(&self) -> Option<String> {
        match &self.whole {
            Err(why) => Some(why.clone()),
            Ok(_) if self.stuck_unread.is_some() => self.stuck_unread.clone(),
            Ok(whole) if whole.unknown > 0 => Some(format!(
                "{} of them stand in a way this count has no row for",
                whole.unknown
            )),
            Ok(_) => None,
        }
    }

    /// The realm's rows, each null where the cells weren't read.
    fn numbers(&self) -> Value {
        self.whole.as_ref().map_or_else(
            |_| {
                json!({
                    "alive": null, "moving": null, "quiet": null, "dormant": null,
                    "paused": null, "needs_you": null, "out_of_reach": null,
                    "lately_out_of_reach": null, "stuck": null,
                })
            },
            |whole| whole.numbers(self.stuck_unread.is_none()),
        )
    }

    /// Each web's rows under its name and title, the worst first, the
    /// cells woven into none under no name; null where the cells weren't
    /// read.
    fn woven(&self, read: &Read) -> Value {
        if self.whole.is_err() {
            return Value::Null;
        }
        let titles: BTreeMap<&str, &str> = read
            .of("woven")
            .unwrap_or_default()
            .iter()
            .filter_map(|web| Some((web["name"].as_str()?, web["title"].as_str()?)))
            .collect();
        let mut webs: Vec<(&Option<String>, &Stood)> = self.webs.iter().collect();
        webs.sort_by(|(a_name, a), (b_name, b)| {
            (b.worst().cmp(&a.worst())).then_with(|| a_name.cmp(b_name))
        });
        webs.into_iter()
            .map(|(name, stood)| {
                let title = name.as_deref().and_then(|name| titles.get(name));
                let mut web = Map::new();
                web.insert("name".to_owned(), name.clone().into());
                web.insert("title".to_owned(), title.copied().into());
                if let Value::Object(rows) = stood.numbers(self.stuck_unread.is_none()) {
                    web.extend(rows);
                }
                Value::Object(web)
            })
            .collect()
    }
}

/// The id of each session the node says is stuck.
fn stuck_sessions(sessions: &[Value]) -> BTreeSet<&str> {
    sessions
        .iter()
        .filter(|session| session["stuck"].is_object())
        .filter_map(|session| session["key"].as_str()?.strip_prefix("session:"))
        .collect()
}

/// Whose ends and landings a node keeps: its own machine's alone, so a
/// count of either says which machine it is of and how many others hold
/// cells whose ends and landings it doesn't have.
struct Elsewhere {
    /// The machine the node is on.
    machine: Option<String>,
    /// How many other machines hold cells.
    machines_unread: Option<u64>,
    /// Why either isn't said, where one isn't.
    unread: Option<String>,
}

impl Elsewhere {
    /// The node's machine, as its `machine` records say which is here,
    /// and the other machines `cells` are on.
    fn of(read: &Read, cells: &Cells) -> Self {
        let here = read.of("machine").and_then(|machines| {
            machines
                .iter()
                .find(|machine| machine["here"] == true)
                .and_then(|machine| machine["name"].as_str())
                .map(str::to_owned)
                .ok_or_else(|| "the node names no machine as its own".to_owned())
        });
        let (machine, unread) = match here {
            Ok(machine) => (Some(machine), cells.whole.as_ref().err().cloned()),
            Err(why) => (None, Some(why)),
        };
        let others = |machine: &String| {
            let others = cells.machines.iter().filter(|each| *each != machine);
            others.count() as u64
        };
        Self {
            machines_unread: machine.as_ref().filter(|_| unread.is_none()).map(others),
            machine,
            unread,
        }
    }
}

/// Whether `record` says in `field` an instant within the day before
/// `now`.
fn in_the_day(record: &Value, field: &str, now: Timestamp) -> bool {
    let Some(at) = instant(&record[field]) else {
        return false;
    };
    at <= now && at >= now - SignedDuration::from_hours(DAY)
}

/// The instant `said` is, as a node writes one.
fn instant(said: &Value) -> Option<Timestamp> {
    said.as_str()?.parse().ok()
}

/// The sessions ended in the last day, by how the node saw each end.
fn ended(read: &Read, now: Timestamp, at: &str, elsewhere: &Elsewhere) -> Value {
    let ends = match read.of("end") {
        Ok(ends) => ends,
        Err(why) => {
            let unread = json!({
                "hours": DAY, "n": null, "asked": null, "exited": null, "failed": null,
                "killed": null, "unstarted": null, "unsaid": null,
                "machine": elsewhere.machine, "machines_unread": elsewhere.machines_unread,
            });
            return group(at, Some(why), unread);
        }
    };
    let mut hows: BTreeMap<&str, u64> = BTreeMap::new();
    let mut n = 0_u64;
    for end in ends.iter().filter(|end| in_the_day(end, "since", now)) {
        n += 1;
        // An end the node saw with no word on how is its own row: most
        // are so, and none of them is a fault.
        let how = match (end["how"].as_str(), end["code"].as_i64()) {
            (Some("exited"), Some(code)) if code != 0 => "failed",
            (Some(how @ ("asked" | "exited" | "killed" | "unstarted")), _) => how,
            _ => "unsaid",
        };
        *hows.entry(how).or_default() += 1;
    }
    let how = |how: &str| hows.get(how).copied().unwrap_or_default();
    let numbers = json!({
        "hours": DAY, "n": n, "asked": how("asked"), "exited": how("exited"),
        "failed": how("failed"), "killed": how("killed"), "unstarted": how("unstarted"),
        "unsaid": how("unsaid"),
        "machine": elsewhere.machine, "machines_unread": elsewhere.machines_unread,
    });
    group(at, elsewhere.unread.clone(), numbers)
}

/// What landed in the last day.
fn landed(read: &Read, now: Timestamp, at: &str, elsewhere: &Elsewhere) -> Value {
    let (n, unread) = match read.of("landing") {
        Ok(landings) => {
            let landed = landings.iter().filter(|each| in_the_day(each, "at", now));
            (Some(landed.count() as u64), elsewhere.unread.clone())
        }
        Err(why) => (None, Some(why)),
    };
    let numbers = json!({
        "hours": DAY, "n": n,
        "machine": elsewhere.machine, "machines_unread": elsewhere.machines_unread,
    });
    group(at, unread, numbers)
}

/// The questions no peer has answered and the holds that stand, with
/// when the oldest question was put; that is null where none waits.
fn questions(read: &Read, at: &str) -> Value {
    let records = match read.of("unanswered") {
        Ok(records) => records,
        Err(why) => {
            let unread = json!({"waiting": null, "holds": null, "oldest": null});
            return group(at, Some(why), unread);
        }
    };
    let (holds, waiting): (Vec<&Value>, Vec<&Value>) = records
        .iter()
        .partition(|record| record["intent"] == "hold");
    let oldest = waiting
        .iter()
        .filter_map(|record| Some((instant(&record["since"])?, record["since"].as_str()?)))
        .min()
        .map(|(_, since)| since);
    let numbers = json!({"waiting": waiting.len(), "holds": holds.len(), "oldest": oldest});
    group(at, None, numbers)
}

/// How many of the busiest cells' messages are counted beside the
/// whole, to say whether a few cells do most of the talking.
const BUSIEST: usize = 5;

/// What the cells sent in the last hour and today, and how much of it
/// the busiest five sent, by each cell's own record of its ties.
fn talk(read: &Read, at: &str, cells: &Cells) -> Value {
    let unread = |why: String| {
        let unread = json!({
            "cells": null, "hour": null, "hour_busiest_five": null,
            "today": null, "today_busiest_five": null,
        });
        group(at, Some(why), unread)
    };
    let ties = match (read.of("tie"), &cells.whole) {
        (Ok(ties), Ok(_)) => ties,
        (Err(why), _) => return unread(why),
        (_, Err(why)) => return unread(why.clone()),
    };
    // A cell's own record is keyed by its name alone; a tie between two
    // holds a `~`, and a receptor's is under `receptor:`.
    let own: Vec<&Value> = ties
        .iter()
        .filter(|tie| {
            let name = tie["key"].as_str().and_then(|key| key.strip_prefix("tie:"));
            name.is_some_and(|name| cells.names.contains(name))
        })
        .collect();
    let sent = |field: &str| {
        let mut sent: Vec<u64> = own.iter().filter_map(|tie| tie[field].as_u64()).collect();
        sent.sort_unstable_by(|a, b| b.cmp(a));
        let busiest: u64 = sent.iter().take(BUSIEST).sum();
        (sent.iter().sum::<u64>(), busiest)
    };
    let (hour, hour_busiest) = sent("hour");
    let (today, today_busiest) = sent("today");
    let numbers = json!({
        "cells": own.len(), "hour": hour, "hour_busiest_five": hour_busiest,
        "today": today, "today_busiest_five": today_busiest,
    });
    group(at, None, numbers)
}

/// How the realm's receptors stand.
struct Receptors {
    /// Those reading that fed a cell today.
    feeding: Option<u64>,
    /// Those reading that fed none today.
    silent: Option<u64>,
    /// Those switched off.
    off: Option<u64>,
    /// Those whose reading fails.
    failing: Option<u64>,
    /// Why a number of them isn't read, where one isn't.
    unread: Option<String>,
}

impl Receptors {
    /// The receptors `read` holds: one fed a cell today where the node
    /// holds its own record of what it fed, counting any.
    fn of(read: &Read) -> Self {
        let receptors = match read.of("receptor") {
            Ok(receptors) => receptors,
            Err(why) => {
                return Self {
                    feeding: None,
                    silent: None,
                    off: None,
                    failing: None,
                    unread: Some(why),
                };
            }
        };
        let state = |state: &str| {
            let so = receptors.iter().filter(|each| each["state"] == state);
            so.count() as u64
        };
        let (off, failing) = (state("off"), state("failing"));
        let reading = receptors.len() as u64 - off - failing;
        let fed = read.of("tie").map(|ties| {
            let fed: BTreeSet<&str> = ties
                .iter()
                .filter(|tie| tie["today"].as_u64().is_some_and(|today| today > 0))
                .filter_map(|tie| tie["key"].as_str()?.strip_prefix("tie:receptor:"))
                .collect();
            let feeding = receptors.iter().filter(|each| {
                let named = format!(
                    "{}@{}",
                    each["source"].as_str().unwrap_or_default(),
                    each["machine"].as_str().unwrap_or_default()
                );
                !matches!(each["state"].as_str(), Some("off" | "failing"))
                    && fed.contains(named.to_lowercase().as_str())
            });
            feeding.count() as u64
        });
        Self {
            feeding: fed.as_ref().ok().copied(),
            silent: fed.as_ref().ok().map(|feeding| reading - feeding),
            off: Some(off),
            failing: Some(failing),
            unread: fed.err(),
        }
    }

    /// Their rows.
    fn numbers(&self) -> Value {
        json!({
            "feeding": self.feeding, "silent": self.silent, "off": self.off,
            "failing": self.failing,
        })
    }
}

/// What is for the person: the cells that stand needing him, the to-dos
/// sessions raised for him, and those of them he can do now.
fn for_you(read: &Read, at: &str, cells: &Cells) -> Value {
    let need_you = cells.whole.as_ref().map(|_| cells.need_you);
    let waiting = read.of("waiting").map(|waiting| {
        let ready = waiting.iter().filter(|each| each["ready"] == true);
        (waiting.len() as u64, ready.count() as u64)
    });
    let unread = (need_you.err().cloned()).or_else(|| waiting.clone().err());
    let numbers = json!({
        "cells": need_you.ok(),
        "to_dos": waiting.as_ref().ok().map(|(to_dos, _)| *to_dos),
        "ready": waiting.as_ref().ok().map(|(_, ready)| *ready),
    });
    group(at, unread, numbers)
}
