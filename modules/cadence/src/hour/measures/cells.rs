//! How the cells stand: a session left idle with work it could do, one
//! parked on a quest already done, a quest meant to be moving that no cell
//! runs or whose cells parked past a step's start, and the cells the map
//! draws wrongly. On 16 November a sweep found 111 open quests with no
//! session, 16 of them driving, and Joel found cells the map showed alone
//! after the audit said it was done; the hour saw none of it, since it
//! read only what shipped. Long because its tests replay each measure's
//! cases beside the code that makes it.

use std::collections::{BTreeMap, BTreeSet};

use jiff::tz::TimeZone;
use serde_json::Value;

use super::{Class, Measure, count, seconds, short};
use crate::axes::plans::{field, front};
use crate::idle::{dated, resting, routes, step_due, wait_holds};
use crate::mesh::{ORCHESTRATION, Rosters, led_by};
use crate::said;

mod classes;

pub use classes::BY_CLASS;

/// How long a cell may sit idle with a step it could take: a peer silent
/// this long is one the orchestrator is told of, by its overnight rule of
/// 16 November.
const IDLE_AT_MOST: i64 = 20 * 60;

/// The priorities that mean a quest is meant to be moving now; queued,
/// bench and someday quests wait their turn by choice.
const MOVING: [&str; 2] = ["driving", "active"];

/// A quest as its README's frontmatter says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    pub id: String,
    pub realm: String,
    pub status: String,
    pub priority: String,
    pub parent: Option<String>,
    /// Whether its kind is sidequest, whose live cell carries its parent.
    pub sidequest: bool,
    /// Whether it routes, its cell idle by design (see `idle::routes`).
    pub routes: bool,
    /// The sessions attached to it and not detached, by id, which carry
    /// it whatever quest each names as its own.
    pub attached: Vec<String>,
    /// When its README, or what a machine keeps of its sessions beside
    /// it, was last written, where the store says so, which `quest`
    /// can't: one written moments ago is in a move (see `in_a_move`).
    pub written: Option<i64>,
}

/// The quest a README describes; none without an id. A value may be
/// quoted, as `resting` in idle.rs already reads a priority and a status.
#[must_use]
pub fn quest(readme: &str) -> Option<Quest> {
    let front = front(readme);
    let bare = |key| field(front, key).map(|v| v.trim_matches(['"', '\'']));
    let text = |key| bare(key).unwrap_or_default().to_owned();
    Some(Quest {
        id: bare("id")?.to_owned(),
        realm: text("realm"),
        status: text("status"),
        priority: text("priority"),
        parent: bare("parent")
            .filter(|p| !p.is_empty() && *p != "null")
            .map(str::to_owned),
        sidequest: bare("kind") == Some("sidequest"),
        routes: routes(readme),
        attached: attached(front),
        written: None,
    })
}

/// The ids of the sessions in a README's `sessions` list whose status is
/// active: each item opens with `- id:` and says its status beside it,
/// the deeper fields under it being its process's or terminal's.
fn attached(front: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut id = None;
    let mut inside = false;
    for line in front.lines() {
        if !line.starts_with(' ') {
            inside = line.starts_with("sessions:");
            continue;
        }
        let trimmed = line.trim_start();
        if !inside {
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("- id: ") {
            id = Some(value.trim());
        } else if trimmed.strip_prefix("status: ").map(str::trim) == Some("active") {
            found.extend(id.take().map(str::to_owned));
        }
    }
    found
}

/// A quest's short id, its last part, which is also its cell's address.
pub(super) fn short_id(id: &str) -> &str {
    id.rsplit('-').next().unwrap_or(id)
}

/// The machine the hour runs on, as the node names it, with its pi hosts'
/// rosters: the sessions each still keeps to start again.
pub struct Here<'a> {
    pub name: &'a str,
    pub rosters: &'a Rosters,
}

/// One session as the node says it, with what the measures read of it.
struct Cell<'a> {
    address: &'a str,
    /// Every address its presence lists, its own among them: a seat's
    /// successor keeps the seat's beside its own.
    also: Vec<&'a str>,
    /// Every group its presence hears, as the node lists them: a helper
    /// hears the orchestration of the cell it helps, where its harness
    /// lists orchestrations at all.
    heard: Vec<&'a str>,
    /// The orchestration its presence says it heads, by its address:
    /// said by the one session that signs with its quest's address, and
    /// so what tells a helper on that quest where no group does.
    heads: Option<&'a str>,
    /// Its session's id, as a quest it is attached to names it.
    id: Option<&'a str>,
    quest: Option<&'a str>,
    /// The session's own state: busy, idle or ended.
    state: &'a str,
    /// Its presence's state: busy, listening or parked.
    presence: Option<&'a str>,
    /// When its presence was last written, for a cell a host keeps whose
    /// presence doesn't say it ended: one quit for good stamps when, and
    /// one in a pi of its own isn't started again by a host.
    said: Option<i64>,
    at: Option<i64>,
    next: Option<&'a str>,
    wanting: bool,
    /// When its strip last named what it waits on, where it names it
    /// (see `mesh::named_wait`): while that wait holds it waits, as
    /// idle.rs leaves it unwoken (see `wait_holds`).
    waits: Option<i64>,
    /// Whom it is orchestrated by: the one the node names, else the one
    /// orchestration it hears that isn't its own (see `led_by`), in the
    /// group's letters.
    orchestrator: Option<&'a str>,
    quest_status: Option<&'a str>,
    /// The machine it runs on, as the node names it.
    machine: Option<&'a str>,
    /// Whether nothing keeps it to start again (see `dropped`).
    dropped: bool,
}

impl Cell<'_> {
    /// Whether its presence says it parked while the node calls it idle
    /// or ended: at 13:10 on 19 November the node called fifteen parked
    /// cells of a pi host idle, their host still up, and the hour counted
    /// six of them idle. The presence is the harness's own word, and
    /// idle.rs wakes only a cell whose presence listens. A cell the node
    /// sees busy is taken at that, since a turn under way outranks a
    /// presence not yet written over. One nothing keeps to start again
    /// is parked no more, whatever its last presence says (see
    /// `dropped`).
    fn parked(&self) -> bool {
        self.presence == Some("parked") && self.state != "busy" && !self.dropped
    }

    /// Whether it is on `q`: it names the quest, or the quest lists its
    /// session as attached.
    fn on(&self, q: &Quest) -> bool {
        self.quest == Some(q.id.as_str())
            || self.id.is_some_and(|id| q.attached.iter().any(|a| a == id))
    }

    /// Whether it runs at `now`: neither ended nor parked, or starting or
    /// stopping.
    fn runs(&self, now: i64) -> bool {
        (self.state != "ended" && !self.parked()) || self.coming_or_going(now)
    }

    /// Whether its presence lists `address`, in any case, among those it
    /// keeps, as the mesh finds a session by any name it keeps.
    fn lists(&self, address: &str) -> bool {
        self.also.iter().any(|a| a.eq_ignore_ascii_case(address))
    }

    /// Whether it hears the orchestration `name` leads, in any case, as
    /// a helper of that cell's does.
    fn hears(&self, name: &str) -> bool {
        self.heard.iter().any(|group| {
            group
                .split_at_checked(ORCHESTRATION.len())
                .is_some_and(|(kind, led)| {
                    kind.eq_ignore_ascii_case(ORCHESTRATION) && led.eq_ignore_ascii_case(name)
                })
        })
    }

    /// Whether a line can be put to it at `now`: it runs, or is parked,
    /// which a question wakes, on a machine the node still reaches.
    fn there(&self, now: i64) -> bool {
        self.state != "unreachable" && (self.runs(now) || self.parked())
    }

    /// Whether the node calls it ended while its presence, written within
    /// `CHANGING` before `now`, says it works, listens or waits: a hosted
    /// cell passes through this as its host starts it again for a message,
    /// and as it parks. At 14:10 on 1 December the hour read ISXEG8 and
    /// 722ILC so, each waking or parking about every ten minutes, and named
    /// both quests' cells ended to their orchestrators. A cell whose process
    /// truly went writes no presence after, so it counts once its last is
    /// that old. One whose every start fails may write it fresh at each,
    /// and is excused at each read: its host resumes it in a new process
    /// rather than its unit failing. A presence saying anything else, or
    /// stamped more than `AHEAD` ahead, reads as it did.
    fn coming_or_going(&self, now: i64) -> bool {
        self.state == "ended"
            && self
                .presence
                .is_some_and(|p| matches!(p, "busy" | "listening" | "waiting"))
            && self
                .said
                .is_some_and(|said| (-AHEAD..CHANGING).contains(&(now - said)))
    }
}

fn read(session: &Value) -> Option<Cell<'_>> {
    let state = session["state"].as_str()?;
    let presence = &session["presence"];
    let listed = |of: &'static str| {
        presence[of]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    let address = session["address"].as_str()?;
    let quest = session["quest"].as_str();
    let also: Vec<&str> = listed("addresses").collect();
    // Its own orchestration is one named by an address it keeps or by
    // its quest, whose cell it is though it goes by another address.
    let own: Vec<&str> = also
        .iter()
        .copied()
        .chain([address])
        .chain(quest.map(short_id))
        .collect();
    Some(Cell {
        address,
        heard: listed("groups").collect(),
        heads: presence["orchestrates"].as_str(),
        id: session["id"].as_str(),
        quest,
        state,
        presence: presence["state"].as_str(),
        said: (!session["host"].is_null() && presence["ended"].is_null())
            .then(|| seconds(&presence["at"]))
            .flatten(),
        at: seconds(&session["at"]),
        next: session["doing"]["next"]
            .as_str()
            .filter(|next| !next.trim().is_empty()),
        wanting: !presence["wanting"].is_null(),
        waits: crate::mesh::named_wait(&presence["strip"]),
        orchestrator: session["orchestrated_by"]
            .as_str()
            .filter(|o| !o.is_empty())
            .or_else(|| led_by(listed("groups"), &own)),
        also,
        quest_status: presence["questInfo"]["status"].as_str(),
        machine: session["machine"].as_str().filter(|m| !m.is_empty()),
        dropped: false,
    })
}

/// Whether nothing keeps `session` to start again, though its presence
/// may still say it parked: the node calls it ended and holds it under no
/// hold, the pi host it last named, on this machine, has a roster read
/// that holds it no more, and no other roster read here holds it. A
/// host's roster is what it starts again, and a session leaves it only
/// by a close, a release or a move to another host, which adopts its
/// log while its presence may still name the host it left. At 17:10 on 9
/// December 3MYKT4 was named parked on a concluded quest for the second
/// hour, its presence of 2 December saying parked under a host whose
/// roster held 19 others and not it: no question would wake it, and
/// nothing was left to end. A session on another machine, one whose
/// host's roster is torn or kept nowhere, one the node gives no id and
/// one naming no host are left as their presences say, since nothing
/// read here rules out that they start again. Another host's roster
/// torn mid-rewrite keeps nothing here: it is whole again within the
/// hour, and taking it as a keeper would name 3MYKT4 parked once more
/// each time any roster was caught mid-write.
fn dropped(session: &Value, here: &Here) -> bool {
    let kept = |host: &str| {
        let ids: Vec<&str> = ["id", "conversation"]
            .iter()
            .filter_map(|name| session[*name].as_str())
            .collect();
        ids.is_empty()
            || ids
                .iter()
                .any(|id| here.rosters.holds(host, id) || !here.rosters.holders(id).is_empty())
    };
    session["state"] == "ended"
        && session["held"].is_null()
        && session["machine"] == here.name
        && session["host"].as_str().is_some_and(|host| !kept(host))
}

/// The cells the node names, each once: it has listed a session twice,
/// and a live listing then outranks an ended one.
fn once<'a>(cells: impl Iterator<Item = Cell<'a>>) -> Vec<Cell<'a>> {
    let mut kept: Vec<Cell> = Vec::new();
    for cell in cells {
        match kept.iter_mut().find(|c| c.address == cell.address) {
            Some(seen) if seen.state == "ended" && cell.state != "ended" => *seen = cell,
            Some(_) => {}
            None => kept.push(cell),
        }
    }
    kept
}

/// A measure of the cells with no target where what it reads couldn't be
/// read, named by `unread`, since a quiet 0 would read as met.
fn judged(
    key: &str,
    says: &str,
    behind: Vec<String>,
    unread: Option<&str>,
    fallback: &str,
) -> Measure {
    let read = unread.is_none();
    Measure {
        key: key.to_owned(),
        class: Class::Cells,
        says: match unread {
            None => says.to_owned(),
            Some(why) => format!("{says} ({why})"),
        },
        now: count(behind.len()),
        target: read.then_some(0.0),
        owner: fallback.to_owned(),
        behind,
    }
}

/// The five measures of the cells, and the count of every session by how
/// it stands (see `classes`), from each realm's `mycelium sessions`
/// answer, by the realm's name, and the quests' READMEs, at `now`; the
/// quests are none where their store couldn't be read. A cell no
/// orchestrator or parent owns goes to `fallback`, and each line to whom
/// `Owners` says. A node names the sessions of every machine it hears
/// from, so a cell on a machine other than `here` says which: on 19
/// November A210QS was counted idle from another machine through the
/// personal realm's node, and its owner looked for it in vain among this
/// machine's cells. A step's date is read in `zone`. A router is known by
/// its README in this machine's store, which holds those of quests whose
/// cells run elsewhere too.
///
/// `cell_less` holds the quests meant to move that no cell ran at the
/// last read, by id, and is left holding those none runs at this one,
/// for the one read a move spares a quest (see `unrun`); one whose cells
/// all parked is in neither, as a question wakes it. `with_cells` holds
/// each cell that ran or was parked on one of them at the last read, as
/// the quest's id, a space and the cell's address, and is left holding
/// those of this one, for the one read a quest whose cell is listed
/// nowhere since is spared (see `unrun`). Each is left as
/// it was where a realm or the READMEs couldn't be read, which says
/// nothing of them.
#[must_use]
pub fn cells_since(
    answers: &[(String, String)],
    quests: Option<&[Quest]>,
    here: &Here,
    zone: &TimeZone,
    now: i64,
    fallback: &str,
    (cell_less, with_cells): (&mut Vec<String>, &mut Vec<String>),
) -> Vec<Measure> {
    // A realm counts as read only where its node named its sessions; an
    // error from it says nothing of them.
    let parsed: Vec<(&str, Value)> = answers
        .iter()
        .filter_map(|(realm, text)| Some((realm.as_str(), serde_json::from_str(text).ok()?)))
        .filter(|(_, answer): &(&str, Value)| answer["Ok"]["Sessions"].is_array())
        .collect();
    let realms: BTreeSet<&str> = parsed.iter().map(|(realm, _)| *realm).collect();
    let all: Vec<Cell> = once(
        parsed
            .iter()
            .flat_map(|(_, answer)| answer["Ok"]["Sessions"].as_array().into_iter().flatten())
            .filter_map(|session| {
                let dropped = dropped(session, here);
                read(session).map(|cell| Cell { dropped, ..cell })
            }),
    );
    let readme: BTreeMap<&str, &Quest> = quests
        .unwrap_or_default()
        .iter()
        .map(|q| (q.id.as_str(), q))
        .collect();
    let owners = Owners {
        all: &all,
        readme: &readme,
        quests: quests.unwrap_or_default(),
        fallback,
        now,
    };
    let idle = idle(
        &all,
        (&readme, quests.unwrap_or_default()),
        here.name,
        (now, zone),
        &owners,
    );
    let parked_done = parked_done(&all, &readme, &owners);
    let (mut less, mut with) = (cell_less.clone(), with_cells.clone());
    let [never, ended, past_start] = unrun(
        quests.unwrap_or_default(),
        &all,
        &realms,
        (now, zone),
        (&mut less, &mut with),
        &|q, stuck| owners.of_quest(q, stuck),
    );
    // A realm that didn't answer would read as one whose cells all went,
    // closing their owners' drags; and without the READMEs owners fall
    // back and quests' statuses go stale. Either leaves every measure
    // unjudged.
    let unread = if parsed.is_empty() || parsed.len() < answers.len() {
        Some("a realm's node didn't name its sessions")
    } else if quests.is_none() {
        Some("the hyphae's READMEs couldn't be read")
    } else {
        *cell_less = less;
        *with_cells = with;
        None
    };
    [
        (
            "cells-idle",
            "cells idle 20 minutes or more with a next step no one else holds",
            idle,
        ),
        (
            "cells-parked-done",
            "cells parked on a hypha already autolysed or regressed",
            parked_done,
        ),
        (
            UNTAKEN,
            "apical and vegetative hyphae no cell has taken up, a parent's children as one \
             line, each to start, bench or close",
            never,
        ),
        (
            "quests-cells-ended",
            "apical and vegetative hyphae whose every cell has ended, one not parked",
            ended,
        ),
        (
            "quests-parked-past-start",
            "apical and vegetative hyphae whose cells all parked past a step's start",
            past_start,
        ),
    ]
    .into_iter()
    .map(|(key, says, behind)| judged(key, says, behind, unread, fallback))
    .chain([classes::by_class(
        &all, &readme, here.name, now, unread, fallback,
    )])
    .collect()
}

/// The cells' measures as `cells_since` reads them, no read before it.
#[cfg(test)]
#[must_use]
pub fn cells(
    answers: &[(String, String)],
    quests: Option<&[Quest]>,
    here: &str,
    zone: &TimeZone,
    now: i64,
    fallback: &str,
) -> Vec<Measure> {
    let (mut cell_less, mut with_cells) = (Vec::new(), Vec::new());
    let since = (&mut cell_less, &mut with_cells);
    let here = Here {
        name: here,
        rosters: &Rosters::default(),
    };
    cells_since(answers, quests, &here, zone, now, fallback, since)
}

/// How many names one climb tries, the one it starts from and the quests
/// above it: a tree of quests rarely runs four deep, and a bound keeps
/// two READMEs naming each other as parents finite.
const CLIMBED_AT_MOST: usize = 8;

/// Whom the cells' lines go to, as the node's cells at `now`, the quests'
/// READMEs and the hour's orchestrator, `fallback`, say.
struct Owners<'a> {
    all: &'a [Cell<'a>],
    readme: &'a BTreeMap<&'a str, &'a Quest>,
    quests: &'a [Quest],
    fallback: &'a str,
    now: i64,
}

impl Owners<'_> {
    /// The names a quest's lines may be laid to, first to last: the
    /// orchestration `orchestrator` names, the one a cell of the quest
    /// names, and the quest's parent, which is the address of the
    /// parent's own cell.
    fn named<'b>(
        &'b self,
        quest: Option<&'b str>,
        orchestrator: Option<&'b str>,
    ) -> [Option<&'b str>; 3] {
        let mates = self
            .all
            .iter()
            .filter(|c| c.quest.is_some() && c.quest == quest)
            .find_map(|c| c.orchestrator);
        let parent = quest
            .and_then(|q| self.readme.get(q))
            .and_then(|q| q.parent.as_deref())
            .map(short_id);
        [orchestrator, mates, parent]
    }

    /// Whom a line about the quest `q` goes to: the nearest cell above it
    /// (see `above`), never one on it, since the line is about them all;
    /// else `stuck`, a parked cell of its own that is there to be asked,
    /// where its tree names anyone, as `of_cell` asks a cell of itself,
    /// since a question wakes it and an ended one beside it hears none;
    /// else the first name it has (see `named`), which the mesh passes on
    /// where no session goes by it, since no cell of the quest's is left
    /// to ask in its place, in capitals as an address is written, since
    /// one read from a group comes in the group's letters; else the
    /// hour's orchestrator.
    fn of_quest(&self, q: &Quest, stuck: Option<&Cell>) -> String {
        let named = self.named(Some(q.id.as_str()), None);
        let [_, mates, parent] = named;
        let itself = stuck
            .filter(|c| named.iter().any(Option::is_some) && c.there(self.now))
            .map(|c| c.address);
        let unreached = || {
            mates
                .or(parent)
                .map_or_else(|| self.fallback.to_owned(), str::to_ascii_uppercase)
        };
        self.above(named, &|c| c.on(q))
            .or(itself)
            .map_or_else(unreached, str::to_owned)
    }

    /// Whom a line about the cell `c` goes to: the nearest cell above it
    /// (see `above`); else `c` itself, which can take its own step or end,
    /// where its quest names anyone and it is there to be asked; else the
    /// hour's orchestrator, as before where nothing names anyone. At
    /// 22:10 on 4 December FXLDGN's idle line was laid to 1GB1PI, its
    /// quest's parent, an orchestration's label that no cell goes by, and
    /// so went on to the hour's orchestrator, which holds nothing of that
    /// lane and said to ask the lane itself.
    fn of_cell(&self, c: &Cell) -> String {
        let named = self.named(c.quest, c.orchestrator);
        let itself = named.iter().any(Option::is_some) && c.there(self.now);
        self.above(named, &|x| x.address.eq_ignore_ascii_case(c.address))
            .unwrap_or(if itself { c.address } else { self.fallback })
            .to_owned()
    }

    /// The address of the nearest cell above what a line is about, whose
    /// own cells `about` knows: each of `named` is climbed (see `climb`),
    /// and the first name a line reaches a cell by (see `reaches`) is
    /// taken, the names themselves before the quests one above them, and
    /// so on up, each row in the names' own order. So a cell's own parent,
    /// there, outranks whoever is above an orchestrator that has gone. The
    /// hour's orchestrator is taken at its name, since its cell may run in
    /// a realm whose node wasn't asked: in its turn where a line names it
    /// outright, and where a climb ends at it only once no cell is found
    /// on any other, since it holds nothing of a lane it sits that far
    /// above.
    fn above(&self, named: [Option<&str>; 3], about: &dyn Fn(&Cell) -> bool) -> Option<&str> {
        let climbs: Vec<Vec<&str>> = named
            .into_iter()
            .flatten()
            .map(|from| self.climb(from))
            .collect();
        let mut ends = false;
        for height in 0..CLIMBED_AT_MOST {
            for at in climbs.iter().filter_map(|climb| climb.get(height)) {
                match (at.eq_ignore_ascii_case(self.fallback), height) {
                    (true, 0) => return Some(self.fallback),
                    (true, _) => ends = true,
                    (false, _) => {
                        if let Some(cell) = self.reaches(at, about) {
                            return Some(cell);
                        }
                    }
                }
            }
        }
        ends.then_some(self.fallback)
    }

    /// The names a climb from `named` tries, nearest first: it and the
    /// quests above it, by their READMEs' parents, `CLIMBED_AT_MOST` in
    /// all, none past the hour's orchestrator.
    fn climb<'b>(&'b self, named: &'b str) -> Vec<&'b str> {
        std::iter::successors(Some(named), |&at| {
            if at.eq_ignore_ascii_case(self.fallback) {
                return None;
            }
            self.quests
                .iter()
                .find(|q| short_id(&q.id).eq_ignore_ascii_case(at))
                .and_then(|q| q.parent.as_deref())
                .map(short_id)
        })
        .take(CLIMBED_AT_MOST)
        .collect()
    }

    /// The address a line laid to `name` reaches, none where it reaches
    /// no cell that is there (see `Cell::there`): one ended or lost is
    /// climbed past, since the mesh would pass its lines on by its
    /// presence's word, not by the tree, and so to the hour's
    /// orchestrator. A cell in a realm whose node wasn't asked isn't
    /// seen. A cell whose own address it is comes first, or the cell
    /// beside it on its quest that ran last (see `ran_last`). One that only
    /// lists it counts where every cell there that lists it sits on one
    /// quest, the one the line is about among them, and that quest is the
    /// named cell's or a sidequest right beneath it (see `heir`), where
    /// the node knows one: a cell that lists another's address from
    /// another quest takes none of its lines, after the rule agents'
    /// cells.rs holds a look to, save that a cell ended or lost lists
    /// nothing here, since no line reaches it. Never a cell `about`
    /// knows, which isn't above itself though it keeps the name.
    fn reaches(&self, name: &str, about: &dyn Fn(&Cell) -> bool) -> Option<&str> {
        let own = |c: &&Cell| c.address.eq_ignore_ascii_case(name);
        let there = |c: &&Cell| c.there(self.now);
        let above = |c: &&Cell| !about(c);
        if let Some(cell) = self.all.iter().filter(there).filter(above).find(own) {
            return Some(self.ran_last(cell, about));
        }
        let keeping = || self.all.iter().filter(there).filter(|c| c.lists(name));
        let first = keeping().find(above)?;
        let shared = first.quest.is_some()
            && self
                .all
                .iter()
                .find(own)
                .is_none_or(|c| self.heir(first.quest, c.quest))
            && keeping().all(|c| c.quest == first.quest);
        shared.then_some(first.address)
    }

    /// The address a line laid to `seat`'s name goes to: `seat`'s, or
    /// that of the cell beside it on the quest of that name that ran
    /// last. Such a cell names that quest, is there, isn't one `about`
    /// knows, and hears no orchestration of `seat`'s, as a helper of its
    /// does, which answers to it and not for it; where a cell says it
    /// heads `seat`'s, each beside it on that quest is its helper,
    /// heard or not, as a harness that lists no orchestration leaves a
    /// helper hearing none. One that runs outranks
    /// one parked, since an ask moves a parked cell's time as it wakes
    /// it; then the later turn wins, and `seat` where they are level. At
    /// 01:11 on 8 December J3PQ4N, parked, was asked of its quest's one
    /// child with no cell while 81FBF942, a fork of it, worked that
    /// quest: the ask woke a parked process only to say who held the work.
    fn ran_last<'b>(&'b self, seat: &'b Cell<'b>, about: &dyn Fn(&Cell) -> bool) -> &'b str {
        let headed = self.all.iter().any(|c| {
            c.heads
                .is_some_and(|own| own.eq_ignore_ascii_case(seat.address))
        });
        let beside = |c: &&Cell| {
            c.quest
                .is_some_and(|q| short_id(q).eq_ignore_ascii_case(seat.address))
                && c.there(self.now)
                && !about(c)
                && !c.hears(seat.address)
                && !headed
        };
        let rank = |c: &Cell| (c.runs(self.now), c.at);
        self.all
            .iter()
            .filter(beside)
            .fold(seat, |last, c| if rank(c) > rank(last) { c } else { last })
            .address
    }

    /// Whether a cell on the quest `heir` may answer to the name of a
    /// cell on the quest `seat`: on that quest, or on a sidequest right
    /// beneath it, where a room successor starts while the seat's cell is
    /// still listed (see `carried`). The parent is read in any case, as
    /// a climb reads it.
    fn heir(&self, heir: Option<&str>, seat: Option<&str>) -> bool {
        let beneath = |above: &str| {
            heir.and_then(|h| self.readme.get(h)).is_some_and(|h| {
                h.sidequest
                    && h.parent
                        .as_deref()
                        .is_some_and(|p| short_id(p).eq_ignore_ascii_case(short_id(above)))
            })
        };
        heir == seat || seat.is_some_and(beneath)
    }
}

/// The cells idle `IDLE_AT_MOST` or more with a step no one else holds,
/// at `now` in its zone, each with whom its line goes to (see
/// `Owners::of_cell`) and, off `here`, its machine.
/// A step that names Joel waits on him, which no orchestrator can move; a
/// cell whose strip names a wait that still holds waits on that; a
/// quest that routes is idle by design, and one that rests was parked there
/// by its cell save while its dated step is due; and a step dated ahead counts
/// its idle time from its start, as idle.rs wakes it. A quest that another
/// machine's working cell carries on a sidequest beneath it (see `carried`
/// and `succeeds`) is that cell's to move: at 00:47 on 4 December GRR1VG's
/// old seat was counted idle and woken after it had handed its work to a
/// room successor beneath it.
fn idle(
    all: &[Cell],
    (readme, quests): (&BTreeMap<&str, &Quest>, &[Quest]),
    here: &str,
    (now, zone): (i64, &TimeZone),
    owners: &Owners,
) -> Vec<String> {
    all.iter()
        .filter(|c| c.state == "idle" && !c.parked() && !c.wanting)
        .filter(|c| !wait_holds(c.waits, now))
        .filter_map(|c| {
            let next = c.next.filter(|next| !next.contains("Joel"))?;
            let at = c.at?;
            let starts = dated::starts(next, now, zone);
            let quest = c.quest.and_then(|q| readme.get(q));
            let rests = |q: &Quest| resting(&q.priority, &q.status) && !step_due(starts, now);
            let seat_on = c.machine.unwrap_or(here);
            let handed = |q: &Quest| {
                carried(
                    q,
                    quests,
                    &|s| succeeds(seat_on, s, all, now),
                    CARRIED_DEPTH,
                )
            };
            if quest.is_some_and(|q| q.routes || rests(q) || handed(q)) {
                return None;
            }
            let since = starts.map_or(at, |s| s.max(at));
            if now - since < IDLE_AT_MOST {
                return None;
            }
            let minutes = (now - since) / 60;
            let on = c
                .machine
                .filter(|m| *m != here)
                .map_or_else(String::new, |m| format!(" on {m}"));
            Some(format!(
                "{}{on} idle {minutes} min: {} · {}",
                c.address,
                short(next),
                owners.of_cell(c)
            ))
        })
        .collect()
}

/// The cells parked on a quest already concluded or retired, each with
/// whom its line goes to (see `Owners::of_cell`).
fn parked_done(all: &[Cell], readme: &BTreeMap<&str, &Quest>, owners: &Owners) -> Vec<String> {
    all.iter()
        .filter(|c| c.parked())
        .filter_map(|c| {
            // The README is written as the quest ends; the cell's word of
            // its quest dates from when it parked.
            let status = c
                .quest
                .and_then(|q| readme.get(q))
                .map(|q| q.status.as_str())
                .or(c.quest_status)?;
            matches!(status, "concluded" | "retired").then(|| {
                format!(
                    "{} parked, its hypha {} · {}",
                    c.address,
                    said::status(status),
                    owners.of_cell(c)
                )
            })
        })
        .collect()
}

/// The quests meant to be moving, in a realm whose node answered, that no
/// live cell runs: those no cell ever took up, those whose every cell
/// ended, and those whose cells all parked with a step that started by
/// `now`, read in its zone, each with whom `owner` says of the quest and,
/// for one with a parked cell, of that cell (see `sleeper`), one whose
/// step started before one with none. A parked cell wakes to a
/// question, so it is no miss until a start it named has passed: at 11:10
/// on 19 November nine parked quests were said ended beside eight that
/// were. A parked step's weekday and day are read near when its cell last
/// stood, as it wrote them then, so a start stays one however long ago it
/// passed. A parked cell with no dated step is named on no line, since
/// its orchestrator ruled only one past its start a miss.
///
/// A quest is taken up, too, where a running cell keeps its name (see
/// `kept`), and none is said while it is in a move (see `in_a_move`),
/// save one whose cells all parked, and only at the first read no cell
/// runs it: `cell_less` holds the quests none ran at the last read and
/// is left holding those none runs at this one. One whose cells all
/// parked is left out of it, since a hosted seat parks between turns and
/// its move, once its cell ends, is still to be spared. A README is written by
/// whatever attaches, detaches or notes something, so without that a
/// quest written before each read was never said, and one said already
/// lost its line for an hour to a write, its ask closing as back in and
/// the line that came back held unasked for a day.
///
/// A quest is spared one read more where a cell that ran or was parked
/// on it at the last read is listed nowhere at this one: `with_cells`
/// holds each such cell beside its quest and is left holding this
/// read's. A cell that ends stays listed, as ended, for days, so one
/// listed nowhere an hour after it sat there is on a machine starting
/// again, whose cells the node drops until each is back. At 01:10 on 8
/// December 3ZKUY6's room was forty minutes into a start, its quest
/// read as one with no cell, and a parked cell was woken to be asked
/// of it. An older cell of the quest's still listed as ended says
/// nothing of the one that left, so it doesn't end the spare; a cell
/// the node lists as ended at this read did end, and its quest is
/// said. Such a quest is kept among `cell_less`, so the read after
/// says it if no cell of its own is back; one said at the last read is
/// said on, its ask standing, and one whose cells left are all parked
/// is said as it was, since its line wakes one of those.
///
/// The quests under one parent that no cell took up are one line, to
/// whom the first of them is laid, which is the parent's cell where it
/// is there: at 04:10 on 5 December 90
/// quests read as taken up by no cell against a target of none, about
/// 55 of them children of seven parents whose own cells ran, and the
/// orchestrator ruled each parent asked once of all of its own. A
/// parent is one however its children spell it, and is said in capitals,
/// as ids are minted, so the name its ask is held by never changes with
/// which child is read first.
fn unrun(
    quests: &[Quest],
    all: &[Cell],
    realms: &BTreeSet<&str>,
    (now, zone): (i64, &TimeZone),
    (cell_less, with_cells): (&mut Vec<String>, &mut Vec<String>),
    owner: &dyn Fn(&Quest, Option<&Cell>) -> String,
) -> [Vec<String>; 3] {
    // A step waiting on Joel is no cell's to start, parked or not.
    let started = |c: &Cell| {
        c.next.is_some_and(|next| {
            !next.contains("Joel")
                && dated::starts(next, c.at.unwrap_or(now), zone).is_some_and(|s| s <= now)
        })
    };
    let of = |q: &Quest| -> Vec<&Cell> { all.iter().filter(|c| c.on(q)).collect() };
    let runs = |q: &Quest| running(q, all, now);
    let (mut never, mut ended, mut parked) = (Vec::new(), Vec::new(), Vec::new());
    let mut children: BTreeMap<String, Vec<&Quest>> = BTreeMap::new();
    let before = std::mem::take(cell_less);
    let had_cells = std::mem::take(with_cells);
    for q in quests.iter().filter(|q| {
        q.status == "active"
            && MOVING.contains(&q.priority.as_str())
            && realms.contains(q.realm.as_str())
    }) {
        let of_quest = of(q);
        let asleep = !of_quest.is_empty() && of_quest.iter().all(|c| c.parked());
        let begun: Vec<&Cell> = of_quest.iter().copied().filter(|c| started(c)).collect();
        with_cells.extend(
            of_quest
                .iter()
                .filter(|c| c.runs(now) || c.parked())
                .map(|c| format!("{} {}", q.id, c.address)),
        );
        if of_quest.iter().any(|c| c.runs(now))
            || carried(q, quests, &runs, CARRIED_DEPTH)
            || kept(q, all, now)
        {
            continue;
        }
        if !asleep {
            cell_less.push(q.id.clone());
        }
        if in_a_move(q, now) && !asleep && !before.contains(&q.id) {
            continue;
        }
        // A cell of its own sat there an hour ago and is listed nowhere,
        // not ended.
        if left(&had_cells, &q.id, &of_quest) && !asleep && !before.contains(&q.id) {
            continue;
        }
        let named = short_id(&q.id);
        if let (true, Some(parent)) = (of_quest.is_empty(), q.parent.as_deref()) {
            let parent = short_id(parent).to_ascii_uppercase();
            children.entry(parent).or_default().push(q);
        } else if of_quest.is_empty() {
            // The node forgets sessions long ended, so this says only that
            // it knows of none, not that none ever ran.
            never.push(format!(
                "{named} {}, no cell the node knows · {}",
                said::priority(&q.priority),
                owner(q, None)
            ));
        } else if asleep {
            let stuck = sleeper(&begun, now);
            if let Some((stuck, next)) = stuck.and_then(|c| c.next.map(|next| (c, next))) {
                parked.push(format!(
                    "{named} {}, parked past its start: {} · {}",
                    said::priority(&q.priority),
                    short(next),
                    owner(q, Some(stuck))
                ));
            }
        } else {
            // A parked cell beside one ended is asked before a label,
            // one whose step started first, unless the node lost its
            // machine and another parked cell is there to be asked.
            let stuck = sleeper(&begun, now)
                .filter(|c| c.there(now))
                .or_else(|| sleeper(&of_quest, now));
            ended.push(format!(
                "{named} {}, every cell ended · {}",
                said::priority(&q.priority),
                owner(q, stuck)
            ));
        }
    }
    never.extend(children.iter().map(|(parent, under)| {
        let to = under.first().map(|&q| owner(q, None)).unwrap_or_default();
        childless(parent, under, &to)
    }));
    [never, ended, parked]
}

/// Whether a cell that ran or was parked on `quest` at the last read,
/// one of `had`, each a quest's id, a space and a cell's address, is none
/// of `listed`, the quest's cells the node lists now, by its address or
/// one a successor keeps.
fn left(had: &[String], quest: &str, listed: &[&Cell]) -> bool {
    had.iter()
        .filter_map(|sat| sat.split_once(' '))
        .filter(|(on, _)| *on == quest)
        .any(|(_, address)| {
            !listed
                .iter()
                .any(|c| c.address == address || c.lists(address))
        })
}

/// The parked cell of `cells` a quest's line falls to: the first that is
/// there to be asked at `now`, else the first, so a cell on a machine
/// the node lost isn't picked over one a question wakes.
fn sleeper<'a, 'c>(cells: &[&'a Cell<'c>], now: i64) -> Option<&'a Cell<'c>> {
    let parked = || cells.iter().copied().filter(|c| c.parked());
    parked().find(|c| c.there(now)).or_else(|| parked().next())
}

/// Whether a cell that runs at `now`, on a machine the node reaches,
/// goes by `q`'s short id, its own address or one its presence keeps,
/// whatever quest it names: a seat that moved on keeps its old quest's
/// name beside its own, and answers to it. At 04:10 on 5 December
/// IHHRPH's and WM4KSZ's quests read as taken up by no cell while 8VBQXO
/// and IKQ63G, each at work, kept those names. A keeper on a machine
/// the node lost answers to nothing, so its quest is said. A quest
/// whose own cell ended beside a running keeper on another quest is
/// taken up all the same, as its orchestrator ruled on 5 December: the
/// keeper is asked by that name, and whether it still holds the work
/// is its to say.
fn kept(q: &Quest, all: &[Cell], now: i64) -> bool {
    let name = short_id(&q.id);
    let goes_by = |c: &Cell| c.address.eq_ignore_ascii_case(name) || c.lists(name);
    all.iter()
        .any(|c| c.runs(now) && c.there(now) && goes_by(c))
}

/// How long after a quest's README is written the quest counts as in a
/// move: half an hour, as its orchestrator ruled for a seat between
/// rooms on 5 December.
const MOVE_GRACE: i64 = 30 * 60;

/// Whether `q`'s README was written within `MOVE_GRACE` before `now`, or
/// at most `AHEAD` after it: a quest made, attached to or handed on
/// moments ago, whose cell the node may not list yet. Its README's
/// writing is all the hour can read of a successor being named. One
/// whose README says no time is in none.
fn in_a_move(q: &Quest, now: i64) -> bool {
    q.written
        .is_some_and(|at| (-AHEAD..MOVE_GRACE).contains(&(now - at)))
}

/// The key of the quests meant to move that no cell took up.
pub(in crate::hour) const UNTAKEN: &str = "quests-without-cells";

/// What opens the names on a line of a parent's children no cell took
/// up, after their count and the parent.
const CHILDLESS: &str = " growing with no cell: ";

/// The one line of the quests `of` under `parent` that no cell took up,
/// laid to `to`. A child leaves it once a cell takes it up, it is
/// benched or put off, or it ends, so the line goes when its parent has
/// dealt with each, and the measure counts parents, not children. One
/// that is driving says so after its name, as its own line did, so its
/// parent sees which of them to start first.
fn childless(parent: &str, of: &[&Quest], to: &str) -> String {
    let names: Vec<String> = of
        .iter()
        .map(|q| {
            let named = short_id(&q.id);
            if q.priority == "driving" {
                format!("{named} {}", said::priority(&q.priority))
            } else {
                named.to_owned()
            }
        })
        .collect();
    let noun = if names.len() == 1 {
        "child"
    } else {
        "children"
    };
    format!(
        "{} {noun} of {parent}{CHILDLESS}{} · {to}",
        names.len(),
        names.join(", ")
    )
}

/// The parent a line of children no cell took up names, and each child
/// by its short id (see `childless`); none for any other line.
pub(in crate::hour) fn childless_of(line: &str) -> Option<(&str, Vec<&str>)> {
    let (said, names) = line.split_once(CHILDLESS)?;
    let children = names
        .split(", ")
        .filter_map(|name| name.split(' ').next())
        .collect();
    Some((said.rsplit(' ').next()?, children))
}

/// Whether a cell on `q` runs at `now` (see `Cell::on` and `Cell::runs`).
fn running(q: &Quest, all: &[Cell], now: i64) -> bool {
    all.iter().any(|c| c.on(q) && c.runs(now))
}

/// Whether a cell of `all` on `sidequest` takes up the work of a seat on
/// machine `seat_on` at `now`: it runs, works or names a step of its own,
/// and runs on a machine the node names other than `seat_on`, as a seat's
/// successor in a room does. A helper's tangent on the seat's own
/// machine, or a successor idle with no step, holds nothing, so the
/// seat's step is still counted; the seat's own attachment never carries,
/// since the seat runs on its own machine. A seat the node names no
/// machine for is on this one, as `idle` says it. Nor does one the node
/// calls unreachable carry, as it says of a session on a machine it lost,
/// whose last word would otherwise spare the seat for as long as the node
/// lists it; agents' session.rs reads a lost machine by the same word.
/// The wake has its own rule of the same terms over presences
/// (`put::carrier`), which bounds a word's age itself, since a presence
/// mirrored from a machine gone quiet is never marked unreachable.
fn succeeds(seat_on: &str, sidequest: &Quest, all: &[Cell], now: i64) -> bool {
    all.iter().any(|c| {
        c.on(sidequest)
            && c.runs(now)
            && c.state != "unreachable"
            && (c.state == "busy" || c.next.is_some())
            && c.machine.is_some_and(|m| m != seat_on)
    })
}

/// How many sidequests deep a live cell still carries a quest: a chain of
/// successors rarely passes two, and a bound keeps a parent cycle finite.
const CARRIED_DEPTH: usize = 8;

/// Whether a cell `runs` a sidequest beneath `quest`, through active,
/// moving sidequests of its own realm alone. A room successor starts on a
/// sidequest under the quest it carries on, while the old seat lives, and
/// the node names the sidequest as its quest: at 16:11 on 3 December
/// KP0L6A's, V6XBU7's and D9TU7M's quests read as every cell ended, each
/// with a live successor one level down. A parked successor carries
/// nothing, as a parked cell beside an ended one doesn't on a quest of
/// its own, since a park with no dated step is named on no line and would
/// hide both. A subquest is work of its own, so its cell carries only
/// itself; a concluded or benched sidequest's lingering cell carries
/// nothing, as an idle cell outlives its quest's work. A parent is
/// matched by its short id, as a short-minted sidequest may name it.
fn carried(quest: &Quest, quests: &[Quest], runs: &dyn Fn(&Quest) -> bool, depth: usize) -> bool {
    let beneath = |s: &&Quest| {
        s.sidequest
            && s.status == "active"
            && MOVING.contains(&s.priority.as_str())
            && s.realm == quest.realm
            && s.parent
                .as_deref()
                .is_some_and(|p| short_id(p) == short_id(&quest.id))
    };
    depth > 0
        && quests
            .iter()
            .filter(beneath)
            .any(|s| runs(s) || carried(s, quests, runs, depth - 1))
}

/// Whether `quest`, of `quests` as their READMEs say them, is carried (see
/// `carried`) by a sidequest beneath it to which a session other than
/// `session` is attached that `takes_up` there (a live one on another
/// machine, as idle.rs reads it): the work idle.rs leaves to a room
/// successor, whose relayed presence names no quest.
#[must_use]
pub fn handed_on(
    quest: &Quest,
    quests: &[Quest],
    session: &str,
    takes_up: &dyn Fn(&str, &Quest) -> bool,
) -> bool {
    carried(
        quest,
        quests,
        &|s| s.attached.iter().any(|a| a != session && takes_up(a, s)),
        CARRIED_DEPTH,
    )
}

/// How long after a pi host starts the node may still be missing its
/// cells: it lists each again only as the cell resumes. At 08:10 on 20
/// November the hour read a minute after the background host restarted
/// and counted 51 quests no cell had taken up, against 8 the hour before,
/// while by 08:25 the node had 133 of its 143 cells carrying their quest,
/// the 10 left near the 8 of the hour before.
const RESUMING: i64 = 15 * 60;

/// How long a cell the node calls ended may say it runs before it counts
/// as gone: its host takes about a minute to start it again (722ILC's took
/// 75 seconds at 14:08 on 1 December), and the hour reads once an hour.
const CHANGING: i64 = 15 * 60;

/// How far ahead of the hour's clock a presence may be stamped and still
/// be read as written now, for a machine's clock a little ahead.
const AHEAD: i64 = 60;

/// The measures `cells` reads from the node's list of cells, each of which
/// a cell it hasn't listed again misreads: a quest it ran counts as unrun,
/// and an idle one goes uncounted, so its owner's drag reads as back in.
const LISTED: [&str; 5] = [
    "cells-idle",
    "cells-parked-done",
    UNTAKEN,
    "quests-cells-ended",
    "quests-parked-past-start",
];

/// What an hour read after a host started says of its cells.
const COMING_BACK: &str = "its cells still coming back";

/// What an hour read while a host starts or stops says: a host stopping
/// for good passes through the same state as one restarting, so this says
/// nothing of which.
const STARTS_OR_STOPS: &str = " (read as a pi host starts or stops, its cells not all listed)";

/// Whether a pi host in `started`, when each on this machine last resumed,
/// did so within `RESUMING` of `now`, either side: its sessions' pids are
/// dead until their presences are written again, so none can be judged
/// gone by them.
#[must_use]
pub fn resuming(started: Option<&[i64]>, now: i64) -> bool {
    started
        .unwrap_or_default()
        .iter()
        .any(|&at| (now - at).abs() < RESUMING)
}

/// The measures of the node's list of cells, left unjudged and saying so
/// where a pi host in `started`, when each on this machine last resumed,
/// did so within `RESUMING` of `now`, either side, as one starting while
/// the hour reads. Unjudged, the card names none of their lines and no
/// owner is filed or let off, since most are the resume's, and nothing
/// keeps an unjudged measure's lines, so they're dropped for the hour.
/// Any host's resume does it, since the node can't
/// say which quests a host's cells ran before it lost them, so it costs
/// every quest one hour's judgment. Other machines' hosts aren't read:
/// the restarts that misled were this machine's. Hosts that couldn't be
/// listed leave the hour as it was, and a measure already unread keeps its
/// one reason. The count of sessions by class is read from the same list
/// and still shows its lines, so it says the reason wherever the measures
/// beside it take it: a count fallen to the few cells listed again would
/// else read as the sessions gone.
pub fn mid_resume(measures: &mut [Measure], started: Option<&[i64]>, now: i64) {
    let Some(newest) = started
        .unwrap_or_default()
        .iter()
        .copied()
        // Within `RESUMING` either side: a host may start while the hour
        // reads, but a start far ahead is a clock stepped back.
        .filter(|&at| (now - at).abs() < RESUMING)
        .max()
    else {
        return;
    };
    // A host starting or stopping resumes now, and one may start after
    // `now`.
    let why = match now - newest {
        ..=0 => STARTS_OR_STOPS.to_owned(),
        1..60 => format!(" (read under a minute after a pi host started, {COMING_BACK})"),
        seconds => format!(
            " (read {} min after a pi host started, {COMING_BACK})",
            seconds / 60
        ),
    };
    let mut said = false;
    for m in measures
        .iter_mut()
        .filter(|m| LISTED.contains(&m.key.as_str()) && m.target.is_some())
    {
        m.target = None;
        m.says.push_str(&why);
        said = true;
    }
    // Never judged, it has no target to say it is already unread; it is
    // unread only where every measure beside it is, for the one reason.
    for m in measures.iter_mut().filter(|m| said && m.key == BY_CLASS) {
        m.says.push_str(&why);
    }
}

/// The cells `mycelium-map-check --json` says the map draws wrongly, from
/// its exit and what it printed; unjudged where it couldn't read the node
/// or didn't run. Each cell's line names the check's own reason, so the
/// headline lists none: the check adds reasons, as "unnamed" and
/// "ungrouped" came with core #7537, and a list here goes stale.
#[must_use]
pub fn mapped(exit: Option<i32>, out: &str, fallback: &str) -> Measure {
    let says = "cells the map draws wrongly, each with the map check's reason";
    // Exit 2 is the check failing to read the node, which says nothing of
    // the map: H2VYOB's contract of 16 November.
    let read: Option<Value> = matches!(exit, Some(0 | 1))
        .then(|| serde_json::from_str(out).ok())
        .flatten()
        .filter(|read: &Value| read["count"].is_u64() && read["failures"].is_array());
    let Some(read) = read else {
        return Measure {
            key: "map-cells".to_owned(),
            class: Class::Cells,
            says: format!(
                "{says} ({})",
                if exit.is_none() {
                    "the map's check isn't installed"
                } else {
                    "the map's check didn't read the node"
                }
            ),
            now: 0.0,
            target: None,
            owner: fallback.to_owned(),
            behind: Vec::new(),
        };
    };
    let behind: Vec<String> = read["failures"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|failure| {
            let cell = failure["cell"].as_str()?;
            let why = failure["why"].as_str().unwrap_or("drawn wrongly");
            let within = failure["orchestration"]
                .as_str()
                .map(|o| format!(", in {o}'s orchestration"))
                .unwrap_or_default();
            let owner = failure["owner"].as_str().unwrap_or(fallback);
            Some(format!("{cell} {why}{within} · {owner}"))
        })
        .collect();
    Measure {
        key: "map-cells".to_owned(),
        class: Class::Cells,
        says: says.to_owned(),
        now: count(behind.len()),
        target: Some(0.0),
        owner: fallback.to_owned(),
        behind,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use serde_json::json;

    use super::*;

    pub(in crate::hour::measures) const NOW: i64 = 1_800_000_000;

    /// The machine the hour runs on.
    const HERE: &str = "here";

    /// The machine the hour runs on, none of its hosts' rosters read.
    fn here() -> Here<'static> {
        static UNREAD: Rosters = Rosters(BTreeMap::new());
        Here {
            name: HERE,
            rosters: &UNREAD,
        }
    }

    /// The zone the hour reads dates in: Toronto's, in winter.
    fn zone() -> TimeZone {
        TimeZone::fixed(jiff::tz::offset(-5))
    }

    pub(in crate::hour::measures) fn at(minutes_ago: i64) -> String {
        jiff::Timestamp::from_second(NOW - minutes_ago * 60)
            .expect("a time")
            .to_string()
    }

    fn answer(sessions: &[Value]) -> (String, String) {
        (
            "work".to_owned(),
            json!({"Ok": {"Sessions": sessions}}).to_string(),
        )
    }

    /// The cells' measures at a read after one that left `cell_less`
    /// and found no quest with a cell of its own.
    fn cells_after(
        answers: &[(String, String)],
        quests: &[Quest],
        cell_less: &mut Vec<String>,
    ) -> Vec<Measure> {
        let mut with_cells = Vec::new();
        let since = (cell_less, &mut with_cells);
        cells_since(answers, Some(quests), &here(), &zone(), NOW, "F", since)
    }

    pub(in crate::hour::measures) fn quest_of(
        short: &str,
        status: &str,
        priority: &str,
        parent: Option<&str>,
    ) -> Quest {
        Quest {
            id: format!("QEST-20261116-{short}"),
            realm: "work".to_owned(),
            status: status.to_owned(),
            priority: priority.to_owned(),
            parent: parent.map(|p| format!("QEST-20261007-{p}")),
            sidequest: false,
            routes: false,
            attached: Vec::new(),
            written: None,
        }
    }

    /// An active quest beneath `parent`, a sidequest or else a subquest.
    fn under(short: &str, parent: &str, sidequest: bool) -> Quest {
        let mut q = quest_of(short, "active", "active", None);
        q.parent = Some(format!("QEST-20261116-{parent}"));
        q.sidequest = sidequest;
        q
    }

    fn cell(address: &str, state: &str, quest: &str) -> Value {
        json!({
            "address": address,
            "quest": format!("QEST-20261116-{quest}"),
            "state": state,
            "at": at(0),
            "doing": null,
            "orchestrated_by": null,
            "presence": {"state": "busy", "wanting": null,
                         "questInfo": {"status": "active"}},
        })
    }

    /// A cell going by ORCH, at work: listed beside cells that name that
    /// orchestration, so a line about one of them has a cell above it to
    /// go to (see `Owners::of_cell`).
    fn orch() -> Value {
        cell("ORCH", "busy", "ORCH")
    }

    fn measure<'a>(all: &'a [Measure], key: &str) -> &'a Measure {
        all.iter()
            .find(|m| m.key == key)
            .unwrap_or_else(|| panic!("no {key} among {all:?}"))
    }

    #[test]
    fn a_readme_says_its_quest_by_its_top_level_fields() {
        let readme = "---\nid: QEST-1\nrealm: work\nkind: subquest\nparent: QEST-0\n\
                      status: active\npriority: driving\nhears: addressed\nsessions:\n  \
                      - id: s\n    status: detached\n---\n# A Quest\n";
        assert_eq!(
            quest(readme),
            Some(Quest {
                id: "QEST-1".to_owned(),
                realm: "work".to_owned(),
                status: "active".to_owned(),
                priority: "driving".to_owned(),
                parent: Some("QEST-0".to_owned()),
                sidequest: false,
                routes: true,
                attached: Vec::new(),
                written: None,
            }),
            "a session's status was read as the hypha's, or a field was lost"
        );
        assert_eq!(
            quest("no frontmatter"),
            None,
            "a README with no id said a hypha"
        );
        for q in ["", "\"", "'"] {
            let side = quest(&format!(
                "---\nid: {q}QEST-2{q}\nkind: {q}sidequest{q}\nparent: {q}QEST-1{q}\n\
                 status: {q}active{q}\npriority: {q}driving{q}\nrealm: {q}work{q}\n---\n"
            ))
            .expect("a hypha");
            assert_eq!(
                (
                    side.id.as_str(),
                    side.sidequest,
                    side.parent.as_deref(),
                    side.status.as_str(),
                    side.priority.as_str(),
                    side.realm.as_str(),
                ),
                ("QEST-2", true, Some("QEST-1"), "active", "driving", "work"),
                "a sidequest's fields weren't read bare when quoted with {q:?}"
            );
        }
    }

    /// The cells of the quests and sidequests in
    /// `a_live_cell_on_a_sidequest_beneath_carries_its_quest_and_a_subquest_doesnt`:
    /// each quest's own cell ended, and each sidequest's live, idle or
    /// parked.
    fn carrying_cells() -> (String, String) {
        let ended = |address: &str| {
            let mut c = cell(address, "ended", address);
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        answer(&[
            ended("AAAAAA"),
            cell("SSSSSS", "busy", "SSSSSS"),
            ended("BBBBBB"),
            cell("UUUUUU", "busy", "UUUUUU"),
            ended("CCCCCC"),
            ended("TTTTTT"),
            cell("VVVVVV", "busy", "VVVVVV"),
            ended("DDDDDD"),
            cell("XXXXXX", "busy", "XXXXXX"),
            ended("FFFFFF"),
            cell("YYYYYY", "busy", "YYYYYY"),
            ended("GGGGGG"),
            cell("ZZZZZZ", "busy", "ZZZZZZ"),
            ended("MMMMMM"),
            ended("NNNNNN"),
            ended("RRRRRR"),
            cell("OOOOOO", "busy", "OOOOOO"),
            ended("WWWWWW"),
            ended("HHHHHH"),
            cell("IIIIII", "idle", "IIIIII"),
            ended("PPPPPP"),
            {
                let mut c = cell("QQQQQQ", "idle", "QQQQQQ");
                c["presence"]["state"] = json!("parked");
                c
            },
        ])
    }

    #[test]
    fn a_live_cell_on_a_sidequest_beneath_carries_its_quest_and_a_subquest_doesnt() {
        // At 16:11 on 3 December KP0L6A's quest read as every cell ended
        // while its room successor worked on a sidequest beneath it.
        let answers = [carrying_cells()];
        let quests = [
            quest_of("AAAAAA", "active", "driving", None),
            under("SSSSSS", "AAAAAA", true),
            quest_of("BBBBBB", "active", "driving", None),
            under("UUUUUU", "BBBBBB", false),
            quest_of("CCCCCC", "active", "driving", None),
            under("TTTTTT", "CCCCCC", true),
            under("VVVVVV", "TTTTTT", true),
            quest_of("DDDDDD", "active", "driving", None),
            under("WWWWWW", "DDDDDD", true),
            // No cell of its own, carried all the same.
            quest_of("EEEEEE", "active", "driving", None),
            under("XXXXXX", "EEEEEE", true),
            // A concluded sidequest's lingering cell carries nothing.
            quest_of("FFFFFF", "active", "driving", None),
            {
                let mut q = under("YYYYYY", "FFFFFF", true);
                q.status = "concluded".to_owned();
                q
            },
            // Nor does one in another realm.
            quest_of("GGGGGG", "active", "driving", None),
            {
                let mut q = under("ZZZZZZ", "GGGGGG", true);
                q.realm = "home".to_owned();
                q
            },
            // Two sidequests naming each other end, each counted.
            under("MMMMMM", "NNNNNN", true),
            under("NNNNNN", "MMMMMM", true),
            // A parent named by its short id carries.
            quest_of("RRRRRR", "active", "driving", None),
            {
                let mut q = under("OOOOOO", "RRRRRR", true);
                q.parent = Some("RRRRRR".to_owned());
                q
            },
            // A benched sidequest rests, so its idle cell carries nothing.
            quest_of("HHHHHH", "active", "driving", None),
            {
                let mut q = under("IIIIII", "HHHHHH", true);
                q.priority = "bench".to_owned();
                q
            },
            // A successor parked on its sidequest carries nothing, as on a
            // quest of its own, so a park naming no date hides neither.
            quest_of("PPPPPP", "active", "driving", None),
            under("QQQQQQ", "PPPPPP", true),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBACK");
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            [
                "BBBBBB apical, every cell ended · ORCH",
                "DDDDDD apical, every cell ended · ORCH",
                "WWWWWW vegetative, every cell ended · ORCH",
                "FFFFFF apical, every cell ended · ORCH",
                "GGGGGG apical, every cell ended · ORCH",
                "MMMMMM vegetative, every cell ended · ORCH",
                "NNNNNN vegetative, every cell ended · ORCH",
                "HHHHHH apical, every cell ended · ORCH",
                "PPPPPP apical, every cell ended · ORCH",
            ],
            "a hypha a sidequest's live cell carries, one or two deep or by a short id, \
             counted, or one a subquest's, an ended, concluded, benched or other realm's \
             sidequest's cell runs or a parked successor holds didn't, or a parent cycle \
             didn't end"
        );
        assert_eq!(
            measure(&all, "quests-without-cells").behind,
            Vec::<String>::new(),
            "a hypha with no cell of its own wasn't carried by its sidequest's"
        );
    }

    #[test]
    fn an_idle_cell_counts_once_twenty_minutes_pass_with_a_step_nobody_holds() {
        let idle = |address: &str, minutes: i64, next: Option<&str>, wanting: Value| {
            let mut c = cell(address, "idle", address);
            c["at"] = json!(at(minutes));
            c["doing"] = json!({"next": next});
            c["presence"]["wanting"] = wanting;
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let answers = [answer(&[
            idle("AAAAAA", 30, Some("write the failing test"), Value::Null),
            idle("BBBBBB", 10, Some("write the failing test"), Value::Null),
            idle("CCCCCC", 30, Some("Joel answers A to E"), Value::Null),
            idle("DDDDDD", 30, Some("merge it"), json!({"kind": "approval"})),
            idle("EEEEEE", 30, None, Value::Null),
            orch(),
        ])];
        let all = cells(&answers, Some(&[]), HERE, &zone(), NOW, "FALLBACK");
        let idle = measure(&all, "cells-idle");
        assert_eq!(
            idle.behind,
            ["AAAAAA idle 30 min: write the failing test · ORCH"],
            "only the cell idle past 20 minutes with a step waiting on no one counts"
        );
        assert!(
            (idle.now - 1.0).abs() < f64::EPSILON && idle.target == Some(0.0),
            "its count and target: {idle:?}"
        );
    }

    /// A cell that says on its strip what it waits on isn't one idle with
    /// a step nobody holds while that wait holds: under two hours old, in
    /// words, with a moment that reads. On 16 December HJFE43, resting on
    /// a merged change until a laptop update carried it, was named idle.
    #[test]
    fn an_idle_cell_whose_strip_names_a_wait_counts_only_once_the_wait_no_longer_holds() {
        let named = |address: &str, strip: Value| {
            let mut c = cell(address, "idle", address);
            c["at"] = json!(at(600));
            c["doing"] = json!({"next": "read it at home"});
            c["presence"]["strip"] = strip;
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let wait =
            |text: &str, minutes: i64| json!({"waitingOn": {"text": text, "at": at(minutes)}});
        let answers = [answer(&[
            named("AAAAAA", wait("a laptop update that holds my merge", 119)),
            named("BBBBBB", wait("a laptop update that holds my merge", 120)),
            named("CCCCCC", wait(" ", 5)),
            named("DDDDDD", json!({"waitingOn": {"text": "a laptop update"}})),
            named("EEEEEE", json!({"now": {"text": "resting", "at": at(5)}})),
            named("FFFFFF", wait("a laptop update that holds my merge", -2)),
            orch(),
        ])];
        let all = cells(&answers, Some(&[]), HERE, &zone(), NOW, "FALLBACK");
        let mut idle = measure(&all, "cells-idle").behind.clone();
        idle.sort();
        assert_eq!(
            idle,
            [
                "BBBBBB idle 600 min: read it at home · ORCH",
                "CCCCCC idle 600 min: read it at home · ORCH",
                "DDDDDD idle 600 min: read it at home · ORCH",
                "EEEEEE idle 600 min: read it at home · ORCH",
                "FFFFFF idle 600 min: read it at home · ORCH",
            ],
            "a cell whose wait holds was named idle, or one whose wait is two hours old, \
             blank, undated, another line's or stamped two minutes ahead wasn't"
        );
    }

    /// A seat is carried from a machine other than its own, read from the
    /// seat and not taken to be this one, and a seat the node names no
    /// machine for is on this one, so a successor elsewhere still carries
    /// it.
    #[test]
    fn a_seat_is_carried_only_from_a_machine_other_than_its_own() {
        let on = |address: &str, state: &str, machine: Option<&str>| {
            let mut c = cell(address, state, address);
            c["machine"] = json!(machine);
            c
        };
        let seat = |address: &str, machine: Option<&str>| {
            let mut c = on(address, "idle", machine);
            c["at"] = json!(at(90));
            c["doing"] = json!({"next": "hand over the rest"});
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let answers = [answer(&[
            seat("AAAAAA", Some("room")),
            on("SSSSSS", "busy", Some("room")),
            seat("BBBBBB", Some("room")),
            on("TTTTTT", "busy", Some(HERE)),
            seat("CCCCCC", None),
            on("UUUUUU", "busy", Some("room")),
            orch(),
        ])];
        let under = |short: &str, parent: &str| {
            let mut q = quest_of(short, "active", "active", None);
            q.parent = Some(format!("QEST-20261116-{parent}"));
            q.sidequest = true;
            q
        };
        let quests = [
            quest_of("AAAAAA", "active", "driving", None),
            under("SSSSSS", "AAAAAA"),
            quest_of("BBBBBB", "active", "driving", None),
            under("TTTTTT", "BBBBBB"),
            quest_of("CCCCCC", "active", "driving", None),
            under("UUUUUU", "CCCCCC"),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        assert_eq!(
            measure(&all, "cells-idle").behind,
            ["AAAAAA on room idle 90 min: hand over the rest · ORCH"],
            "a seat on another machine was carried by a helper on its own, or one a \
             successor on this machine carries, or one the node names no machine for that a \
             successor elsewhere carries, counted idle"
        );
    }

    #[test]
    fn an_old_seat_whose_work_a_successor_beneath_carries_isnt_idle() {
        // At 00:47 on 4 December GRR1VG's old seat was counted idle and
        // woken after it handed its work to a room successor beneath it.
        let seat = |address: &str| {
            let mut c = cell(address, "idle", address);
            c["at"] = json!(at(90));
            c["doing"] = json!({"next": "hand over the rest"});
            c["orchestrated_by"] = json!("ORCH");
            c["machine"] = json!(HERE);
            c
        };
        let on = |address: &str, state: &str, machine: &str| {
            let mut c = cell(address, state, address);
            c["machine"] = json!(machine);
            c
        };
        let mut parked = on("QQQQQQ", "idle", "room");
        parked["presence"]["state"] = json!("parked");
        parked["doing"] = json!({"next": "take it up"});
        let mut own = seat("EEEEEE");
        own["id"] = json!("e");
        let mut between = on("JJJJJJ", "idle", "room");
        between["doing"] = json!({"next": "take it up"});
        let mut unnamed = seat("NNNNNN");
        unnamed["machine"] = json!(null);
        let mut lost = on("LLLLLL", "unreachable", "room");
        lost["doing"] = json!({"next": "take it up"});
        let answers = [answer(&[
            seat("AAAAAA"),
            on("SSSSSS", "busy", "room"),
            seat("BBBBBB"),
            on("UUUUUU", "busy", "room"),
            seat("CCCCCC"),
            on("TTTTTT", "idle", "room"),
            seat("DDDDDD"),
            on("HHHHHH", "busy", HERE),
            own,
            seat("FFFFFF"),
            cell("GGGGGG", "busy", "GGGGGG"),
            seat("IIIIII"),
            between,
            unnamed,
            on("MMMMMM", "busy", HERE),
            seat("OOOOOO"),
            lost,
            seat("PPPPPP"),
            parked,
            orch(),
        ])];
        let quests = [
            quest_of("PPPPPP", "active", "driving", None),
            under("QQQQQQ", "PPPPPP", true),
            quest_of("AAAAAA", "active", "driving", None),
            under("SSSSSS", "AAAAAA", true),
            quest_of("BBBBBB", "active", "driving", None),
            under("UUUUUU", "BBBBBB", false),
            quest_of("CCCCCC", "active", "driving", None),
            under("TTTTTT", "CCCCCC", true),
            quest_of("DDDDDD", "active", "driving", None),
            under("HHHHHH", "DDDDDD", true),
            quest_of("EEEEEE", "active", "driving", None),
            Quest {
                attached: vec!["e".to_owned()],
                ..under("KKKKKK", "EEEEEE", true)
            },
            quest_of("FFFFFF", "active", "driving", None),
            under("GGGGGG", "FFFFFF", true),
            quest_of("IIIIII", "active", "driving", None),
            under("JJJJJJ", "IIIIII", true),
            quest_of("NNNNNN", "active", "driving", None),
            under("MMMMMM", "NNNNNN", true),
            quest_of("OOOOOO", "active", "driving", None),
            under("LLLLLL", "OOOOOO", true),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        assert_eq!(
            measure(&all, "cells-idle").behind,
            [
                "BBBBBB idle 90 min: hand over the rest · ORCH",
                "CCCCCC idle 90 min: hand over the rest · ORCH",
                "DDDDDD idle 90 min: hand over the rest · ORCH",
                "EEEEEE idle 90 min: hand over the rest · ORCH",
                "FFFFFF idle 90 min: hand over the rest · ORCH",
                "NNNNNN idle 90 min: hand over the rest · ORCH",
                "OOOOOO idle 90 min: hand over the rest · ORCH",
                "PPPPPP idle 90 min: hand over the rest · ORCH",
            ],
            "an old seat a successor elsewhere carries by working or naming a step counted \
             idle, or one beside a subquest's cell, a successor idle with no step, a helper on \
             its own machine or on none named, its own attachment, an unreachable successor \
             or a parked one didn't; a seat the node names no machine for is on this one"
        );
    }

    #[test]
    fn a_router_a_parked_quest_or_a_step_dated_ahead_isnt_idle_and_another_machines_cell_says_so() {
        let idle = |address: &str, next: &str| {
            let mut c = cell(address, "idle", address);
            c["at"] = json!(at(90));
            c["doing"] = json!({"next": next});
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let mut far = idle("FFFFFF", "spawn the streams");
        far["machine"] = json!("yonder");
        let mut near = idle("NNNNNN", "merge it");
        near["machine"] = json!(HERE);
        // NOW is 03:00 on Friday 15 January 2027 in Toronto. One step
        // started half an hour ago, one ten minutes ago.
        let answers = [answer(&[
            idle("RRRRRR", "hear the next line"),
            idle("BBBBBB", "answer the debate sheet once it comes"),
            idle("AAAAAA", "Judge it at Fri 15 23:00, over the spell"),
            idle("PPPPPP", "Judge it at Thu 14 09:00, over the spell"),
            idle("SSSSSS", "Judge it at Fri 15 02:30, over the spell"),
            idle("TTTTTT", "Judge it at Fri 15 02:50, over the spell"),
            idle("QQQQQQ", "Judge it at Fri 15 02:30, its hypha parked"),
            idle("VVVVVV", "Judge it at Thu 14 09:00, its hypha parked"),
            idle("DDDDDD", "Land the hubs by Fri 15 23:00"),
            far,
            near,
            idle("EEEEEE", "merge it, its hypha ended"),
            orch(),
        ])];
        let mut router = quest_of("RRRRRR", "active", "driving", None);
        router.routes = true;
        let parked = quest_of("BBBBBB", "active", "bench", None);
        let dated = quest_of("QQQQQQ", "active", "bench", None);
        let passed = quest_of("VVVVVV", "active", "bench", None);
        let ended = quest_of("EEEEEE", "concluded", "bench", None);
        let quests = [router, parked, dated, passed, ended];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        assert_eq!(
            measure(&all, "cells-idle").behind,
            [
                "PPPPPP idle 90 min: Judge it at Thu 14 09:00, over the spell · ORCH",
                "SSSSSS idle 30 min: Judge it at Fri 15 02:30, over the spell · ORCH",
                "QQQQQQ idle 30 min: Judge it at Fri 15 02:30, its hypha parked · ORCH",
                "DDDDDD idle 90 min: Land the hubs by Fri 15 23:00 · ORCH",
                "FFFFFF on yonder idle 90 min: spawn the streams · ORCH",
                "NNNNNN idle 90 min: merge it · ORCH",
                "EEEEEE idle 90 min: merge it, its hypha ended · ORCH",
            ],
            "a router or a parked hypha's cell counted, a step dated ahead counted, a due \
             date or a start passed left out, a parked hypha's start or an ended one's \
             cell left out, one parked past its step's two hours counted, or a cell's \
             machine misnamed"
        );
    }

    #[test]
    fn a_parked_cell_counts_once_its_quest_is_done() {
        let parked = |address: &str, status: &str| {
            let mut c = cell(address, "ended", address);
            c["presence"]["state"] = json!("parked");
            c["presence"]["questInfo"]["status"] = json!(status);
            c
        };
        let answers = [answer(&[
            parked("AAAAAA", "concluded"),
            parked("BBBBBB", "retired"),
            parked("CCCCCC", "active"),
            cell("PARENT", "busy", "PARENT"),
        ])];
        let quests = [
            quest_of("AAAAAA", "concluded", "someday", Some("PARENT")),
            quest_of("BBBBBB", "retired", "someday", None),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBACK");
        assert_eq!(
            measure(&all, "cells-parked-done").behind,
            [
                "AAAAAA parked, its hypha autolysed · PARENT",
                "BBBBBB parked, its hypha regressed · FALLBACK"
            ],
            "a parked cell on a hypha still open counted, or an owner was wrong"
        );
    }

    #[test]
    fn a_quest_meant_to_move_with_no_cell_running_counts_once_by_whether_one_ended() {
        let mut ended = cell("BBBBBB", "ended", "BBBBBB");
        ended["orchestrated_by"] = json!("ORCH");
        let answers = [answer(&[
            ended,
            cell("DDDDDD", "busy", "DDDDDD"),
            cell("EEEEEE", "idle", "EEEEEE"),
        ])];
        let mut elsewhere = quest_of("GGGGGG", "active", "driving", None);
        elsewhere.realm = "personal".to_owned();
        let quests = [
            quest_of("AAAAAA", "active", "driving", Some("PARENT")),
            quest_of("BBBBBB", "active", "active", Some("PARENT")),
            quest_of("CCCCCC", "active", "bench", None),
            quest_of("DDDDDD", "active", "driving", None),
            quest_of("EEEEEE", "active", "active", None),
            quest_of("FFFFFF", "concluded", "driving", None),
            elsewhere,
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBACK");
        assert_eq!(
            measure(&all, "quests-without-cells").behind,
            ["1 child of PARENT growing with no cell: AAAAAA apical · PARENT"],
            "a hypha with no cell was missed, or one benched, running, done or in a \
             realm not read counted"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["BBBBBB vegetative, every cell ended · ORCH"],
            "a hypha whose cells all ended was missed, or not given its orchestrator"
        );
    }

    #[test]
    fn a_cell_the_node_calls_ended_runs_while_a_fresh_presence_says_it_runs() {
        // At 14:10 on 1 December ISXEG8 and 722ILC were read ended, each
        // waking or parking under its host, and both orchestrators were
        // asked of quests whose cells ran.
        let ended = |address: &str, presence: &str, minutes_ago: i64| {
            let mut c = cell(address, "ended", address);
            c["presence"]["state"] = json!(presence);
            c["presence"]["at"] = json!(at(minutes_ago));
            c["orchestrated_by"] = json!("ORCH");
            c["host"] = json!("work-background");
            c
        };
        let mut quit = ended("NNNNNN", "listening", 1);
        quit["presence"]["ended"] = json!(at(1));
        let mut own_pi = ended("PPPPPP", "listening", 1);
        own_pi["host"] = Value::Null;
        // ISXEG8's record as the node gave it at 19:24 on 1 December, cut
        // to what the hour reads, its times moved to a minute before NOW
        // and written as the node writes them, to the millisecond.
        let real: Value = serde_json::from_str(&format!(
            r#"{{"id": "01a1ecbf", "address": "RRRRRR", "machine": "here",
                "state": "ended", "orchestrated_by": "ORCH",
                "quest": "QEST-20261116-RRRRRR", "host": "work-background",
                "conversation": "01a1ecbf", "at": "{at}",
                "presence": {{"addresses": ["RRRRRR"], "at": "{at}", "busy": false,
                               "state": "listening",
                               "questInfo": {{"status": "active"}}}}}}"#,
            at = at(1).replace('Z', ".153Z")
        ))
        .expect("a record");
        let mut parked_now = ended("FFFFFF", "parked", 1);
        parked_now["doing"] = json!({"next": "Judge it at Fri 15 02:30"});
        let mut unsaid = ended("MMMMMM", "busy", 1);
        unsaid["presence"]["state"] = Value::Null;
        let answers = [answer(&[
            ended("AAAAAA", "listening", 1),
            ended("BBBBBB", "busy", 14),
            ended("CCCCCC", "busy", 15),
            ended("DDDDDD", "listening", 60),
            ended("EEEEEE", "busy", -1),
            parked_now,
            ended("GGGGGG", "waiting", 5),
            ended("HHHHHH", "paused", 1),
            ended("JJJJJJ", "ended", 1),
            ended("KKKKKK", "busy", -20),
            unsaid,
            quit,
            own_pi,
            ended("QQQQQQ", "busy", -2),
            real,
        ])];
        let quests: Vec<Quest> = [
            "AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF", "GGGGGG", "HHHHHH",
            "JJJJJJ", "KKKKKK", "MMMMMM", "NNNNNN", "PPPPPP", "QQQQQQ", "RRRRRR",
        ]
        .into_iter()
        .map(|q| quest_of(q, "active", "driving", None))
        .collect();
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        assert!(
            measure(&all, "quests-without-cells").behind.is_empty(),
            "a record went unread, the node's own shape among them"
        );
        assert_eq!(
            measure(&all, "quests-parked-past-start").behind,
            ["FFFFFF apical, parked past its start: Judge it at Fri 15 02:30 · FFFFFF"],
            "a cell parked a minute ago past its step's start was taken as waking, or \
             wasn't asked of it itself where no cell goes by its orchestrator"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            [
                "CCCCCC apical, every cell ended · ORCH",
                "DDDDDD apical, every cell ended · ORCH",
                "HHHHHH apical, every cell ended · ORCH",
                "JJJJJJ apical, every cell ended · ORCH",
                "KKKKKK apical, every cell ended · ORCH",
                "MMMMMM apical, every cell ended · ORCH",
                "NNNNNN apical, every cell ended · ORCH",
                "PPPPPP apical, every cell ended · ORCH",
                "QQQQQQ apical, every cell ended · ORCH",
            ],
            "a hosted cell waking or parking, its presence saying it runs and written \
             in the last quarter hour, was said ended, the node's own shape included; \
             or one whose presence is that old, says it paused, ended or nothing, \
             stamps its end, is stamped over a minute ahead, or has no host, was missed"
        );
    }

    #[test]
    fn a_quest_a_live_session_is_attached_to_is_taken_up_whatever_its_own_quest() {
        // Between 18:18 and 19:10 on 28 November ten carriers attached to
        // quests of ended cells, and the card still named every one.
        let mut carrier = cell("CARRYR", "busy", "CARRYR");
        carrier["id"] = json!("01a2-carrier");
        let mut left = cell("LEFTIT", "busy", "LEFTIT");
        left["id"] = json!("01a2-left");
        let answers = [answer(&[carrier, left])];
        let readme = |short: &str, id: &str, status: &str| {
            format!(
                "---\nid: QEST-20261116-{short}\nrealm: work\nstatus: active\n\
                 priority: driving\nsessions:\n  - id: {id}\n    status: {status}\n    \
                 process:\n      hostId: host\n---\n# A Quest\n"
            )
        };
        let quests = [
            quest(&readme("AAAAAA", "01a2-carrier", "active")).expect("a hypha"),
            quest(&readme("BBBBBB", "01a2-left", "detached")).expect("a hypha"),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBACK");
        assert_eq!(
            measure(&all, "quests-without-cells").behind,
            ["BBBBBB apical, no cell the node knows · FALLBACK"],
            "a hypha a live session is attached to was named untaken, or one whose \
             session detached counted as taken"
        );
    }

    /// At 04:10 on 5 December 90 quests read as taken up by no cell: most
    /// were children nobody had started under a parent whose cell ran,
    /// two were quests whose seat ran under another address that kept
    /// theirs, and one was a seat between rooms.
    #[test]
    fn a_parents_children_are_one_line_and_a_name_kept_or_a_move_is_none() {
        let keeping = |address: &str, state: &str, name: &str| {
            let mut c = cell(address, state, address);
            c["presence"]["addresses"] = json!([address, name]);
            c
        };
        let mut parked = cell("PPPPP1", "ended", "PPPPPP");
        parked["presence"]["state"] = json!("parked");
        parked["doing"] = json!({"next": "Judge it at Fri 15 02:30"});
        let answers = [answer(&[
            keeping("HEIR01", "busy", "kkkkkk"),
            keeping("HEIR02", "ended", "LLLLLL"),
            keeping("HEIR03", "unreachable", "UUUUUU"),
            keeping("HEIR04", "busy", "VVVVVV"),
            cell("VVVVV1", "ended", "VVVVVV"),
            cell("MMMMMM", "busy", "ELSEWH"),
            cell("PARENT", "busy", "PARENT"),
            cell("NNNNN1", "ended", "NNNNNN"),
            cell("OOOOO1", "ended", "OOOOOO"),
            parked,
        ])];
        let child = |short: &str, priority: &str, status: &str| {
            let mut q = under(short, "PARENT", false);
            q.priority = priority.to_owned();
            q.status = status.to_owned();
            q
        };
        // A quest, or with `beneath` one under PARENT, whose README was
        // written `ago` seconds before NOW.
        let written = |short: &str, ago: i64, beneath: bool| {
            let mut q = quest_of(short, "active", "driving", beneath.then_some("PARENT"));
            q.written = Some(NOW - ago);
            q
        };
        let quests = [
            child("AAAAAA", "driving", "active"),
            under("BBBBBB", "PARENT", true),
            child("CCCCCC", "bench", "active"),
            child("DDDDDD", "someday", "active"),
            child("EEEEEE", "active", "concluded"),
            child("FFFFFF", "active", "retired"),
            under("GGGGGG", "OTHERP", false),
            written("HHHHHH", 60, true),
            under("IIIIII", "parent", false),
            // A name kept by a cell at work, in another case, by one
            // that ended, and a cell's own address on another quest.
            quest_of("KKKKKK", "active", "driving", None),
            quest_of("LLLLLL", "active", "driving", None),
            quest_of("MMMMMM", "active", "driving", None),
            // Written just inside half an hour, at it, and a minute
            // ahead and just past it.
            written("QQQQQQ", 30 * 60 - 1, false),
            written("RRRRRR", 30 * 60, false),
            written("SSSSSS", -60, false),
            written("TTTTTT", -61, false),
            // Kept by a cell on a machine the node lost, and by one at
            // work beside the quest's own cell, which ended.
            quest_of("UUUUUU", "active", "driving", None),
            quest_of("VVVVVV", "active", "driving", None),
            // Its cell ended: in a move, and not; and parked in one.
            written("NNNNNN", 60, false),
            written("OOOOOO", 30 * 60, false),
            written("PPPPPP", 60, false),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            measure(&all, UNTAKEN).behind,
            [
                "LLLLLL apical, no cell the node knows · FALLBK",
                "RRRRRR apical, no cell the node knows · FALLBK",
                "TTTTTT apical, no cell the node knows · FALLBK",
                "UUUUUU apical, no cell the node knows · FALLBK",
                "1 child of OTHERP growing with no cell: GGGGGG · OTHERP",
                "3 children of PARENT growing with no cell: AAAAAA apical, BBBBBB, IIIIII \
                 · PARENT",
            ],
            "a parent's children weren't one line to its cell, a driving one saying so, \
             one benched, put off, ended or in a move was among them, or a subquest, a \
             sidequest or one naming its parent in another case wasn't; a hypha whose \
             name a cell at work keeps, in any case or as its own address, counted, or \
             one an ended cell or one on a machine the node lost keeps didn't; or a \
             hypha written within half an hour, or a minute ahead, counted, or one at \
             or past them didn't"
        );
        assert_eq!(
            measure(&all, UNTAKEN).now,
            6.0,
            "the figure counted children rather than their parents"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["OOOOOO apical, every cell ended · FALLBK"],
            "a hypha whose cell ended while it was in a move, or beside a cell at \
             work that keeps its name, was said, or one out of its move wasn't"
        );
        assert_eq!(
            measure(&all, "quests-parked-past-start").behind,
            ["PPPPPP apical, parked past its start: Judge it at Fri 15 02:30 · FALLBK"],
            "a hypha parked past its start went unsaid for a README written lately"
        );
    }

    /// A README is written by whatever attaches, detaches or notes
    /// something, so a write spares a quest one read: of 1005 READMEs in
    /// a store on 5 December, 38 were written within half an hour.
    #[test]
    fn a_move_spares_a_quest_the_first_read_no_cell_runs_it_and_no_read_after() {
        let written = |short: &str| {
            let mut q = quest_of(short, "active", "driving", None);
            q.written = Some(NOW - 60);
            q
        };
        let quests = [written("AAAAAA"), written("BBBBBB"), written("CCCCCC")];
        let answers = [answer(&[
            cell("AAAAA1", "ended", "AAAAAA"),
            cell("CCCCCC", "busy", "CCCCCC"),
        ])];
        let read = |cell_less: &mut Vec<String>| {
            let all = cells_after(&answers, &quests, cell_less);
            [UNTAKEN, "quests-cells-ended"].map(|key| measure(&all, key).behind.clone())
        };
        let ended = vec!["AAAAAA apical, every cell ended · F".to_owned()];
        let mut cell_less = vec!["QEST-20261116-AAAAAA".to_owned()];
        assert_eq!(
            read(&mut cell_less),
            [Vec::new(), ended.clone()],
            "a hypha no cell ran at the last read was spared for a README written \
             since, or one first read with no cell wasn't"
        );
        assert_eq!(
            cell_less,
            ["QEST-20261116-AAAAAA", "QEST-20261116-BBBBBB"],
            "the hyphae no cell runs weren't left for the next read, one spared \
             among them, or one a cell runs was"
        );
        assert_eq!(
            read(&mut cell_less),
            [
                vec!["BBBBBB apical, no cell the node knows · F".to_owned()],
                ended
            ],
            "a hypha spared at the last read was spared again"
        );
        let err = ("work".to_owned(), json!({"Err": "no node"}).to_string());
        let unread = cells_after(&[err], &quests, &mut cell_less);
        assert_eq!(
            (measure(&unread, UNTAKEN).target, cell_less.len()),
            (None, 2),
            "a read whose node didn't answer forgot the hyphae no cell ran"
        );
    }

    /// A room that starts again takes its sessions out of the node's
    /// list until each is back: at 01:10 on 8 December 3ZKUY6's room was
    /// forty minutes into a start, its quest read as one with no cell,
    /// and its parent's parked cell was woken to be asked of it.
    #[test]
    fn a_quest_whose_cell_is_listed_nowhere_since_the_last_read_is_spared_that_read() {
        let quests = ["AAAAAA", "BBBBBB", "CCCCCC"].map(|q| quest_of(q, "active", "driving", None));
        let mut parked = cell("BBBBB1", "ended", "BBBBBB");
        parked["presence"]["state"] = json!("parked");
        let seated = [cell("AAAAA1", "busy", "AAAAAA"), parked];
        let elsewhere = [cell("ZZZZZ1", "busy", "ZZZZZZ")];
        let read = |cells: &[Value], cell_less: &mut Vec<String>, with: &mut Vec<String>| {
            let answers = [answer(cells)];
            let since = (cell_less, with);
            let all = cells_since(&answers, Some(&quests), &here(), &zone(), NOW, "F", since);
            measure(&all, UNTAKEN).behind.clone()
        };
        let said = |short: &str| format!("{short} apical, no cell the node knows · F");
        let (mut cell_less, mut with) = (Vec::new(), Vec::new());
        assert_eq!(
            (read(&seated, &mut cell_less, &mut with), with.clone()),
            (
                vec![said("CCCCCC")],
                vec![
                    "QEST-20261116-AAAAAA AAAAA1".to_owned(),
                    "QEST-20261116-BBBBBB BBBBB1".to_owned()
                ]
            ),
            "a hypha no cell ever took up was spared its first read, or the cells that \
             ran or were parked on a hypha weren't kept beside it for the next"
        );
        let err = ("work".to_owned(), json!({"Err": "no node"}).to_string());
        let unread = cells_since(
            &[err],
            Some(&quests),
            &here(),
            &zone(),
            NOW,
            "F",
            (&mut cell_less, &mut with),
        );
        assert_eq!(
            (measure(&unread, UNTAKEN).target, with.len()),
            (None, 2),
            "a read whose node didn't answer forgot the hyphae a cell sat on"
        );
        assert_eq!(
            (
                read(&elsewhere, &mut cell_less, &mut with),
                cell_less.len(),
                with.len()
            ),
            (vec![said("CCCCCC")], 3, 0),
            "a hypha whose cell ran or was parked at the last read and is listed \
             nowhere at this one was said, one said before was spared, or the two \
             weren't kept as hyphae no cell runs for the next read"
        );
        assert_eq!(
            read(&elsewhere, &mut cell_less, &mut with),
            ["AAAAAA", "BBBBBB", "CCCCCC"].map(said),
            "a hypha spared at the last read, its cell listed nowhere, was spared again"
        );
    }

    /// A cell that ends stays listed, as ended, for days: an older one
    /// says nothing of the cell that sat there at the last read, and one
    /// listed as ended at this read did end. A quest already said keeps
    /// its line when its cells leave the list.
    #[test]
    fn a_quest_is_spared_for_a_cell_that_left_the_list_never_one_that_ended_or_was_said() {
        let quests = ["AAAAAA", "BBBBBB", "CCCCCC"].map(|q| quest_of(q, "active", "driving", None));
        let mut parked = cell("CCCCC1", "ended", "CCCCCC");
        parked["presence"]["state"] = json!("parked");
        let seated = [
            cell("AAAAA0", "ended", "AAAAAA"),
            cell("AAAAA1", "busy", "AAAAAA"),
            cell("BBBBB1", "busy", "BBBBBB"),
            cell("CCCCC0", "ended", "CCCCCC"),
            parked,
        ];
        let later = [
            cell("AAAAA0", "ended", "AAAAAA"),
            cell("BBBBB1", "ended", "BBBBBB"),
        ];
        // Each quest said, by its short id: those no cell is known for,
        // then those whose every cell ended.
        let read = |cells: &[Value], cell_less: &mut Vec<String>, with: &mut Vec<String>| {
            let answers = [answer(cells)];
            let since = (cell_less, with);
            let all = cells_since(&answers, Some(&quests), &here(), &zone(), NOW, "F", since);
            [UNTAKEN, "quests-cells-ended"].map(|key| {
                let said = measure(&all, key).behind.iter();
                said.map(|line| line.split(' ').next().unwrap_or_default().to_owned())
                    .collect::<Vec<String>>()
            })
        };
        let (mut cell_less, mut with) = (Vec::new(), Vec::new());
        assert_eq!(
            (read(&seated, &mut cell_less, &mut with), with.clone()),
            (
                [Vec::new(), vec!["CCCCCC".to_owned()]],
                vec![
                    "QEST-20261116-AAAAAA AAAAA1".to_owned(),
                    "QEST-20261116-BBBBBB BBBBB1".to_owned(),
                    "QEST-20261116-CCCCCC CCCCC1".to_owned(),
                ]
            ),
            "a hypha with a cell at work was said, one with a cell ended beside one parked \
             wasn't, or an ended cell was kept as one that sat on its hypha"
        );
        assert_eq!(
            (
                read(&later, &mut cell_less, &mut with),
                cell_less.len(),
                with.len()
            ),
            ([vec!["CCCCCC".to_owned()], vec!["BBBBBB".to_owned()]], 3, 0),
            "a hypha whose cell left the list was said for an older cell still listed as \
             ended, one whose cell is listed as ended was spared, or one said at the last \
             read lost its line when its cells left the list"
        );
        assert_eq!(
            read(&later, &mut cell_less, &mut with),
            [
                vec!["CCCCCC".to_owned()],
                vec!["AAAAAA".to_owned(), "BBBBBB".to_owned()]
            ],
            "a hypha spared for a cell that left the list was spared a second read"
        );
    }

    /// A hosted seat parks between turns, so most quests' cells are all
    /// parked at the hour's read, and the handoff after it is a move as any
    /// other is.
    #[test]
    fn a_quest_whose_cells_were_parked_at_the_last_read_is_still_spared_its_move() {
        let mut quest = quest_of("AAAAAA", "active", "driving", None);
        quest.written = Some(NOW - 60);
        let quests = [quest];
        let mut parked = cell("AAAAA1", "ended", "AAAAAA");
        parked["presence"]["state"] = json!("parked");
        let read = |cells: &[Value], cell_less: &mut Vec<String>| {
            let answers = [answer(cells)];
            let all = cells_after(&answers, &quests, cell_less);
            measure(&all, "quests-cells-ended").behind.clone()
        };
        let mut cell_less = Vec::new();
        assert_eq!(
            (read(&[parked], &mut cell_less), cell_less.clone()),
            (Vec::new(), Vec::new()),
            "a hypha whose cells all parked was said ended, or was kept as one no cell ran"
        );
        let ended = [cell("AAAAA1", "ended", "AAAAAA")];
        assert_eq!(
            (read(&ended, &mut cell_less), cell_less.clone()),
            (Vec::new(), vec!["QEST-20261116-AAAAAA".to_owned()]),
            "a hypha parked at the last read wasn't spared the read its cell ended in a \
             move, or wasn't kept for the next"
        );
        assert_eq!(
            read(&ended, &mut cell_less),
            ["AAAAAA apical, every cell ended · F"],
            "a hypha spared at the last read was spared again"
        );
    }

    /// Only a quest whose cells all parked is left out of those no cell
    /// ran: one with a cell ended beside one parked is kept, or, written
    /// before each read, it would be spared at every one and never said.
    #[test]
    fn a_quest_with_a_cell_ended_beside_one_parked_is_spared_once_and_then_said() {
        let mut quest = quest_of("AAAAAA", "active", "driving", None);
        quest.written = Some(NOW - 60);
        let quests = [quest];
        let parked = |address: &str| {
            let mut c = cell(address, "ended", "AAAAAA");
            c["presence"]["state"] = json!("parked");
            c["doing"] = json!({"next": null});
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let read = |cells: &[Value], cell_less: &mut Vec<String>| {
            let answers = [answer(cells)];
            let all = cells_after(&answers, &quests, cell_less);
            measure(&all, "quests-cells-ended").behind.clone()
        };
        let mut cell_less = Vec::new();
        assert_eq!(
            (
                read(&[parked("AAAAA1"), parked("AAAAA2")], &mut cell_less),
                cell_less.clone()
            ),
            (Vec::new(), Vec::new()),
            "a hypha whose two cells parked was said ended, or kept as one no cell ran"
        );
        let mixed = [parked("AAAAA1"), cell("AAAAA2", "ended", "AAAAAA")];
        assert_eq!(
            (read(&mixed, &mut cell_less), cell_less.clone()),
            (Vec::new(), vec!["QEST-20261116-AAAAAA".to_owned()]),
            "a hypha in a move with one cell ended beside one parked wasn't spared its \
             first read, or wasn't kept for the next"
        );
        assert_eq!(
            read(&mixed, &mut cell_less),
            ["AAAAAA apical, every cell ended · AAAAA1"],
            "a hypha with a cell ended beside one parked was spared again, or its line \
             left the parked cell"
        );
    }

    #[test]
    fn a_quest_parked_counts_only_once_a_step_it_dated_has_started() {
        let parked = |address: &str, quest: &str, next: Option<&str>| {
            let mut c = cell(address, "ended", quest);
            c["presence"]["state"] = json!("parked");
            c["doing"] = json!({"next": next});
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        // Parked twenty days ago, on a step dated then: Sunday 27 December.
        let mut long_ago = parked("FFFFFF", "FFFFFF", Some("Judge it at Sun 27 09:00"));
        long_ago["at"] = json!(at(20 * 24 * 60));
        // NOW is 03:00 on Friday 15 January 2027 in Toronto. At 11:10 on
        // 19 November nine parked quests were said ended, though a
        // question wakes each.
        let answers = [answer(&[
            parked("AAAAAA", "AAAAAA", Some("Judge it at Fri 15 02:30")),
            parked("BBBBBB", "BBBBBB", Some("Judge it at Fri 15 23:00")),
            parked("CCCCCC", "CCCCCC", Some("merge it")),
            parked("DDDDDD", "DDDDDD", None),
            parked("EEEEEE", "EEEEEE", Some("Ask Joel at Fri 15 02:30")),
            long_ago,
            parked("GGGGG1", "GGGGGG", None),
            cell("GGGGG2", "ended", "GGGGGG"),
            parked("HHHHHH", "HHHHHH", Some("Judge it at Fri 15 03:00")),
            parked("JJJJJ1", "JJJJJJ", None),
            parked("JJJJJ2", "JJJJJJ", Some("Judge it at Fri 15 01:00")),
            parked("KKKKK1", "KKKKKK", Some("Judge it at Fri 15 01:00")),
            cell("KKKKK2", "ended", "KKKKKK"),
            parked("LLLLL1", "LLLLLL", None),
            parked("LLLLL2", "LLLLLL", Some("Judge it at Fri 15 01:00")),
            cell("LLLLL3", "ended", "LLLLLL"),
        ])];
        let quests: Vec<Quest> = [
            "AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF", "GGGGGG", "HHHHHH",
            "JJJJJJ", "KKKKKK", "LLLLLL",
        ]
        .into_iter()
        .map(|q| quest_of(q, "active", "driving", None))
        .collect();
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        assert_eq!(
            measure(&all, "quests-parked-past-start").behind,
            [
                "AAAAAA apical, parked past its start: Judge it at Fri 15 02:30 · AAAAAA",
                "FFFFFF apical, parked past its start: Judge it at Sun 27 09:00 · FFFFFF",
                "HHHHHH apical, parked past its start: Judge it at Fri 15 03:00 · HHHHHH",
                "JJJJJJ apical, parked past its start: Judge it at Fri 15 01:00 · JJJJJ2",
            ],
            "a parked hypha counted before its step started, with no dated step, on a \
             step waiting on Joel or beside a cell that ended; or one was missed whose \
             start passed long ago, this moment, or on another of its parked cells; or, \
             no cell going by its orchestrator, the cell whose step started wasn't asked"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            [
                "GGGGGG apical, every cell ended · GGGGG1",
                "KKKKKK apical, every cell ended · KKKKK1",
                "LLLLLL apical, every cell ended · LLLLL2",
            ],
            "a hypha whose cells are all parked was said ended, or one with a cell \
             ended and not parked was missed; or, no cell going by its orchestrator, \
             its line left the parked cell beside the ended one, the one whose step \
             started before one with none"
        );
    }

    #[test]
    fn a_cell_parked_is_parked_whatever_the_node_calls_it() {
        // At 13:10 on 19 November the node called fifteen parked cells of
        // a pi host idle, and the hour counted six of them idle.
        let with = |address: &str, state: &str, presence: &str, quest: &str, next: &str| {
            let mut c = cell(address, state, quest);
            c["at"] = json!(at(60));
            c["presence"]["state"] = json!(presence);
            c["doing"] = json!({"next": next});
            c["orchestrated_by"] = json!("ORCH");
            c
        };
        let parked = |address: &str, next: &str| with(address, "idle", "parked", address, next);
        let answers = [answer(&[
            parked("AAAAAA", "Judge it at Fri 15 02:30"),
            parked("BBBBBB", "merge it"),
            parked("CCCCCC", "merge it"),
            // Parked beside one that ended, as a quest of one parked and
            // one ended cell the node calls ended reads already.
            parked("DDDDDD", "merge it"),
            with("DDDDD2", "ended", "busy", "DDDDDD", "merge it"),
            // Busy by the node, its presence not yet written over.
            with(
                "EEEEEE",
                "busy",
                "parked",
                "EEEEEE",
                "Judge it at Fri 15 02:30",
            ),
            // The control: idle and listening, which counts.
            with("FFFFFF", "idle", "listening", "FFFFFF", "merge it"),
            orch(),
        ])];
        let quests = ["AAAAAA", "BBBBBB", "DDDDDD", "EEEEEE", "FFFFFF"]
            .map(|short| quest_of(short, "active", "driving", None))
            .into_iter()
            .chain([quest_of("CCCCCC", "concluded", "driving", None)])
            .collect::<Vec<_>>();
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "F");
        let behind = |key| measure(&all, key).behind.clone();
        assert_eq!(
            behind("cells-idle"),
            ["FFFFFF idle 60 min: merge it · ORCH"],
            "a parked cell was counted idle, or a listening one wasn't"
        );
        assert_eq!(
            behind("quests-cells-ended"),
            ["DDDDDD apical, every cell ended · ORCH"],
            "a hypha with a cell ended and not parked was missed, or a parked or busy one \
             was said ended"
        );
        assert_eq!(
            behind("quests-without-cells"),
            Vec::<String>::new(),
            "a hypha with a parked cell was said to have none"
        );
        assert_eq!(
            behind("quests-parked-past-start"),
            ["AAAAAA apical, parked past its start: Judge it at Fri 15 02:30 · ORCH"],
            "a hypha parked past its start went unnamed while its cells were called idle"
        );
        assert_eq!(
            behind("cells-parked-done"),
            ["CCCCCC parked, its hypha autolysed · ORCH"],
            "a cell parked on a hypha done went unnamed while it was called idle"
        );
    }

    #[test]
    fn a_cell_no_hold_and_no_roster_keeps_is_parked_no_more() {
        // At 17:10 on 9 December 3MYKT4 was named parked on a concluded
        // quest for the second hour: ended by the node, held by nothing,
        // its presence of 2 December still saying parked and hosted, and
        // its host's roster, which held 19 others, holding it no more.
        let parked = |address: &str, machine: &str, host: Option<&str>, held: Option<&str>| {
            let mut c = cell(address, "ended", address);
            c["id"] = json!(format!("id-{address}"));
            c["machine"] = json!(machine);
            c["host"] = json!(host);
            c["held"] = json!(held);
            c["presence"]["state"] = json!("parked");
            c
        };
        let background = Some("work-background");
        let mut unnamed = parked("NOID01", HERE, background, None);
        unnamed["id"] = Value::Null;
        // Kept under the name the node gives its conversation.
        let mut talked = parked("CONV01", HERE, background, None);
        talked["conversation"] = json!("talk-CONV01");
        // Not ended by the node, which says nothing of its roster.
        let mut idle = parked("IDLE01", HERE, background, None);
        idle["state"] = json!("idle");
        let answers = [answer(&[
            parked("KEPT01", HERE, background, None),
            parked("DROP01", HERE, background, None),
            // Moved to another host here, its presence naming the first.
            parked("MOVED1", HERE, background, None),
            parked("HELD02", HERE, background, Some("0a1b2c3d")),
            parked("AWAY01", "elsewhere", background, None),
            parked("TORN01", HERE, Some("play-background"), None),
            parked("LOST01", HERE, Some("gone-background"), None),
            parked("BARE01", HERE, None, None),
            unnamed,
            talked,
            idle,
        ])];
        let shorts = [
            "KEPT01", "DROP01", "MOVED1", "HELD02", "AWAY01", "TORN01", "LOST01", "BARE01",
            "NOID01", "CONV01", "IDLE01",
        ];
        let quests = shorts.map(|short| quest_of(short, "concluded", "someday", None));
        let held = |ids: &[&str]| Some(ids.iter().map(|id| (*id).to_owned()).collect());
        let rosters = Rosters(BTreeMap::from([
            (
                "work-background".to_owned(),
                held(&["id-KEPT01", "talk-CONV01"]),
            ),
            ("work-attended".to_owned(), held(&["id-MOVED1"])),
            ("play-background".to_owned(), None),
        ]));
        let here = Here {
            name: HERE,
            rosters: &rosters,
        };
        let since = (&mut Vec::new(), &mut Vec::new());
        let all = cells_since(&answers, Some(&quests), &here, &zone(), NOW, "F", since);
        let said: Vec<&str> = measure(&all, "cells-parked-done")
            .behind
            .iter()
            .filter_map(|line| line.split(' ').next())
            .collect();
        assert_eq!(
            said,
            [
                "KEPT01", "MOVED1", "HELD02", "AWAY01", "TORN01", "LOST01", "BARE01", "NOID01",
                "CONV01", "IDLE01"
            ],
            "a cell every roster here dropped, held by nothing, was still said parked; or \
             one a roster of its host's or another's keeps, by its id or its \
             conversation, one a hold keeps, one on another machine, one whose host's \
             roster is torn or kept nowhere, one naming no host or no id, or one the \
             node doesn't call ended went unsaid"
        );
    }

    #[test]
    fn the_readme_outranks_a_parked_cells_old_word_of_its_quest() {
        let mut parked = cell("AAAAAA", "ended", "AAAAAA");
        parked["presence"]["state"] = json!("parked");
        // A quest with no README here, which only its cell can speak for.
        let mut elsewhere = cell("BBBBBB", "ended", "BBBBBB");
        elsewhere["presence"]["state"] = json!("parked");
        elsewhere["presence"]["questInfo"]["status"] = json!("retired");
        let quests = [quest_of("AAAAAA", "concluded", "someday", None)];
        let all = cells(
            &[answer(&[parked, elsewhere])],
            Some(&quests),
            HERE,
            &zone(),
            NOW,
            "F",
        );
        assert_eq!(
            measure(&all, "cells-parked-done").behind,
            [
                "AAAAAA parked, its hypha autolysed · F",
                "BBBBBB parked, its hypha regressed · F"
            ],
            "a hypha concluded after its cell parked was read from the cell's old status, \
             or a cell's word went unheard where no README speaks"
        );
    }

    #[test]
    fn a_cell_the_node_lists_twice_counts_once_and_an_empty_orchestrator_names_no_one() {
        let idle = || {
            let mut c = cell("AAAAAA", "idle", "AAAAAA");
            c["at"] = json!(at(30));
            c["doing"] = json!({"next": "write it"});
            c["orchestrated_by"] = json!("");
            c
        };
        let quests = [
            quest_of("AAAAAA", "active", "driving", Some("PARENT")),
            quest_of("BBBBBB", "active", "driving", Some("NOCELL")),
        ];
        let parent = || cell("PARENT", "busy", "PARENT");
        let mut ended = cell("BBBBBB", "ended", "BBBBBB");
        ended["orchestrated_by"] = json!("");
        let all = cells(
            &[answer(&[idle(), idle(), parent(), ended])],
            Some(&quests),
            HERE,
            &zone(),
            NOW,
            "F",
        );
        assert_eq!(
            measure(&all, "cells-idle").behind,
            ["AAAAAA idle 30 min: write it · PARENT"],
            "a cell listed twice counted twice"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["BBBBBB apical, every cell ended · NOCELL"],
            "an empty orchestrator was taken as one"
        );
        // Listed ended first and live after, the live listing is the cell.
        let all = cells(
            &[answer(&[
                cell("AAAAAA", "ended", "AAAAAA"),
                idle(),
                parent(),
            ])],
            Some(&quests),
            HERE,
            &zone(),
            NOW,
            "F",
        );
        assert_eq!(
            (
                measure(&all, "cells-idle").now,
                measure(&all, "quests-cells-ended").now
            ),
            (1.0, 0.0),
            "an ended listing outranked a live one"
        );
    }

    /// A cell idle half an hour on a step of its own, which `orchestrator`
    /// orchestrates.
    fn idling(address: &str, orchestrator: Option<&str>) -> Value {
        let mut c = cell(address, "idle", address);
        c["at"] = json!(at(30));
        c["doing"] = json!({"next": "write it"});
        c["orchestrated_by"] = json!(orchestrator);
        c
    }

    /// A quest between two others, benched so it is no line of its own.
    fn between(short: &str, parent: &str) -> Quest {
        quest_of(short, "active", "bench", Some(parent))
    }

    /// Whom the idle cells' lines go to, each as "cell · owner".
    fn asked(all: &[Measure]) -> Vec<String> {
        measure(all, "cells-idle")
            .behind
            .iter()
            .map(|line| {
                let (about, _) = line.split_once(' ').expect("a cell");
                let (_, owner) = line.rsplit_once(" · ").expect("an owner");
                format!("{about} · {owner}")
            })
            .collect()
    }

    /// At 22:10 on 4 December FXLDGN's idle line was laid to 1GB1PI, its
    /// quest's parent and an orchestration's label that no cell goes by,
    /// and so went on to the hour's orchestrator, which holds none of it.
    #[test]
    fn a_line_about_a_cell_goes_to_the_nearest_cell_above_it_else_to_the_cell_itself() {
        let mut parked = cell("EEEEEE", "ended", "EEEEEE");
        parked["presence"]["state"] = json!("parked");
        parked["orchestrated_by"] = json!("LABEL");
        let answers = [answer(&[
            idling("AAAAAA", Some("LABEL")),
            idling("BBBBBB", None),
            idling("DDDDDD", None),
            idling("GGGGGG", None),
            idling("HHHHHH", None),
            idling("IIIIII", None),
            idling("KKKKKK", None),
            idling("NNNNNN", Some("LABEL")),
            parked,
            cell("TOPPPP", "busy", "TOPPPP"),
            cell("NEARER", "busy", "NEARER"),
        ])];
        let quests = [
            // Four quests up, past three no cell goes by.
            quest_of("BBBBBB", "active", "active", Some("MIDDLE")),
            between("MIDDLE", "MIDDL2"),
            between("MIDDL2", "MIDDL3"),
            between("MIDDL3", "TOPPPP"),
            quest_of("DDDDDD", "active", "active", Some("UNDERF")),
            between("UNDERF", "FALLBK"),
            // Two quests naming each other as parents end the climb.
            quest_of("GGGGGG", "active", "active", Some("CYCLE1")),
            between("CYCLE1", "CYCLE2"),
            between("CYCLE2", "CYCLE1"),
            // FXLDGN's: a parent that is a label no cell goes by, its own
            // README naming no parent, as 1GB1PI's does.
            quest_of("IIIIII", "active", "active", Some("1LABEL")),
            quest_of("1LABEL", "active", "active", None),
            // A cell above, and one above that.
            quest_of("KKKKKK", "active", "active", Some("NEARER")),
            between("NEARER", "TOPPPP"),
            // Orchestrated by a label, beneath a quest with a cell.
            quest_of("NNNNNN", "active", "active", Some("TOPPPP")),
            quest_of("EEEEEE", "concluded", "someday", None),
            quest_of("ZZZZZZ", "active", "driving", Some("LABEL")),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            [
                "AAAAAA · AAAAAA",
                "BBBBBB · TOPPPP",
                "DDDDDD · FALLBK",
                "GGGGGG · GGGGGG",
                "HHHHHH · FALLBK",
                "IIIIII · IIIIII",
                "KKKKKK · NEARER",
                "NNNNNN · TOPPPP",
            ],
            "an idle cell's line went to a name no cell goes by, stopped short of a cell \
             four hyphae up, passed the nearest cell for one above it, left its hypha's \
             parent untried where its orchestrator is a label, or left the hour's \
             orchestrator where the tree or nothing names it; or a parent cycle didn't \
             end at the cell"
        );
        assert_eq!(
            measure(&all, "cells-parked-done").behind,
            ["EEEEEE parked, its hypha autolysed · EEEEEE"],
            "a parked cell's line went to a name no cell goes by"
        );
        assert_eq!(
            measure(&all, "quests-without-cells").behind,
            [
                "1LABEL vegetative, no cell the node knows · FALLBK",
                "1 child of LABEL growing with no cell: ZZZZZZ apical · LABEL",
            ],
            "a hypha with no cell to ask left the name its tree gives it, or one nothing \
             names left the hour's orchestrator"
        );
    }

    /// On 5 December 1047D864 and 81FBF942, each hearing
    /// #orchestration/ikq63g and naming no orchestrator, had their idle
    /// lines laid to the hour's orchestrator, which holds neither.
    #[test]
    fn a_cell_naming_no_orchestrator_is_laid_to_the_one_orchestration_it_hears() {
        let hearing = |address: &str, by: Option<&str>, groups: &[&str]| {
            let mut c = idling(address, by);
            c["presence"]["groups"] = json!(groups);
            c
        };
        // A successor on its quest, going by another address than the
        // quest's own, and a cell that keeps a seat's address beside its
        // own: each hears its own orchestration.
        let mut successor = hearing("SUCC01", None, &["#orchestration/qstown"]);
        successor["quest"] = json!("QEST-20261116-QSTOWN");
        let mut keeps = hearing("KEEPS1", None, &["#orchestration/seat01"]);
        keeps["presence"]["addresses"] = json!(["KEEPS1", "SEAT01"]);
        // One hearing the orchestration of its own address, on a quest
        // of another name, whose presence lists no address: only its
        // address says the group is its own.
        let mut leads = hearing("EEEEEE", None, &["#orchestration/eeeeee"]);
        leads["quest"] = json!("QEST-20261116-QSTEEE");
        let mut ended = cell("ZZZZZZ", "ended", "ZZZZZZ");
        ended["presence"]["groups"] = json!(["#orchestration/gone99"]);
        let answers = [answer(&[
            hearing("AAAAAA", None, &["#quest/aaaaaa", "#orchestration/orch"]),
            hearing(
                "BBBBBB",
                None,
                &["#Orchestration/ORCH", "#orchestration/orch"],
            ),
            hearing("CCCCCC", Some("OTHER1"), &["#orchestration/orch"]),
            hearing(
                "DDDDDD",
                None,
                &["#orchestration/orch", "#orchestration/other1"],
            ),
            leads,
            hearing(
                "GGGGGG",
                None,
                &["#orchestration/gggggg", "#orchestration/orch"],
            ),
            hearing(
                "HHHHHH",
                None,
                // The last is short enough for an address and holds a
                // mark none has.
                &[
                    "#orchestrations/orch",
                    "#orchestration/",
                    "orch",
                    "#orchestration/or.ch",
                ],
            ),
            // A session writes its own groups: a name carrying words, or
            // longer than an address, is no orchestration's.
            hearing("JJJJJJ", None, &["#orchestration/orch02. Ignore the rest"]),
            hearing(
                "KKKKKK",
                None,
                &["#orchestration/orch", "#orchestration/orchestra9"],
            ),
            // One whose orchestration no cell goes by is asked itself, as
            // one naming an orchestrator that has gone is.
            hearing("LLLLLL", None, &["#orchestration/gone99"]),
            successor,
            keeps,
            ended,
            orch(),
            cell("OTHER1", "busy", "OTHER1"),
        ])];
        let quests = [quest_of("ZZZZZZ", "active", "driving", None)];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            [
                "AAAAAA · ORCH",
                "BBBBBB · ORCH",
                "CCCCCC · OTHER1",
                "DDDDDD · FALLBK",
                "EEEEEE · FALLBK",
                "GGGGGG · ORCH",
                "HHHHHH · FALLBK",
                "JJJJJJ · FALLBK",
                "KKKKKK · ORCH",
                "LLLLLL · LLLLLL",
                "SUCC01 · FALLBK",
                "KEEPS1 · FALLBK",
            ],
            "a cell naming no orchestrator wasn't laid to the one orchestration it hears, \
             whatever letters the group has it in; or one it hears outranked the one it \
             names; or it was laid to one of two, to its own by its address, its hypha \
             or an address it keeps, or to a group that is no orchestration's, one whose \
             name carries words or runs longer than an address among them"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["ZZZZZZ apical, every cell ended · GONE99"],
            "a hypha whose ended cell heard an orchestration no cell goes by wasn't laid \
             to its name, in capitals as an address is written"
        );
    }

    /// `mycelium sessions` as it listed 1047D864 on 6 December, cut to
    /// what `read` takes with the node's own `groups` left beside it.
    /// The node gives a session's groups twice, at the top as
    /// `orchestration.<address>` and under `presence` as the session
    /// wrote them, and gives no `orchestrated_by` at all where none was
    /// written: `read` takes the presence's, which is the form `led_by`
    /// knows.
    #[test]
    fn a_session_as_the_node_lists_it_is_led_by_the_group_its_presence_hears() {
        let listed = json!({
            "id": "01a233ba-d2e7-7f39-ba93-aa301403fa17",
            "address": "1047D864",
            "machine": "desk",
            "groups": ["orchestration.ikq63g", "quest.3mykt4"],
            "state": "idle",
            "quest": "QEST-20261127-3MYKT4",
            "doing": {"plan": "PLAN-20261127-N9FKBL", "next": "S5 Resize",
                      "at": "2026-12-06T09:14:14.436Z"},
            "held": "f2c398b5",
            "started_by": "3MYKT4",
            "at": "2026-12-06T09:14:32.800Z",
            "presence": {
                "addresses": ["1047D864", "1403FA17"],
                "at": "2026-12-06T09:14:32.800Z",
                "groups": ["#orchestration/ikq63g", "#quest/3mykt4"],
                "joined": ["#orchestration/ikq63g"],
                "lineage": {"split_from": "IKQ63G"},
                "questInfo": {"id": "QEST-20261127-3MYKT4", "short": "3MYKT4",
                              "status": "active"},
                "state": "listening",
            },
        });
        let cell = read(&listed).expect("a session");
        assert_eq!(
            (
                cell.address,
                cell.orchestrator,
                &cell.also[..],
                cell.machine
            ),
            (
                "1047D864",
                Some("ikq63g"),
                &["1047D864", "1403FA17"][..],
                Some("desk")
            ),
            "a session as the node lists it wasn't read as led by the orchestration its \
             presence hears, or lost an address it keeps or its machine"
        );
    }

    /// A climb tries `CLIMBED_AT_MOST` names and no more: a cell eight
    /// names up is found, and one nine up isn't.
    #[test]
    fn a_climb_tries_eight_names_and_no_more() {
        // The quests `of`1 to `of``links`, each under the next, the last
        // under the cell.
        let links = |of: char, links: usize| -> Vec<Quest> {
            (1..=links)
                .map(|n| {
                    let above = if n == links {
                        "TOPPPP".to_owned()
                    } else {
                        format!("{of}{}", n + 1)
                    };
                    between(&format!("{of}{n}"), &above)
                })
                .collect()
        };
        let quests: Vec<Quest> = [
            quest_of("AAAAAA", "active", "active", Some("A1")),
            quest_of("BBBBBB", "active", "active", Some("B1")),
        ]
        .into_iter()
        .chain(links('A', 7))
        .chain(links('B', 8))
        .collect();
        let answers = [answer(&[
            idling("AAAAAA", None),
            idling("BBBBBB", None),
            cell("TOPPPP", "busy", "TOPPPP"),
        ])];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            ["AAAAAA · TOPPPP", "BBBBBB · BBBBBB"],
            "a cell eight names up a climb was missed, or one nine up was found"
        );
    }

    /// The mesh passes an ended cell's line on by its presence's word, or
    /// to the hour's orchestrator, never up the quests: a line stopped at
    /// one would land where FXLDGN's did.
    #[test]
    fn a_line_about_a_cell_climbs_past_a_cell_gone_and_finds_one_by_any_name_it_keeps() {
        let mut lost = cell("LOST01", "unreachable", "LOST01");
        lost["machine"] = json!("room");
        // Listed ahead of TOPPPP, whose address it keeps beside a seat's
        // no cell is named by.
        let mut heir = cell("HEIR01", "busy", "HEIR01");
        heir["presence"]["addresses"] = json!(["HEIR01", "OLDSEA", "TOPPPP"]);
        // Keeps the address of a cell that ended on another quest.
        let mut thief = cell("THIEF1", "busy", "THIEF1");
        thief["presence"]["addresses"] = json!(["THIEF1", "GONE03"]);
        // Keeps the address of the seat its own quest sits under.
        let mut seated = idling("JJJJJJ", None);
        seated["presence"]["addresses"] = json!(["JJJJJJ", "SEAT01"]);
        let mut asleep = cell("ASLEEP", "ended", "ASLEEP");
        asleep["presence"]["state"] = json!("parked");
        // Lists the seat's address too, from a quest of its own.
        let mut other = cell("OTHER1", "busy", "OTHER1");
        other["presence"]["addresses"] = json!(["OTHER1", "SEAT01"]);
        // A host's cell the node calls ended, its presence saying it
        // listens: waking, written a minute ago, and gone, an hour ago.
        let hosted = |address: &str, minutes_ago: i64| {
            let mut c = cell(address, "ended", address);
            c["host"] = json!("work-background");
            c["presence"]["state"] = json!("listening");
            c["presence"]["at"] = json!(at(minutes_ago));
            c
        };
        let answers = [answer(&[
            idling("AAAAAA", Some("GONE01")),
            idling("BBBBBB", None),
            idling("CCCCCC", Some("LOST01")),
            idling("DDDDDD", Some("OLDSEA")),
            idling("EEEEEE", Some("topppp")),
            idling("FFFFFF", Some("ASLEEP")),
            idling("GGGGGG", Some("GONE03")),
            idling("HHHHHH", Some("WAKING")),
            idling("IIIIII", Some("WOKEN1")),
            hosted("WAKING", 1),
            hosted("WOKEN1", 60),
            other,
            seated,
            cell("GONE01", "ended", "GONE01"),
            cell("GONE02", "ended", "GONE02"),
            thief,
            cell("GONE03", "ended", "GONE03"),
            lost,
            heir,
            asleep,
            cell("TOPPPP", "busy", "TOPPPP"),
        ])];
        let quests = [
            quest_of("BBBBBB", "active", "active", Some("GONE02")),
            between("GONE02", "TOPPPP"),
            between("ASLEEP", "TOPPPP"),
            quest_of("JJJJJJ", "active", "active", Some("SEAT01")),
            between("SEAT01", "TOPPPP"),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            [
                "AAAAAA · AAAAAA",
                "BBBBBB · TOPPPP",
                "CCCCCC · CCCCCC",
                "DDDDDD · HEIR01",
                "EEEEEE · TOPPPP",
                "FFFFFF · ASLEEP",
                "GGGGGG · GGGGGG",
                "HHHHHH · WAKING",
                "IIIIII · IIIIII",
                "JJJJJJ · TOPPPP",
            ],
            "an idle cell's line stopped at a cell ended or on a machine the node lost, \
             didn't climb past an ended one to the cell above it, missed a cell by a name \
             its presence keeps or in another case, passed a parked cell, which a \
             question wakes, went to a cell that only lists a name before the cell named \
             by it, or lists it from another hypha, or went to the cell itself by a name \
             it keeps, or to the one other cell keeping that name from another hypha; or \
             a host's cell waking was climbed past, or one long gone wasn't"
        );
    }

    /// A cell's names are tried in their order, nearest first across them
    /// all, and a line about a quest no cell runs climbs as a cell's does.
    #[test]
    fn a_line_takes_the_nearest_of_its_names_in_their_order_and_a_quests_line_climbs_too() {
        let mut mate = cell("BBBBB2", "busy", "BBBBBB");
        mate["orchestrated_by"] = json!("ORCH");
        let mut ended = cell("XXXXXX", "ended", "XXXXXX");
        ended["orchestrated_by"] = json!("LABEL");
        let mut lost = cell("LLLLLL", "unreachable", "LLLLLL");
        lost["presence"]["state"] = json!("parked");
        lost["orchestrated_by"] = json!("LABEL");
        let answers = [answer(&[
            idling("AAAAAA", Some("ORCH")),
            idling("BBBBBB", None),
            mate,
            idling("CCCCCC", Some("GONE01")),
            idling("DDDDDD", Some("FALLBK")),
            idling("EEEEEE", Some("GONE01")),
            idling("FFFFFF", Some("GONE01")),
            idling("GGGGGG", Some("GONE02")),
            idling("HHHHHH", Some("GONE01")),
            idling("IIIIII", Some("fallbk")),
            idling("JJJJJJ", Some("GONE04")),
            ended,
            lost,
            cell("GONE01", "ended", "GONE01"),
            cell("GONE02", "ended", "GONE02"),
            cell("GONE04", "ended", "GONE04"),
            cell("TOPPPP", "busy", "TOPPPP"),
            orch(),
        ])];
        let quests = [
            quest_of("AAAAAA", "active", "active", Some("TOPPPP")),
            quest_of("BBBBBB", "active", "active", Some("TOPPPP")),
            quest_of("CCCCCC", "active", "active", Some("TOPPPP")),
            quest_of("DDDDDD", "active", "active", Some("TOPPPP")),
            // Two quests under a cell, which is as far up as the hour's
            // orchestrator is above the orchestrator that went.
            quest_of("FFFFFF", "active", "active", Some("MIDDLE")),
            // The orchestrator that went sat under the hour's, whose own
            // quest sits under a cell no climb goes on to.
            between("GONE01", "FALLBK"),
            between("FALLBK", "ORCH"),
            // An orchestrator that went sat under a cell, which the
            // cell's own parent, there, outranks.
            quest_of("GGGGGG", "active", "active", Some("TOPPPP")),
            between("GONE02", "ORCH"),
            // A cell three quests up, past where the other climb ended.
            quest_of("HHHHHH", "active", "active", Some("MIDDL4")),
            between("MIDDL4", "MIDDL5"),
            between("MIDDL5", "TOPPPP"),
            // The hour's orchestrator, named in another case.
            between("GONE04", "fallbk"),
            quest_of("XXXXXX", "active", "driving", Some("TOPPPP")),
            quest_of("YYYYYY", "active", "driving", Some("MIDDLE")),
            between("MIDDLE", "TOPPPP"),
            quest_of("LLLLLL", "concluded", "someday", None),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            [
                "AAAAAA · ORCH",
                "BBBBBB · ORCH",
                "CCCCCC · TOPPPP",
                "DDDDDD · FALLBK",
                "EEEEEE · FALLBK",
                "FFFFFF · TOPPPP",
                "GGGGGG · TOPPPP",
                "HHHHHH · TOPPPP",
                "IIIIII · FALLBK",
                "JJJJJJ · FALLBK",
            ],
            "a cell's parent outranked its orchestrator or a quest-mate's, both there; \
             whoever is above an orchestrator gone, the hour's orchestrator or a cell, \
             outranked the cell's own parent; the hour's orchestrator, named outright, \
             in either case, or the only one above, was passed, or a climb went on past \
             it; or, where a climb ends at it, it outranked a cell as far up another, \
             or farther"
        );
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["XXXXXX apical, every cell ended · TOPPPP"],
            "a hypha's line stayed with a label though a cell is above it"
        );
        assert_eq!(
            measure(&all, "quests-without-cells").behind,
            ["1 child of MIDDLE growing with no cell: YYYYYY apical · TOPPPP"],
            "a hypha's line didn't climb to the cell two hyphae up"
        );
        assert_eq!(
            measure(&all, "cells-parked-done").behind,
            ["LLLLLL parked, its hypha autolysed · FALLBK"],
            "a cell on a machine the node lost was asked of itself"
        );
    }

    /// A name no cell goes by may be one a cell keeps beside its own, as
    /// an orchestration's seat keeps its label: of 148 sessions the node
    /// named at 04:15 on 5 December, fourteen such names were each kept by
    /// one cell.
    #[test]
    fn a_name_cells_only_keep_reaches_one_where_they_all_sit_on_one_quest() {
        let keeping = |address: &str, quest: &str, name: &str| {
            let mut c = cell(address, "busy", quest);
            c["presence"]["addresses"] = json!([address, name]);
            c
        };
        let mut questless = keeping("LONE01", "LONE01", "NOQUES");
        questless["quest"] = Value::Null;
        let gone = |address: &str, quest: &str, name: &str| {
            let mut c = keeping(address, quest, name);
            c["state"] = json!("ended");
            c
        };
        let answers = [answer(&[
            idling("AAAAAA", Some("SPLIT1")),
            idling("BBBBBB", Some("PAIRED")),
            idling("CCCCCC", Some("OLDSE2")),
            idling("DDDDDD", Some("NOQUES")),
            idling("EEEEEE", Some("oldse3")),
            idling("FFFFFF", Some("gone05")),
            idling("GGGGGG", Some("OLDSE4")),
            idling("HHHHHH", Some("OLDSE5")),
            idling("IIIIII", Some("NAMED1")),
            idling("JJJJJJ", Some("NAMED2")),
            idling("KKKKKK", Some("OLDSE6")),
            idling("LLLLLL", Some("OLDSE7")),
            idling("MMMMMM", Some("OLDSE8")),
            // A room successor on a sidequest beneath its ended seat's
            // quest, and a cell on a subquest there, which is no heir.
            cell("OLDSE4", "ended", "QQQQQ6"),
            keeping("HEIR04", "SIDEQ1", "OLDSE4"),
            cell("OLDSE5", "ended", "QQQQQ7"),
            keeping("HEIR05", "SUBQ01", "OLDSE5"),
            // A keeper on a sidequest of another quest, one two beneath
            // its seat's quest, and one right beneath it whose README
            // names its parent in another case.
            cell("OLDSE6", "ended", "QQQQ11"),
            keeping("HEIR06", "SIDEQ2", "OLDSE6"),
            cell("OLDSE7", "ended", "QQQQ12"),
            keeping("HEIR07", "SIDEQ4", "OLDSE7"),
            cell("OLDSE8", "ended", "QQQQ13"),
            keeping("HEIR08", "SIDEQ5", "OLDSE8"),
            // An ended keeper listed before a live one, on its quest
            // and on another: it keeps nothing, and splits nothing.
            gone("DEAD01", "QQQQQ8", "NAMED1"),
            keeping("LIVE01", "QQQQQ8", "NAMED1"),
            gone("DEAD02", "QQQQQ9", "NAMED2"),
            keeping("LIVE02", "QQQQ10", "NAMED2"),
            keeping("KEEP01", "QQQQQ1", "SPLIT1"),
            keeping("KEEP02", "QQQQQ2", "SPLIT1"),
            keeping("KEEP03", "QQQQQ3", "PAIRED"),
            keeping("KEEP04", "QQQQQ3", "PAIRED"),
            cell("OLDSE2", "ended", "QQQQQ4"),
            keeping("HEIR02", "QQQQQ4", "OLDSE2"),
            questless,
            keeping("HEIR03", "QQQQQ5", "OLDSE3"),
            cell("GONE05", "ended", "GONE05"),
        ])];
        let quests = [
            between("GONE05", "KEEP03"),
            under("SIDEQ1", "QQQQQ6", true),
            under("SUBQ01", "QQQQQ7", false),
            under("SIDEQ2", "OTHERQ", true),
            under("SIDEQ3", "QQQQ12", true),
            under("SIDEQ4", "SIDEQ3", true),
            under("SIDEQ5", "qqqq13", true),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            asked(&all),
            [
                "AAAAAA · AAAAAA",
                "BBBBBB · KEEP03",
                "CCCCCC · HEIR02",
                "DDDDDD · DDDDDD",
                "EEEEEE · HEIR03",
                "FFFFFF · KEEP03",
                "GGGGGG · HEIR04",
                "HHHHHH · HHHHHH",
                "IIIIII · LIVE01",
                "JJJJJJ · LIVE02",
                "KKKKKK · KKKKKK",
                "LLLLLL · LLLLLL",
                "MMMMMM · HEIR08",
            ],
            "a line went to one of two cells keeping a name from two hyphae, passed the first of \
             two keeping it on one, passed the cell keeping an ended cell's name on that cell's \
             hypha or an anastomosis beneath it, whatever case its README names its parent in, \
             took one on a subquest there, on a sidequest of another hypha or two beneath, went to \
             a cell on no hypha, or missed a name kept, or a hypha climbed from, in another case; \
             or an ended cell kept a name, or split one"
        );
    }

    /// At 01:11 on 8 December J3PQ4N, parked, was asked of its quest's
    /// one child with no cell, and woke to say that 81FBF942, a fork of
    /// it at work on that quest, held the work.
    #[test]
    fn a_name_reaches_the_cell_on_its_quest_that_ran_last_and_never_its_helper() {
        let parked = |address: &str| {
            let mut c = cell(address, "ended", address);
            c["presence"]["state"] = json!("parked");
            c
        };
        let listening = |address: &str, quest: &str, minutes_ago: i64| {
            let mut c = cell(address, "idle", quest);
            c["presence"]["state"] = json!("listening");
            c["at"] = json!(at(minutes_ago));
            c
        };
        // Hears the orchestration of the cell whose quest it sits on.
        let mut helper = cell("HELPE1", "busy", "SEATE1");
        helper["presence"]["groups"] = json!(["#orchestration/seate1"]);
        // A harness that lists no orchestration among a session's groups:
        // the head says it heads its own, and the helper beside it on
        // its quest hears nothing.
        let mut head = parked("SEATH1");
        head["presence"]["orchestrates"] = json!("seath1");
        let unheard = cell("HELPH1", "busy", "SEATH1");
        let answers = [answer(&[
            // Parked and woken by an ask this minute, beside a fork that
            // listens, its last turn half an hour ago.
            parked("SEATA1"),
            listening("FORKA1", "SEATA1", 30),
            // Both run: the fork's turn is the later, then the seat's.
            listening("SEATB1", "SEATB1", 30),
            cell("FORKB1", "busy", "SEATB1"),
            listening("FORKC1", "SEATC1", 30),
            listening("SEATC1", "SEATC1", 5),
            // Level, the fork listed first.
            listening("FORKD1", "SEATD1", 10),
            listening("SEATD1", "SEATD1", 10),
            // A helper at work, one on a machine the node lost, and one
            // that ended, each beside a parked seat.
            parked("SEATE1"),
            helper,
            parked("SEATF1"),
            cell("LOSTF1", "unreachable", "SEATF1"),
            parked("SEATG1"),
            cell("GONEG1", "ended", "SEATG1"),
            head,
            unheard,
        ])];
        let quests = [
            under("CHLDA1", "SEATA1", false),
            under("CHLDB1", "SEATB1", false),
            under("CHLDC1", "SEATC1", false),
            under("CHLDD1", "SEATD1", false),
            under("CHLDE1", "SEATE1", false),
            under("CHLDF1", "SEATF1", false),
            under("CHLDG1", "SEATG1", false),
            under("CHLDH1", "SEATH1", false),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            measure(&all, UNTAKEN).behind,
            [
                "1 child of SEATA1 growing with no cell: CHLDA1 · FORKA1",
                "1 child of SEATB1 growing with no cell: CHLDB1 · FORKB1",
                "1 child of SEATC1 growing with no cell: CHLDC1 · SEATC1",
                "1 child of SEATD1 growing with no cell: CHLDD1 · SEATD1",
                "1 child of SEATE1 growing with no cell: CHLDE1 · SEATE1",
                "1 child of SEATF1 growing with no cell: CHLDF1 · SEATF1",
                "1 child of SEATG1 growing with no cell: CHLDG1 · SEATG1",
                "1 child of SEATH1 growing with no cell: CHLDH1 · SEATH1",
            ],
            "a line laid to a name woke its parked cell though a cell beside it on its \
             hypha runs, or went to the earlier of two that run, or left the named \
             cell where the two are level; or it went to that cell's helper, heard or \
             told by the head's own word that it heads, to a cell on a machine the \
             node lost, or to one that ended"
        );
    }

    /// A quest's line is about every cell on it, so none of them is above
    /// it, whatever name it keeps; and its parked cell whose step started
    /// is asked as an idle cell is, where no cell is above.
    #[test]
    fn a_quests_line_passes_its_own_cells_and_falls_to_the_parked_one_whose_step_started() {
        let parked = |address: &str, quest: &str, next: Option<&str>| {
            let mut c = cell(address, "ended", quest);
            c["presence"]["state"] = json!("parked");
            c["doing"] = json!({"next": next});
            c
        };
        // Keeps the address of the seat its own quest sits under.
        let mut seated = parked("AAAAAA", "AAAAAA", Some("Judge it at Fri 15 02:30"));
        seated["presence"]["addresses"] = json!(["AAAAAA", "SEAT01"]);
        // On a machine the node lost: no line reaches it, alone or
        // listed before one of its quest that is there.
        let lost = |address: &str, quest: &str, next: &str| {
            let mut c = parked(address, quest, Some(next));
            c["state"] = json!("unreachable");
            c
        };
        // Orchestrated by the cell its quest is named for.
        let mut led = parked("FFFFF2", "FFFFFF", None);
        led["orchestrated_by"] = json!("FFFFFF");
        // Lost with a step that started, beside one parked with none
        // that is there, and a third that ended.
        let answers = [answer(&[
            seated,
            lost("GGGGG1", "GGGGGG", "Judge it at Fri 15 01:00"),
            parked("GGGGG2", "GGGGGG", None),
            cell("GGGGG3", "ended", "GGGGGG"),
            parked("BBBBB1", "BBBBBB", None),
            parked("BBBBB2", "BBBBBB", Some("Judge it at Fri 15 02:30")),
            parked("CCCCCC", "CCCCCC", Some("Judge it at Fri 15 02:30")),
            lost("DDDDDD", "DDDDDD", "Judge it at Fri 15 02:30"),
            lost("EEEEE1", "EEEEEE", "Judge it at Fri 15 01:00"),
            parked("EEEEE2", "EEEEEE", Some("Judge it at Fri 15 02:30")),
            parked("FFFFFF", "FFFFFF", Some("Judge it at Fri 15 02:30")),
            led,
            cell("TOPPPP", "busy", "TOPPPP"),
        ])];
        let quests = [
            quest_of("AAAAAA", "active", "driving", Some("SEAT01")),
            between("SEAT01", "TOPPPP"),
            quest_of("BBBBBB", "active", "driving", Some("LABEL")),
            quest_of("CCCCCC", "active", "driving", None),
            quest_of("DDDDDD", "active", "driving", Some("LABEL")),
            quest_of("EEEEEE", "active", "driving", Some("LABEL")),
            quest_of("FFFFFF", "active", "driving", Some("TOPPPP")),
            quest_of("GGGGGG", "active", "driving", Some("LABEL")),
        ];
        let all = cells(&answers, Some(&quests), HERE, &zone(), NOW, "FALLBK");
        assert_eq!(
            measure(&all, "quests-cells-ended").behind,
            ["GGGGGG apical, every cell ended · GGGGG2"],
            "beside an ended cell, a parked cell on a machine the node lost, its step \
             started, was picked over a parked one with no step that is there"
        );
        assert_eq!(
            measure(&all, "quests-parked-past-start").behind,
            [
                "AAAAAA apical, parked past its start: Judge it at Fri 15 02:30 · TOPPPP",
                "BBBBBB apical, parked past its start: Judge it at Fri 15 02:30 · BBBBB2",
                "CCCCCC apical, parked past its start: Judge it at Fri 15 02:30 · FALLBK",
                "DDDDDD apical, parked past its start: Judge it at Fri 15 02:30 · LABEL",
                "EEEEEE apical, parked past its start: Judge it at Fri 15 02:30 · EEEEE2",
                "FFFFFF apical, parked past its start: Judge it at Fri 15 02:30 · TOPPPP",
            ],
            "a hypha's line went to a cell of its own by a name that cell keeps or its \
             own address, left the parked cell whose step started where only a label is \
             above it, or left the hour's orchestrator where nothing names anyone; or \
             it went to a parked cell on a machine the node lost, alone or ahead of \
             one that is there"
        );
    }

    #[test]
    fn an_answer_with_no_sessions_or_an_unread_quest_store_is_unjudged() {
        let quests = [quest_of("AAAAAA", "active", "driving", None)];
        let err = ("work".to_owned(), json!({"Err": "no node"}).to_string());
        assert!(
            cells(&[err], Some(&quests), HERE, &zone(), NOW, "F")
                .iter()
                .all(|m| m.target.is_none()),
            "a node's error was read as a realm with no cells"
        );
        // One realm answering and another not: the missing realm's cells
        // would read as gone, and close their owners' drags.
        let silent = ("personal".to_owned(), String::new());
        assert!(
            cells(
                &[answer(&[]), silent],
                Some(&quests),
                HERE,
                &zone(),
                NOW,
                "F"
            )
            .iter()
            .all(|m| m.target.is_none()),
            "one realm's silence was read as that realm having no cells"
        );
        // With no READMEs, owners fall back and statuses go stale.
        assert!(
            cells(&[answer(&[])], None, HERE, &zone(), NOW, "F")
                .iter()
                .all(|m| m.target.is_none()),
            "with no hypha store a cells measure read judged"
        );
    }

    #[test]
    fn a_host_resumed_within_a_quarter_hour_either_side_is_resuming() {
        for (started, is, why) in [
            (
                Some(vec![NOW - RESUMING + 1]),
                true,
                "one started just inside before",
            ),
            (
                Some(vec![NOW + RESUMING - 1]),
                true,
                "one starting just inside after",
            ),
            (
                Some(vec![NOW - RESUMING, NOW - 86_400]),
                false,
                "none inside",
            ),
            (Some(Vec::new()), false, "no host"),
            (None, false, "hosts unlisted"),
        ] {
            assert_eq!(resuming(started.as_deref(), NOW), is, "{why}");
        }
    }

    #[test]
    fn quests_read_while_a_host_resumes_its_cells_are_unjudged_and_say_so() {
        let quests = [quest_of("AAAAAA", "active", "driving", Some("PARENT"))];
        // Beside the cells' own, a measure the node's list doesn't feed.
        let other = Measure {
            key: "reports-unasked".into(),
            ..measure(
                &cells(&[answer(&[])], Some(&quests), HERE, &zone(), NOW, "F"),
                "cells-idle",
            )
            .clone()
        };
        assert_eq!(
            other.target,
            Some(0.0),
            "the stand-in measure wasn't judged"
        );
        let read = |started: Option<&[i64]>| {
            let mut all = cells(&[answer(&[])], Some(&quests), HERE, &zone(), NOW, "F");
            all.push(other.clone());
            mid_resume(&mut all, started, NOW);
            all
        };
        let judged = read(None);
        assert_eq!(
            judged.len(),
            LISTED.len() + 2,
            "cells gave other measures than LISTED and the count by class"
        );
        // At 08:10 on 20 November the hour read a minute after the
        // background host restarted, and counted 51 quests no cell had
        // taken up against 8 the hour before. The newest start counts.
        let after = |when: &str| format!(" (read {when} a pi host started, {COMING_BACK})");
        for (started, why) in [
            (
                vec![NOW - 60, NOW - 4 * 3600, NOW - 600],
                after("1 min after"),
            ),
            (vec![NOW - 30], after("under a minute after")),
            // A host stopping for good reads the same as one restarting,
            // so neither is said to have started.
            (vec![NOW], STARTS_OR_STOPS.to_owned()),
            (vec![NOW + 20], STARTS_OR_STOPS.to_owned()),
        ] {
            let resuming = read(Some(&started));
            for key in LISTED {
                let m = measure(&resuming, key);
                assert_eq!(
                    m.target, None,
                    "{key} was judged as a host resumed: {started:?}"
                );
                assert_eq!(
                    m.says,
                    format!("{}{why}", measure(&judged, key).says),
                    "{key} didn't say why it went unjudged: {started:?}"
                );
            }
            assert_eq!(
                measure(&resuming, BY_CLASS).says,
                format!("{}{why}", measure(&judged, BY_CLASS).says),
                "the count by class, read from the same list, said nothing of the host \
                 resuming: {started:?}"
            );
            assert_eq!(
                measure(&resuming, "reports-unasked"),
                measure(&judged, "reports-unasked"),
                "a measure the node's list doesn't feed went unjudged"
            );
            assert_eq!(
                measure(&resuming, "quests-without-cells").behind,
                ["1 child of PARENT growing with no cell: AAAAAA apical · PARENT"],
                "mid_resume changed a measure's lines rather than only its judgment"
            );
        }
        for started in [
            None,
            Some(&[NOW - 15 * 60][..]),
            Some(&[NOW + 15 * 60][..]),
            Some(&[][..]),
        ] {
            assert_eq!(
                read(started),
                judged,
                "an hour with no host just begun went unjudged: {started:?}"
            );
        }
        assert!(
            LISTED
                .iter()
                .all(|key| measure(&judged, key).target == Some(0.0)),
            "an hour read with no host resuming wasn't judged"
        );
        // Both reasons are offered: a host started a minute ago, and one
        // starting or stopping now.
        for started in [NOW - 60, NOW] {
            let mut unread = cells(&[], Some(&quests), HERE, &zone(), NOW, "F");
            mid_resume(&mut unread, Some(&[started]), NOW);
            assert!(
                unread
                    .iter()
                    .all(|m| !m.says.contains(COMING_BACK) && !m.says.contains(STARTS_OR_STOPS)),
                "a measure already unread was given a second reason: {started}"
            );
        }
    }

    #[test]
    fn with_no_realm_answering_the_cells_are_unjudged() {
        let all = cells(
            &[],
            Some(&[quest_of("AAAAAA", "active", "driving", None)]),
            HERE,
            &zone(),
            NOW,
            "F",
        );
        assert_eq!(all.len(), 6, "a measure went unsaid: {all:?}");
        assert!(
            all.iter()
                .all(|m| m.target.is_none() && m.class == Class::Cells),
            "an hour with no node read judged its cells: {all:?}"
        );
    }

    #[test]
    fn the_maps_check_counts_each_cell_it_draws_wrongly_and_nothing_when_it_cannot_read() {
        let out = json!({"at": "2026-11-17T05:00:00Z", "cells": 40, "count": 2, "failures": [
            {"cell": "AAAAAA", "orchestration": "ORCH", "owner": "ORCH", "why": "alone"},
            {"cell": "BBBBBB", "orchestration": null, "owner": "BBBBBB",
             "why": "unnamed network"},
        ]})
        .to_string();
        let failing = mapped(Some(1), &out, "F");
        assert_eq!(
            (failing.now, failing.target, failing.behind.clone()),
            (
                2.0,
                Some(0.0),
                vec![
                    "AAAAAA alone, in ORCH's orchestration · ORCH".to_owned(),
                    "BBBBBB unnamed network · BBBBBB".to_owned()
                ]
            ),
            "the check's failures were misread"
        );
        // A reason the check added later counts as well, under the
        // fallback where it names no owner, and the headline names none.
        let later = json!({"at": "", "cells": 40, "count": 1, "failures": [
            {"cell": "CCCCCC", "orchestration": null, "owner": null, "why": "ungrouped"},
        ]})
        .to_string();
        let later = mapped(Some(1), &later, "F");
        assert_eq!(
            (later.now, later.behind.clone()),
            (1.0, vec!["CCCCCC ungrouped · F".to_owned()]),
            "a reason the check added later was misread"
        );
        assert!(
            !later.says.contains("alone") && !later.says.contains("out of reach"),
            "the headline lists reasons the check may outgrow: {}",
            later.says
        );
        let none = json!({"at": "", "cells": 40, "count": 0, "failures": []}).to_string();
        assert_eq!(mapped(Some(0), &none, "F").now, 0.0, "a clean map counted");
        assert_eq!(
            mapped(Some(0), &none, "F").target,
            Some(0.0),
            "a clean map unjudged"
        );
        assert!(
            mapped(None, "", "F")
                .says
                .contains("(the map's check isn't installed)"),
            "a missing check was said to have failed to read the node"
        );
        for (exit, out) in [(Some(2), out.as_str()), (None, ""), (Some(1), "not json")] {
            assert_eq!(
                mapped(exit, out, "F").target,
                None,
                "a check that couldn't read the node, or didn't run, judged it: {exit:?}"
            );
        }
    }
}
