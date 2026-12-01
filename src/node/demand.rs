//! Machines made from demand: how long a room made for agents is kept,
//! what budget a make is held to, and the marks its maker gave it.
//!
//! A room is a shared node: cells are packed onto it up to its ceiling, so
//! it isn't let go as its first work hands over, but once nothing has run
//! there for [`EMPTY_FOR`]. A make is held to the budget the person writes
//! in the file named by `--makes-within`, read again at each make. And
//! what a machine reaches and refuses is taken from its maker's word, kept
//! in its make's line or written with `--via-marks`, so no machine draws
//! the cells that need a network such as [`WORLD`] by saying it reaches
//! it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use serde::Deserialize;

use crate::declared::{Declared, Effect, Taint};
use crate::facts;
use crate::handover;
use crate::link::dial::Program;
use crate::made::{Book, Doubt, Made, Marks, Via};
use crate::offer::Costs;

/// How long a room made for agents stands with no work in it or on its
/// way ([`Seen::room_use`]) before it is let go: long enough that a cell
/// between two pieces of work, or one whose start is a while coming, finds
/// it still there, and short enough that an hour of an idle machine is
/// never paid for.
pub const EMPTY_FOR: Duration = Duration::from_secs(20 * 60);

/// How often a room's sessions are looked at, to tell when it has stood
/// empty for [`EMPTY_FOR`]: a fraction of it, so it is let go within a
/// minute of that.
const EMPTY_LOOKED_EVERY: Duration = Duration::from_secs(30);

/// How often a make past its budget looks again for room, as a machine
/// made before is let go, while its start waits.
const BUDGET_LOOKED_EVERY: Duration = Duration::from_secs(1);

/// How long a make past its budget waits for room before its start is
/// refused, as a start short of room waits ([`super::START_WAITS_MOST`]).
const BUDGET_WAITS_MOST: Duration = Duration::from_millis(super::START_WAITS_MOST.unsigned_abs());

/// The network only a machine's maker may say it reaches, and the taint
/// that keeps every other cell off it. It is ISXEG8's term: only cells
/// naming `world` land on a world node, and a cell naming it lands only on
/// a node its maker marked. A machine's own word can't be taken for it,
/// since a cell able to say it of its machine would draw world work onto
/// ground nobody marked.
pub const WORLD: &str = "world";

/// What a node knows of its machines' makers: the marks of each machine
/// it made, the `--via-marks` the person gave, the machines seen carrying
/// the world taint, and the budget its makes are held to.
pub struct Demand {
    /// Each `--via` machine's name, once its hello says it, with the marks
    /// its `--via-marks` gave it.
    via: ViaMarks,
    /// What changes as machines are made and let go.
    kept: Mutex<Kept>,
    /// The budget makes are held to.
    pub makes: Arc<Makes>,
    /// The file `--vias-taints` names, if any.
    taints: Option<PathBuf>,
}

/// The marks of each machine made, by name, with the place it was made
/// at, so letting one go never forgets the marks of a make of the same
/// name since; and the machines seen carrying the world taint, which
/// carry it till they are let go. Only the marks outlive a restart, read
/// again from the book and the command line; the rest is in memory.
#[derive(Default)]
struct Kept {
    marks: BTreeMap<String, (String, Marks)>,
    world_tainted: BTreeSet<String>,
    /// How many runs this node handed on to each machine still run, so a
    /// room running one isn't let go: the room's node holds no run.
    runs: BTreeMap<String, usize>,
    /// What the journal was last told of the taints file not being read,
    /// or not being there, if it was.
    taints_unread: Option<String>,
    /// The taints held now, from the file's reads that could be taken.
    taints_last: Tainted,
    /// Each taint held, by machine and key, that the last read taken
    /// didn't give.
    taints_lacked: BTreeSet<(String, String)>,
    /// Whether a read of the taints file was ever taken.
    taints_taken: bool,
}

/// A run this node handed on to a machine, counted as running there till
/// this is dropped.
pub struct Running {
    demand: Arc<Demand>,
    machine: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        let mut kept = self.demand.lock();
        if let Some(runs) = kept.runs.get_mut(&self.machine) {
            *runs = runs.saturating_sub(1);
            if *runs == 0 {
                kept.runs.remove(&self.machine);
            }
        }
    }
}

/// Each `--via` machine's name, as its dial learns it once linked, with
/// what its `--via-marks` said of it.
pub type ViaMarks = Vec<(Arc<OnceLock<String>>, Via)>;

/// What a node is given of its makes' demand: each `--via` machine's
/// marks, by the name its dial learns, and the budget file, if any.
#[derive(Default)]
pub struct Given {
    /// Each `--via` machine's name, as its dial learns it, and its marks.
    pub via_marks: ViaMarks,
    /// The file `--makes-within` names.
    pub makes_within: Option<PathBuf>,
    /// The file `--vias-taints` names.
    pub taints: Option<PathBuf>,
}

/// Each machine the taints file names, by the name it says hello with,
/// and the taints the file gives it; under [`EVERY_MACHINE`], those
/// given every machine.
pub type Tainted = BTreeMap<String, Vec<Taint>>;

/// What [`Tainted`] names every machine by: no name, which no line of
/// the file can give a machine.
const EVERY_MACHINE: &str = "";

/// The taint every machine is given while the taints file has never been
/// read, so a node can't tell which machines it keeps work off.
const UNREAD: &str = "taints-unread";

/// What the taints file says, `said`, as each machine it names and its
/// taints: a line `MACHINE KEY WHY` each, WHY optional, which keeps work
/// off MACHINE unless it tolerates KEY. Each refuses outright (`never`),
/// since the file only narrows where work goes; it can't widen it. Blank
/// lines and lines starting `#` are passed over, as is a line naming a
/// machine alone.
#[must_use]
pub fn taints_said(said: &str) -> Tainted {
    let mut tainted = Tainted::new();
    let lines = said.lines().map(str::trim);
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let Some((machine, rest)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let rest = rest.trim_start();
        let (key, why) = rest
            .split_once(char::is_whitespace)
            .map_or((rest, ""), |(key, why)| (key, why.trim()));
        let why = if why.is_empty() {
            "the taints file names it"
        } else {
            why
        };
        tainted.entry(machine.to_owned()).or_default().push(Taint {
            key: key.to_owned(),
            effect: Effect::Never,
            why: why.to_owned(),
        });
    }
    tainted
}

/// Refuses a taints file gone from a folder others may write, as taking
/// it away lifts its taints: the folder is held to the file's owners,
/// and may be written by others only where it is sticky, so only those
/// owners may take the file from it.
fn kept_folder(file: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt as _;
    let folder = match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => std::path::Path::new("."),
    };
    let about = std::fs::metadata(folder).map_err(|error| format!("its folder: {error}"))?;
    if ![0, rustix::process::getuid().as_raw()].contains(&about.uid()) {
        return Err("it is gone from a folder another user owns".to_owned());
    }
    if about.mode() & 0o022 != 0 && about.mode() & 0o1000 == 0 {
        return Err("it is gone from a folder its group or anyone may write".to_owned());
    }
    Ok(())
}

/// What is held once a read of the taints file gives `said`: each taint
/// it gives, and each `held` it doesn't but the read before did, since
/// one read may catch a write part-way. `lacked` comes in as the taints
/// the read before didn't give, and leaves as those this one didn't and
/// still holds. The hold kept while the file was never read isn't kept,
/// as this read is taken.
fn lifted(held: Tainted, said: Tainted, lacked: &mut BTreeSet<(String, String)>) -> Tainted {
    let lacked_before = std::mem::take(lacked);
    let mut holding = said;
    for (machine, taints) in held {
        if machine == EVERY_MACHINE {
            continue;
        }
        for taint in taints {
            let given = holding
                .get(&machine)
                .is_some_and(|given| given.iter().any(|one| one.key == taint.key));
            let which = (machine.clone(), taint.key.clone());
            if given || lacked_before.contains(&which) {
                continue;
            }
            lacked.insert(which);
            holding.entry(machine.clone()).or_default().push(taint);
        }
    }
    holding
}

/// Gives `machine` each taint `tainted` names it with, beside its own,
/// but for one it already refuses outright by the same key. One that
/// said nothing of itself is held out of reach instead, kept from all
/// work while the file names it: a carry reads a room that says
/// something as the person's own, so a word given it would widen where
/// sessions go.
pub fn taint(machine: &mut facts::Machine, tainted: &Tainted) {
    let (named, every) = (tainted.get(&machine.name), tainted.get(EVERY_MACHINE));
    if named.is_none() && every.is_none() {
        return;
    }
    let Some(declared) = machine.declared.as_mut() else {
        machine.state = facts::Readiness::Unreachable;
        return;
    };
    for taint in named.into_iter().chain(every).flatten() {
        let refused = |one: &Taint| one.key == taint.key && one.effect == Effect::Never;
        if !declared.taints.iter().any(refused) {
            declared.taints.push(taint.clone());
        }
    }
}

/// Each `--via-marks` given, by the name its `--via` machine's dial learns
/// as it links, so the marks follow the machine rather than its place.
///
/// # Errors
///
/// When one names a place no `--via` of `programs` dials, as a mistyped
/// place would leave the machine it meant unmarked.
pub fn via_marks(programs: &[Program], marks: Vec<(String, Via)>) -> Result<ViaMarks, String> {
    marks
        .into_iter()
        .map(|(place, marks)| {
            let program = programs
                .iter()
                .find(|program| program.place == place)
                .ok_or_else(|| format!("--via-marks names {place}, but no --via dials it"))?;
            Ok((program.named.clone(), marks))
        })
        .collect()
}

impl Demand {
    /// What a node of `realm` keeps, from what it was given.
    pub fn of(given: Given, realm: &str) -> Self {
        let costing = given
            .via_marks
            .iter()
            .filter_map(|(named, via)| Some((named.clone(), via.costs.clone()?)))
            .collect();
        Self {
            via: given.via_marks,
            kept: Mutex::default(),
            makes: Arc::new(Makes::at(given.makes_within, realm).counting(costing)),
            taints: given.taints,
        }
    }

    /// What the taints file says now ([`taints_said`]), read at each ask,
    /// as the agent rooms are; nothing where none is given, and a file
    /// not there says nothing, since taking it away is how its taints
    /// are lifted, but only from a folder others can't take it from
    /// (`kept_folder`). What a read adds holds at once, but a taint lifts only
    /// once two reads running don't give it, whatever else changed, as
    /// the links file's lines go, since a read may catch a write part-way
    /// (`lifted`). One that can't be read, or is refused as the links
    /// file is, keeps what was held, so a slip of its mode sends no work
    /// where it said not to; before any read could be taken, it keeps
    /// work off every other machine, a hold the first read taken ends.
    /// Each change in that, and a file not there, is said in the node's
    /// journal once. A file only
    /// narrows where work goes, but one others may write could keep work
    /// off every machine, so it is held to the same owners.
    #[must_use]
    pub fn tainted(&self) -> Tainted {
        self.taints_read()
    }

    /// Why no machine may be made now, where the taints file has never
    /// been read ([`Demand::tainted`]): one made would be kept from work
    /// as every other machine is, and let go unused.
    #[must_use]
    pub fn makes_nothing(&self) -> Option<String> {
        let tainted = self.taints_read();
        let held = tainted.get(EVERY_MACHINE)?;
        let unread = held.iter().find(|taint| taint.key == UNREAD)?;
        Some(format!("no machine is made while {}", unread.why))
    }

    /// What [`Demand::tainted`] says, read now.
    fn taints_read(&self) -> Tainted {
        let Some(file) = &self.taints else {
            return Tainted::new();
        };
        // Read under the lock, so reads are taken in the order they're
        // made: one made before a write, taken after a read of it, could
        // lift a taint that write had just given.
        let mut kept = self.lock();
        // A link pointing nowhere is no file taken away, so it is read,
        // and refused as one that can't be.
        let missing = matches!(
            std::fs::symlink_metadata(file),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        let read = if missing {
            kept_folder(file).map(|()| String::new())
        } else {
            crate::link::discovery::read(file)
        };
        let missing = missing && read.is_ok();
        let unread = match &read {
            Err(why) if kept.taints_taken => {
                Some(format!("can't be read, so what it said last stands: {why}"))
            }
            Err(why) => Some(format!(
                "can't be read, so no work goes to another machine, and none is made, \
                 till it can: {why}"
            )),
            Ok(_) if missing => Some(
                "isn't there, so what it gave lifts once a second read finds it gone".to_owned(),
            ),
            Ok(_) => None,
        };
        if kept.taints_unread != unread {
            match &unread {
                Some(why) => eprintln!("the taints file {} {why}", file.display()),
                None => eprintln!("the taints file {} is read", file.display()),
            }
            kept.taints_unread = unread;
        }
        match read {
            Ok(said) => {
                let held = std::mem::take(&mut kept.taints_last);
                let mut lacked = std::mem::take(&mut kept.taints_lacked);
                kept.taints_last = lifted(held, taints_said(&said), &mut lacked);
                kept.taints_lacked = lacked;
                kept.taints_taken = true;
            }
            Err(why) if !kept.taints_taken => {
                let unread = Taint {
                    key: UNREAD.to_owned(),
                    effect: Effect::Never,
                    why: format!("the taints file can't be read: {why}"),
                };
                kept.taints_last = Tainted::from([(EVERY_MACHINE.to_owned(), vec![unread])]);
            }
            Err(_) => {}
        }
        kept.taints_last.clone()
    }

    /// Keeps `made`'s marks, as its make's line says them, while it is
    /// booked, which is how this node knows it made it.
    pub fn booked(&self, made: &Made) {
        self.lock().marks.insert(
            made.machine.clone(),
            (made.place.clone(), made.marks.clone().unwrap_or_default()),
        );
    }

    /// Forgets `made`'s marks, and that it carried the world taint, as it
    /// is let go.
    pub fn unbooked(&self, made: &Made) {
        let mut kept = self.lock();
        if kept
            .marks
            .get(&made.machine)
            .is_some_and(|(place, _)| *place == made.place)
        {
            kept.marks.remove(&made.machine);
        }
        kept.world_tainted.remove(&made.machine);
    }

    /// `machine` as its maker marked it: as [`marked`] reads it, with the
    /// marks of its make where this node made it and hasn't let it go,
    /// those of its `--via-marks` where it came in by `--via`, and none
    /// otherwise, as `doubt` leaves the book's word.
    pub fn mark(&self, machine: &mut facts::Machine, doubt: &Doubt) {
        let via = self
            .via
            .iter()
            .find(|(named, _)| named.get() == Some(&machine.name))
            .map(|(_, via)| via.marks.clone());
        let mut kept = self.lock();
        let made_here = kept
            .marks
            .get(&machine.name)
            .map(|(_, marks)| marks.clone());
        let booked = made_here.is_some();
        let marks = made_here.or(via);
        // A booked machine's own line read, so only a doubt naming it, or
        // one that may hide any make, leaves its marks unknown; one not
        // booked is in doubt only where what is left of a line names it.
        let doubted = match doubt {
            Doubt::None => false,
            Doubt::Of { machines, .. } => machines.contains_key(&machine.name),
            Doubt::Any(_) => booked,
        };
        let Kept { world_tainted, .. } = &mut *kept;
        marked(machine, marks.as_ref(), doubted, world_tainted);
    }

    /// Counts a run this node handed on to `machine` as running there
    /// till what this answers is dropped.
    pub fn running_on(self: &Arc<Self>, machine: &str) -> Running {
        *self.lock().runs.entry(machine.to_owned()).or_default() += 1;
        Running {
            demand: Arc::clone(self),
            machine: machine.to_owned(),
        }
    }

    /// How many runs this node handed on to `machine` still run.
    pub fn runs_on(&self, machine: &str) -> usize {
        self.lock().runs.get(machine).copied().unwrap_or(0)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Kept> {
        // A panic while holding the lock leaves the marks as they were
        // before the change that panicked, so carrying on with them is
        // sound.
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Holds `machine` to its maker's word: it reaches [`WORLD`] only where
/// `marks` say so, whatever it says of itself, and carries the taints of
/// `marks` beside its own, since a taint only narrows what lands there.
/// Where its make is `doubted`, its marks unknown, it carries the world
/// taint, so nothing that doesn't name world lands on what may be a world
/// node. Once it carries the world taint, `world_tainted` keeps it, so it
/// carries it till it is let go, whatever it says since. That set lives
/// only in memory, so a restart forgets it: the taint of a machine marked
/// to reach world comes back from its marks, and one whose make was in
/// doubt carries it again while the doubt stands, so what is forgotten
/// is only a taint no mark or doubt gives.
pub fn marked(
    machine: &mut facts::Machine,
    marks: Option<&Marks>,
    doubted: bool,
    world_tainted: &mut BTreeSet<String>,
) {
    let marks = marks.filter(|_| !doubted);
    let adds_nothing = marks.is_none_or(|marks| marks.reach.is_empty() && marks.taints.is_empty())
        && !doubted
        && !world_tainted.contains(&machine.name);
    let declared = match &mut machine.declared {
        Some(declared) => declared,
        None if adds_nothing => return,
        None => machine.declared.insert(said_nothing()),
    };
    declared.reach.retain(|one| one != WORLD);
    declared.probes.remove(WORLD);
    if let Some(marks) = marks {
        for network in &marks.reach {
            if !declared.reach.contains(network) {
                declared.reach.push(network.clone());
            }
        }
        for taint in &marks.taints {
            if !declared.taints.contains(taint) {
                declared.taints.push(taint.clone());
            }
        }
    }
    // A machine its maker marks as reaching world carries the world taint
    // whatever its marks name, so only world work lands on it, and so
    // that taint comes back from its marks after a restart, which forgets
    // `world_tainted`.
    let reaches_world = marks.is_some_and(|marks| marks.reach.iter().any(|one| one == WORLD));
    if reaches_world && !declared.taints.iter().any(|taint| taint.key == WORLD) {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "its maker marked it as reaching world".to_owned(),
        });
    }
    if doubted {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "its make's line can't be read, so it may be a world machine".to_owned(),
        });
    }
    if declared.taints.iter().any(|taint| taint.key == WORLD) {
        world_tainted.insert(machine.name.clone());
    } else if world_tainted.contains(&machine.name) {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "it carried the world taint, which stays till it is let go".to_owned(),
        });
    }
}

/// A machine's word that says nothing, to carry its maker's marks where
/// it has said nothing of itself.
fn said_nothing() -> Declared {
    Declared {
        reach: Vec::new(),
        probes: BTreeMap::new(),
        outlives: Vec::new(),
        costs_money: false,
        taints: Vec::new(),
        cores: None,
        sessions_at_most: None,
        agents: BTreeMap::new(),
        leaves_at: None,
        within: None,
        hosts: Vec::new(),
        fence: None,
        pi_fences_itself: false,
        takes_carries: false,
        basin: None,
        kept_lively: None,
        needs_in: Vec::new(),
        prefers_in: Vec::new(),
    }
}

/// Whether a machine made, whose make ends at `until`, is kept at `now`
/// though its work has handed over: a room made for agents (`room`) is,
/// while cells may still come to it, so till it is near its end, when it
/// is let go as any machine made is.
pub fn kept_past_handover(room: bool, now: jiff::Timestamp, until: jiff::Timestamp) -> bool {
    room && now < until - handover::HANDOVER
}

/// How a machine made is used, as [`emptied`] looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// It is no room made for agents, so it is let go as its work hands
    /// over, never for standing empty.
    NoRoom,
    /// Work runs there, or a start or run is on its way there.
    Used,
    /// It is a room, and nothing runs there or is on its way.
    Empty,
}

/// What this node sees of the work in a room it made, from which
/// [`Seen::room_use`] judges it as the room's own handover would
/// ([`handover::running`]), since this node can't run that check itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Seen {
    /// Its sessions running a turn.
    pub busy: usize,
    /// Its sessions waiting for something to do that a holder there keeps,
    /// each among what it holds.
    pub idle_held: usize,
    /// How many programs its node says it holds running, parked ones
    /// aside ([`facts::Machine::holds`]), or unknown where it hasn't said.
    pub holds: Option<u32>,
    /// The runs this node handed on to it that still run.
    pub runs: usize,
    /// Whether a start placed there is on its way.
    pub starting: bool,
}

impl Seen {
    /// How a room is used: used while a session there runs a turn, a run
    /// or start this node sent there is under way, or its node holds a
    /// program, such as a build, that is no idle session; and used where
    /// its node hasn't said what it holds, since a room is never let go
    /// while it may hold work. A session ended, parked, idle and unheld,
    /// or out of reach is no work, so a room holding only those is empty.
    #[must_use]
    pub fn room_use(&self) -> Use {
        let holds_work = self
            .holds
            .is_none_or(|holds| usize::try_from(holds).unwrap_or(usize::MAX) > self.idle_held);
        if self.busy > 0 || self.runs > 0 || self.starting || holds_work {
            Use::Used
        } else {
            Use::Empty
        }
    }
}

/// Ends once `look` has said a room stood empty for [`EMPTY_FOR`], looked
/// at each [`EMPTY_LOOKED_EVERY`]: any look finding it used, or no room,
/// starts the wait over. It never ends for a machine that is no room.
pub async fn emptied(look: impl Fn() -> Use) {
    let mut since = tokio::time::Instant::now();
    loop {
        tokio::time::sleep(EMPTY_LOOKED_EVERY).await;
        match look() {
            Use::Empty if since.elapsed() >= EMPTY_FOR => return,
            Use::Empty => {}
            Use::NoRoom | Use::Used => since = tokio::time::Instant::now(),
        }
    }
}

/// Why a machine stood empty is let go, as the book keeps it.
pub fn emptied_why() -> String {
    format!("no work ran there for {} minutes", EMPTY_FOR.as_secs() / 60)
}

/// The budget a realm's makes are held to, from the file `--makes-within`
/// names, read again at each make, and the makes under way it hasn't yet
/// seen in the book.
pub struct Makes {
    file: Option<PathBuf>,
    realm: String,
    /// Each make under way, by a number of its own, with its hourly cost
    /// in nano-dollars, or none where it isn't in dollars.
    reserved: Mutex<(u64, BTreeMap<u64, Option<u128>>)>,
    /// Each `--via` machine its `--via-marks` gave a cost, by the name its
    /// dial learns, counted from its first link, as no make's line keeps
    /// it.
    linked: Vec<(Arc<OnceLock<String>>, Costs)>,
    /// What the journal last said of the budget being unbounded, so it
    /// says so once each time that changes.
    said: Mutex<Option<String>>,
}

/// One realm's budget, as the file writes it: either limit unwritten
/// holds nothing back.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    #[serde(default)]
    machines_at_most: Option<usize>,
    #[serde(default)]
    usd_an_hour_at_most: Option<String>,
}

/// A make under way, counted against the budget till it is dropped, as it
/// is once the book keeps its line, or it failed.
pub struct Reserved {
    makes: Arc<Makes>,
    number: u64,
}

impl Reserved {
    /// Writes `made`'s line in `book`, letting this reservation go once
    /// the book counts the machine. Where the line can't be written, the
    /// reservation is kept till the make ends, as it is `now`, since the
    /// machine stands though the book doesn't say so, and is let go by
    /// then at the latest.
    pub fn booked(self, book: &Book, made: &Made, now: jiff::Timestamp) {
        let Err(error) = book.made(made) else {
            return;
        };
        eprintln!(
            "{} was made, but the book doesn't say so, so it counts against the budget \
             till its make ends at {}: {error}",
            made.machine, made.until
        );
        let left = Duration::try_from(now.duration_until(made.until)).unwrap_or_default();
        tokio::spawn(async move {
            tokio::time::sleep(left).await;
            drop(self);
        });
    }
}

impl Drop for Reserved {
    fn drop(&mut self) {
        self.makes.reserved().1.remove(&self.number);
    }
}

/// What the budget says of one more make.
enum Judged {
    /// It is within the budget, reserved.
    Room(Reserved),
    /// It would pass the budget, for this reason, so it waits.
    Past(String),
    /// The budget, or what was made, can't be read, so nothing is made.
    Refused(String),
}

impl Makes {
    /// The budget in `file`, if any, for `realm`'s makes.
    pub fn at(file: Option<PathBuf>, realm: &str) -> Self {
        Self {
            file,
            realm: realm.to_owned(),
            reserved: Mutex::default(),
            linked: Vec::new(),
            said: Mutex::default(),
        }
    }

    /// These makes, counting each of `linked`, a `--via` machine by the
    /// name its dial learns and its cost, as standing once it is linked.
    #[must_use]
    pub fn counting(self, linked: Vec<(Arc<OnceLock<String>>, Costs)>) -> Self {
        Self { linked, ..self }
    }

    /// Room for one more make at `costs` within the budget, as `book` says
    /// what stands made as of `now`, reserved till it is dropped. Past the budget, it
    /// looks again each [`BUDGET_LOOKED_EVERY`], as a machine made before
    /// may be let go meanwhile, for [`BUDGET_WAITS_MOST`] at most.
    ///
    /// # Errors
    ///
    /// When it would still pass the budget then, saying which limit and
    /// the counts, or when the budget or the book can't be read.
    pub async fn room_for(
        self: &Arc<Self>,
        book: &Book,
        costs: &Costs,
        now: jiff::Timestamp,
    ) -> Result<Reserved, String> {
        let waiting = tokio::time::Instant::now();
        loop {
            // The time of day moves on with the wait, so the clock that
            // times it is the one a test pins.
            let then = now + waiting.elapsed();
            match self.judged(book, costs, then) {
                Judged::Room(reserved) => return Ok(reserved),
                Judged::Refused(why) => return Err(why),
                Judged::Past(why) if waiting.elapsed() >= BUDGET_WAITS_MOST => {
                    return Err(format!(
                        "{why}, and no machine was let go in the {} seconds it waited",
                        BUDGET_WAITS_MOST.as_secs()
                    ));
                }
                Judged::Past(_) => tokio::time::sleep(BUDGET_LOOKED_EVERY).await,
            }
        }
    }

    /// What the budget says of one more make at `costs`, `now`.
    fn judged(self: &Arc<Self>, book: &Book, costs: &Costs, now: jiff::Timestamp) -> Judged {
        let budget = match self.budget() {
            Ok(Some(budget)) => budget,
            Ok(None) => return Judged::Room(self.reserve(None)),
            Err(why) => return Judged::Refused(why),
        };
        // The book is read under the lock, so a make that lets its
        // reservation go once its line is written is counted by one or
        // the other, never by neither.
        let mut reserved = self.reserved();
        let standing = match book.standing() {
            Ok(standing) => standing,
            Err(error) => {
                return Judged::Refused(format!(
                    "the book of machines made can't be read, so no make is held to the \
                     budget: {error}"
                ));
            }
        };
        if let Some(why) = standing.doubt.why() {
            return Judged::Refused(format!(
                "the book of machines made may hide a make, so no make is held to the \
                 budget: {why}"
            ));
        }
        let (standing, linked) = self.standing(&standing.made, now);
        let counting = if linked == 0 {
            String::new()
        } else {
            format!(", counting {linked} linked by --via")
        };
        let this = nanos_an_hour(costs);
        let made: Vec<Option<u128>> = standing
            .into_iter()
            .chain(reserved.1.values().copied())
            .collect();
        if let Some(most) = budget.machines_at_most
            && made.len() >= most
        {
            return Judged::Past(format!(
                "making it would pass this realm's budget of at most {most} machines made, \
                 as {} are made and not let go{counting}",
                made.len()
            ));
        }
        if let Some(most) = &budget.usd_an_hour_at_most {
            let Some(most_nanos) = nanos(most) else {
                return Judged::Refused(format!(
                    "the budget's usd_an_hour_at_most, {most}, isn't an amount of dollars"
                ));
            };
            let Some(spent) = made.iter().copied().sum::<Option<u128>>() else {
                return Judged::Refused(
                    "a machine made and not let go costs in a currency other than dollars, so \
                     makes can't be held to a budget in dollars"
                        .to_owned(),
                );
            };
            let Some(more) = this else {
                return Judged::Refused(format!(
                    "it costs {} {} an hour, not in dollars, so it can't be held to a budget \
                     in dollars",
                    costs.hourly, costs.currency
                ));
            };
            if spent + more > most_nanos {
                return Judged::Past(format!(
                    "making it would pass this realm's budget of at most {most} dollars an \
                     hour, as the {} machines made and not let go cost {} and it costs \
                     {}{counting}",
                    made.len(),
                    dollars(spent),
                    dollars(more)
                ));
            }
        }
        reserved.0 += 1;
        let number = reserved.0;
        reserved.1.insert(number, this);
        drop(reserved);
        Judged::Room(Reserved {
            makes: self.clone(),
            number,
        })
    }

    /// The hourly cost of each machine standing `now`, and how many of
    /// them are linked: each of `made` not let go, and each `--via`
    /// machine given a cost once its dial has learned its name, unless a
    /// make of that name stands, so one both made and dialled counts once.
    fn standing(&self, made: &[Made], now: jiff::Timestamp) -> (Vec<Option<u128>>, usize) {
        let made: Vec<&Made> = made.iter().filter(|made| made.until > now).collect();
        let stands = |name: &String| made.iter().any(|made| made.machine == *name);
        let linked: Vec<Option<u128>> = self
            .linked
            .iter()
            .filter(|(named, _)| named.get().is_some_and(|name| !stands(name)))
            .map(|(_, costs)| nanos_an_hour(costs))
            .collect();
        let count = linked.len();
        let costs = made.iter().map(|made| nanos_an_hour(&made.costs));
        (costs.chain(linked).collect(), count)
    }

    /// Reserves a make that no budget holds back.
    fn reserve(self: &Arc<Self>, costs: Option<u128>) -> Reserved {
        let mut reserved = self.reserved();
        reserved.0 += 1;
        let number = reserved.0;
        reserved.1.insert(number, costs);
        Reserved {
            makes: self.clone(),
            number,
        }
    }

    /// This realm's budget, none where no `--makes-within` names one, so
    /// a node asked for no cap makes without bound. Each time what it
    /// says changes, the journal says so once.
    ///
    /// # Errors
    ///
    /// When `--makes-within` names a file that isn't there, can't be read,
    /// isn't a budget or names none for this realm, so nothing is made
    /// past a cap the person asked for but this node can't see.
    fn budget(&self) -> Result<Option<Budget>, String> {
        let Some(file) = &self.file else {
            self.say(Some(
                "machines are made without bound, as no --makes-within names a budget",
            ));
            return Ok(None);
        };
        let budget = self.read_budget(file);
        self.say(budget.as_ref().err().map(String::as_str));
        budget.map(Some)
    }

    /// This realm's budget, as `file` writes it.
    fn read_budget(&self, file: &std::path::Path) -> Result<Budget, String> {
        let text = std::fs::read(file).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => format!(
                "the budget {} isn't there, so nothing is made",
                file.display()
            ),
            _ => format!(
                "the budget in {} can't be read, so nothing is made: {error}",
                file.display()
            ),
        })?;
        let mut budgets: BTreeMap<String, Budget> =
            serde_json::from_slice(&text).map_err(|error| {
                format!(
                    "the budget in {} doesn't read, so nothing is made: {error}",
                    file.display()
                )
            })?;
        budgets.remove(&self.realm).ok_or_else(|| {
            format!(
                "the budget in {} names none for {}, so nothing is made",
                file.display(),
                self.realm
            )
        })
    }

    /// Says `why` makes are unbounded or refused, once each time it
    /// changes, or that they are held to a budget again.
    fn say(&self, why: Option<&str>) {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        if said.as_deref() != why {
            match why {
                Some(why) => eprintln!("{why}"),
                None => eprintln!("machines made are held to a budget again"),
            }
            *said = why.map(str::to_owned);
        }
    }

    fn reserved(&self) -> std::sync::MutexGuard<'_, (u64, BTreeMap<u64, Option<u128>>)> {
        // A panic while holding the lock leaves the makes under way as
        // they were before it, so carrying on with them is sound.
        self.reserved.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// An hour of `costs` in nano-dollars: nothing where it costs nothing,
/// whatever its currency, and none where it is in another currency or
/// isn't an amount, so it is never weighed as cheaper than it is.
fn nanos_an_hour(costs: &Costs) -> Option<u128> {
    if costs.free() {
        return Some(0);
    }
    (costs.currency == "USD")
        .then(|| nanos(&costs.hourly))
        .flatten()
}

/// A decimal amount, such as `0.12`, in billionths, without rounding;
/// none where it isn't one or is finer than a billionth.
fn nanos(amount: &str) -> Option<u128> {
    let (whole, part) = amount.split_once('.').unwrap_or((amount, ""));
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    if (whole.is_empty() && part.is_empty()) || !digits(whole) || !digits(part) {
        return None;
    }
    let part = part.trim_end_matches('0');
    if part.len() > 9 {
        return None;
    }
    let whole: u128 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let part: u128 = format!("{part:0<9}").parse().ok()?;
    whole.checked_mul(1_000_000_000)?.checked_add(part)
}

/// Billionths of a dollar written out as dollars, without rounding.
fn dollars(billionths: u128) -> String {
    let part = format!("{:09}", billionths % 1_000_000_000);
    let part = part.trim_end_matches('0');
    if part.is_empty() {
        format!("{}", billionths / 1_000_000_000)
    } else {
        format!("{}.{part}", billionths / 1_000_000_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(name: &str) -> facts::Machine {
        facts::measure(name, &facts::Sources::nowhere())
    }

    /// `name`, heard saying something of itself, if only that it
    /// declares nothing in particular.
    fn declaring(name: &str) -> facts::Machine {
        facts::Machine {
            declared: Some(said_nothing()),
            ..heard(name)
        }
    }

    #[test]
    fn the_taints_file_keeps_work_off_each_machine_it_names() {
        let tainted = taints_said(
            "# shown list\n\nwren unshown not yet on the shown list\n\
             osprey  unshown\nosprey proof\nkestrel\n",
        );
        let mut wren = declaring("wren");
        taint(&mut wren, &tainted);
        let mut skiff = heard("skiff");
        taint(&mut skiff, &tainted);
        let mut osprey = declaring("osprey");
        taint(&mut osprey, &tainted);
        taint(&mut osprey, &tainted);

        let taints = |machine: &facts::Machine| {
            machine
                .declared
                .as_ref()
                .map(|declared| declared.taints.clone())
        };
        assert_eq!(
            taints(&wren),
            Some(vec![Taint {
                key: "unshown".to_owned(),
                effect: Effect::Never,
                why: "not yet on the shown list".to_owned(),
            }]),
            "a machine named refuses work that doesn't tolerate the key, for the reason given"
        );
        assert_eq!(taints(&skiff), None, "one not named is left as it said");
        let keys: Vec<_> = taints(&osprey)
            .unwrap_or_default()
            .into_iter()
            .map(|taint| (taint.key, taint.effect, taint.why))
            .collect();
        let named = |key: &str| {
            (
                key.to_owned(),
                Effect::Never,
                "the taints file names it".to_owned(),
            )
        };
        assert_eq!(
            keys,
            [named("unshown"), named("proof")],
            "each line its own taint, given once however often it is marked"
        );
        assert!(
            !tainted.contains_key("kestrel"),
            "a machine named alone gives nothing"
        );
    }

    #[test]
    fn a_taint_the_machine_only_prefers_not_is_narrowed_to_never() {
        let tainted = taints_said("wren unshown\n");
        let mut wren = heard("wren");
        wren.declared = Some(Declared {
            taints: vec![Taint {
                key: "unshown".to_owned(),
                effect: Effect::PreferNot,
                why: "its own".to_owned(),
            }],
            ..said_nothing()
        });
        taint(&mut wren, &tainted);

        let effects: Vec<_> = wren
            .declared
            .iter()
            .flat_map(|declared| declared.taints.iter().map(|taint| taint.effect))
            .collect();
        assert_eq!(effects, [Effect::PreferNot, Effect::Never]);
    }

    // A taint rides on what a machine says of itself, and a carry reads a
    // room that says something as the person's own, so giving one that
    // said nothing a word to carry it widened where sessions went.
    #[test]
    fn a_machine_that_said_nothing_and_is_tainted_is_kept_from_all_work() {
        let tainted = taints_said("wren unshown\n");
        let mut wren = heard("wren");
        wren.state = facts::Readiness::Ready;
        taint(&mut wren, &tainted);

        assert!(wren.declared.is_none(), "it is given no word it didn't say");
        assert_eq!(
            wren.state,
            facts::Readiness::Unreachable,
            "so it takes no work at all while the file names it"
        );
    }

    #[test]
    fn a_node_reads_its_taints_file_at_each_ask_and_refuses_one_others_may_write() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        assert!(
            demand.tainted().is_empty(),
            "a file not there gives nothing"
        );

        std::fs::write(&file, "wren unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "what it says once written"
        );

        // Refused, as anyone may write it, and emptied meanwhile: what
        // it said last stands, so a slip of its mode or a write under way
        // sends no work to the machines it keeps work off.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).expect("set");
        std::fs::write(&file, "").expect("emptied");
        for _ in 0..2 {
            assert_eq!(
                demand.tainted().keys().collect::<Vec<_>>(),
                ["wren"],
                "a file anyone may write is refused, keeping what is held, read as often"
            );
        }
        // Read again, it says nothing, which may be a write caught
        // part-way: what it lacks holds until a second read lacks it too.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "lacking it at one read, what it lifts waits"
        );
        assert!(
            demand.tainted().is_empty(),
            "lacking it two reads running, it says nothing"
        );
        std::fs::write(&file, "wren unshown\n").expect("written");
        assert!(!demand.tainted().is_empty(), "what it adds holds at once");
        std::fs::remove_file(&file).expect("removed");
        assert!(
            !demand.tainted().is_empty(),
            "taken away, it lifts nothing at the read that finds it gone"
        );
        assert!(
            demand.tainted().is_empty(),
            "a file taken away gives nothing, as one never there doesn't"
        );
        assert!(
            Demand::of(Given::default(), "work").tainted().is_empty(),
            "and a node given none has none"
        );
    }

    // What a refused file said last is nothing at a node's first read, so
    // a slip of its mode as the node starts sent work everywhere it said
    // not to.
    #[test]
    fn a_taints_file_refused_at_its_first_read_keeps_work_off_every_machine() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "wren unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let refused = |demand: &Demand| {
            let mut osprey = heard("osprey");
            osprey.declared = Some(said_nothing());
            taint(&mut osprey, &demand.tainted());
            osprey
                .declared
                .iter()
                .flat_map(|declared| declared.taints.iter())
                .any(|taint| taint.effect == Effect::Never)
        };

        assert!(
            refused(&demand),
            "no machine takes work while it can't be read"
        );
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert!(
            !refused(&demand),
            "read at last, only what it names is held, as it said nothing to lift"
        );
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "and what it names is"
        );
    }

    // A taints file a tool writes afresh at each read, as with a header
    // saying when, was never read the same twice, so no taint ever lifted.
    #[test]
    fn a_taint_lifts_once_two_reads_running_lack_it_whatever_else_changed() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "# at 1\nwren unshown\nskiff unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let held = || demand.tainted().into_keys().collect::<Vec<_>>();
        assert_eq!(held(), ["skiff", "wren"]);

        std::fs::write(&file, "# at 2\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff", "wren"],
            "lacking it at one read only, it may be a write caught part-way"
        );
        std::fs::write(&file, "# at 3\nwren unshown\nskiff unshown\n").expect("written");
        assert_eq!(held(), ["skiff", "wren"]);
        std::fs::write(&file, "# at 4\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff", "wren"],
            "given again between, it starts over"
        );
        std::fs::write(&file, "# at 5\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff"],
            "lacking it two reads running, it lifts, though the rest changed"
        );
    }

    // A machine kept by two taints, read as the file was cut between
    // them, lost the second at once had a taint been judged by machine.
    #[test]
    fn a_taint_lifts_by_its_machine_and_key() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "osprey unshown\nosprey proof\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let keys = || {
            let mut keys: Vec<String> = demand
                .tainted()
                .remove("osprey")
                .unwrap_or_default()
                .into_iter()
                .map(|taint| taint.key)
                .collect();
            keys.sort();
            keys
        };
        assert_eq!(keys(), ["proof", "unshown"]);

        std::fs::write(&file, "osprey proof\n").expect("written");
        assert_eq!(keys(), ["proof", "unshown"], "one read lacks unshown");
        std::fs::write(&file, "osprey unshown\n").expect("written");
        assert_eq!(
            keys(),
            ["proof", "unshown"],
            "the next lacks proof, not unshown, so neither has lacked two"
        );
        assert_eq!(
            keys(),
            ["unshown"],
            "proof lacking two reads running lifts, and unshown stays"
        );
    }

    // Taking the file away lifts its taints, so a folder others may
    // write let them lift every one, and a link left pointing nowhere
    // lifted them though nobody took the file away.
    #[test]
    fn a_taints_file_gone_lifts_only_from_a_folder_kept_and_by_no_dangling_link() {
        use std::os::unix::fs::PermissionsExt as _;
        let tainted_by = |file: &std::path::Path| {
            std::fs::write(file, "wren unshown\n").expect("written");
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).expect("set");
            let demand = Demand::of(
                Given {
                    taints: Some(file.to_owned()),
                    ..Given::default()
                },
                "work",
            );
            assert!(!demand.tainted().is_empty(), "read, it holds wren");
            demand
        };

        let shared = tempfile::tempdir().expect("a temporary folder");
        let file = shared.path().join("vias-taints");
        let demand = tainted_by(&file);
        std::fs::set_permissions(shared.path(), std::fs::Permissions::from_mode(0o777))
            .expect("set");
        std::fs::remove_file(&file).expect("removed");
        for _ in 0..3 {
            assert_eq!(
                demand.tainted().into_keys().collect::<Vec<_>>(),
                ["wren"],
                "gone from a folder anyone may write, it lifts nothing"
            );
        }

        let kept = tempfile::tempdir().expect("a temporary folder");
        let held = kept.path().join("held");
        let file = kept.path().join("vias-taints");
        std::os::unix::fs::symlink(&held, &file).expect("linked");
        // Written through the link, which makes what it points at.
        let demand = tainted_by(&file);
        std::fs::remove_file(&held).expect("removed");
        for _ in 0..3 {
            assert_eq!(
                demand.tainted().into_keys().collect::<Vec<_>>(),
                ["wren"],
                "a link pointing nowhere is no file taken away"
            );
        }
    }

    #[test]
    fn amounts_read_in_billionths_without_rounding() {
        assert_eq!(nanos("0.12"), Some(120_000_000));
        assert_eq!(nanos("2"), Some(2_000_000_000));
        assert_eq!(nanos(".5"), Some(500_000_000));
        assert_eq!(nanos("1.0000000001"), None, "finer than a billionth");
        assert_eq!(nanos("1.5000000000"), Some(1_500_000_000));
        assert_eq!(nanos("one"), None);
        assert_eq!(nanos("."), None);
        assert_eq!(dollars(1_500_000_000), "1.5");
        assert_eq!(dollars(2_000_000_000), "2");
    }
}
