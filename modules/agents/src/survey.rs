//! The realm as the places of Networks, Machines, Health and Footprint
//! read it: the node's machine and network records, every cell with how
//! it stands, and what each machine and network holds of them. One
//! reading, so a count on a machine's row, on its page and in Health is
//! the same count.
//!
//! A cell's standing is judged once, by `standing.rs`'s one rule, and
//! handed in here by its word, so nothing in these places judges it
//! again. It is a plain view, each field a record or a figure as its
//! source says it, so a place is a pure function of it and its cases run
//! from the contract's realm with no daemon behind them.
//!
//! Long because it is that one reading: a count read here in two files
//! could come to be read two ways, and its cases stand beside the
//! fields they hold.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::Value;

use crate::address;
use crate::called::Called;
use crate::clock;
use crate::health::Signs;
use crate::own_cost;
use crate::rent::Rent;
use crate::said::Said;
use crate::spoken::Spoken;
use crate::standing::{STANDINGS, Standing};
use crate::tally::Tally;

/// A cell as these places read it: its address, as its presence wrote
/// it and so compared by its capitals alone, pi's id for its session,
/// the machine it runs on and how it stands, by the one judgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell<'a> {
    pub address: &'a str,
    /// What its row is called.
    pub name: &'a str,
    pub session: &'a str,
    pub machine: &'a str,
    pub standing: Standing,
    /// The trees it works in, as its presence lists them, each naming
    /// its repository by the harness's key; no list where it says none.
    pub trees: &'a Value,
    /// What its own harness says it used, as its presence carries it,
    /// which a sum reads what its own calls cost from (`own_cost.rs`);
    /// nothing where it says none.
    pub usage: &'a Value,
}

/// The trees of a cell that says none.
pub const NO_TREES: &Value = &Value::Null;

/// The usage of a cell that says none.
pub const NO_USAGE: &Value = &Value::Null;

impl Cell<'_> {
    /// Whether it still stands anywhere: an ended cell is held by no
    /// machine and counted in no network.
    #[must_use]
    pub fn lives(&self) -> bool {
        self.standing.lives()
    }
}

/// What a session's control group holds of its machine, as the kernel
/// counts it: processors busy, as cores, and memory, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
pub struct Hold {
    pub cores: f64,
    pub memory: u64,
}

/// What the agents' slice takes of a machine: its memory, in bytes,
/// and the processors it keeps busy, as cores, once two readings of it
/// say them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slice {
    pub cores: Option<f64>,
    pub memory: u64,
}

impl From<Hold> for Slice {
    fn from(hold: Hold) -> Self {
        let cores = Some(hold.cores);
        let memory = hold.memory;
        Self { cores, memory }
    }
}

/// How spend-watch's collection stands for a thing with no figure of
/// its own to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpendSeen {
    /// Read, and shown: a thing it says nothing of spent none.
    Read,
    /// No day was read: the collection isn't there, is the one a watch
    /// on hold writes, or holds no cut by session. What a thing spent
    /// is unread. None is a figure, said only of a day that was read.
    Unread,
    /// The screen is shared, whatever was read: no amount is said, and
    /// none is an amount, a false one there.
    Hidden,
}

/// The realm, as last heard.
pub struct Survey<'a> {
    /// The places' words.
    pub spoken: &'a Spoken,
    /// Agents' own words, which a count of cells is said in (tally.rs).
    pub words: &'a Said,
    /// The node's `machine` records.
    pub machines: Vec<&'a Value>,
    /// The node's `network` records.
    pub networks: Vec<&'a Value>,
    /// Every cell, ended ones too, in the one order cells keep.
    pub cells: &'a [Cell<'a>],
    /// What each session's control group holds, by pi's id for it, where
    /// something read it.
    pub holds: &'a HashMap<String, Hold>,
    /// What the agents' slice holds of a machine, by the machine's name,
    /// where something read it: this machine's own reader, or the
    /// machine's node in its record (`machine_uses.rs`).
    pub slices: &'a HashMap<String, Slice>,
    /// What the machines rented for the work cost; none where
    /// spend-watch says none, or none that is a reading of now.
    pub rent: Option<Rent<'a>>,
    /// Spend-watch's notes on rent it holds that is no reading of now,
    /// which say why no figure of it is said while spend-watch still
    /// runs; none where it holds no rent, or holds a reading of now.
    pub rent_lapsed: Option<Vec<String>>,
    /// The machines the rent spend-watch holds lists, a reading of now
    /// or not: one it last listed was rented, which Idle minds while
    /// the figures can't be read. None where it says nothing of which
    /// are rented (rent.rs's `listed`).
    pub rent_listed: Option<Vec<&'a str>>,
    /// How spend-watch's collection stands, which says what a thing
    /// with no figure of its own says of what it spent.
    pub spend_seen: SpendSeen,
    /// Spend-watch's books of spans, today's among them, the cells they
    /// are trusted to leave out for having spent nothing and whom they
    /// name each cell by (`spend_book.rs`).
    pub spans: crate::spend_spans::Book<'a>,
    /// Landed's records as its place lists them (landed.rs), which a
    /// page's Landed lists its own of; read when a page first asks.
    pub landings: &'a dyn Fn() -> Arc<Vec<Value>>,
    /// The acts an orchestration has today, by its lead's address, as
    /// its row in the tree offers them.
    pub acts_of: &'a dyn Fn(&str) -> Vec<Value>,
    /// The closed orchestrators' records (closed.rs), the one last live
    /// first.
    pub closed: &'a [Value],
    /// The busy share of the reached machines' processors at each of
    /// the last readings kept, at least five seconds apart, the newest
    /// last; none kept draws no line.
    pub busy_shares: &'a [f64],
    /// When the node was first heard to say a machine stopped or
    /// released, in milliseconds since 1970, by the machine's name:
    /// what rent's last sample is weighed against (rent.rs's
    /// `node_runs`).
    pub stopped: &'a HashMap<String, i64>,
    /// What Health's checks read from beyond these records.
    pub signs: &'a Signs<'a>,
    /// The realm's map, where the daemon is told of one.
    pub map: Option<&'a str>,
    /// Now, in milliseconds since 1970.
    pub now: i64,
    /// Where each of `cells` stands in that list, by its address, found
    /// once when first asked: leave it empty, and never change `cells`
    /// after asking.
    pub found: OnceCell<HashMap<String, usize>>,
    /// What each of `machines` is said as (called.rs), read of them
    /// all when first asked: leave it empty, as `found` is.
    pub called: OnceCell<Called>,
}

impl<'a> Survey<'a> {
    /// What the machine going by `name` is said as: the name its node
    /// says a person can say, where that names it alone, else `name`.
    #[must_use]
    pub fn called<'n>(&'n self, name: &'n str) -> &'n str {
        self.names().said(name)
    }

    /// The name of the machine going by `name` that its row doesn't
    /// say and is still found by (the row's `keywords`): its whole one
    /// where it is said as called, and what it is called where another
    /// is called alike.
    #[must_use]
    pub fn found_by<'n>(&'n self, name: &'n str) -> Option<&'n str> {
        self.names().found_by(name)
    }

    /// What the machine going by `name` is called where it is said
    /// whole since another goes by that name too.
    #[must_use]
    pub fn shared(&self, name: &str) -> Option<&str> {
        self.names().shared(name)
    }

    fn names(&self) -> &Called {
        self.called.get_or_init(|| Called::among(&self.machines))
    }

    /// The machine going by `name`, as the node last said it.
    #[must_use]
    pub fn machine(&self, name: &str) -> Option<&'a Value> {
        self.machines
            .iter()
            .copied()
            .find(|one| name_of(one) == name)
    }

    /// The network going by `name`, as the node last said it.
    #[must_use]
    pub fn network(&self, name: &str) -> Option<&'a Value> {
        self.networks
            .iter()
            .copied()
            .find(|one| name_of(one) == name)
    }

    /// The living cells a machine holds, in the one order.
    #[must_use]
    pub fn held_by(&self, machine: &str) -> Vec<&'a Cell<'a>> {
        self.cells
            .iter()
            .filter(|cell| cell.lives() && cell.machine == machine)
            .collect()
    }

    /// The living cells of a network, in the one order, each once: those
    /// its record names that are cells here, so a receptor it names, or a
    /// cell the node knows a beat before this daemon does, counts as none.
    #[must_use]
    pub fn cells_of(&self, network: &Value) -> Vec<&'a Cell<'a>> {
        // Each named cell is found by its address rather than every cell
        // asked of every network, which at 5,000 cells in 1,000 networks
        // was five million askings a making.
        let found = self.found.get_or_init(|| {
            let mut found = HashMap::new();
            for (at, cell) in self.cells.iter().enumerate() {
                // The first kept: the ended stand last, so a living cell
                // is found before an ended one that went by its address.
                // By its capitals, as a network's record is asked: a
                // presence writes its own address however it likes.
                found.entry(address::capitals(cell.address)).or_insert(at);
            }
            found
        });
        let at: HashSet<usize> = network["cells"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(|named| found.get(&address::capitals(named)).copied())
            .collect();
        let mut at: Vec<usize> = at.into_iter().collect();
        at.sort_unstable();
        at.into_iter()
            .map(|at| &self.cells[at])
            .filter(|cell| cell.lives())
            .collect()
    }

    /// What each of `cells` spent today, the costliest first, with
    /// whether that is an estimate; one that spent nothing is left out,
    /// as is each session after the first of a quest read by that
    /// quest, whose figure is all of theirs. A cell the book says no
    /// figure of is listed by what its own harness says its calls cost
    /// (`own_cost.rs`), an estimate and a floor, as the page's sum
    /// counts it: never on a shared screen, and only where the cell's
    /// own page lets its harness speak (`Book::unread`).
    #[must_use]
    pub fn costliest(&self, cells: &[&'a Cell<'a>]) -> Vec<(&'a Cell<'a>, f64, bool)> {
        let mut said = std::collections::HashSet::new();
        let own = |cell: &Cell| {
            let shown = self.spend_seen != SpendSeen::Hidden;
            let unread = shown && self.spans.unread(cell.session, own_cost::TODAY);
            let floor = || own_cost::floor(cell.usage, own_cost::TODAY, self.now);
            unread.then(floor).flatten().map(|cost| (cost, true))
        };
        let spent = cells.iter().filter_map(|cell| {
            let quest = self.spans.quest(cell.session);
            if quest.is_some_and(|quest| !said.insert(quest)) {
                return None;
            }
            // A figure under nothing is none the watch counted.
            let figure = self.spans.figure(cell.session, "today");
            let figure = figure.filter(|(spent, _)| *spent >= 0.0);
            let (dollars, estimated) = figure.or_else(|| own(cell))?;
            (dollars >= 0.005).then_some((*cell, dollars, estimated))
        });
        let mut spent: Vec<(&Cell, f64, bool)> = spent.collect();
        spent.sort_by(|one, other| {
            let by_cost = other.1.partial_cmp(&one.1);
            by_cost
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(one.0.address.cmp(other.0.address))
        });
        spent
    }

    /// How many processors the machines the node reaches have busy, the
    /// share of theirs that is, and how many they have; none while any
    /// of them is unmeasured, or the node reaches none.
    #[must_use]
    pub fn cores_busy(&self) -> Option<(f64, f64, u64)> {
        let reached = || self.machines.iter().copied().filter(|one| reached(one));
        let (busy, share) = busy_among(reached())?;
        Some((busy, share, reached().map(cores).sum()))
    }

    /// Whether `machine` may be rented, by all that is held of rent: the
    /// node says it lent, rent lists or last listed it whatever the
    /// node's record says, or rent says nothing of which machines are
    /// rented, when none is ruled out. Idle's amount and a machine's own
    /// page both ask this, so the two never say otherwise of one
    /// machine.
    #[must_use]
    pub fn rentable(&self, machine: &Value) -> bool {
        let listed = self.rent_listed.as_ref();
        lent(machine) || listed.is_none_or(|listed| listed.contains(&name_of(machine)))
    }

    /// The networks listed: every one but the machines' own, which is
    /// Machines' part.
    #[must_use]
    pub fn listed(&self) -> Vec<&'a Value> {
        self.networks
            .iter()
            .copied()
            .filter(|network| network["shape"] != "machines")
            .collect()
    }

    /// The listed networks a cell is in.
    #[must_use]
    pub fn networks_of(&self, cell: &Cell) -> Vec<&'a Value> {
        self.listed()
            .into_iter()
            .filter(|network| {
                self.cells_of(network)
                    .iter()
                    .any(|one| one.address == cell.address)
            })
            .collect()
    }
}

/// How `cells` stand, counted.
#[must_use]
pub fn tally(cells: &[&Cell]) -> Tally {
    Tally::standing(cells.iter().map(|cell| cell.standing))
}

/// Whether a list is at rest: none of its cells needs Joel, is stuck or
/// moves.
#[must_use]
pub fn rests(tally: &Tally) -> bool {
    let astir = [Standing::Needs, Standing::Stuck, Standing::Moving];
    astir.into_iter().all(|stands| tally.count(stands) == 0)
}

/// The worst any living cell of a list stands, or none where it has none.
#[must_use]
pub fn worst(tally: &Tally) -> Option<Standing> {
    let live = STANDINGS.into_iter().filter(|stands| stands.lives());
    live.into_iter().find(|stands| tally.count(*stands) > 0)
}

/// The strip a list's row draws, or none where it has no living cell.
#[must_use]
pub fn strip(tally: &Tally) -> Option<Value> {
    (tally.live() > 0).then(|| tally.strip())
}

/// A record's name, or nothing where it says none.
#[must_use]
pub fn name_of(record: &Value) -> &str {
    record["name"].as_str().unwrap_or_default()
}

/// Whether the node reaches a machine now: one it says is out of reach,
/// or stopped on purpose, takes no work and measures nothing.
#[must_use]
pub fn reached(machine: &Value) -> bool {
    !matches!(
        machine["state"].as_str(),
        Some("unreachable" | "stopped" | "released")
    )
}

/// Whether the node says a machine runs: yes of one it reaches, no of
/// one stopped on purpose or released, and nothing of one out of
/// reach, which may be either.
#[must_use]
pub fn runs(machine: &Value) -> Option<bool> {
    match machine["state"].as_str() {
        Some("unreachable") => None,
        Some("stopped" | "released") => Some(false),
        _ => Some(true),
    }
}

/// How many processors a machine has, 0 where its node says none.
#[must_use]
pub fn cores(machine: &Value) -> u64 {
    machine["cpu"]["cores"].as_u64().unwrap_or(0)
}

/// The share of its processors a machine has busy, from 0 to 1, or none
/// where its node doesn't say.
#[must_use]
pub fn busy(machine: &Value) -> Option<f64> {
    machine["cpu"]["busy"]
        .as_f64()
        .map(|share| share.clamp(0.0, 1.0))
}

/// A machine's memory, in bytes: what it uses of what it has, where its
/// node says both.
#[must_use]
pub fn memory(machine: &Value) -> Option<(u64, u64)> {
    let total = machine["memory"].as_u64().filter(|total| *total > 0)?;
    let free = machine["room"]["memory_available"].as_u64()?;
    Some((total.saturating_sub(free), total))
}

/// A machine's disk, in bytes: what it holds of its size, where its node
/// says both.
#[must_use]
pub fn disk(machine: &Value) -> Option<(u64, u64)> {
    let total = machine["disk"].as_u64().filter(|total| *total > 0)?;
    let free = machine["disk_free"].as_u64()?;
    Some((total.saturating_sub(free), total))
}

/// A machine's processors as a real number, where its node says a whole
/// count of them: the count [`cores`] says, so a share and the count
/// said beside it are of the same processors.
fn whole_cores(machine: &Value) -> Option<f64> {
    let said = &machine["cpu"]["cores"];
    said.as_u64().and_then(|_| said.as_f64())
}

/// How many processors a machine has busy, as its node measured them.
#[must_use]
pub fn busy_cores(machine: &Value) -> Option<f64> {
    Some(busy(machine)? * whole_cores(machine)?)
}

/// How many processors the `machines` the node reaches have busy, and
/// the share of all theirs that is. None while one of them says no
/// measure of its processors, or they have none: a sum short of a
/// machine is never said as the whole.
pub fn busy_among<'a>(machines: impl IntoIterator<Item = &'a Value>) -> Option<(f64, f64)> {
    let mut reached = machines.into_iter().filter(|machine| reached(machine));
    let (busy, all) = reached.try_fold((0.0, 0.0), |(busy, all), machine| {
        Some((busy + busy_cores(machine)?, all + whole_cores(machine)?))
    })?;
    (all > 0.0).then(|| (busy, busy / all))
}

/// How finely a share is counted: to the millionth, far past the
/// hundredth one is said to.
const SHARE_PARTS: u32 = 1_000_000;

/// A part of a whole as a share from 0 to 1, and nothing of nothing.
/// Counted whole, to the nearest of [`SHARE_PARTS`], since sizes are
/// whole bytes that a real number may not hold.
#[must_use]
pub fn share(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    let (part, whole) = (u128::from(part), u128::from(whole));
    let parts = (part * u128::from(SHARE_PARTS) + whole / 2) / whole;
    // A part past four thousand times its whole is said as that.
    let parts = u32::try_from(parts).unwrap_or(u32::MAX);
    f64::from(parts) / f64::from(SHARE_PARTS)
}

/// When a machine was last measured, in milliseconds since 1970.
#[must_use]
pub fn measured(machine: &Value) -> Option<i64> {
    clock::ms_of(&machine["measured_at"])
}

/// The resources a machine's queue says it is past its limit of, as the
/// node names them (`memory`, `cpu`).
#[must_use]
pub fn short_of(machine: &Value) -> Vec<&str> {
    machine["room"]["over"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Whether a machine's record says it is lent or paid for and none of
/// Joel's own: the node reached it as a worker, or it declares a cost or
/// a time it leaves, the three signs the shell's Machines reads
/// (RealmMachines.js's `lent`).
#[must_use]
pub fn lent(machine: &Value) -> bool {
    let declared = &machine["declared"];
    machine["worker"] == true || declared["costs_money"] == true || !declared["leaves_at"].is_null()
}

/// The heavy work a machine has in hand, running and waiting, where its
/// queue says.
#[must_use]
pub fn in_hand(machine: &Value) -> Option<(u64, u64)> {
    let hand = machine["room"]["in_hand"].as_object()?;
    let count = |field: &str| hand.get(field).and_then(Value::as_u64).unwrap_or(0);
    Some((count("running"), count("waiting")))
}

/// The heavy work the `machines` the node reaches have in hand, running
/// and waiting, summed over those whose queue it read, and none where
/// it read none's. A machine that keeps no queue's record says nothing
/// of one for good (a tenth of a real realm's), so the sum is of the
/// queues there are rather than unsaid for want of that machine's.
pub fn in_hand_among<'a>(machines: impl IntoIterator<Item = &'a Value>) -> Option<(u64, u64)> {
    let reached = machines.into_iter().filter(|machine| reached(machine));
    let sum =
        |(running, waiting): (u64, u64), (its, held): (u64, u64)| (running + its, waiting + held);
    reached.filter_map(in_hand).reduce(sum)
}

/// The realm the contract's page lays out (contract/realm.json), with
/// its cells standing as that page's table says, for the cases that make
/// each place's rows from it and hold them to contract/places.json.
#[cfg(test)]
pub(crate) mod fixture {
    use serde_json::Value;

    use super::{Cell, Hold, Rent, Slice, Survey};
    use crate::ready::Made;
    use crate::said::Said;
    use crate::spoken::Spoken;
    use crate::standing::Standing;
    use std::cell::OnceCell;
    use std::collections::HashMap;

    /// The realm's records, by the node's kind.
    const REALM: &str = include_str!("../contract/realm.json");

    /// The moment the fixture stands at, the realm's own `now`: noon UTC
    /// on 14 December 2026.
    pub(crate) const NOW: i64 = 1_797_249_600_000;

    /// Every cell of the realm, in the one order, as the page's table
    /// says each stands.
    pub(crate) const CELLS: [Cell<'static>; 14] = [
        cell(
            "REEF01",
            "Chart the Reef",
            "s-reef01",
            "osprey",
            Standing::Needs,
        ),
        cell(
            "LAMP01",
            "Keep the Lamp Lit",
            "s-lamp01",
            "harbour",
            Standing::Needs,
        ),
        cell(
            "NETS01",
            "Mend the Nets",
            "s-nets01",
            "heron",
            Standing::Stuck,
        ),
        cell(
            "CHAN01",
            "Sound the Channel",
            "s-chan01",
            "harbour",
            Standing::Paused,
        ),
        cell(
            "REEF02",
            "Reef Survey",
            "s-reef02",
            "heron",
            Standing::Moving,
        ),
        cell(
            "TIDE01",
            "Tide Tables",
            "s-tide01",
            "heron",
            Standing::Moving,
        ),
        cell(
            "LAMP02",
            "Light the Beacon",
            "s-lamp02",
            "osprey",
            Standing::Moving,
        ),
        cell("VOID01", "The Void", "s-void01", "harbour", Standing::Quiet),
        cell(
            "SKIF01",
            "Skiff Repairs",
            "s-skif01",
            "harbour",
            Standing::Quiet,
        ),
        cell("KELP01", "Kelp Count", "s-kelp01", "tern", Standing::Quiet),
        cell(
            "HLOG01",
            "Harbour Log",
            "s-hlog01",
            "harbour",
            Standing::Dormant,
        ),
        cell(
            "DORY01",
            "Haul the Dory",
            "s-dory01",
            "dory",
            Standing::Unreachable,
        ),
        cell(
            "MOOR01",
            "Winter Moorings",
            "s-moor01",
            "harbour",
            Standing::Ended,
        ),
        cell(
            "OLDC01",
            "Old Charts",
            "s-oldc01",
            "harbour",
            Standing::Ended,
        ),
    ];

    const fn cell(
        address: &'static str,
        name: &'static str,
        session: &'static str,
        machine: &'static str,
        standing: Standing,
    ) -> Cell<'static> {
        Cell {
            address,
            name,
            session,
            machine,
            standing,
            trees: super::NO_TREES,
            usage: super::NO_USAGE,
        }
    }

    /// The names of a place's rows, in the order shown.
    pub(crate) fn names(place: &Made) -> Vec<&str> {
        place
            .rows
            .iter()
            .map(|row| row["name"].as_str().unwrap_or_default())
            .collect()
    }

    /// What the realm's records hold, read once for a case.
    pub(crate) struct Read {
        records: Value,
        spoken: Spoken,
        words: Said,
        pub(crate) holds: HashMap<String, Hold>,
        pub(crate) slices: HashMap<String, Slice>,
        busy_shares: Vec<f64>,
        stopped: HashMap<String, i64>,
    }

    /// The holds a part of the realm's records gives, by what each is of.
    fn holds(records: &Value) -> HashMap<String, Hold> {
        records
            .as_object()
            .into_iter()
            .flatten()
            .map(|(of, hold)| {
                let cores = hold["cores"].as_f64().expect("a hold's cores");
                let memory = hold["memory"].as_u64().expect("a hold's memory");
                (of.clone(), Hold { cores, memory })
            })
            .collect()
    }

    /// What each session holds, as the readings the realm's records
    /// give of what it uses say it (uses.rs).
    fn used(records: &Value) -> HashMap<String, Hold> {
        let told = crate::contract::uses(records);
        let now = std::time::Instant::now();
        let ids = records["session"].as_object().into_iter().flatten();
        ids.filter_map(|(id, _)| Some((id.clone(), told.used(id, now)?.hold()?)))
            .collect()
    }

    impl Read {
        pub(crate) fn new() -> Self {
            let records: Value = serde_json::from_str(REALM).expect("the contract's realm is JSON");
            Self {
                holds: used(&records),
                slices: (holds(&records["slice"]).into_iter())
                    .map(|(name, hold)| (name, hold.into()))
                    .collect(),
                busy_shares: serde_json::from_value(records["busy"].clone())
                    .expect("the busy shares kept"),
                spoken: crate::spoken::spoken(),
                words: Said::of_thing(crate::said::LAUNCHERS, "agents")
                    .expect("the launcher's words read"),
                stopped: HashMap::new(),
                records,
            }
        }

        /// The realm's spend, as spend-watch's collection holds it, for
        /// a case that reads it changed.
        pub(crate) fn spend(&self) -> &Value {
            &self.records["spend"]
        }

        /// The realm as the places read it, at the fixture's moment.
        pub(crate) fn survey(&self) -> Survey<'_> {
            let of = |kind: &str| -> Vec<&Value> {
                self.records[kind]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(_, record)| record)
                    .collect()
            };
            Survey {
                spoken: &self.spoken,
                words: &self.words,
                slices: &self.slices,
                rent: Rent::read(Some(self.spend()), NOW),
                rent_lapsed: Rent::lapsed(Some(self.spend()), NOW),
                rent_listed: crate::rent::listed(Some(self.spend())),
                machines: of("machine"),
                networks: of("network"),
                cells: &CELLS,
                holds: &self.holds,
                spend_seen: super::SpendSeen::Read,
                spans: crate::spend_spans::Book::bare(Some(self.spend())),
                landings: &landings,
                acts_of: &no_acts,
                closed: &[],
                busy_shares: &self.busy_shares,
                stopped: &self.stopped,
                signs: &crate::health::UNREAD_SIGNS,
                map: self.records["map"].as_str(),
                now: NOW,
                found: OnceCell::new(),
                called: OnceCell::new(),
            }
        }
    }

    /// The fixture's orchestration offers no act but stepping in and Peek.
    fn no_acts(_lead: &str) -> Vec<Value> {
        Vec::new()
    }

    /// Landed's records: three cells landed one thing each today.
    fn landings() -> std::sync::Arc<Vec<Value>> {
        let day = crate::clock::date_of(NOW);
        let landed = |address: &str| {
            let key = format!("{}-1", address.to_ascii_lowercase());
            serde_json::json!({"key": format!("landed:agents:{key}"), "kind": "landed",
                "landed": {"key": key, "at": NOW, "name": format!("Landed by {address}"),
                    "url": "", "day": day, "session": {"address": address}}})
        };
        std::sync::Arc::new(["REEF02", "TIDE01", "LAMP02"].map(landed).to_vec())
    }

    #[test]
    fn the_realm_is_the_contracts_page() {
        let read = Read::new();
        let survey = read.survey();
        let held = |machine: &str| survey.held_by(machine).len();
        assert_eq!(
            [
                held("harbour"),
                held("heron"),
                held("osprey"),
                held("tern"),
                held("lighthouse"),
                held("skiff"),
                held("dory")
            ],
            [5, 3, 2, 1, 0, 0, 1],
            "each machine holds the living cells the page's table gives it"
        );
        let kelp = survey.network("repo.kelp").expect("the kelp repository");
        let cells: Vec<&str> = survey
            .cells_of(kelp)
            .iter()
            .map(|cell| cell.address)
            .collect();
        assert_eq!(
            cells,
            [
                "REEF01", "NETS01", "REEF02", "TIDE01", "LAMP02", "KELP01", "DORY01"
            ],
            "every cell on heron, osprey, tern and dory, in the one order"
        );
        assert_eq!(
            survey.listed().len(),
            7,
            "the machines' network is not listed"
        );
        let mail = survey.network("outside.mail").expect("the mail's network");
        assert_eq!(
            survey.cells_of(mail),
            Vec::<&Cell>::new(),
            "a receptor is no cell here"
        );
        let mut cells = CELLS.to_vec();
        let kelp01 = cells.iter().find(|cell| cell.address == "KELP01");
        let again = Cell {
            session: "s-kelp00",
            standing: Standing::Ended,
            ..*kelp01.expect("KELP01 is a cell of the fixture")
        };
        cells.push(again);
        let reopened = Survey {
            cells: &cells,
            ..read.survey()
        };
        assert!(
            reopened
                .cells_of(kelp)
                .iter()
                .any(|cell| cell.address == "KELP01"),
            "a living cell is counted though an ended session went by its address"
        );
        let written = Cell {
            address: "kelp01",
            ..again
        };
        let lower = Survey {
            cells: &[Cell {
                standing: Standing::Quiet,
                ..written
            }],
            ..read.survey()
        };
        assert_eq!(
            lower.cells_of(kelp).len(),
            1,
            "a cell whose presence writes its address small is the cell its network names"
        );
        assert_eq!(
            (survey.now, NOW),
            (NOW, crate::contract::now_ms()),
            "the fixture stands at the moment its realm says"
        );
    }
}
