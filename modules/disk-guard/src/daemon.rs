//! The guard's loop, one step at a time: read the clocks, band and
//! forecast every filesystem a source lies on, and run a pass on each one
//! that needs it, journalling what it did and keeping what it learned.

mod asked;
mod beside;
mod counting;
mod deletes;
mod hearing;
mod holds;
mod keeps_now;
mod left_behind;
mod measuring;
mod nix_garbage;
mod outage;
mod pained;
mod passes;
mod put_off;
mod quest_trees;
mod relist;
mod revived;
mod routine;
mod runaways;
mod running;
mod short;
mod spacing;
mod status;
mod steps;
mod survey_says;
mod surveying;
mod swapping;
mod unmeasured;
mod unrecorded;
mod watching;
mod who_writes;
mod wont_run;

pub use counting::{Counter, Hears, Lost, Moving, Placing};

use crate::band::{Band, Space};
use crate::config::{Config, GARBAGE, Source};
use crate::decide::{Decision, Fill};
use crate::disk_reads::Walked;
use crate::finished::{Answers, Predicate};
use crate::garbage::{Listed, Listing};
use crate::journal::Journal;
use crate::moments::{Power, Pressure};
use crate::pass::{End, Goal};
use crate::plan::Candidate;
use crate::replaced::Uses;
use crate::socket::Responder;
use crate::state::Memory;
use crate::writers::Writers;
pub use hearing::LISTEN_TRIES;
pub use routine::Waits;
pub use status::{
    ClearedStatus, FilesystemStatus, LastPass, Passing, Preview, STATUS_VERSION, Status, Writing,
    news,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
pub use unmeasured::{Moment, Unmeasured};

/// What the machine is doing, read by the caller each step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses {
    pub power: Power,
    /// Whether the power profile is saving power.
    pub saver: bool,
    pub pressure: Pressure,
}

/// A filesystem a source lies on, as last seen.
struct Watched {
    path: PathBuf,
    band: Band,
    /// The band its young generations are judged in, as the last step
    /// that measured it found: its own, or the next where a rate that
    /// has held brings it there (`decide::judged`).
    judged: Band,
    /// The band they were judged in as this guard's last whole survey
    /// began, or at the first step to measure the disk where it has
    /// walked none: a survey offers them by that band, so one judged
    /// worse since has young generations no pass was offered
    /// (`spacing::Guard::space_surveys`).
    offered: Option<Band>,
    fill: Fill,
    space: Option<Space>,
    /// After a pass that fell short: no other until this monotonic time,
    /// unless the band gets worse than it was.
    rest: Option<Rest>,
    /// The pool this filesystem's freed blocks go back to, as an image on
    /// it that discards (`pool::image_of`).
    backing: Option<u64>,
    /// The band the pass last due for it reached for, when it reached: a
    /// forecast's is past the band the disk is in (`short::calm`).
    reach: Option<Band>,
    /// Whether a step has measured it since the last pass on it ended,
    /// or since it was first watched where none has: until one does,
    /// what that pass's own measures found is the newer. A step that
    /// can't measure it after one that did takes this back from none.
    measured_since: bool,
    /// Its room and its band as the last measure a pass made left
    /// them, at the step of that pass and at each after it that can't
    /// measure the disk: the newest known of it, which the status
    /// says. `band` and `space` stay the step's:
    /// every pass of a step is judged, rested and gives way by the
    /// one measure, so none takes another's leavings for where the
    /// step began. The next step to measure it moves from this band
    /// and spends it; one that can't measure it keeps here what the
    /// status last said of it, the newest known, and takes its band
    /// for the step's, so a writer that pass spared stays spared,
    /// one frozen before it is thawed, nothing takes the disk for
    /// as short of room as it was before the pass, and the status
    /// says the disk as last measured, and not nothing.
    left: Option<(Space, Band)>,
    /// The measure that last read its room, a step's or the last
    /// one a pass made: what the status says of it is weighed by
    /// this against what a beat found since.
    read: Moment,
    /// Its measure as one that fails, for as long as it does.
    unmeasured: unmeasured::Failing,
    /// The folders found on it at the last step, or held then to lie
    /// on it, by which one that can't be looked up is known to lie
    /// here still.
    under: BTreeSet<PathBuf>,
    /// The lookups of its folders as ones that fail, for as long as
    /// one does.
    lookups: outage::Outage,
}

#[derive(Clone, Copy, Debug)]
struct Rest {
    until: f64,
    seconds: f64,
    band: Band,
    /// Whether the pass fell short while the system daemon couldn't be
    /// asked about the processes this account can't read, so what it kept
    /// may only have wanted that word. Such a rest ends once the daemon
    /// answers again: on 8 November the first pass after a start sometimes
    /// went unheard, and a critical disk's cache waited a minute. Never
    /// twice in a row, so a daemon whose word keeps failing costs a survey
    /// a rest, not one a step.
    unvouched: bool,
    /// Whether the pass ended with nothing left it may clear, the system
    /// daemon having answered, so a second such pass in a row on a filling
    /// disk empties it.
    exhausted: bool,
    /// Whether a second pass in a row found nothing left to clear on a
    /// filling disk, so the disk rests until what it was offered ripens
    /// (`passes::emptied_rest`) and the status says it has
    /// cleared all it may, whatever passes run on other disks meanwhile.
    emptied: bool,
    /// How many passes in a row, up to this rest, ran out short of
    /// emptying the disk since one was told Nix's garbage was listed
    /// again, those spared among them (`relist::row_after`).
    row: u8,
}

/// How far back writes are weighed when choosing what to freeze.
const WRITING_WINDOW: f64 = 60.0;

type DedupeOut = (f64, Arc<AtomicBool>, Receiver<Result<Option<u64>, String>>);

/// What holds the store, as cheaply read as it changes: the processes with
/// temporary roots, by their files' names, and each of Nix's roots that
/// still leads somewhere, by its link.
#[derive(Clone, Debug, Default, PartialEq)]
struct Holding {
    processes: BTreeSet<OsString>,
    roots: BTreeSet<PathBuf>,
}

impl Holding {
    fn read(temp_roots: &Path, roots: &Path) -> Holding {
        let names = |dir: &Path| -> Vec<fs::DirEntry> {
            fs::read_dir(dir).map_or_default(|entries| entries.filter_map(Result::ok).collect())
        };
        let processes = names(temp_roots)
            .into_iter()
            .map(|entry| entry.file_name())
            .collect();
        // Following each link, as Nix does: a result deleted leaves its
        // link behind, leading nowhere, until a collection tidies it.
        let roots = names(&roots.join("auto"))
            .into_iter()
            .map(|entry| entry.path())
            .filter(|link| fs::metadata(link).is_ok())
            .collect();
        Holding { processes, roots }
    }
}

/// Where a guard keeps and reads things.
#[derive(Clone, Debug, PartialEq)]
pub struct Places {
    /// Its memory and journal.
    pub state: PathBuf,
    /// Its status file, when the config asks for one.
    pub status: Option<PathBuf>,
    /// A folder that lasts until the next boot and is held in memory,
    /// where the machine has one: what is kept only to spare a walk, and
    /// can be made again, is kept there and never written to a disk.
    pub boot: Option<PathBuf>,
    /// Where processes are read from: `/proc`.
    pub processes: PathBuf,
    /// The system daemon's socket, for a user daemon to ask about the
    /// processes it can't read.
    pub system: Option<PathBuf>,
    /// Links to the systems running and booted, whose generations stay.
    pub running: Vec<PathBuf>,
}

/// How `config`'s finished sources ask whether a checkout is done, leaving
/// out any whose remote isn't a pattern.
fn predicates(config: &Config) -> Vec<Predicate> {
    config
        .sources
        .values()
        .filter_map(|source| match source {
            Source::Finished {
                remote,
                command,
                timeout,
            } => Some(Predicate {
                remote: regex_lite::Regex::new(remote).ok()?,
                command: command.iter().map(OsString::from).collect(),
                timeout: timeout.0,
            }),
            _ => None,
        })
        .collect()
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "its four flags are independent facts about unrelated work, not one state"
)]
pub struct Guard {
    config: Config,
    processes: PathBuf,
    system: Option<PathBuf>,
    memory_path: PathBuf,
    memory: Memory,
    journal: Journal,
    status_path: Option<PathBuf>,
    /// Where the last whole survey is kept, when not beside the memory.
    boot: Option<PathBuf>,
    predicates: Vec<Predicate>,
    answers: Answers,
    /// Where the answers are kept for the next guard.
    answers_path: PathBuf,
    watched: BTreeMap<u64, Watched>,
    /// The folders whose lookup fails with no disk held for them,
    /// which no watched disk says.
    unheld: watching::Unheld,
    /// What measures a filesystem's space, for every band the guard
    /// reads, each pass's own measure and what a pass asks of the
    /// other disks. A cargo source's budget reads the machine's own
    /// count beside it.
    measure: crate::filesystem::Measure,
    /// What looks up the pool a folder lies on, at every look the
    /// step holds as out: its watch's, those beside it, and each
    /// file a writer it walks has open.
    lookup: crate::pool::Lookup,
    /// What finds the file a disk first watched lives in.
    image: crate::pool::Image,
    last: Option<LastPass>,
    /// The pass whose failing still stands: kept through passes elsewhere
    /// or ones that free nothing, until a pass on its disk frees some or
    /// finds it no longer filling.
    failed: Option<LastPass>,
    /// The pass at work, while one is, so the status each beat writes
    /// again says so.
    passing: Option<Passing>,
    /// The disks whose passes this step journalled as started and has not
    /// yet journalled as ended, each with when its start line says it
    /// began, so each pass journals its start once and its row says
    /// that same moment.
    started: BTreeMap<PathBuf, f64>,
    saved_at: Option<f64>,
    /// The refusal of a save last told of, while saves are refused, so
    /// one isn't told again at every step until it changes or ends.
    save_refused: Option<String>,
    written: Option<(f64, Status)>,
    /// The status last written, which each beat writes again fresh,
    /// with what its beats couldn't measure since.
    beaten: Arc<Mutex<status::Beaten>>,
    /// Whether what an earlier run left moved aside has been seen to.
    resumed: bool,
    /// When this step began, as its tick was read, so what a step does
    /// is timed from the tick's wall time by how long the step has run:
    /// a pass after a long one in the same step, or after the survey, is
    /// stamped when it ran, not when the step began.
    stepped: Instant,
    /// Nix's garbage as last listed, for the system daemon, and where it's
    /// kept for the next guard.
    listing: Option<Listing>,
    listing_path: PathBuf,
    /// When a listing last began, so one that failed waits.
    listing_begun: Option<f64>,
    /// A listing under way on its own thread, and when it began.
    listing_out: Option<(f64, Listening)>,
    /// When the last listing ended, and how long it took.
    listing_ended: Option<(f64, f64)>,
    /// Whether the last listing failed, which rests however full the store:
    /// it freed nothing, and the locked one held Nix's lock all along.
    listing_failed: bool,
    /// Whether a writers' hold stood when the step began, by a mark or
    /// by a call: no pass, listing, collection, measure of what holds the
    /// disks or walk for the hourly marks starts short of nearly full
    /// while one does.
    /// Not `held_ended`, a process that held store paths having ended.
    writers_held: bool,
    /// What the steps have seen of what holds, kept from look to look:
    /// the writers' marks and the calls the accounts say are on.
    holds_seen: holds::Looked,
    /// Since when a listing that's due has waited for the machine to have
    /// room.
    room_awaited: Option<f64>,
    /// What a reach cut short at its length judged, by the filesystem it
    /// reached on, so the next reach there takes up from where it stopped
    /// rather than judging the same again.
    reached_short: BTreeMap<u64, BTreeSet<crate::plan::Key>>,
    /// The step whose upkeep passes are being judged, by its wall clock,
    /// and whether the upkeep before them had gone unheard, so each of
    /// them is judged against that and not against the one before it.
    upkeep_judged: Option<(f64, bool)>,
    /// What a system daemon hears from user daemons.
    hearing: Option<Hearing>,
    /// For a user daemon, the filesystems the system daemon collects
    /// garbage on, by device, as it last said.
    collected_on: BTreeSet<u64>,
    /// Links to the systems running and booted.
    running: Vec<PathBuf>,
    /// For a user daemon, whether the system daemon answered its last
    /// heartbeat.
    system_heard: bool,
    /// Whether garbage is to be listed again, and how soon.
    relist: relist::Relist,
    /// What this round's passes have tried, so the pass on the disk beneath
    /// an image doesn't try again what the image's own pass did: a target
    /// taken stays an empty folder, a trimmed log stays, and a command
    /// leaves nothing to look at. A kept one counts too: an install kept
    /// as written again while it was cleared has been emptied once, and a
    /// second pass would empty what its owner just wrote. The next round
    /// tries again.
    tried: BTreeSet<crate::plan::Key>,
    /// Whether a batch from the listing held was refused as stale. Builds
    /// root again what a listing called dead, on 28 October 538 roots
    /// reaching into one batch of 2,000 two minutes after it was made, so
    /// its other batches meet the same, each refusal a whole look for roots, while the listing
    /// that would cure it waits on the lock those deletes take: none is
    /// offered until the next listing is heard. The batch of what came
    /// alive before, after the others, refused so says nothing of the
    /// listing, and what it met is held longer instead.
    stale_listing: bool,
    /// The store's dead paths the system refused a delete, left out of every
    /// batch after: from 04:11 on 12 November a Mac's guard met one app
    /// under App Management in 33 passes of 87 and freed nothing beside it.
    /// Kept until the guard restarts, as a switch restarts it.
    refused: BTreeSet<String>,
    /// The store's dead paths Nix called alive since the listing, by the
    /// wall clock when it last did and how many times more it did, which a
    /// batch holding them pays nothing for while they live: a revived path
    /// of a GiB let small garbage through a rest beside it each time it was
    /// offered. Each is held out a while after it's refused, longer each
    /// time, and then offered again, so a dead one still goes; kept until
    /// the next listing, which says whether it died.
    revived: BTreeMap<String, (f64, u32)>,
    /// The batch of what Nix called alive giving up at the fourth it met,
    /// until a try of it judges its paths or a listing comes: the next try
    /// waits a first hold, then leaves out what the give-ups met.
    alive_gave_up: Option<revived::GaveUp>,
    /// What held the store at the last look: the processes with temporary
    /// roots, and the results Nix's roots link to that are still there.
    holding: Option<Holding>,
    /// What the status last told of the commands that won't run, kept
    /// so the keeps are read again only once they change.
    told_wont_run: std::cell::RefCell<Option<wont_run::Judged>>,
    /// When owners were last looked at, in monotonic seconds.
    owners_at: Option<f64>,
    /// The producers whose watched files said something new at that look,
    /// each to run on its own rather than make all of upkeep due.
    produced: Vec<String>,
    /// When, in wall seconds, the soonest build the last whole survey found
    /// in a pinned snapshot will have gone an hour unused, and so be spent.
    snapshot_spends: Option<f64>,
    /// The pinned snapshots the last look at the owners found, so one cut
    /// since, which no survey has offered yet, times its own hour.
    snapshots_known: Option<Vec<PathBuf>>,
    /// The disks, by device, holding builds whose owner ended or that went
    /// an hour unused in a snapshot, which no pass there has judged since:
    /// a pass due on one goes past a survey's spacing. Every disk watched
    /// is marked, since what was spent may lie on any, and each is cleared
    /// by its own pass alone, as a pass is offered only what lies on its
    /// disk. `memory.spent_due` says whether any is marked, so a guard
    /// restarted before they were judged marks every disk it watches.
    spent_on: BTreeSet<u64>,
    /// When, in wall seconds, a cargo source's disk past its budget last
    /// made upkeep due, so one still past it after the pass, its builds
    /// all recent, asks again only an hour on.
    budget_looked: Option<f64>,
    /// Whether a root left since the listing began, or a process holding
    /// paths ended, either of which makes garbage the listing lacks.
    root_left: bool,
    held_ended: bool,
    /// Whether the listing's garbage is to be looked at for a pass of its
    /// own, something having let some of it go.
    collect: bool,
    /// Until when, in wall seconds, the garbage's own passes rest, and how
    /// long the rest was, after one that left all it was offered.
    collect_rest: Option<(f64, f64)>,
    /// The paths such a pass left, which bring no pass while it rests.
    left_by_collect: BTreeSet<String>,
    /// How Nix's deletes rest after the last, short of nearly full, or
    /// nearly full while they take too little, as passes on the store's
    /// disk judge it.
    delete_rest: crate::band::DeleteRest,
    /// A run linking the store's identical files: when it began, what
    /// stops it, and where it tells how it ended.
    dedupe_out: Option<DedupeOut>,
    /// When the last such run failed.
    dedupe_failed: Option<f64>,
    /// When each build's artifacts were last opened, shared with whatever
    /// hears the opens, and what keeps it for the next guard.
    uses: Arc<Mutex<Uses>>,
    uses_kept: crate::uses_kept::Kept,
    /// What hears the opens, once the guard listens, and when it last
    /// marked what's built, with what it marks from.
    opens: Option<Arc<crate::opens::Watch>>,
    marks: crate::marks::Marks,
    /// A hash of the marks as last saved, so marks nothing changed in
    /// aren't written again.
    marks_saved: Option<u64>,
    /// Whether what hears the opens still does: its thread ends on an
    /// error reading them, after which nothing is heard.
    listening: Arc<AtomicBool>,
    /// Nix's own `min-free`, when it was read, and how many reads of it in
    /// a row have failed since.
    min_free: Option<(f64, Option<u64>, u32)>,
    /// The account's home, which sentences write as `~`, for a guard run
    /// in one; the system's guard has none.
    home: Option<PathBuf>,
    /// What freezes a runaway writer, once given one, and what each
    /// process has written lately.
    freeze: Option<Box<dyn crate::freeze::Freeze>>,
    /// The disks it says the writes and wear of, once given them.
    disks: Option<crate::disks::Watch>,
    /// Whether the daemon has been told to stop, which a survey asks as it
    /// walks; without one given, nothing stops a survey.
    stop: Box<dyn Fn() -> bool>,
    writers: Writers,
    /// Who writes unread at a step's sample, for as long as it is.
    writers_unread: outage::Outage,
    /// The look at the writers a freeze left behind for one their unit
    /// says is frozen.
    left_behind: left_behind::LeftBehind,
    /// The look at the guard's own scopes for one frozen that nothing
    /// remembers.
    own_scopes: runaways::OwnScopes,
    /// What the last survey couldn't read, and why it went unvouched.
    unread: (usize, Option<String>),
    /// Whether the memory read was damaged, and is still to be set aside.
    damaged: bool,
    /// The trees the last survey kept for their use without offering.
    kept: Vec<(PathBuf, crate::activity::Use)>,
    /// What the last whole survey noted of mycelium's ledgers, for the
    /// daemon to say once it's done.
    ledgers_noted: crate::survey::LedgerNotes,
    /// What the daemon has said and not seen mended: of the ledgers, each
    /// note once when first noted, so its log isn't told it every survey,
    /// and of the quests unread, each change of them once.
    said: survey_says::Said,
    /// Why each command the last survey offered nothing has none, by
    /// the name its offer goes by: what the survey found of its folder,
    /// or the keep that held it off. For the daemon's own surveys to
    /// say: a plan's survey finds them too, and says nothing.
    unoffered: BTreeMap<String, String>,
    /// The last whole survey's journal line, until a daemon's own says it.
    survey_said: Option<crate::journal::Line>,
    /// What parked sessions' markers held lately, held past their going.
    lingering: crate::parks::Lingering,
    /// What the last survey offered, less what passes took since, so a
    /// holder can say how much of it the guard may clear, and how much a
    /// clear would take now; none before the first survey, which a disk
    /// well under its budget may not make for six hours.
    offered: Option<crate::holders::Offers>,
    /// What surveys sized, so the next sizes only what changed since.
    sizes: crate::sizes::Sizes,
    /// Whether the holders are to be measured again on the next step,
    /// a clear having just changed them, and what clears took from since.
    remeasure: measuring::Again,
    /// What holds the disks, as last measured and when, in wall seconds,
    /// and how much each grew in the day before.
    measured: Measured,
    /// The thread measuring them, while it does, and what stops it.
    measuring: Option<measuring::Measuring>,
    /// The counts of the disks for their account, and the one under way.
    counts: counting::Counts,
    /// When the measures the last guard left began, until this one's
    /// first steps act on them.
    left: measuring::Left,
    /// What a disk past its bound is said by, and which have been,
    /// for a guard told to say its pain.
    pained: Option<pained::Pained>,
}

/// What holds the disks, as a thread of its own measured it.
type Measured = Arc<Mutex<Option<crate::ledger::Measure>>>;

/// Why a path stays or would go.
#[derive(Clone, Debug, PartialEq)]
pub enum Explained {
    /// A source offers it, or what holds it, in use this way now.
    Offered {
        candidate: Candidate,
        used: crate::activity::Use,
    },
    /// A source found the tree holding it, which is kept for its use.
    Kept {
        path: PathBuf,
        used: crate::activity::Use,
    },
    /// No source finds it or anything holding it.
    Nothing,
}

/// Where a listing on its own thread sends the dead paths, or why not.
type Listening = Receiver<Result<Vec<Listed>, String>>;

/// What a system daemon hears from user daemons through its socket.
pub struct Hearing {
    /// When a user daemon last spoke for each filesystem, by device.
    pub spoken: Arc<Mutex<HashMap<u64, Instant>>>,
    /// The collects asked for: a path on the filesystem, the band to take
    /// its garbage as, and the connection to answer on.
    pub collects: Receiver<(PathBuf, Band, Responder)>,
}

/// What set a pass going, for its journal line: a goal alone can't say,
/// since Nix's garbage passes as upkeep, and a user daemon's collect as a
/// reach, and in the day to 03:00 on 21 November half the passes freed
/// nothing with no way to tell which of these each was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// Free space short of the target, or forecast to be; a forecast's line
    /// shows the band it reaches for, not the one the disk is in.
    Reach,
    /// A healthy disk's routine: every six hours, and at once when a new
    /// boot or guard binary starts, a snapshot's build
    /// goes an hour unused, a builds disk passes its budget, or a garbage
    /// listing finds some to let go; again ten minutes after one that kept
    /// what only an unheard system daemon could vouch for, and at the next
    /// spare step after one left unfinished or stopped. The line can't say
    /// which of these.
    Upkeep,
    /// Nix's garbage, once something let some go: alone, with no survey,
    /// unless another disk was due in the same step, when the survey's
    /// offers on the store's disk come too, and the line says how long
    /// that survey took. With a survey it runs as the routine, putting off
    /// every disk's next six-hourly upkeep; alone it judges no build, so
    /// the upkeep stays due when it was.
    Garbage,
    /// Producers whose watched files said something new.
    Producers,
    /// The trees whose last holder or quest ended, surveyed alone.
    Ended,
    /// What Joel asked cleared.
    Clear,
    /// The system's share of the store, asked for by a user daemon.
    Collect,
}

impl Why {
    fn word(self) -> &'static str {
        match self {
            Why::Reach => "reach",
            Why::Upkeep => "upkeep",
            Why::Garbage => "garbage",
            Why::Producers => "producers",
            Why::Ended => "ended",
            Why::Clear => "clear",
            Why::Collect => "collect",
        }
    }
}

/// What a pass plans by and is for, what set it going, and how long the
/// survey that offered it its candidates took and what it read, when one
/// did. Every pass one survey served says so, the passes of one step
/// sharing its walk, so none reads as having needed none.
struct Aim {
    band: Band,
    goal: Goal,
    why: Why,
    surveyed: Option<Walked>,
}

/// A decision's aim, offered by the survey `surveyed`, when one did.
fn aim(decision: Decision, surveyed: Option<Walked>) -> Aim {
    let (band, goal, why) = match decision {
        Decision::Reach(band) => (band, Goal::Reach, Why::Reach),
        Decision::Collect => (Band::Healthy, Goal::Upkeep, Why::Garbage),
        // A rest is never due, so never aimed; it reads as the routine only
        // so that the match needs no arm that can't run.
        Decision::Upkeep | Decision::Rest => (Band::Healthy, Goal::Upkeep, Why::Upkeep),
    };
    Aim {
        band,
        goal,
        why,
        surveyed,
    }
}

/// The time now, in wall seconds.
fn wall_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64())
}

/// Whether a writers' hold, when `held`, keeps passes off a disk in
/// `band`: every band short of nearly full waits for the hold to end.
/// Passes and the status both ask this, so what the status says is what
/// the passes do.
pub(crate) fn held_off(held: bool, band: Band) -> bool {
    held && band < Band::NearlyFull
}

/// How a pass ended, in the journal's words.
fn ending(end: &End) -> String {
    match end {
        End::Reached => "reached".to_owned(),
        End::Exhausted => "exhausted".to_owned(),
        End::Stalled => "stalled".to_owned(),
        End::Stopped => "stopped".to_owned(),
        End::Unfinished => "unfinished".to_owned(),
        End::Waiting => crate::pass::WAITING.to_owned(),
        End::Failed(why) => format!("failed: {why}"),
    }
}

#[cfg(test)]
mod tests;
