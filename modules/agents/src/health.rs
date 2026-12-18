//! Health (the place `health`): ten checks in one order always (Cells,
//! Machines, Links, Queue, Receptors, Starts, Carried, Budgets, Spec,
//! Asked For), each good, worth a look or bad, each stepping in to the place
//! that holds what it judges, then Pause All Agents. Starts has no such
//! place: it steps in to the row under it, which stands there only
//! while starts are stopped, and has no act otherwise.
//!
//! Machines is judged by `system status`'s own code (the `system`
//! crate's parts), handed the node's records in the form its owner
//! answers in, so the two can't disagree; over it stands the contract's
//! one rule: a machine out of reach that holds no cell is not ill
//! health, and one that holds a cell is bad.
//!
//! Links reads the node's own word of its link with each other
//! machine (`link` on that machine's record): how many links with it
//! dropped in the last day, and whether a refusal stands under its
//! name. A link down is a machine out of reach, which Machines judges,
//! so Links is worth a look only where a machine is out of reach and
//! its refusal stands: the node tried and was turned away. A refusal
//! on a machine in reach weighs nothing, since any end can say a name,
//! and drops alone are said and are no ill. A node from before the
//! word says no `link`, and Links is unread there.
//!
//! A check whose source the daemon doesn't hear, or whose source is
//! silent, says "…" and holds its place; its reading is handed in by
//! what reads it ([`Signs`], signs.rs).
//!
//! Long because ten checks are laid out here, five of them judged
//! here from the node's records, and their cases are two fifths of it:
//! the rule of a machine out of reach alone takes three of them.

use serde_json::{Value, json};
use system::parts::machines as judged_machines;
use system::record::{Health, Thing};

use crate::clock;
use crate::machine_page::heavy;
use crate::machines_place;
use crate::page::{self, Glance, Row, hued, said};
use crate::ready::{self, Made};
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Survey};

/// The place Health is.
pub const PLACE: &str = "health";

/// The thing of the vocabulary that names and marks Health.
const THING: &str = "agents:health";

/// The ten checks, in their order, each with the thing of the
/// vocabulary that names it, since a check goes by the name of the place
/// it opens, and the thing whose mark it wears unread: the place it
/// judges, as the words mark that place. A tick says well, and a well
/// not known isn't said (B3QV1X, 2026-12-14). Starts judges whether new
/// work may start, so it wears the mark of Start New Work, the place
/// the top's Start opens, and what is carried is a cell, so Carried
/// wears the agents' own.
const CHECKS: [(&str, &str, &str); 10] = [
    ("cells", "agents:health:cells", "agents:cells"),
    ("machines", "agents:health:machines", "agents:machines"),
    ("links", "agents:health:links", "agents:machines"),
    ("queue", "agents:health:queue", "jobs"),
    ("receptors", "agents:health:receptors", "receptors"),
    ("starts", "agents:health:starts", "agents:start-new-work"),
    ("carries", "agents:health:carried", "agents"),
    ("budgets", "agents:health:budgets", "agents:budgets"),
    ("spec", "agents:health:spec", "agents:spec"),
    ("asked", "agents:health:asked-for", "agents:asked-for"),
];

/// What `system status` says at the side of a machine it can't reach
/// (the `system` crate's parts/machines.rs).
const OUT_OF_REACH: &str = "out of reach";

/// How long a carry may be on its way before it is worth a look.
const CARRY_LATE_MS: i64 = 10 * 60 * 1000;

/// Whether `carry` has been on its way, ordered or carrying, longer
/// than it may be before it is worth a look, at `now_ms`. The one rule
/// this check and the place it steps in to both read
/// (`carried_place.rs`), so the row that warns and the carry marked
/// there are never two.
pub fn carry_late(carry: &Value, now_ms: i64) -> bool {
    let ordered = clock::ms_of(&carry["at"]);
    matches!(carry["state"].as_str(), Some("ordered" | "carrying"))
        && ordered.is_some_and(|at| now_ms.saturating_sub(at) > CARRY_LATE_MS)
}

/// How one check reads, as its source judged it: how it stands, what its
/// row says, and the place it steps in to where that isn't its usual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub health: Health,
    pub said: String,
    pub to: Option<String>,
    /// Set where it is well only of what its source counted: the
    /// source's own phrase of the whole, empty where it gave none. Such
    /// a one is no worry and no tick either, since a tick vouches for
    /// what nothing counted.
    pub short: Option<String>,
}

impl Reading {
    /// A reading stepping in to its check's usual place.
    #[must_use]
    pub fn new(health: Health, said: impl Into<String>) -> Self {
        Self {
            health,
            said: said.into(),
            to: None,
            short: None,
        }
    }
}

/// What the checks that aren't the realm's own records read from, each
/// none until something reads it.
#[derive(Debug, Default, Clone)]
pub struct Signs<'a> {
    /// Whether the node's watch of its machines is away, so what is
    /// held of them is what it last said and no reading of now.
    pub node_away: bool,
    /// Whether Joel has stopped agents starting sessions, as the node
    /// says while it answers (`starts_stopped::said`).
    pub starts_stopped: Option<bool>,
    /// Whether the node's list of sessions counts as read: its watch
    /// has answered with its records and stands, or the node is away
    /// and the list read as that watch went (surveyed.rs). Otherwise
    /// its cells are an empty list or its last, and no reading of now.
    pub cells_read: bool,
    /// The node's `carry` records of the last day, once its watch of
    /// them has answered with its records and while it stands.
    pub carries: Option<&'a [Value]>,
    /// How the receptors read, by their owner's judgement.
    pub receptors: Option<Reading>,
    /// How the budgets read, by spend-watch's.
    pub budgets: Option<Reading>,
    /// How the cadence's spec reads, by its daemon's.
    pub spec: Option<Reading>,
    /// How what was asked for reads, by its daemon's.
    pub asked: Option<Reading>,
    /// Whether a well is unsure though no ill is read: cadence is on
    /// this machine and its headlines aren't both read, awaited or
    /// past its wait (measured.rs); or a half of Asked For is here
    /// and unread with no count over none beside it (signs.rs); or
    /// the node's watch of its receptors has yet to answer with
    /// records that read (surveyed.rs). No ill is ruled out then.
    pub unsure: bool,
    /// Why Spec can't be said, and why Asked For can't or is said as a
    /// floor, as the facts of each one's drawer (causes.rs): none while
    /// it is read whole, awaited, or its source isn't on this machine.
    pub spec_why: Vec<Value>,
    pub asked_why: Vec<Value>,
}

/// No check's reading in hand yet: every one of them says "…".
pub static UNREAD_SIGNS: Signs<'static> = Signs {
    node_away: false,
    starts_stopped: None,
    cells_read: false,
    carries: None,
    receptors: None,
    budgets: None,
    spec: None,
    asked: None,
    unsure: false,
    spec_why: Vec::new(),
    asked_why: Vec::new(),
};

/// One check: its id, where it steps in to, and how it reads, none while
/// nothing has read it.
struct Check {
    id: &'static str,
    steps: Steps,
    reading: Option<Reading>,
    /// What the headline says of it where that is shorter than its row.
    brief: Option<String>,
    /// Why its source has no whole reading, as its drawer's facts.
    why: Vec<Value>,
}

/// Where Return on a check steps in to.
enum Steps {
    /// The place that holds what it judges.
    To(String),
    /// The row under it, for one with no place of its own.
    Under,
    /// Nowhere: it has no place of its own and nothing under it, and a
    /// step that lands on no row is no act.
    Nowhere,
}

impl Check {
    fn of(id: &'static str, to: &str, reading: Option<Reading>) -> Self {
        let own = reading.as_ref().and_then(|reading| reading.to.clone());
        Self {
            id,
            steps: Steps::To(own.unwrap_or_else(|| to.to_owned())),
            reading,
            brief: None,
            why: Vec::new(),
        }
    }

    fn health(&self) -> Health {
        self.reading
            .as_ref()
            .map_or(Health::Unread, |reading| reading.health)
    }

    /// Whether it is worth a look or bad.
    fn ill(&self) -> bool {
        matches!(self.health(), Health::Watch | Health::Bad)
    }

    /// Its source's phrase of the whole, where it is well only of what
    /// was counted ([`Reading::short`]).
    fn short(&self) -> Option<&str> {
        self.reading.as_ref()?.short.as_deref()
    }
}

/// The mark of a check well only of what its source counted: cadence's
/// own for a headline so, which the shell draws on cadence's rows.
const PENDING: &str = "pending";

/// The ten checks, in their order.
fn checks(survey: &Survey) -> Vec<Check> {
    let signs = survey.signs;
    let spoken = survey.spoken;
    let (machines, brief) = machines(survey);
    let (links, refused) = links(survey);
    let stuck = ready::named(&["lens", "standing", Standing::Stuck.id()]);
    // Cells and carries are the node's lists, each by a watch of its
    // own: before that watch's first answer, while it is away and while
    // the node is, an empty list or its last one is no reading of now,
    // as its machines and queue aren't.
    let in_reach = !signs.node_away;
    let carries = signs.carries.filter(|_| in_reach);
    let cells = (in_reach && signs.cells_read).then(|| cells(survey));
    vec![
        Check::of("cells", &stuck, cells),
        Check {
            brief,
            ..Check::of("machines", machines_place::PLACE, machines)
        },
        Check {
            brief: refused,
            ..Check::of("links", machines_place::PLACE, links)
        },
        Check::of("queue", "queue", queue(survey)),
        Check::of("receptors", "receptors", signs.receptors.clone()),
        // The row that lifts a stop stands under Starts only while
        // starts are stopped (`starts_stopped.rs`).
        Check {
            id: "starts",
            steps: match signs.starts_stopped {
                Some(true) => Steps::Under,
                _ => Steps::Nowhere,
            },
            reading: signs.starts_stopped.map(|stopped| starts(spoken, stopped)),
            brief: None,
            why: Vec::new(),
        },
        Check {
            // Read, it says in its drawer what its list leaves out.
            why: carries.map_or_else(Vec::new, |_| carried_short(spoken)),
            ..Check::of(
                "carries",
                "carried",
                carries.map(|carries| carried(survey, carries)),
            )
        },
        Check::of("budgets", "spend", signs.budgets.clone()),
        Check {
            why: signs.spec_why.clone(),
            ..Check::of("spec", "spec", signs.spec.clone())
        },
        Check {
            why: signs.asked_why.clone(),
            ..Check::of("asked", "asked", signs.asked.clone())
        },
    ]
}

/// Health: its headline and its rows.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let checks = checks(survey);
    let mut rows: Vec<Value> = checks
        .iter()
        .map(|check| row(spoken, check).made())
        .collect();
    // The safe word's daemon is asked it, as the shell asks it today.
    let asked = json!({"ask": {"ask": "pause", "scope": "all"}});
    let pause = page::act(spoken, PLACE, "pause-all", ("agents:pause-all", asked));
    rows.push(pause.after_a_gap().with("sure", true).made());
    let glance = glance_of(spoken, &checks, survey.signs.unsure);
    page::headed(PLACE, &glance, rows)
}

/// Health at a glance, as Agents' top says it and as its own head does,
/// the two made by the one rule from the one reading: "all well", else
/// the two worst checks and how many more, each in its hue, with a
/// strip of the ten, a stroke a check by how it reads.
#[must_use]
pub fn glance(survey: &Survey) -> Glance {
    glance_of(survey.spoken, &checks(survey), survey.signs.unsure)
}

/// How high the strip draws a check: bad the tallest, one worth a look
/// under it, a good one low and one not read not at all.
fn stroke(health: Health) -> f64 {
    match health {
        Health::Bad => 1.0,
        Health::Watch => 0.7,
        Health::Good => 0.1,
        Health::Unread => 0.0,
    }
}

/// The checks all well waits on, each read wherever the node answers:
/// its three lists and how starts stand by its own answer. Receptors
/// is the node's too and can't stand here, since a node that says no
/// receptor leaves it unread for good: its watch's first answer is
/// waited on apart (`Signs::unsure`), so a node that refuses that
/// watch, or never answers it, holds all well back for as long.
/// Queue reads the machines'
/// records, and is unread for good where no machine says a queue.
const NODES: [&str; 4] = ["machines", "cells", "carries", "starts"];

/// `unsure` says a well can't be said though no ill is read
/// (`Signs::unsure`). An ill that is read leads all the same.
fn glance_of(spoken: &Spoken, checks: &[Check], unsure: bool) -> Glance {
    let mut ill: Vec<&Check> = checks.iter().filter(|check| check.ill()).collect();
    // The worst first; checks alike keep their order.
    ill.sort_by_key(|check| std::cmp::Reverse(check.health()));
    let Some(worst) = ill.first() else {
        // With the node away, or before it has said a machine, its
        // machines are unread, and an ill among them is not ruled out:
        // nothing ill is then not well. So it is while a cadence on
        // this machine hasn't said both its headlines, which may say
        // an ill yet, and while a half of Asked For is here and
        // unread. Its cells and its carries are the node's lists as
        // its machines are, each by a watch of its own: one of them
        // unread beside machines read is a list the node has yet to
        // answer, which may hold a stuck cell or a carry refused. How
        // its starts stand is its own answer too, and unread it may
        // be a stop. Another check unread holds nothing back: its source may not
        // be on this machine at all, and Health would then never say
        // all is well.
        let read = |id: &str| {
            let read = |check: &Check| check.id == id && check.health() != Health::Unread;
            checks.iter().any(read)
        };
        if NODES.into_iter().all(read) && !unsure {
            return Glance {
                side: vec![said(spoken.word("agents:health/allWell"))],
                ..Glance::default()
            };
        }
        // Unread wears the place's own mark, muted, as a check does.
        return Glance {
            side: vec![said(spoken.unread())],
            hue: Some(page::MUTED),
            ..Glance::default()
        };
    };
    let hue = |health: Health| {
        if health == Health::Bad {
            "alert"
        } else {
            "warning"
        }
    };
    let mut side: Vec<Value> = ill
        .iter()
        .take(2)
        .zip([3, 2])
        .map(|(check, keep)| {
            let reading = check.reading.as_ref();
            let brief = check.brief.clone();
            let brief = brief.or_else(|| reading.map(|reading| reading.said.clone()));
            let parts = [
                ("check", name(spoken, check.id)),
                ("said", brief.unwrap_or_default()),
            ];
            let parts = parts
                .each_ref()
                .map(|(part, value)| (*part, value.as_str()));
            let words = spoken.say("agents:health/worst", &parts);
            hued(words, hue(check.health()), Some(keep))
        })
        .collect();
    if ill.len() > 2 {
        side.push(page::kept(spoken.count("more", ill.len() - 2), 1));
    }
    let strokes: Vec<f64> = checks.iter().map(|check| stroke(check.health())).collect();
    let warn = worst.health() == Health::Bad;
    Glance {
        side,
        graph: Some(json!({"shape": "strip", "values": strokes, "warn": warn})),
        hue: Some(hue(worst.health())),
    }
}

fn name(spoken: &Spoken, id: &str) -> String {
    let known = CHECKS.iter().find(|(check, ..)| *check == id);
    known.map_or_else(String::new, |(_, thing, _)| spoken.name(thing))
}

/// The mark a check wears: caution while it is worth a look or bad,
/// Health's own tick while it is well, pending while it is well only
/// of what was counted, and unread the mark of the place it judges,
/// which says only what it is a check of.
fn mark<'a>(spoken: &'a Spoken, check: &Check) -> &'a str {
    let judged = CHECKS.iter().find(|(id, ..)| *id == check.id);
    let thing = match (check.health(), judged) {
        (Health::Watch | Health::Bad, _) => return page::CAUTION,
        (Health::Good, _) if check.short().is_some() => return PENDING,
        (Health::Unread, Some((.., place))) => place,
        _ => THING,
    };
    spoken.glyph(thing).unwrap_or_default()
}

/// A check's row.
fn row(spoken: &Spoken, check: &Check) -> Row {
    let health = check.health();
    let (hue, side_hue) = match health {
        // No tick and no colour: nothing is wrong, and not all is known.
        Health::Good if check.short().is_some() => ("muted", None),
        Health::Good => (page::PROGRAM, None),
        Health::Watch => ("warning", Some("warning")),
        Health::Bad => ("alert", Some("alert")),
        Health::Unread => ("muted", None),
    };
    let reading = check.reading.as_ref();
    let words = reading.map_or_else(|| spoken.unread(), |reading| reading.said.clone());
    let mark = mark(spoken, check);
    let side = match side_hue {
        Some(hue) => hued(words, hue, None),
        None => said(words),
    };
    let held = match health {
        Health::Unread => "unread",
        read => read.word(),
    };
    // One with no act serves an empty list, as every part with nothing
    // under it does, never a row without the key: one shape for the
    // shell to read.
    let mut acts = match &check.steps {
        Steps::To(place) => vec![page::step_to(place)],
        Steps::Under => vec![page::step()],
        Steps::Nowhere => Vec::new(),
    };
    let name = name(spoken, check.id);
    // A check has a drawer only where that says more than its row: its
    // source's phrase of the whole, or why its source has no whole
    // reading, so one unread for good is no dead end.
    let whole = check.short().filter(|whole| !whole.is_empty());
    let facts = match whole {
        Some(whole) => vec![json!({"name": name, "said": whole})],
        None => check.why.clone(),
    };
    let drawer = (!facts.is_empty()).then(|| {
        acts.push(page::peek());
        json!({"title": name, "facts": facts})
    });
    Row::new(PLACE, check.id, "check", &name)
        .marked(mark, hue)
        .side(vec![side])
        .acts(acts)
        .with_some("drawer", drawer)
        .with("held", json!({"health": held}))
}

/// Cells: worth a look while one is stuck.
fn cells(survey: &Survey) -> Reading {
    let spoken = survey.spoken;
    let stuck = survey
        .cells
        .iter()
        .filter(|cell| cell.standing == Standing::Stuck)
        .count();
    if stuck > 0 {
        Reading::new(Health::Watch, spoken.count("stuck", stuck))
    } else {
        Reading::new(Health::Good, spoken.word("agents:health:cells/good"))
    }
}

/// The node's machines in the form `mycelium machines` answers in, this
/// machine first, as `system status` reads them.
fn answered(survey: &Survey) -> Value {
    let here = |machine: &&&Value| machine["here"] == true;
    let first = survey.machines.iter().filter(here);
    let rest = survey.machines.iter().filter(|machine| !here(machine));
    let list: Vec<&Value> = first.chain(rest).copied().collect();
    json!({"Ok": {"Machines": list}})
}

/// The node's name for a machine `system status` judged.
fn own(thing: &Thing) -> &str {
    thing.own.as_deref().unwrap_or(&thing.name)
}

/// Machines, by `system status`'s judgement of each, under the
/// contract's rule for one out of reach; and what the headline says of
/// it where that is shorter.
fn machines(survey: &Survey) -> (Option<Reading>, Option<String>) {
    let spoken = survey.spoken;
    let part = judged_machines(&Ok(answered(survey)), &Err(String::new()), None, None, None);
    // A node away, or one that has said no machine yet, is not read, as
    // `system status` says of it: its last word is no reading of now.
    if survey.signs.node_away || part.health == Health::Unread {
        return (None, None);
    }
    let machines = part.things.iter().filter(|thing| thing.kind == "machine");
    let mut away_holding = 0;
    let mut away_idle = 0;
    let mut ill: Vec<(Health, String)> = Vec::new();
    for thing in machines {
        // One stopped is said as one out of reach wherever a machine is
        // said, so it is judged as one here.
        let lost = thing.looks.iter().any(|look| look.side == OUT_OF_REACH);
        let away = lost || !survey.machine(own(thing)).is_none_or(survey::reached);
        if away {
            // One out of reach is judged by whether it holds a cell, and
            // by nothing its last measure said.
            let holds = !survey.held_by(own(thing)).is_empty();
            away_holding += usize::from(holds);
            away_idle += usize::from(!holds);
            continue;
        }
        if let Some(look) = thing
            .looks
            .first()
            .filter(|look| look.health > Health::Good)
        {
            let called = survey
                .machine(own(thing))
                .map_or_else(|| thing.name.clone(), |one| survey::name_of(one).to_owned());
            let called = survey.called(&called);
            ill.push((look.health, format!("{called} {}", look.side)));
        }
    }
    if away_holding > 0 {
        let brief = spoken.count("away", away_holding);
        let said = if away_holding == 1 {
            spoken.word("agents:health:machines/holding")
        } else {
            let count = spoken.whole(away_holding);
            spoken.say("agents:health:machines/holdingMany", &[("count", &count)])
        };
        return (Some(Reading::new(Health::Bad, said)), Some(brief));
    }
    ill.sort_by_key(|(health, _)| std::cmp::Reverse(*health));
    if let Some((health, worst)) = ill.first() {
        let more = (ill.len() > 1).then(|| spoken.count("more", ill.len() - 1));
        let said = Spoken::dotted(&[worst.clone(), more.unwrap_or_default()]);
        return (Some(Reading::new(*health, said)), None);
    }
    // Whether one out of reach holds a cell is the cells' list to say:
    // before that list has answered, none in it is not none held, and
    // no well is said of them. An ill is said all the same above.
    if away_idle > 0 && !survey.signs.cells_read {
        return (None, None);
    }
    // Well with some out of reach that hold no cell is still well, and
    // says so: "all in reach" is said only where none is out of reach.
    let said = match away_idle {
        0 => spoken.word("agents:health:machines/good"),
        1 => spoken.word("agents:health:machines/idleOne"),
        idle => {
            let count = spoken.whole(idle);
            spoken.say("agents:health:machines/idle", &[("count", &count)])
        }
    };
    (Some(Reading::new(Health::Good, said)), None)
}

/// Links, by the node's own word of its link with each other machine:
/// how many are down, how many of those it refused, and how many links
/// dropped in the last day; and for the headline, how many it refused
/// alone. A link is down where its machine is out of reach, and not
/// where the machine was stopped on purpose or released, whose link is
/// meant to be. Worth a look only while the node has refused a machine
/// out of reach, and it then steps in to that machine where it is the
/// one, whose page says when. Not read while the node is away or says
/// that word of no machine: one from before the word does, and so does
/// one whose realm is this machine alone.
fn links(survey: &Survey) -> (Option<Reading>, Option<String>) {
    let spoken = survey.spoken;
    let said = |machine: &&&Value| machine["link"].is_object();
    let linked: Vec<&Value> = survey.machines.iter().filter(said).copied().collect();
    if survey.signs.node_away || linked.is_empty() {
        return (None, None);
    }
    let down = || {
        linked
            .iter()
            .filter(|machine| survey::runs(machine).is_none())
    };
    // A refusal on a machine in reach is another end saying its name.
    let refused = down().filter(|machine| machine["link"]["refused"].is_object());
    // By its whole name, which its place is: none of them is said here.
    let refused: Vec<&str> = refused.map(|machine| survey::name_of(machine)).collect();
    let drops = |machine: &&Value| machine["link"]["dropped_last_day"].as_u64();
    let dropped: u64 = linked.iter().filter_map(drops).sum();
    let counted = |word: &str, count: usize| {
        let key = format!("agents:health:links/{word}");
        let count = spoken.whole(count);
        (count != "0").then(|| spoken.say(&key, &[("count", &count)]))
    };
    let dropped = usize::try_from(dropped).unwrap_or(usize::MAX);
    let up = counted("down", down().count());
    let up = up.unwrap_or_else(|| spoken.word("agents:health:links/good"));
    let brief = counted("refused", refused.len());
    let rest = [brief.clone(), counted("dropped", dropped)];
    let [refusals, dropped] = rest.map(Option::unwrap_or_default);
    let health = if refused.is_empty() {
        Health::Good
    } else {
        Health::Watch
    };
    let mut reading = Reading::new(health, Spoken::dotted(&[up, refusals, dropped]));
    if let [one] = refused.as_slice() {
        reading.to = Some(ready::named(&["machine", one]));
    }
    (Some(reading), brief)
}

/// Queue: the heavy work the machines the node reaches have in hand,
/// worth a look while one with work waiting is short of memory; not
/// read while the node is away, has said no machine or read no queue.
fn queue(survey: &Survey) -> Option<Reading> {
    if survey.signs.node_away || survey.machines.is_empty() {
        return None;
    }
    let reached = || {
        survey
            .machines
            .iter()
            .filter(|machine| survey::reached(machine))
    };
    // None read, none judged: no queue's record is not no work.
    let in_hand = survey::in_hand_among(survey.machines.iter().copied())?;
    let starved = reached().any(|machine| {
        let waits = survey::in_hand(machine).is_some_and(|(_, waiting)| waiting > 0);
        waits && survey::short_of(machine).contains(&"memory")
    });
    let said = heavy(survey.spoken, in_hand);
    if starved {
        let spoken = survey.spoken;
        let memory = spoken.word("machines/memory");
        let short = spoken.say("machines/short", &[("what", &memory)]);
        Some(Reading::new(Health::Watch, Spoken::dotted(&[said, short])))
    } else {
        Some(Reading::new(Health::Good, said))
    }
}

/// Starts: worth a look while Joel has stopped them.
fn starts(spoken: &Spoken, stopped: bool) -> Reading {
    if stopped {
        Reading::new(Health::Watch, spoken.word("agents:health:starts/stopped"))
    } else {
        Reading::new(Health::Good, spoken.word("agents:health:starts/good"))
    }
}

/// What Carried's drawer says its list leaves out. This machine's node
/// serves the carries it kept itself, and a machine it made tells it of
/// none of its own, so a cell carried between two such machines is in
/// no list read here: the row says its count as from here, and this
/// says the rest is not counted, until the node serves them.
fn carried_short(spoken: &Spoken) -> Vec<Value> {
    let name = name(spoken, "carries");
    let said = spoken.word("agents:health:carried/others");
    vec![json!({"name": name, "said": said})]
}

/// Carries, from the node's `carry` records of the last day, which are
/// those this machine's node kept: bad while one is refused or stuck,
/// worth a look while one has been on its way more than ten minutes,
/// and else how many, said as from here.
fn carried(survey: &Survey, carries: &[Value]) -> Reading {
    let spoken = survey.spoken;
    let state = |carry: &Value, word: &str| carry["state"] == word;
    // Carried's own words count each: "1 refused", "2 stuck".
    let counted = |word: &str, count: usize| {
        let one = if count == 1 { "One" } else { "" };
        let said = spoken.say(
            &format!("agents:carried/{word}Count{one}"),
            &[("count", &spoken.whole(count))],
        );
        (count > 0).then_some(said)
    };
    let count = |word: &str| carries.iter().filter(|carry| state(carry, word)).count();
    let failed = [
        counted("refused", count("refused")),
        counted("stuck", count("stuck")),
    ];
    let failed: Vec<String> = failed.into_iter().flatten().collect();
    if !failed.is_empty() {
        return Reading::new(Health::Bad, Spoken::dotted(&failed));
    }
    let late = (carries.iter())
        .filter(|carry| carry_late(carry, survey.now))
        .count();
    if late > 0 {
        let said = counted("underWay", late).unwrap_or_default();
        return Reading::new(Health::Watch, said);
    }
    if carries.is_empty() {
        Reading::new(Health::Good, spoken.word("agents:health:carried/good"))
    } else {
        let count = spoken.whole(carries.len());
        Reading::new(
            Health::Good,
            spoken.say("agents:health:carried/here", &[("count", &count)]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::fixture::Read;

    /// Readings made up for the checks whose sources are other
    /// programs', as signs.rs hands them in.
    fn signs() -> Signs<'static> {
        let good = |said: &str| Some(Reading::new(Health::Good, said));
        Signs {
            node_away: false,
            starts_stopped: Some(false),
            cells_read: true,
            carries: Some(&[]),
            receptors: good("all taking in"),
            budgets: Some(Reading {
                to: Some("budget/proxy".to_owned()),
                ..Reading::new(Health::Watch, "week 84%")
            }),
            spec: good("all in spec"),
            asked: good("all with someone on it"),
            unsure: false,
            spec_why: Vec::new(),
            asked_why: Vec::new(),
        }
    }

    /// No sign read but that the sessions' watch answered, so Cells
    /// judges the realm's own cells.
    fn cells_read() -> Signs<'static> {
        Signs {
            cells_read: true,
            ..Signs::default()
        }
    }

    fn check<'a>(place: &'a Made, id: &str) -> &'a Value {
        let key = format!("row:health:{id}");
        let found = place.rows.iter().find(|row| row["key"] == key.as_str());
        found.unwrap_or_else(|| panic!("Health holds {key}"))
    }

    #[test]
    fn a_check_another_daemon_reads_says_what_that_one_judged() {
        let read = Read::new();
        let signs = signs();
        let survey = Survey {
            signs: &signs,
            ..read.survey()
        };
        let made = place(&survey);
        let budgets = check(&made, "budgets");
        assert_eq!(
            budgets["side"],
            json!([{"said": "week 84%", "hue": "warning"}]),
            "its own words, in the hue of how it stands"
        );
        assert_eq!(budgets["held"], json!({"health": "watch"}));
        assert_eq!(
            budgets["acts"][0]["to"],
            json!("budget/proxy"),
            "it steps in to the place its reading names"
        );
        let receptors = check(&made, "receptors");
        assert_eq!(receptors["side"], json!([{"said": "all taking in"}]));
        assert_eq!(
            receptors["hue"],
            json!("program"),
            "a check that is well has no role"
        );
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("Machines 1 out of reach \u{b7} Cells 1 stuck \u{b7} 2 more"),
            "the two worst are named and the rest counted"
        );
    }

    #[test]
    fn a_check_nothing_reads_yet_holds_its_place_and_is_no_ill() {
        let (read, signs) = (Read::new(), cells_read());
        let made = place(&Survey {
            signs: &signs,
            ..read.survey()
        });
        let ids: Vec<&str> = made
            .rows
            .iter()
            .filter(|row| row["kind"] == "check")
            .filter_map(|row| row["key"].as_str()?.rsplit(':').next())
            .collect();
        assert_eq!(
            ids,
            [
                "cells",
                "machines",
                "links",
                "queue",
                "receptors",
                "starts",
                "carries",
                "budgets",
                "spec",
                "asked"
            ],
            "ten checks, in the one order, whatever reads"
        );
        let spec = check(&made, "spec");
        assert_eq!(spec["side"], json!([{"said": "\u{2026}"}]));
        assert_eq!(spec["held"], json!({"health": "unread"}));
        assert_eq!(spec["hue"], json!("muted"));
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("Machines 1 out of reach \u{b7} Cells 1 stuck \u{b7} 1 more"),
            "a check not read is not among the ill"
        );
    }

    #[test]
    fn a_check_well_only_of_what_was_counted_wears_no_tick_and_is_no_worry() {
        let read = Read::new();
        let whole = "all counted in spec, 3 not counted yet";
        let made = |short: Option<&str>| {
            let spec = Reading {
                short: short.map(str::to_owned),
                ..Reading::new(Health::Good, "3 not counted yet")
            };
            let signs = Signs {
                spec: Some(spec),
                ..signs()
            };
            let survey = Survey {
                signs: &signs,
                ..read.survey()
            };
            let glance = glance(&survey);
            let spec = check(&place(&survey), "spec").clone();
            (spec, glance.head(), glance.hue)
        };
        let (spec, head, hue) = made(Some(whole));
        let step = json!({"key": "verb:more", "step": "rows", "to": "spec"});
        assert_eq!(
            [&spec["side"], &spec["glyph"], &spec["hue"], &spec["held"]],
            [
                &json!([{"said": "3 not counted yet"}]),
                &json!("pending"),
                &json!("muted"),
                &json!({"health": "good"})
            ],
            "how many, uncoloured, under cadence's own mark for it and never the tick"
        );
        assert_eq!(
            [&spec["acts"], &spec["drawer"]],
            [
                &json!([step, {"key": "verb:details", "step": "drawer"}]),
                &json!({"title": "Spec", "facts": [{"name": "Spec", "said": whole}]})
            ],
            "its drawer says cadence's phrase whole, which is more than the row"
        );
        // Unread for a cause, or said as a floor: the drawer says why.
        let why = json!({"name": "Cadence", "said": "not answering"});
        let signs = Signs {
            spec: None,
            spec_why: vec![why.clone()],
            asked_why: vec![why.clone()],
            ..signs()
        };
        let survey = Survey {
            signs: &signs,
            ..read.survey()
        };
        let caused = place(&survey);
        let drawer = |id: &str, title: &str| {
            let row = check(&caused, id);
            assert_eq!(
                [&row["acts"][1], &row["drawer"]],
                [
                    &json!({"key": "verb:details", "step": "drawer"}),
                    &json!({"title": title, "facts": [why]})
                ],
                "a check short of a source says which in its drawer, read or not: {row}"
            );
        };
        drawer("spec", "Spec");
        drawer("asked", "Asked For");
        let (well, well_head, well_hue) = made(None);
        assert_eq!(
            [&well["glyph"], &well["hue"], &well["acts"], &well["drawer"]],
            [
                &json!("fine"),
                &json!("program"),
                &json!([step]),
                &Value::Null
            ],
            "one well of the whole keeps the tick and has no drawer"
        );
        assert_eq!(
            (head, hue),
            (well_head, well_hue),
            "and Health's headline is as it is with Spec well: it is no worry"
        );
        let (wordless, ..) = made(Some(""));
        assert_eq!(
            [&wordless["glyph"], &wordless["acts"], &wordless["drawer"]],
            [&json!("pending"), &json!([step]), &Value::Null],
            "with no phrase of cadence's there is no drawer to open"
        );
    }

    #[test]
    fn each_check_unread_reads_its_mark_from_its_own_place_and_no_other() {
        // The launcher's words mark six of these places alike, so each
        // thing is given its own id for a mark: a check that read its
        // mark from another place would then wear that place's name.
        let mut words: Value = serde_json::from_str(crate::said::LAUNCHERS).expect("the words");
        for thing in words["things"].as_array_mut().into_iter().flatten() {
            thing["glyph"] = thing["id"].clone();
        }
        let spoken = Spoken::from_vocabulary(&words.to_string()).expect("the words read");
        let read = Read::new();
        let survey = Survey {
            machines: Vec::new(),
            signs: &UNREAD_SIGNS,
            spoken: &spoken,
            ..read.survey()
        };
        let made = place(&survey);
        let unread = [
            ("cells", "agents:cells"),
            ("machines", "agents:machines"),
            ("links", "agents:machines"),
            ("queue", "jobs"),
            ("receptors", "receptors"),
            ("starts", "agents:start-new-work"),
            ("carries", "agents"),
            ("budgets", "agents:budgets"),
            ("spec", "agents:spec"),
            ("asked", "agents:asked-for"),
        ];
        let worn = unread.map(|(id, _)| check(&made, id)["glyph"].clone());
        assert_eq!(worn, unread.map(|(_, place)| json!(place)));
    }

    #[test]
    fn a_check_unread_wears_the_mark_of_the_place_it_judges_and_never_the_tick() {
        let read = Read::new();
        let survey = Survey {
            machines: Vec::new(),
            signs: &UNREAD_SIGNS,
            ..read.survey()
        };
        let made = place(&survey);
        let worn = |id: &str| {
            let check = check(&made, id);
            (check["glyph"].clone(), check["hue"].clone())
        };
        let unread = [
            ("cells", "agent"),
            ("machines", "computer"),
            ("links", "computer"),
            ("queue", "timed"),
            ("receptors", "receptor"),
            ("starts", "agent"),
            ("carries", "agent"),
            ("budgets", "agent"),
            ("spec", "agent"),
            ("asked", "agent"),
        ];
        for (id, mark) in unread {
            assert_eq!(
                check(&made, id)["held"],
                json!({"health": "unread"}),
                "{id}"
            );
            assert_eq!(
                worn(id),
                (json!(mark), json!("muted")),
                "{id} unread wears its place's mark in muted: a well not known isn't said"
            );
        }
        assert_eq!(
            worn("queue").0,
            json!(survey.spoken.glyph("jobs")),
            "Queue wears the launcher's Queue's own mark, as the row the shell lends does"
        );
        let signs = cells_read();
        let read_now = place(&Survey {
            signs: &signs,
            ..read.survey()
        });
        let stuck = check(&read_now, "cells");
        assert_eq!(
            (&stuck["glyph"], &stuck["hue"]),
            (&json!("caution"), &json!("warning")),
            "a check that is read keeps the mark of how it stands"
        );
        let unstuck = |cell: &&survey::Cell| cell.standing != Standing::Stuck;
        let moving: Vec<_> = survey.cells.iter().filter(unstuck).copied().collect();
        let well = Survey {
            cells: &moving,
            signs: &signs,
            ..read.survey()
        };
        assert_eq!(
            check(&place(&well), "cells")["glyph"],
            json!("fine"),
            "and one that is well the tick"
        );
    }

    // A link said nothing of its own, only its machine's readiness, so
    /// Health's Links row over `machines`, the node read as `signs` say.
    fn links_row(machines: &[Value], signs: &Signs) -> Value {
        let read = Read::new();
        let made = place(&Survey {
            machines: machines.iter().collect(),
            signs,
            ..read.survey()
        });
        check(&made, "links").clone()
    }

    /// The contract's machines, each changed by `change`.
    fn machines_but(change: &dyn Fn(&mut Value)) -> Vec<Value> {
        let read = Read::new();
        let mut machines: Vec<Value> = read.survey().machines.into_iter().cloned().collect();
        machines.iter_mut().for_each(change);
        machines
    }

    /// What a check's row says and how it reads.
    fn reads(row: &Value) -> (&str, &str) {
        let said = row["side"][0]["said"].as_str().unwrap_or_default();
        (said, row["held"]["health"].as_str().unwrap_or_default())
    }

    // Links was no check; the node now says what dropped and whether a
    // refusal stands.
    #[test]
    fn links_say_what_dropped_and_are_ill_only_of_a_refusal_by_a_machine_out_of_reach() {
        let here = &UNREAD_SIGNS;
        let own = links_row(&machines_but(&|_| ()), here);
        assert_eq!(
            reads(&own),
            ("2 down \u{b7} 1 refused \u{b7} 3 dropped today", "watch"),
            "skiff is out of reach and the node refused it; heron's refusal, in reach, \
             weighs nothing, and dory's link is down with none"
        );
        let unrefused = machines_but(&|machine| {
            if machine["name"] == "skiff" {
                machine["link"]["refused"] = Value::Null;
            }
        });
        assert_eq!(
            reads(&links_row(&unrefused, here)),
            ("2 down \u{b7} 3 dropped today", "good"),
            "links down and links dropped are said and are no ill"
        );
        let up = machines_but(&|machine| {
            if machine["here"] != true {
                machine["state"] = json!("ready");
                machine["link"] = json!({"dropped_last_day": 0, "refused": {}});
            }
        });
        assert_eq!(
            reads(&links_row(&up, here)),
            ("all up", "good"),
            "none down, none dropped"
        );
        let before = machines_but(&|machine| machine["link"] = Value::Null);
        let away = Signs {
            node_away: true,
            ..UNREAD_SIGNS.clone()
        };
        let unread = [
            links_row(&before, here),
            links_row(&machines_but(&|_| ()), &away),
        ];
        assert_eq!(
            unread.each_ref().map(reads),
            [("\u{2026}", "unread"); 2],
            "a node from before the word says it of no machine, and one away says nothing \
             of now: unread, never all up"
        );
    }

    // A machine stopped on purpose kept Links worth a look for as long
    // as it stayed stopped, and the ill named no machine.
    #[test]
    fn a_refusal_is_ill_only_of_a_machine_out_of_reach_and_steps_in_to_the_one() {
        let here = &UNREAD_SIGNS;
        let to = |row: &Value| row["acts"][0]["to"].clone();
        let own = links_row(&machines_but(&|_| ()), here);
        assert_eq!(
            to(&own),
            json!("machine/skiff"),
            "the one refused is stepped in to"
        );
        let called = machines_but(&|machine| {
            if machine["name"] == "skiff" {
                machine["declared"]["called"] = json!("gull");
            }
        });
        assert_eq!(
            to(&links_row(&called, here)),
            json!("machine/skiff"),
            "by its whole name, which its place is, whatever its node calls it"
        );
        for state in ["stopped", "released"] {
            let meant = machines_but(&|machine| {
                if machine["name"] == "skiff" {
                    machine["state"] = json!(state);
                }
            });
            let row = links_row(&meant, here);
            assert_eq!(
                (reads(&row), to(&row)),
                (("1 down \u{b7} 3 dropped today", "good"), json!("machines")),
                "a machine {state} on purpose has no link down and its old refusal is no ill"
            );
        }
        let undated = machines_but(&|machine| {
            if machine["state"] == "unreachable" {
                machine["link"]["refused"] = json!({});
            }
        });
        let row = links_row(&undated, here);
        assert_eq!(
            (reads(&row), to(&row)),
            (
                ("2 down \u{b7} 2 refused \u{b7} 3 dropped today", "watch"),
                json!("machines")
            ),
            "a refusal that says no moment is one all the same, and two step in to Machines"
        );
        // Lighthouse well, skiff refused and holding no cell: Links is
        // the one ill, and the headline says its refusals alone.
        let read = Read::new();
        let survey = read.survey();
        let machines = ["lighthouse", "skiff"].map(|name| survey.machine(name).expect("listed"));
        let glance = glance(&Survey {
            machines: machines.to_vec(),
            cells: &[],
            ..read.survey()
        });
        assert_eq!(
            glance.head()["said"],
            json!("Links 1 refused"),
            "the headline leaves out what is down and what dropped, which are no ill"
        );
    }

    #[test]
    fn a_machine_out_of_reach_holding_no_cell_is_not_ill_health() {
        let read = Read::new();
        let survey = read.survey();
        let cells: Vec<_> = survey
            .cells
            .iter()
            .filter(|cell| cell.machine != "dory")
            .copied()
            .collect();
        let unanswered = Survey {
            cells: &cells,
            ..read.survey()
        };
        assert_eq!(
            check(&place(&unanswered), "machines")["side"],
            json!([{"said": "\u{2026}"}]),
            "before the cells' list has answered, none in it is not none held: no well \
             is said of machines out of reach"
        );
        let answered = Signs {
            cells_read: true,
            ..UNREAD_SIGNS.clone()
        };
        let survey = Survey {
            cells: &cells,
            signs: &answered,
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["side"],
            json!([{"said": "2 out of reach hold no cell"}]),
            "skiff and dory are out of reach and hold nothing, which is well and is \
             not all in reach"
        );
        assert_eq!(machines["held"], json!({"health": "good"}));
        assert_eq!(machines["hue"], json!("program"));
        // The same with fewer of them out of reach: one, then none.
        let said = |back: &[&str], signs: &Signs| {
            let reached = |one: &&Value| {
                let mut one = (*one).clone();
                if back.iter().any(|name| one["name"] == *name) {
                    one["state"] = json!("ready");
                }
                one
            };
            let machines: Vec<Value> = survey.machines.iter().map(reached).collect();
            let survey = Survey {
                machines: machines.iter().collect(),
                cells: &cells,
                signs,
                ..read.survey()
            };
            let machines = check(&place(&survey), "machines").clone();
            [
                machines["side"][0]["said"].clone(),
                machines["glyph"].clone(),
            ]
        };
        assert_eq!(
            [
                said(&["skiff"], &answered),
                said(&["skiff", "dory"], &answered),
                said(&["skiff", "dory"], &UNREAD_SIGNS)
            ],
            [
                [json!("1 out of reach holds no cell"), json!("fine")],
                [json!("all in reach"), json!("fine")],
                [json!("all in reach"), json!("fine")]
            ],
            "one is said as one, and all in reach only where none is out of reach, \
             each under the tick; that well needs nothing of the cells' list, and is \
             said before it answers"
        );
    }

    #[test]
    fn a_machine_stopped_that_holds_a_cell_is_bad_as_one_out_of_reach_is() {
        let read = Read::new();
        let survey = read.survey();
        let mut dory = survey.machine("dory").expect("dory is listed").clone();
        dory["state"] = json!("stopped");
        let machines = survey.machines.iter();
        let machines = machines.map(|one| if one["name"] == "dory" { &dory } else { *one });
        let survey = Survey {
            machines: machines.collect(),
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["held"],
            json!({"health": "bad"}),
            "Machines and its own page say it out of reach in alert, so Health does: {machines}"
        );
    }

    #[test]
    fn machines_a_node_away_last_said_or_never_said_are_not_read() {
        let read = Read::new();
        let unread = |made: &Made, id: &str| {
            let check = check(made, id);
            assert_eq!(
                check["side"],
                json!([{"said": "\u{2026}"}]),
                "{id}: {check}"
            );
            assert_eq!(check["held"], json!({"health": "unread"}), "{id}: {check}");
        };
        let none = Survey {
            machines: Vec::new(),
            ..read.survey()
        };
        let made = place(&none);
        unread(&made, "machines");
        unread(&made, "queue");
        let unsaid = Survey {
            machines: Vec::new(),
            cells: &[],
            ..read.survey()
        };
        assert_eq!(
            glance(&unsaid).head(),
            json!({"said": "\u{2026}"}),
            "a node yet to say a machine has ruled no ill out"
        );
        let mut queueless: Vec<Value> = read.survey().machines.into_iter().cloned().collect();
        for machine in &mut queueless {
            if let Some(room) = machine["room"].as_object_mut() {
                room.remove("in_hand");
            }
        }
        let unqueued = Survey {
            machines: queueless.iter().collect(),
            ..read.survey()
        };
        let made = place(&unqueued);
        unread(&made, "queue");
        assert_eq!(
            check(&made, "machines")["held"]["health"],
            json!("bad"),
            "machines whose queues are unread are judged all the same"
        );
        let signs = Signs {
            node_away: true,
            ..Signs::default()
        };
        let away = Survey {
            signs: &signs,
            ..read.survey()
        };
        let made = place(&away);
        unread(&made, "machines");
        unread(&made, "queue");
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("\u{2026}"),
            "what a node away last said, of its machines or of its cells, is no ill"
        );
        let well = Survey {
            cells: &[],
            signs: &signs,
            ..read.survey()
        };
        let glance = glance(&well);
        assert_eq!(
            (glance.head(), glance.hue),
            (json!({"said": "\u{2026}"}), Some("muted")),
            "with its machines unread nothing ill is not all well, and is said muted"
        );
    }

    #[test]
    fn cells_and_carried_are_read_each_of_its_own_watch_and_of_a_node_in_reach() {
        let read = Read::new();
        // Whether the node is away, whether the sessions' watch and the
        // carries' have each answered, and whether any cell is held.
        let said = |[node_away, cells_read, carries_read, held]: [bool; 4]| {
            let signs = Signs {
                node_away,
                cells_read,
                carries: carries_read.then_some(&[][..]),
                ..Signs::default()
            };
            let mut survey = Survey {
                signs: &signs,
                ..read.survey()
            };
            if !held {
                survey.cells = &[];
            }
            let made = place(&survey);
            ["cells", "carries"].map(|id| check(&made, id)["side"][0]["said"].clone())
        };
        let unread = json!("\u{2026}");
        assert_eq!(
            [
                said([false, true, true, true]),
                said([false, true, true, false])
            ],
            [
                [json!("1 stuck"), json!("none from here today")],
                [json!("none stuck"), json!("none from here today")]
            ],
            "of watches that answered, its cells and its carries are read, an empty list too"
        );
        assert_eq!(
            [
                said([false, false, true, false]),
                said([false, true, false, true])
            ],
            [
                [unread.clone(), json!("none from here today")],
                [json!("1 stuck"), unread.clone()]
            ],
            "each by its own watch: the empty list of one yet to answer says neither none \
             stuck nor none today, whatever the other's says"
        );
        assert_eq!(
            said([true, true, true, true]),
            [unread.clone(), unread],
            "and what a node away last said is no reading of now"
        );
    }

    #[test]
    fn carried_says_in_its_drawer_what_its_list_leaves_out_wherever_it_is_read() {
        let read = Read::new();
        let stuck = [json!({"state": "stuck", "at": "2026-12-14T11:40:00Z"})];
        // Carried's row of the carries the node listed, none where its
        // watch is yet to answer.
        let row = |carries: Option<&[Value]>| {
            let signs = Signs {
                carries,
                ..Signs::default()
            };
            let survey = Survey {
                signs: &signs,
                ..read.survey()
            };
            check(&place(&survey), "carries").clone()
        };
        let short = json!({"title": "Carried", "facts": [{"name": "Carried",
            "said": "carries kept by another machine's node are not counted yet"}]});
        let peek = json!({"key": "verb:details", "step": "drawer"});
        for (carries, said) in [(&[][..], "none from here today"), (&stuck[..], "1 stuck")] {
            let read = row(Some(carries));
            assert_eq!(
                [&read["side"][0]["said"], &read["drawer"], &read["acts"][1]],
                [&json!(said), &short, &peek],
                "read, well or ill, its drawer says a carry kept by another machine's node \
                 is in no list read here"
            );
        }
        let unread = row(None);
        assert_eq!(
            [&unread["drawer"], &unread["acts"][1]],
            [&Value::Null, &Value::Null],
            "unread, it says nothing of a list it hasn't"
        );
    }

    #[test]
    fn machines_are_judged_as_system_status_judges_them() {
        let read = Read::new();
        let survey = read.survey();
        let mut tern = survey.machine("tern").expect("tern is listed").clone();
        tern["disk_band"] = json!("nearly-full");
        tern["disk_free"] = json!(3_000_000_000_u64);
        let machines: Vec<&Value> = survey
            .machines
            .iter()
            .map(|machine| {
                if machine["name"] == "tern" {
                    &tern
                } else {
                    *machine
                }
            })
            .collect();
        let cells: Vec<_> = survey
            .cells
            .iter()
            .filter(|cell| cell.machine != "dory")
            .copied()
            .collect();
        let survey = Survey {
            machines,
            cells: &cells,
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["side"],
            json!([{"said": "petrel nearly full disk, 3 GB free", "hue": "alert"}]),
            "in system status's own words for it"
        );
        assert_eq!(machines["held"], json!({"health": "bad"}));
    }

    #[test]
    fn carries_and_starts_read_from_what_the_node_says() {
        let read = Read::new();
        let survey = read.survey();
        let carry = |state: &str, at: &str| json!({"state": state, "at": at});
        assert_eq!(
            carried(&survey, &[carry("arrived", "2026-12-14T11:10:00Z")]),
            Reading::new(Health::Good, "1 from here today")
        );
        assert_eq!(
            carried(&survey, &[]),
            Reading::new(Health::Good, "none from here today"),
            "an empty list is none this machine's node kept, and says no more than that"
        );
        assert_eq!(
            carried(&survey, &[carry("carrying", "2026-12-14T11:55:00Z")]),
            Reading::new(Health::Good, "1 from here today"),
            "five minutes on its way is no look yet"
        );
        assert_eq!(
            carried(&survey, &[carry("carrying", "2026-12-14T11:40:00Z")]),
            Reading::new(Health::Watch, "1 on its way")
        );
        assert_eq!(
            carried(
                &survey,
                &[
                    carry("stuck", "2026-12-14T11:40:00Z"),
                    carry("refused", "2026-12-13T20:00:00Z")
                ]
            ),
            Reading::new(Health::Bad, "1 refused \u{b7} 1 stuck")
        );
        assert_eq!(
            starts(survey.spoken, true),
            Reading::new(Health::Watch, "stopped")
        );
    }

    #[test]
    fn a_carry_is_late_past_ten_minutes_on_its_way_and_never_once_it_landed() {
        let now = crate::contract::now_ms();
        let late = |state: &str, at: &str| carry_late(&json!({"state": state, "at": at}), now);
        assert!(
            !late("carrying", "2026-12-14T11:50:00.000Z")
                && !late("ordered", "2026-12-14T12:05:00Z"),
            "ten minutes to the second is no look yet, nor is one stamped ahead"
        );
        assert!(
            late("carrying", "2026-12-14T11:49:59.999Z") && late("ordered", "2026-12-14T09:00:00Z"),
            "a moment past ten minutes is, ordered or carrying"
        );
        assert!(
            !late("arrived", "2026-12-14T09:00:00Z") && !late("stuck", "2026-12-14T09:00:00Z"),
            "one that landed or went wrong is not on its way"
        );
        assert!(
            !late("carrying", "soon"),
            "and one whose time can't be read isn't called late on no evidence"
        );
    }

    #[test]
    fn heavy_work_waiting_on_a_machine_short_of_memory_is_worth_a_look() {
        let read = Read::new();
        let survey = read.survey();
        let mut harbour = survey
            .machine("harbour")
            .expect("harbour is listed")
            .clone();
        harbour["room"]["over"] = json!(["memory"]);
        let machines: Vec<&Value> = survey
            .machines
            .iter()
            .map(|machine| {
                if machine["here"] == true {
                    &harbour
                } else {
                    *machine
                }
            })
            .collect();
        let survey = Survey {
            machines,
            ..read.survey()
        };
        assert_eq!(
            queue(&survey),
            Some(Reading::new(
                Health::Watch,
                "1 running \u{b7} 1 waiting \u{b7} short of memory"
            ))
        );
    }

    #[test]
    fn all_well_is_said_only_of_a_node_that_answered_all_it_says() {
        let read = Read::new();
        let survey = read.survey();
        let machines: Vec<&Value> = vec![survey.machine("lighthouse").expect("it is listed")];
        // The node has answered its three lists and how starts stand,
        // and no other source has.
        let answered = Signs {
            cells_read: true,
            carries: Some(&[]),
            starts_stopped: Some(false),
            ..UNREAD_SIGNS.clone()
        };
        let survey = Survey {
            machines: machines.clone(),
            cells: &[],
            signs: &answered,
            ..read.survey()
        };
        let glance = glance(&survey);
        assert_eq!(
            glance.head(),
            json!({"said": "all well"}),
            "with the node's machines, cells, carries and starts read and well, the checks \
             whose sources are silent here hold nothing back, and there is no strip to draw"
        );
        let mut before = machines[0].clone();
        before["link"] = Value::Null;
        let unlinked = Survey {
            machines: vec![&before],
            cells: &[],
            signs: &answered,
            ..read.survey()
        };
        assert_eq!(
            (
                super::glance(&unlinked).head(),
                reads(check(&place(&unlinked), "links"))
            ),
            (json!({"said": "all well"}), ("\u{2026}", "unread")),
            "Links unread, as on a node from before the word, holds all well back from nothing"
        );
        let empty = Some(&[][..]);
        let lacking = [
            (false, empty, Some(false)),
            (true, None, Some(false)),
            (true, empty, None),
        ];
        let short = lacking.map(|(cells_read, carries, starts_stopped)| {
            let signs = Signs {
                starts_stopped,
                cells_read,
                carries,
                ..UNREAD_SIGNS.clone()
            };
            let survey = Survey {
                machines: machines.clone(),
                cells: &[],
                signs: &signs,
                ..read.survey()
            };
            let glance = super::glance(&survey);
            (glance.head(), glance.hue)
        });
        let unread = (json!({"said": "\u{2026}"}), Some("muted"));
        assert_eq!(
            short,
            [unread.clone(), unread.clone(), unread],
            "its machines read and its cells, its carries or how its starts stand yet to \
             answer, a stuck cell, a carry refused or a stop is not ruled out, and nothing \
             ill is not all well"
        );
        assert_eq!(
            glance_of(survey.spoken, &[], false).head(),
            json!({"said": "\u{2026}"}),
            "with no check of its machines at all, nothing ill is not all well"
        );
        assert_eq!(glance.hue, None);
        // Cadence's headlines asked and not yet in hand, or not watched.
        let unsure = Signs {
            unsure: true,
            ..answered.clone()
        };
        let waiting = Survey {
            signs: &unsure,
            ..survey
        };
        let glance = super::glance(&waiting);
        assert_eq!(
            (glance.head(), glance.hue),
            (json!({"said": "\u{2026}"}), Some("muted")),
            "while cadence may yet say an ill, nothing ill read is not all well"
        );
        let stuck = Survey {
            signs: &unsure,
            ..read.survey()
        };
        let glance = super::glance(&stuck);
        assert_eq!(
            (glance.side[0]["said"].clone(), glance.hue),
            (json!("Machines 1 out of reach"), Some("alert")),
            "an ill that is read leads all the same, in its hue"
        );
    }
}
