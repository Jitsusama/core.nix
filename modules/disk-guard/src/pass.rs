//! Carrying out a plan: reclaim a batch, let the frees settle, measure
//! them, and plan again.

use crate::band::{Band, Space, Thresholds};
use crate::decide::Decision;
use crate::plan::{Candidate, Class, Group, Key, Step, plan};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;

mod lines;
mod measuring;
mod sessions;
pub use lines::{Spent, told, unheard_line, unpaid_line};
use measuring::{Stalls, Unmeasured};
pub use sessions::session_kept_none_line;
pub use sessions::{SessionKept, left_for_sessions, session_kept, session_kept_line};

/// How long a batch may go before the pass looks again at what its frees
/// are due: settling and measuring them, where a measure is.
const BATCH_SECONDS: f64 = 5.0;

/// A batch freeing under this share of its prediction made no progress,
/// and this many of them running in a group stop that group: something is
/// holding its extents, a snapshot, a reflink or a hard link, and deleting
/// more of it won't help. The pass goes on to the next group, which may
/// hold what will.
const STALL_SHARE: f64 = 0.1;
const STALL_BATCHES: usize = 3;

/// The least a batch must predict for its measurement to mean anything. A
/// build writes a gigabyte in seconds, so a batch of temp files predicting
/// a few megabytes measures the writer, not itself: it counts no stall,
/// though what it frees still teaches.
const STALL_FLOOR: u64 = 1 << 30;

/// The longest a routine pass goes before it ends unfinished, leaving the
/// rest due. Each entry is judged against every process, so a pass is as
/// long as what's due: on 12 November a laptop's upkeep held 38,000 quest
/// entries at 3.6 s each, a day and a half, and every switch restarted it
/// within the hour, so its upkeep was never once recorded, its memory went
/// unsaved, and every stop waited on an entry until systemd killed it.
/// Twenty minutes keeps the survey each pass begins with a small share.
pub const ROUTINE_LONGEST: f64 = 20.0 * 60.0;

/// The longest a pass reaching for room on a disk no worse than filling
/// goes before it ends unfinished, so the next step surveys again. On 23
/// November an account's reach judged its survey's 88,000 offers for 15
/// hours, never offered what had come since and never saying a pass. A
/// fuller disk's goes on, since a survey's walk there clears nothing while
/// it runs; on a filling one, two hours keeps a 40-minute walk a fraction.
pub const REACH_LONGEST: f64 = 2.0 * 60.0 * 60.0;

/// The filesystem a pass works on.
pub trait Disk {
    fn space(&mut self) -> io::Result<Space>;
    /// Waits until what was deleted shows as free.
    fn settle(&mut self) -> io::Result<()>;
    /// Monotonic seconds.
    fn now(&self) -> f64;
}

/// Reclaims one candidate, judging it once more first.
pub trait Reclaimer {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome;

    /// Whether a stop waits, which ends the pass before its next
    /// candidate. Once one waits the pacer stops resting, and on 10
    /// November a pass of thousands of cache files went on unpaced until
    /// systemd killed the guard 90 s after its stop, its desktop shell gone
    /// with it.
    fn stopping(&self) -> bool {
        crate::commands::stop_waiting()
    }

    /// Whether this pass kept garbage that waits for a rest or another
    /// process to finish, so a pass reaching for room ends there rather
    /// than taking what costs more to lose than garbage while it waits.
    fn waiting(&self) -> bool {
        false
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Reclaimed,
    /// Judged again and kept, with why.
    Kept(String),
    Failed(String),
}

/// Why a delete kept a folder written to as it was emptied: what it
/// held before is gone all the same.
pub const WRITTEN_AGAIN: &str = "written again while it was cleared, so what's new stays";

/// Why a linking of the store's files was kept, stopped part way as
/// its moment ended: what it linked by then stays linked.
pub const LINKED_IN_PART: &str = "stopped as the moment ended, keeping what it linked";

/// What a linking of the store's files is journalled as when it
/// begins, nothing ended yet: what it links from then on stays
/// linked, whether or not the guard that began it lives to say how
/// it ended.
pub const LINKING: &str = "begun, keeping what it links from here on";

/// Whether a keep for `why` took from the disk all the same, as a
/// journal's line of it is read too.
#[must_use]
pub fn kept_took(why: &str) -> bool {
    [WRITTEN_AGAIN, LINKED_IN_PART, LINKING].contains(&why)
}

impl Outcome {
    /// Whether it may have taken anything from the disk: a reclaim, one
    /// that failed, which may have unlinked part before it did, a
    /// folder kept for what was written as it was emptied, and a
    /// linking of the store's files stopped part way. Any other keep
    /// judged its candidate and touched nothing.
    #[must_use]
    pub fn took(&self) -> bool {
        match self {
            Outcome::Reclaimed | Outcome::Failed(_) => true,
            Outcome::Kept(why) => kept_took(why),
        }
    }
}

/// Why a delete kept a batch whose every path a running program holds by
/// Nix's link, which judges the paths themselves.
pub const HELD_BY_RUNNING: &str = "running programs hold all of it";

/// Why a delete kept a batch the system refused every path of.
pub const REFUSED_BY_SYSTEM: &str = "the system refuses to let it go";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// A healthy disk's upkeep: everything due, whatever free space says.
    Upkeep,
    /// What a survey of part of the sources offers, as upkeep takes it,
    /// without the rest of upkeep's survey: producers whose files said
    /// something new, or the trees whose owners ended.
    Produce,
    /// Free space back to the target.
    Reach,
    /// What Joel asked cleared: everything given, as a critically full
    /// disk's windows take it, whatever free space says.
    Clear,
}

/// How a pass that ended [`End::Waiting`] is journalled and answered, which
/// a user daemon reads back from the system daemon it asked.
pub const WAITING: &str = "waiting";

/// How a collect that ran out short of room is answered while Nix's
/// garbage is listed again or is to be: what it couldn't take may be
/// garbage only that listing names, so the asker's disk isn't emptied.
/// Every user daemon reads it as any end but waiting, as one from
/// before read the running out, and one that knows it notes it too.
/// A reach that ran out uncounted for it is journalled under it as
/// well, and so told in the status, where the notices and the bar's
/// disk piece each have words for it.
pub const RELISTING: &str = "relisting";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Reached,
    Exhausted,
    Stalled,
    /// A stop came, and what was left waits for the next start.
    Stopped,
    /// A routine pass ran `ROUTINE_LONGEST`, or one reaching for room on a
    /// disk no worse than filling ran `REACH_LONGEST`, and what was left is
    /// due again at the next step.
    Unfinished,
    /// A pass reaching for room kept garbage for a rest or another process
    /// and left what costs more to lose for when that's over.
    Waiting,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Learned {
    ratios: BTreeMap<String, (f64, f64)>,
}

impl Learned {
    /// The weight a kind's past keeps against each new measurement, so its
    /// ratio follows what it frees now.
    const MEMORY: f64 = 0.8;

    /// The share of its logical size a kind has been measured to free. A
    /// kind never measured is predicted at its size.
    pub fn ratio(&self, class: Class) -> f64 {
        match self.ratios.get(class.kind()) {
            Some(&(freed, logical)) if logical > 0.0 => (freed / logical).clamp(0.05, 2.0),
            _ => 1.0,
        }
    }

    pub fn learn(&mut self, class: Class, logical: f64, freed: f64) {
        let entry = self
            .ratios
            .entry(class.kind().to_owned())
            .or_insert((0.0, 0.0));
        *entry = (
            entry.0 * Self::MEMORY + freed,
            entry.1 * Self::MEMORY + logical,
        );
    }
}

/// What a pass did.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub end: End,
    /// The worst band it saw, whose windows it planned by.
    pub band: Band,
    /// The worst band a measure of its own found its disk in, by the
    /// thresholds alone, or none where it measured nothing: each
    /// measure it takes before it plans and each it makes of what it
    /// took, the last a pass that ends waiting makes among them. The band
    /// above also holds the one the pass was aimed in and the margin
    /// that keeps a disk in a band it is leaving, so it can't say how
    /// full the disk came to be: a forecast aims a reach at nearly full
    /// on a disk that measures filling.
    pub measured: Option<Band>,
    /// The disk's space as the last of those measures found it, or
    /// none where it measured nothing. A step measures its disk before
    /// any pass of it, so this is the newer once the pass ends, and
    /// the guard holds the disk by it until a step measures again.
    pub space: Option<Space>,
    /// Free space gained, measured.
    pub freed: u64,
    /// The listed size of what it took since it last measured, where the
    /// pass ended before measuring that: stopped between two takes, or
    /// failing as it settled or measured. On 11 December a pass took a
    /// 682 MB install and was stopped as it settled, and said it freed
    /// nothing, which was all its line gave. Only takes that finished
    /// count: one a stop or a failure cut part way is kept, with no
    /// size anything lists, so none here says nothing of such a take.
    pub unmeasured: u64,
    /// The times it settled to measure: once a batch for a pass reaching
    /// for room, and for a routine one once for as many batches as
    /// together predict enough for a measure to mean anything. Not the
    /// batches it took, which `Unmeasured` counts for itself.
    pub settles: usize,
    /// The seconds it waited for those to settle. A pass that can wait
    /// waits out the filesystem's own commit for each, so one take can
    /// cost half a minute here that no row otherwise says.
    pub settled: f64,
    /// How many of what it was offered its windows made due, as it last
    /// planned: those it judged and those its plan still held, which a
    /// pass its length cut leaves for the next.
    pub due: usize,
    /// Why what a pass its length cut took went unmeasured, where its
    /// closing measure failed: the pass keeps its end, so its line says
    /// this, or nothing would.
    pub unmeasured_for: Option<String>,
    pub actions: Vec<Acted>,
}

impl Report {
    /// Takes in `space`, a measure the pass made of its disk, for the
    /// worst band any of them found by `thresholds` alone, and as the
    /// last it made.
    fn found(&mut self, thresholds: &Thresholds, space: &Space) {
        let found = thresholds.band(space, Band::Healthy);
        self.measured = self.measured.max(Some(found));
        self.space = Some(*space);
    }

    /// A pass that has done nothing yet, begun on a disk last in `band`.
    fn begun(band: Band) -> Report {
        Report {
            end: End::Exhausted,
            band,
            measured: None,
            space: None,
            freed: 0,
            unmeasured: 0,
            settles: 0,
            settled: 0.0,
            due: 0,
            unmeasured_for: None,
            actions: Vec::new(),
        }
    }
}

/// One candidate a pass judged, and what became of it. Its class's
/// kind goes with its path, as its journal line keeps both: found
/// again by the path among the offers, two offered under one name
/// were both noted as the first's class.
#[derive(Clone, Debug, PartialEq)]
pub struct Acted {
    pub path: PathBuf,
    /// As `Class::kind` names its class.
    pub kind: &'static str,
    pub outcome: Outcome,
}

impl Acted {
    /// What tells the candidate judged from every other, as
    /// `Candidate::key` does.
    #[must_use]
    pub fn key(&self) -> Key {
        (self.path.clone(), self.kind)
    }
}

/// How a pass on a disk at least filling went wrong where nobody would
/// see it: what it tried all failed or was kept and it took nothing, or
/// something it ran timed out. What a pass took and never measured is
/// taken: a routine pass measures once for many batches, so one stopped
/// before that holds `freed` 0 beside hundreds of takes. On 11 November
/// a laptop's system guard went 90 minutes with every delete of the
/// store's garbage refused, saying only that it had nothing left to
/// clear.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Failing {
    /// What it tried and didn't keep on judging again.
    pub tried: usize,
    pub failed: usize,
    pub timed_out: bool,
    /// Why the last that failed did.
    pub last: String,
}

/// Whether `why`, an action's failure, says it ran out of time.
pub fn timed_out(why: &str) -> bool {
    why.contains(" ran past ")
}

/// How `report` went wrong, if it's a pass that ought to be told. A
/// batch given up on as stale isn't a failure: a switch roots new paths
/// between the listing and the delete, and the guard mends it by listing
/// again, or, for the batch of what came alive before, by holding what it
/// met longer. On 14 November each of two switches left an error line so.
///
/// What a pass took and never measured counts as taken by its listed
/// size. A command lists none, so one stopped as its own measure settles
/// still reads as a pass that took nothing.
pub fn failing(report: &Report) -> Option<Failing> {
    let failures: Vec<&str> = report
        .actions
        .iter()
        .filter_map(|acted| match &acted.outcome {
            Outcome::Failed(why) if !crate::garbage::stale(why) => Some(why.as_str()),
            _ => None,
        })
        .collect();
    let last = failures.last()?;
    let timed_out = failures.iter().any(|why| timed_out(why));
    let tried = report
        .actions
        .iter()
        .filter(|acted| !matches!(acted.outcome, Outcome::Kept(_)))
        .count();
    let took_nothing = report.freed == 0 && report.unmeasured == 0;
    (report.band >= Band::Filling && (took_nothing || timed_out)).then(|| Failing {
        tried,
        failed: failures.len(),
        timed_out,
        last: gist(last),
    })
}

/// The most a failure's reason says in a notice or a log line.
const GIST_CHARS: usize = 300;

/// A failure's reason in one line: a command's error stream can run to
/// pages of warnings and retries before the error that ended it, as Nix's
/// did asking each substituter four times, so the last line that says
/// `error:` is the one, else the first, cut to `GIST_CHARS`.
fn gist(why: &str) -> String {
    let lines = || why.lines().map(str::trim).filter(|line| !line.is_empty());
    let line = lines()
        .rfind(|line| line.contains("error:"))
        .or_else(|| lines().next())
        .unwrap_or(why);
    match line.char_indices().nth(GIST_CHARS) {
        Some((end, _)) => format!("{}...", &line[..end]),
        None => line.to_owned(),
    }
}

/// The error line a failing pass leaves in the guard's log, said at
/// `when`.
pub fn failed_line(failing: &Failing, report: &Report, when: &str) -> String {
    let shown = crate::units::shown;
    let freed = match (report.freed, report.unmeasured) {
        (0, 0) => "freed nothing".to_owned(),
        (0, unmeasured) => format!(
            "took {} as listed and measured none of it",
            shown(unmeasured)
        ),
        (freed, 0) => format!("freed only {}", shown(freed)),
        (freed, unmeasured) => format!(
            "freed only {}, with {} more as listed taken and never measured",
            shown(freed),
            shown(unmeasured)
        ),
    };
    let timing = if failing.timed_out {
        ", one timing out"
    } else {
        ""
    };
    format!(
        "disk-guard: error: at {when} a pass {} {freed}: {} of the {} it tried failed{timing}; \
         the last: {}",
        while_band(report.band),
        failing.failed,
        failing.tried,
        failing.last
    )
}

fn while_band(band: Band) -> &'static str {
    match band {
        Band::Healthy => "while healthy",
        Band::Filling => "while filling",
        Band::NearlyFull => "while nearly full",
        Band::CriticallyFull => "while critically full",
    }
}

/// What a pass with `goal` still has to free, given the space `before`
/// its next batch, the worst `band` it has seen and how long it has `ran`,
/// or how it ends there: a reach that reached its target, or a pass past
/// the longest it may run. Checked once a batch is measured, so what it
/// freed is counted.
fn still_to_free(
    goal: Goal,
    thresholds: &Thresholds,
    before: &Space,
    band: Band,
    ran: f64,
) -> Result<Option<u64>, End> {
    let remaining = match goal {
        Goal::Upkeep | Goal::Produce | Goal::Clear => None,
        Goal::Reach if before.free >= thresholds.target => return Err(End::Reached),
        Goal::Reach => Some(thresholds.target - before.free),
    };
    let longest = match goal {
        Goal::Upkeep => Some(ROUTINE_LONGEST),
        Goal::Reach if band <= Band::Filling => Some(REACH_LONGEST),
        Goal::Reach | Goal::Produce | Goal::Clear => None,
    };
    if longest.is_some_and(|longest| ran >= longest) {
        return Err(End::Unfinished);
    }
    Ok(remaining)
}

/// Takes what the plan says until free space reaches the target, nothing
/// is left to take, or deletes stop freeing anything. A pass reaching for
/// room settles and measures each batch before the next is planned, so a
/// writer filling the disk as it goes is planned for; a routine one, which
/// takes all that's due whatever a measure says, measures as `Unmeasured`
/// says. What each kind frees is learned from the measurement, never the
/// sum of sizes. The pass plans by the
/// worst band it has seen, so a disk freed from nearly full to filling
/// still reaches the target. A batch that stalls teaches nothing, since a
/// ratio learned from it would plan everything, and a group that keeps
/// stalling is left for the next: a pass ends stalled only when it then
/// runs out of anything else to take.
pub fn pass(
    disk: &mut impl Disk,
    reclaimer: &mut impl Reclaimer,
    candidates: &[Candidate],
    thresholds: &Thresholds,
    previous: Band,
    goal: Goal,
    learned: &mut Learned,
) -> Report {
    let mut report = Report::begun(previous);
    let mut taken = vec![false; candidates.len()];
    let mut band = previous;
    let began = disk.now();
    let mut stalls = Stalls::default();
    let mut unmeasured = Unmeasured::default();
    let floor = match goal {
        Goal::Upkeep | Goal::Produce => STALL_FLOOR,
        Goal::Reach | Goal::Clear => 0,
    };
    loop {
        let before = match disk.space() {
            Ok(space) => space,
            Err(error) => {
                report.unmeasured = unmeasured.listed();
                return failed(report, &error);
            }
        };
        band = thresholds.band(&before, band);
        report.band = report.band.max(band);
        report.found(thresholds, &before);
        let remaining =
            match still_to_free(goal, thresholds, &before, report.band, disk.now() - began) {
                Ok(remaining) => remaining,
                Err(end) => {
                    let measured =
                        unmeasured.measure(disk, thresholds, &mut report, learned, &mut stalls);
                    return ended(report, measured, end);
                }
            };
        let windows = match goal {
            Goal::Upkeep | Goal::Produce => Band::Healthy,
            Goal::Clear => Band::CriticallyFull,
            Goal::Reach => report.band,
        };
        let left: Vec<usize> = (0..candidates.len()).filter(|&i| !taken[i]).collect();
        let offered: Vec<Candidate> = left.iter().map(|&i| candidates[i].clone()).collect();
        let mut steps = plan(&offered, windows, None, |class| learned.ratio(class));
        report.due = report.actions.len() + steps.len();
        steps.retain(|step| !stalls.given_up.contains(&step.group));
        if steps.is_empty() {
            let measured = unmeasured.measure(disk, thresholds, &mut report, learned, &mut stalls);
            let end = if stalls.given_up.is_empty() {
                End::Exhausted
            } else {
                End::Stalled
            };
            return ended(report, measured, end);
        }

        let room = (!unmeasured.is_empty()).then(|| floor.saturating_sub(unmeasured.predicted));
        let taking = take(&steps, &offered, reclaimer, disk, goal, remaining, room);
        for &tried in &taking.tried {
            taken[left[tried]] = true;
        }
        report.actions.extend(taking.actions);
        let listed: u64 = taking.freeing.iter().map(|taken| taken.size).sum();
        // Asked again once the batch is done: a rest in its last take
        // may have found what the pass gives way to, or a stop come,
        // and the measure that follows may wait out a commit.
        if taking.stopped || reclaimer.stopping() {
            // A stop can't wait for a commit.
            report.unmeasured = unmeasured.listed() + listed;
            report.end = End::Stopped;
            return report;
        }
        // A batch that tried nothing met what is measured apart from
        // the takes the pass holds, so they are measured first.
        let apart_next = taking.tried.is_empty();
        let Taking {
            predicted,
            freeing: batch,
            groups,
            waiting,
            ..
        } = taking;
        // A command's measure is its own: of nothing taken before it,
        // and made before anything is taken after.
        let alone = batch.iter().any(|taken| taken.class.command());
        if !batch.is_empty() {
            unmeasured.add(&before, predicted, &batch, groups);
        }
        if waiting || alone || apart_next || unmeasured.predicted >= floor {
            let measured = unmeasured.measure(disk, thresholds, &mut report, learned, &mut stalls);
            if let Err(error) = measured {
                return failed(report, &error);
            }
        }
        if waiting {
            report.end = End::Waiting;
            return report;
        }
    }
}

/// The `report` of a pass that ends at `end` once what it had still to
/// measure was `measured`, or that failed measuring it. A pass its
/// length cut stays unfinished though that last measure failed: what it
/// took is said unmeasured with why, and the rest it never came to stays
/// due at the next step, where a failed upkeep's would wait for the next
/// upkeep.
fn ended(mut report: Report, measured: io::Result<()>, end: End) -> Report {
    match measured {
        Err(error) if end != End::Unfinished => return failed(report, &error),
        Err(error) => report.unmeasured_for = Some(error.to_string()),
        Ok(()) => {}
    }
    report.end = end;
    report
}

/// What one batch took of what a pass offered.
struct Taking<'a> {
    /// The places in what was offered of each candidate tried, kept or not.
    tried: Vec<usize>,
    /// What the plan said the reclaimed ones would free.
    predicted: u64,
    /// The candidates reclaimed, whose measurement teaches.
    freeing: Vec<&'a Candidate>,
    groups: Vec<Group>,
    actions: Vec<Acted>,
    /// Whether the guard was stopping before the batch was done.
    stopped: bool,
    /// Whether, reaching for room, the reclaimer kept garbage to wait for.
    waiting: bool,
}

/// Takes the plan's steps over `offered` into one batch, until it holds
/// enough for `remaining`, a command is to be measured alone, its time is
/// up, the guard is stopping or, reaching for room, the reclaimer kept
/// garbage to wait for. `room` says, where the pass holds takes it has
/// yet to measure, how much more they may predict before they are
/// measured: the batch ends there, and beside them no command is run and
/// no take begun that predicts `STALL_FLOOR` by itself, since each of
/// those is measured apart. A batch that so tried nothing asks for what
/// is held to be measured first.
fn take<'a>(
    steps: &[Step],
    offered: &'a [Candidate],
    reclaimer: &mut impl Reclaimer,
    disk: &impl Disk,
    goal: Goal,
    remaining: Option<u64>,
    room: Option<u64>,
) -> Taking<'a> {
    let started = disk.now();
    let mut taking = Taking {
        tried: Vec::new(),
        predicted: 0,
        freeing: Vec::new(),
        groups: Vec::new(),
        actions: Vec::new(),
        stopped: false,
        waiting: false,
    };
    for step in steps {
        let candidate = &offered[step.index];
        // Asked first: a stop can't wait for what is held to be measured.
        if reclaimer.stopping() {
            taking.stopped = true;
            break;
        }
        // A command is measured alone, so what it frees is credited to no
        // one else, and is measured before anything more goes, since it may
        // have been enough.
        if candidate.class.command() && (room.is_some() || !taking.freeing.is_empty()) {
            break;
        }
        // A take that could stall its group by itself is judged by its own
        // measure, which small ones that freed before it would hide.
        if room.is_some() && step.predicted >= STALL_FLOOR {
            break;
        }
        taking.tried.push(step.index);
        let outcome = reclaimer.reclaim(candidate);
        let freeing = outcome == Outcome::Reclaimed;
        if freeing {
            taking.predicted += step.predicted;
            taking.freeing.push(candidate);
            if !taking.groups.contains(&step.group) {
                taking.groups.push(step.group);
            }
        }
        taking.actions.push(Acted {
            path: candidate.path.clone(),
            kind: candidate.class.kind(),
            outcome,
        });
        if goal == Goal::Reach && reclaimer.waiting() {
            taking.waiting = true;
            break;
        }
        let enough = remaining.is_some_and(|remaining| taking.predicted >= remaining);
        let full = room.is_some_and(|room| taking.predicted >= room);
        let measure = freeing && candidate.class.command();
        if enough || full || measure || disk.now() - started >= BATCH_SECONDS {
            break;
        }
    }
    taking
}

fn failed(mut report: Report, error: &io::Error) -> Report {
    report.end = End::Failed(error.to_string());
    report
}

/// What the next reach on a disk skips once a pass for `decision` there
/// ended at `end` having tried `tried`, from what it skipped, `skipped`.
///
/// Only a reach its length cuts, one no worse than filling, skips what a
/// cut one judged, so none judges the same two hours of offers again. One
/// cut adds the files every pass in its step tried, which for a disk an
/// image is backed by may hold a few its own pass never judged; one that
/// waited, stalled or was stopped
/// keeps what was skipped, and so does a collection of Nix's garbage,
/// which runs in a reach's rest. Anything else (a reach that got through
/// or ran at a worse band, or upkeep, which a healthy disk alone gets)
/// skips nothing more. A command or a garbage batch is named, not found,
/// and its name comes again each round for other work (the oldest batch
/// is always the first), so only files are kept, each told by its kind:
/// a file may lie at a command's very name. It lives only in memory, so
/// a guard started afresh judges everything again.
pub fn skipped_after(
    skipped: Option<BTreeSet<Key>>,
    decision: Decision,
    end: &End,
    tried: &BTreeSet<Key>,
) -> Option<BTreeSet<Key>> {
    let cuttable = matches!(decision, Decision::Reach(band) if band <= Band::Filling);
    match end {
        End::Unfinished if cuttable => {
            let mut skipped = skipped.unwrap_or_default();
            skipped.extend(tried.iter().filter(|key| !named(key)).cloned());
            Some(skipped)
        }
        End::Waiting | End::Stalled | End::Stopped if cuttable => skipped,
        _ if decision == Decision::Collect => skipped,
        _ => None,
    }
}

/// Whether a candidate's key is a command's or garbage's rather than
/// a file's, by its kind: a file's path may hold the mark
/// `survey::named` writes, and one may lie at a command's very name.
fn named((_, kind): &Key) -> bool {
    Class::runs(kind)
}

/// The `offers` a reach skipping `skipped` is given, each told by `key`:
/// all of them when skipping would leave no file, since a reach given only
/// what is named (garbage batches and commands, never skipped) would call
/// the disk exhausted, and tell Joel to delete by hand, over files it was
/// never shown.
pub fn left_to_judge<T: Clone>(
    offers: &[T],
    skipped: Option<&BTreeSet<Key>>,
    key: impl Fn(&T) -> Key,
) -> Vec<T> {
    let Some(skipped) = skipped else {
        return offers.to_vec();
    };
    let left: Vec<T> = offers
        .iter()
        .filter(|offer| !skipped.contains(&key(offer)))
        .cloned()
        .collect();
    if left.iter().all(|offer| named(&key(offer))) {
        offers.to_vec()
    } else {
        left
    }
}

/// Whether a reach skipping `skipped` had judged every file among
/// `offers`, each told by `key`, so `left_to_judge` gives it all of
/// them. It then starts afresh: kept, the skip set would cover the same
/// files again, and every reach after would judge the same two hours.
/// What is named is never skipped, so it counts for neither.
pub fn judged_all<T>(
    offers: &[T],
    skipped: Option<&BTreeSet<Key>>,
    key: impl Fn(&T) -> Key,
) -> bool {
    skipped.is_some_and(|skipped| {
        let files: Vec<Key> = offers
            .iter()
            .map(&key)
            .filter(|found| !named(found))
            .collect();
        !files.is_empty() && files.iter().all(|found| skipped.contains(found))
    })
}
