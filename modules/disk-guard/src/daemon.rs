//! The guard's loop, one step at a time: read the clocks, band and
//! forecast every filesystem a source lies on, and run a pass on each one
//! that needs it, journalling what it did and keeping what it learned.

mod asked;
mod deletes;
mod hearing;
mod keeps_now;
mod nix_garbage;
mod passes;
mod put_off;
mod relist;
mod revived;
mod runaways;
mod status;
mod steps;
mod surveying;
mod wont_run;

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
use crate::state;
use crate::state::Memory;
use crate::writers::Writers;
pub use hearing::LISTEN_TRIES;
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
    fill: Fill,
    space: Option<Space>,
    /// After a pass that fell short: no other until this monotonic time,
    /// unless the band gets worse than it was.
    rest: Option<Rest>,
    /// The pool this filesystem's freed blocks go back to, as an image on
    /// it that discards (`pool::backed_by`).
    backing: Option<u64>,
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
    /// Where processes are read from: `/proc`.
    pub processes: PathBuf,
    /// The system daemon's socket, for a user daemon to ask about the
    /// processes it can't read.
    pub system: Option<PathBuf>,
    /// Links to the systems running and booted, whose generations stay.
    pub running: Vec<PathBuf>,
}

/// What `path` holds, or a fresh one when it can't be read, since what it
/// remembers is only ever a head start.
fn loaded<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    state::load(path).ok().flatten().unwrap_or_default()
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
    predicates: Vec<Predicate>,
    answers: Answers,
    /// Where the answers are kept for the next guard.
    answers_path: PathBuf,
    watched: BTreeMap<u64, Watched>,
    last: Option<LastPass>,
    /// The pass whose failing still stands: kept through passes elsewhere
    /// or ones that free nothing, until a pass on its disk frees some or
    /// finds it no longer filling.
    failed: Option<LastPass>,
    /// The pass at work, while one is, so the status each beat writes
    /// again says so.
    passing: Option<Passing>,
    /// The disks whose passes this step journalled as started and has not
    /// yet journalled as ended, so each pass journals its start once.
    started: BTreeSet<PathBuf>,
    saved_at: Option<f64>,
    /// The refusal of a save last told of, while saves are refused, so
    /// one isn't told again at every step until it changes or ends.
    save_refused: Option<String>,
    written: Option<(f64, Status)>,
    /// The status last written, which each beat writes again fresh.
    beaten: Arc<Mutex<Option<Status>>>,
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
    /// disks or hourly marks starts short of nearly full while one does.
    /// Not `held_ended`, a process that held store paths having ended.
    writers_held: bool,
    /// When an account's calls-heard last said a call is on, on the
    /// monotonic clock, so one that says nothing for a moment ends none.
    call_heard: Option<f64>,
    /// Since when a listing that's due has waited for the machine to have
    /// room.
    room_awaited: Option<f64>,
    /// What a reach cut short at its length judged, by the filesystem it
    /// reached on, so the next reach there takes up from where it stopped
    /// rather than judging the same again.
    reached_short: BTreeMap<u64, BTreeSet<PathBuf>>,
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
    tried: BTreeSet<PathBuf>,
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
    /// hears the opens, and where it's kept for the next guard.
    uses: Arc<Mutex<Uses>>,
    uses_path: PathBuf,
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
    /// When the writers a freeze left behind were last looked at for one
    /// their unit says is frozen, a minute apart, as each look asks systemd.
    unfrozen_looked: Option<f64>,
    /// When the guard's own scopes are next looked at for one frozen that
    /// nothing remembers, on the monotonic clock, and the wait that led
    /// there: at once, then after a failed look alone.
    scopes_due: Option<(f64, f64)>,
    /// Why the last look at the guard's own scopes failed, as told.
    scopes_refused: Option<String>,
    /// What the last survey couldn't read, and why it went unvouched.
    unread: (usize, Option<String>),
    /// Whether the memory read was damaged, and is still to be set aside.
    damaged: bool,
    /// The trees the last survey kept for their use without offering.
    kept: Vec<(PathBuf, crate::activity::Use)>,
    /// What the last whole survey noted of mycelium's ledgers, for the
    /// daemon to say once it's done.
    ledgers_noted: crate::survey::LedgerNotes,
    /// What the daemon has said of them and not seen mended, each said once
    /// when first noted, so its log isn't told it every survey.
    ledgers_said: BTreeMap<PathBuf, crate::survey::LedgerNote>,
    /// Why each command the last survey offered nothing has none, by
    /// the name its offer goes by: what the survey found of its folder,
    /// or the keep that held it off. For the daemon's own surveys to
    /// say: a plan's survey finds them too, and says nothing.
    unoffered: BTreeMap<String, String>,
    /// What the last survey offered, less what passes took since, so a
    /// holder can say how much of it the guard may clear, and how much a
    /// clear would take now; none before the first survey, which a disk
    /// well under its budget may not make for six hours.
    offered: Option<crate::holders::Offers>,
    /// What surveys sized, so the next sizes again only what changed
    /// since.
    sizes: crate::sizes::Sizes,
    /// Whether the holders are to be measured again on the next step,
    /// since a clear has just changed them.
    remeasure: bool,
    /// What holds the disks, as last measured and when, in wall seconds,
    /// and how much each grew in the day before.
    measured: Measured,
    /// The thread measuring them, while it does, giving how long it took
    /// and what it read from disk.
    measuring: Option<std::thread::JoinHandle<Walked>>,
    /// When the measure the last guard left unfinished began, said as
    /// this one measures again, so `plan` and `explain`, which build a
    /// guard on the daemon's state and never measure, don't say it.
    unfinished: Option<f64>,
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

/// Whether a call is on, given what the accounts' files say now, at the
/// monotonic time `now`, and when one was `last` heard on: one heard on
/// goes on through [`crate::calls::UNSURE`] of no file saying anything,
/// and ends at once when one says none is on. Answers with when a call
/// was last heard on, for the next look.
fn call_goes_on(heard: &crate::calls::Heard, last: Option<f64>, now: f64) -> Option<f64> {
    match heard {
        crate::calls::Heard::On(_) => Some(now),
        crate::calls::Heard::Off => None,
        crate::calls::Heard::Nothing => {
            last.filter(|at| (0.0..crate::calls::UNSURE).contains(&(now - at)))
        }
    }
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

// Pins which why and goal each decision gives its pass. Which survey a
// garbage pass beside another disk's is handed is chosen in `passes`,
// which needs two watched disks in one step, and no fixture builds that,
// so this test doesn't cover it.
#[cfg(test)]
mod tests {
    use super::deletes::ends_waiting;
    use super::nix_garbage::min_free_again;
    use super::passes::{in_a_row, pressed, spacing_ended, survey_spacing};
    use super::revived::{GaveUp, held_at, judged, revived_hold};
    use super::surveying::upkept_after;
    use super::{Band, Decision, Goal, Walked, Why, aim, call_goes_on};
    use crate::collected::Deletes;
    use crate::pass::End;
    use std::collections::BTreeMap;

    #[test]
    fn only_an_ask_whose_resting_garbage_its_pass_took_none_of_ends_waiting() {
        // An account reads any answer but waiting as its garbage taken, and
        // the guard's own passes go on past garbage the rest keeps; past a
        // rest only for little, an account's goes on too.
        let rested = Deletes {
            rested: true,
            ..Deletes::default()
        };
        let little = Deletes {
            little: true,
            ..rested
        };
        let short = [
            End::Exhausted,
            End::Stalled,
            End::Stopped,
            End::Unfinished,
            End::Waiting,
            End::Failed("nix failed".to_owned()),
        ];
        let none: [String; 0] = [];
        let some = ["/nix/store/a".to_owned()];
        let unrested = Deletes::default();
        let ask = Why::Collect;
        for end in &short {
            assert!(ends_waiting(end, ask, rested, &none), "{end:?}");
            assert!(!ends_waiting(end, ask, rested, &some), "took: {end:?}");
            assert!(!ends_waiting(end, ask, unrested, &none), "kept: {end:?}");
            assert!(!ends_waiting(end, ask, little, &none), "little: {end:?}");
            for why in [Why::Reach, Why::Garbage] {
                assert!(!ends_waiting(end, why, rested, &none), "{why:?}: {end:?}");
            }
        }
        let reached = ends_waiting(&End::Reached, ask, rested, &none);
        assert!(!reached, "an ask that reached its room waits");
    }

    #[test]
    fn a_survey_shorter_than_five_seconds_spaces_nothing() {
        let spaced: Vec<f64> = [4.9, 5.0, 600.0, 1800.0]
            .into_iter()
            .map(survey_spacing)
            .collect();
        assert_eq!(
            spaced,
            [0.0, 60.0, 7200.0, 10800.0],
            "a survey was spaced other than not at all under five seconds, then twelve \
             times its walk up to three hours"
        );
    }

    #[test]
    fn a_pass_follows_in_a_row_from_when_the_spacing_let_it_go() {
        // A rest that ended at 1,000 s, with a quarter hour to follow it
        // in, and a spacing that ended at 4,600 s or not at all.
        let follows = |held: Option<f64>, now: f64| in_a_row(1000.0, held, now, 900.0);
        assert!(
            follows(None, 1900.0) && !follows(None, 1901.0),
            "a pass nothing held off didn't count from its rest's end"
        );
        assert!(
            follows(Some(4600.0), 5500.0) && !follows(Some(4600.0), 5501.0),
            "a pass the spacing held off didn't count from the spacing's end"
        );
        assert!(
            !follows(Some(400.0), 1901.0),
            "a spacing that ended before the rest moved when the pass could go"
        );
    }

    #[test]
    fn a_spacing_has_ended_only_once_its_survey_is_behind_the_clock_by_it() {
        let tick = |wall: f64| crate::clock::Tick {
            wall,
            monotonic: 50_000.0,
            suspended: 0.0,
            boot: String::new(),
        };
        // A walk of 300 s that ended at 10,000 s spaces until 13,600 s.
        let surveyed = Some((10_000.0, 300.0));
        let ended: Vec<Option<f64>> = [9000.0, 13_599.0, 13_600.0, 13_700.0]
            .into_iter()
            .map(|wall| spacing_ended(surveyed, &tick(wall)))
            .collect();
        assert_eq!(
            ended,
            [None, None, Some(50_000.0), Some(49_900.0)],
            "a spacing ended other than twelve walks after a survey behind the clock"
        );
        assert_eq!(
            spacing_ended(Some((10_000.0, 4.0)), &tick(13_700.0)),
            None,
            "a survey too short to space any held a pass off"
        );
        assert_eq!(spacing_ended(None, &tick(13_700.0)), None);
    }

    #[test]
    fn a_call_goes_on_a_minute_through_silence_and_ends_at_a_word() {
        use crate::calls::Heard;
        let on = Heard::On(std::path::PathBuf::from("/run/user/1000/calls-heard"));
        assert_eq!(call_goes_on(&on, None, 100.0), Some(100.0));
        assert_eq!(
            call_goes_on(&Heard::Nothing, Some(100.0), 159.0),
            Some(100.0),
            "a call ended the moment its account said nothing"
        );
        assert_eq!(
            call_goes_on(&Heard::Nothing, Some(100.0), 160.0),
            None,
            "a call went on past a minute of nothing said"
        );
        assert_eq!(
            call_goes_on(&Heard::Off, Some(100.0), 101.0),
            None,
            "a call went on though its account said it ended"
        );
        assert_eq!(
            call_goes_on(&Heard::Nothing, None, 100.0),
            None,
            "silence began a call"
        );
    }

    #[test]
    fn any_upkeep_of_a_step_that_kept_unvouched_brings_the_retry_once() {
        // Two disks' upkeep passes in one step, as a user guard watching a
        // home pool and a build image makes, the later one keeping what
        // only the unheard system daemon could vouch for.
        let (wall, retry) = (100_000.0, 79_000.0);
        let judged = |kept: [bool; 2], before: bool| {
            kept.iter()
                .fold(None, |upkept: Option<(f64, bool)>, &kept| {
                    upkept_after(upkept.map(|(at, _)| at), (wall, retry), before, kept).or(upkept)
                })
        };
        assert_eq!(
            judged([false, true], false),
            Some((retry, true)),
            "a later disk's unvouched keep was lost to an earlier disk that kept nothing"
        );
        assert_eq!(
            judged([true, false], false),
            Some((retry, true)),
            "a later disk that kept nothing took back the retry an earlier one set"
        );
        assert_eq!(
            judged([false, true], true),
            Some((wall, false)),
            "a retry that kept unvouched again was retried"
        );
    }

    #[test]
    fn a_disk_worse_than_filling_or_forecast_to_be_goes_past_a_survey_s_spacing() {
        let cases = [
            (Decision::Reach(Band::NearlyFull), Band::Filling),
            (Decision::Reach(Band::CriticallyFull), Band::NearlyFull),
            (Decision::Reach(Band::NearlyFull), Band::NearlyFull),
            (Decision::Reach(Band::Filling), Band::Filling),
            (Decision::Reach(Band::Filling), Band::Healthy),
            (Decision::Upkeep, Band::Healthy),
        ];
        let went: Vec<bool> = cases
            .iter()
            .map(|&(decision, band)| pressed(decision, band))
            .collect();
        assert_eq!(
            went,
            [true, true, true, false, false, false],
            "a pass went past a survey's spacing other than for a disk worse than filling \
             or forecast to be"
        );
    }

    #[test]
    fn a_failing_min_free_read_waits_twice_as_long_each_time_up_to_an_hour() {
        let waits: Vec<f64> = (1..=7).map(min_free_again).collect();
        assert_eq!(
            waits,
            [300.0, 600.0, 1200.0, 2400.0, 3600.0, 3600.0, 3600.0],
            "failures in a row waited other than 5, 10, 20 and 40 minutes, then hourly"
        );
    }

    #[test]
    fn a_path_nix_keeps_calling_alive_is_held_twice_as_long_each_time_up_to_four_hours() {
        let holds = [0, 1, 2, 3, 4, 5, u32::MAX].map(revived_hold);
        assert_eq!(
            holds,
            [900.0, 1800.0, 3600.0, 7200.0, 14400.0, 14400.0, 14400.0],
            "refusals after the first held other than 15, 30 and 60 minutes, two hours, then four"
        );
    }

    #[test]
    fn a_given_up_alive_batch_waits_a_first_hold_then_leaves_out_what_it_met_by_name() {
        let met = ["a", "b", "c", "d"].map(str::to_owned);
        let mark = GaveUp::again(None, (100.0, 110.0), &met);
        let held = |revived: &BTreeMap<String, (f64, u32)>, now: f64, met_out: bool| {
            let held = held_at(revived, Some(&mark), now, met_out).into_iter();
            held.cloned().collect::<Vec<_>>()
        };
        // Four met in a give-up's step from 100 s to 110 s, their holds set
        // back to the first by a root leaving, beside one it never tried,
        // due since before the step, one refused at 600 s, and one an
        // ordinary batch of that step met, which the give-up didn't.
        let four = met.clone().map(|path| (path, (109.0, 0)));
        let others = [("e", -1000.0), ("f", 600.0), ("g", 105.0)];
        let others = others.map(|(path, at)| (path.to_owned(), (at, 0)));
        let revived: BTreeMap<_, _> = four.into_iter().chain(others).collect();
        let every = ["a", "b", "c", "d", "e", "f", "g"];
        let in_step = held(&revived, 100.0, true);
        assert_eq!(in_step, every, "tried in the give-up's own step");
        assert_eq!(held(&revived, 1009.0, true), every, "tried in a first hold");
        let own = ["a", "b", "c", "d", "f"];
        let named = held(&revived, 1450.0, true);
        assert_eq!(named, own, "the four met, or one in its own hold, tried");
        let later = held(&revived, 9000.0, true);
        assert_eq!(later, met, "the four met offered before a try judged them");
        let alone = held(&revived, 1450.0, false);
        assert_eq!(alone, ["f"], "held past own holds with no rest to offer");
        let set_back = held(&revived, 50.0, true);
        let ahead = ["a", "b", "c", "d", "f", "g"];
        assert_eq!(set_back, ahead, "held past their own holds before the step");
        // A give-up after keeps those before, so eight live paths can't swap
        // in fours ahead of a dead one.
        let after = GaveUp::again(Some(mark.clone()), (2000.0, 2010.0), &["h".to_owned()]);
        let kept: Vec<&String> = after.met.iter().collect();
        assert_eq!(kept, ["a", "b", "c", "d", "h"], "forgot an earlier give-up");
        let timed = (after.began, after.ended);
        assert_eq!(timed, (2000.0, 2010.0), "timed by an earlier give-up");
    }

    #[test]
    fn a_give_ups_names_end_only_with_a_try_that_judged_the_batch() {
        use crate::pass::{HELD_BY_RUNNING, Outcome, REFUSED_BY_SYSTEM};
        let kept = |why: &str| judged(&Outcome::Kept(why.to_owned()));
        assert!(judged(&Outcome::Reclaimed), "a take kept the names");
        assert!(kept(HELD_BY_RUNNING), "one running programs hold kept them");
        assert!(kept(REFUSED_BY_SYSTEM), "one the system refuses kept them");
        let failed = Outcome::Failed("nix store delete timed out".to_owned());
        assert!(judged(&failed), "a delete that failed kept them");
        let gave_up = Outcome::Failed(crate::garbage::gave_up());
        assert!(!judged(&gave_up), "a give-up ended them");
        // Each of these is kept before a delete runs, so the rest of the
        // batch wasn't reached and the names must stay.
        let unreached = [
            "Nix's deletes rest, each reading all its links",
            "another process is writing Nix's database",
            "its listing was found stale this pass",
            crate::host::STOPPED,
        ];
        for why in unreached {
            assert!(!kept(why), "a try put off by {why:?} ended them");
        }
    }

    fn walked(seconds: f64) -> Walked {
        Walked {
            seconds,
            read: Some(4096),
        }
    }

    #[test]
    fn each_decision_aims_its_pass_with_its_why_and_the_survey_it_was_given() {
        let garbage = aim(Decision::Collect, None);
        assert_eq!(
            (garbage.goal, garbage.why, garbage.surveyed),
            (Goal::Upkeep, Why::Garbage, None)
        );
        let beside = aim(Decision::Collect, Some(walked(1.5)));
        assert_eq!(
            (beside.why, beside.surveyed),
            (Why::Garbage, Some(walked(1.5)))
        );
        let reach = aim(Decision::Reach(Band::Filling), Some(walked(2.0)));
        assert_eq!(
            (reach.goal, reach.why, reach.surveyed),
            (Goal::Reach, Why::Reach, Some(walked(2.0)))
        );
        assert_eq!(reach.band, Band::Filling);
        let upkeep = aim(Decision::Upkeep, Some(walked(3.0)));
        assert_eq!(
            (upkeep.why, upkeep.surveyed),
            (Why::Upkeep, Some(walked(3.0)))
        );
    }
}
