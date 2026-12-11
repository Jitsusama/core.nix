//! Measuring what holds the disks: a thread of its own sizes every
//! holder, and stands down as a writers' hold begins.

use super::{Guard, held_off};
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::disk_reads::{Walk, Walked};
use crate::holders::{Asking, Clears, LastMeasure, LastWalk};
use crate::hours::Hours;
use crate::journal::Line;
use crate::ledger::Noted;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::thread::JoinHandle;

mod says;
mod why;
use why::{Asks, Hour, Why};

/// What hears each line the guard says of a measure.
type Hears = Arc<dyn Fn(&str) + Send + Sync>;

/// What the next measure of what holds the disks goes by.
#[derive(Default)]
pub(super) struct Again {
    /// Whether it is to begin on the next step, a clear asked for having
    /// just changed the holders.
    pub(super) asked: bool,
    /// Whether the last, which no clear asked for, was cut short: it
    /// goes on in its hours.
    cut_short: bool,
    /// When the guard last said its hours keep a measure waiting.
    waited: Option<f64>,
    /// What hears each line the guard says of a measure, beside the
    /// line being said: what a case listens with.
    hears: Option<Hears>,
    /// Each path a clear took from within the day, with when. A place
    /// one lies in, or under, is sized whatever rest its last walk
    /// earned where the clear is no older than the walk, so no holder
    /// says for a day what a clear has since taken. Kept until a day
    /// old and not until a measure, so one cut short, or whose thread
    /// never ran, loses none; a guard started again reads them from
    /// its journal.
    cleared: Clears,
}

/// How many of the folders a fold left standing its line names, the
/// shallowest first: the rest are counted.
const NAMED: usize = 3;

impl Again {
    /// What the next measure goes by as a guard starts, the last
    /// guard having `left` one unfinished or not: one a clear asked
    /// for is owed at once still, where cut short by the guard's end
    /// it waited for its hours as if nobody had asked.
    pub(super) fn after(left: Option<&LastMeasure>) -> Again {
        Again {
            asked: left.is_some_and(|left| left.asked),
            ..Again::default()
        }
    }

    /// Notes a measure cut short, or never begun, as owed: at once
    /// where a clear `asked` for it, and in its hours otherwise.
    fn owes(&mut self, asked: bool) {
        if asked {
            self.asked = true;
        } else {
            self.cut_short = true;
        }
    }

    /// Says `line` of a measure in the guard's log, at `level`, and
    /// hands it to what a case has listen.
    fn says(&self, level: &str, line: &str) {
        say!("{level}disk-guard: {line}");
        if let Some(hears) = &self.hears {
            hears(line);
        }
    }

    /// Notes that a clear took from `path` at `at`, in wall seconds,
    /// and says so in the guard's log once more are noted than are
    /// kept apart: folders then stand for them, and each place in or
    /// over one that was walked before the newest clear beneath it is
    /// walked again, which where the root is one reads gigabytes.
    pub(super) fn took(&mut self, path: &Path, at: f64) {
        self.took_to(&mut std::io::stderr(), path, at);
    }

    /// As `took`, saying its line to `log`.
    fn took_to(&mut self, log: &mut dyn std::io::Write, path: &Path, at: f64) {
        if let Some(folded) = crate::holders::took(&mut self.cleared, path, at) {
            let (most, kept, count) = (crate::holders::CLEARS, folded.kept, folded.stood.len());
            // The shallowest stand over the most places, so they are
            // the ones named where there are too many to name.
            let named: Vec<String> = folded
                .stood
                .iter()
                .take(NAMED)
                .map(|folder| crate::quoted(folder))
                .collect();
            let more = match count.saturating_sub(NAMED) {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            crate::tell(
                log,
                format_args!(
                    "disk-guard: clears took from more than {most} paths within a day, so \
                     the fullest folders stand for the clears beneath them, {count} in this \
                     fold: {}{more}; {kept} kept in all: no place in or over such a folder \
                     rests on a walk older than the newest clear beneath it",
                    named.join(", ")
                ),
            );
        }
    }

    /// What the guard's log says where its `hours` keep a measure
    /// waiting at `now`, the last `whole` one as old as it is
    /// (`why::waits`), noted as said, so it is said once a day and not
    /// at each step.
    fn waits(&mut self, whole: Option<f64>, hours: Hours, now: f64) -> Option<String> {
        let line = why::waits(whole, hours, now, self.waited)?;
        self.waited = Some(now);
        Some(line)
    }

    /// Begins a measure at `now`: no longer asked for, owed or waited
    /// for, it is handed each clear within the day, those an `earlier`
    /// run of the guard journalled among them, which a guard's first
    /// measure takes.
    fn begins(&mut self, now: f64, earlier: Vec<(PathBuf, f64)>) -> Clears {
        (self.asked, self.cut_short, self.waited) = (false, false, None);
        // A clear a day old ends no rest, so it is never noted: a
        // journal's end holds thousands, 6,339 on 10 December, which
        // noted before they were let go reached the most kept, and the
        // root stood for them at each guard's first measure, every
        // place walked and 7 GB read.
        let within = |at: f64| now - at < crate::holders::RESTS;
        for (path, at) in earlier.into_iter().filter(|(_, at)| within(*at)) {
            // One journalled ahead of now, the clock set back since,
            // is noted as of now: it ends each rest there is, and is
            // let go a day on rather than once the clock passes it.
            self.took(&path, at.min(now));
        }
        crate::holders::forget(&mut self.cleared, now);
        self.cleared.clone()
    }
}

/// What a whole measure did: of how many places, how many it walked,
/// how many it spared the walk, how many it rested, how many a fault
/// left short or with no size, and the costliest of the walks it made.
struct Ended {
    places: usize,
    walks: usize,
    spared: usize,
    rested: usize,
    short: usize,
    costliest: Vec<(PathBuf, LastWalk)>,
}

/// What a measure's thread gives: how long it took and what it read
/// from disk, with what it did, or none where it was cut short.
type Gave = (Walked, Option<Ended>);

/// What a measure's thread is handed: the state folder, when it began in
/// wall seconds, each clear within the day, how old a walk a place may
/// rest on, if any, what tells it to stop, and where its sizes go.
struct Handed {
    state: PathBuf,
    now: f64,
    cleared: Clears,
    rest: Option<f64>,
    stop: Arc<AtomicBool>,
    measured: super::Measured,
}

impl Handed {
    /// Measures `places` on the thread it is called on, at idle priority.
    fn measure(self, places: Vec<crate::holders::Place>) -> Gave {
        // At idle priority, so sizing never slows what the person or a
        // build does. A Mac's only way lowers the whole process, passes
        // too, so there it runs as it is.
        #[cfg(target_os = "linux")]
        crate::commands::idle();
        self.measure_by(places, &crate::holders::size, &mut std::io::stderr())
    }

    /// Measures `places`, each walked by `size`, and keeps what the
    /// measure found: the sizes for the status, short ones among them,
    /// and the ledger's entry, which keeps a short size apart. It says
    /// in `log`, the guard's, which places weren't sized whole and why:
    /// nothing else names them.
    fn measure_by(
        self,
        places: Vec<crate::holders::Place>,
        size: &crate::holders::Sizing,
        log: &mut dyn std::io::Write,
    ) -> Gave {
        let walk = Walk::start();
        let named = places.len();
        let boot = crate::subvolume::boot();
        let asking = Asking {
            now: self.now,
            stamp: &crate::holders::stamped,
            stop: &|| self.stop.load(Ordering::Relaxed),
            size,
            read: &crate::disk_reads::so_far,
            cleared: &self.cleared,
            rest: self.rest,
        };
        let Some(whole) = crate::holders::measure_kept(&self.state, places, boot, &asking) else {
            return (walk.end(), None);
        };
        if let Some(line) = crate::holders::left_short(&whole.short) {
            crate::tell(log, format_args!("disk-guard: {line}"));
        }
        // A ledger that won't write leaves the holders unsaid only in
        // how much they grew, and a guard started again without the
        // day each rested size is of. It keeps a size short by a
        // folder apart: the holder says that size, and nothing of
        // growth.
        let grew = whole.record(&self.state, self.now);
        let grew = grew.unwrap_or_else(|error| {
            crate::tell(log, format_args!("disk-guard: keeping the ledger: {error}"));
            crate::ledger::Grown::new()
        });
        let ended = Ended {
            places: named,
            walks: whole.walked,
            spared: whole.spared,
            rested: whole.rested.len(),
            short: whole.short.len(),
            costliest: whole.costliest,
        };
        let noted = Noted {
            grew,
            sized_at: whole.rested,
        };
        let measured = &mut *self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        *measured = Some((self.now, whole.sized, noted));
        (walk.end(), Some(ended))
    }
}

/// A measure of what holds the disks under way on its thread.
pub(super) struct Measuring {
    thread: JoinHandle<Gave>,
    /// Set as a writers' hold begins, for it to stop at the next folder.
    stop: Arc<AtomicBool>,
    /// Whether a clear asked for it: cut short, it goes on at any hour.
    asked: bool,
}

impl Guard {
    /// Has `hears` hear each line the guard says of a measure of what
    /// holds the disks, beside saying it: what a case hands a guard to
    /// prove what it says of one, and when.
    pub fn measure_heard_by(&mut self, hears: Hears) {
        self.remeasure.hears = Some(hears);
    }

    /// When the last measure to end whole began, in wall seconds: this
    /// guard's, or the one before's as its ledger kept it.
    fn measured_whole(&self) -> Option<f64> {
        let measured = self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        measured.as_ref().map(|(at, ..)| *at)
    }

    /// Whether a disk is below healthy or holds more than its budget:
    /// only then is what holds the disks measured.
    fn pressed(&self) -> bool {
        let budget = self.config.budget;
        self.watched.values().any(|watched| {
            watched.band != Band::Healthy
                || budget
                    .zip(watched.space.as_ref())
                    .is_some_and(|(budget, space)| {
                        space.total.saturating_sub(space.free) > budget.of(space.total)
                    })
        })
    }

    /// Starts measuring what holds the disks, when one is below healthy
    /// or holds more than its budget, and a measure begins (`why`): the
    /// first in its hours, or one a clear asked for, unless one still
    /// runs.
    pub(super) fn measure_holders(&mut self, now: f64) {
        let held = held_off(self.writers_held, self.worst_band());
        let hours = self.config.holders.hours;
        if let Some(measuring) = &self.measuring
            && !measuring.thread.is_finished()
        {
            // Under way as a hold begins, it stands down: begun before a
            // call it read on through it, a quarter of an hour at 70 MB
            // a second on 8 December.
            if held && !measuring.stop.swap(true, Ordering::Relaxed) {
                let goes_on = says::goes_on(measuring.asked, hours);
                self.remeasure.says("", &says::stood_down(&goes_on));
            }
            return;
        }
        if let Some(Measuring { thread, asked, .. }) = self.measuring.take() {
            if let Ok((walked, ended)) = thread.join() {
                self.measure_ended(now, asked, walked, ended);
            } else {
                // Its thread panicked, and no line would say the
                // measure the log saw begin ever ended.
                let began = self.memory.holders_measured.as_ref();
                let at = began.map_or(now, |began| began.at);
                self.remeasure.says(WARNING_LEVEL, &says::unheard(at));
            }
        }
        if !self.pressed() {
            return;
        }
        let used = self
            .watched
            .iter()
            .filter_map(|(disk, watched)| {
                let space = watched.space.as_ref()?;
                Some((*disk, space.total.saturating_sub(space.free)))
            })
            .collect();
        let sources: std::collections::BTreeSet<String> =
            self.config.sources.keys().cloned().collect();
        let last = self.memory.holders_measured.as_ref();
        let asks = Asks {
            asked: self.remeasure.asked,
            // One the last guard left unfinished is cut short too.
            cut_short: self.remeasure.cut_short || self.unfinished.is_some(),
            // A source the last measure didn't size shows unsized until
            // one does. One gone leaves nothing unsized, so it waits; one
            // renamed is new by its name, which its holders are owned by,
            // so it is sized.
            unsized_source: last.is_some_and(|last| {
                last.sources
                    .as_ref()
                    .is_none_or(|sized| !sources.is_subset(sized))
            }),
            last,
            used: &used,
        };
        let hour = Hour::at(hours, now);
        let Some(why) = asks.why(hour, now) else {
            // By the last to end whole: the last begun says nothing
            // of how old the sizes are where each since was cut short.
            let whole = self.measured_whole();
            let waits = hours.and_then(|hours| self.remeasure.waits(whole, hours, now));
            if let Some(line) = waits {
                self.remeasure.says(WARNING_LEVEL, &line);
            }
            return;
        };
        // It keeps for the hold's end: it sizes every holder whole, 23 GB
        // read in seventeen minutes on 8 December, begun three minutes
        // into a call.
        if held {
            return;
        }
        let asked = why == Why::Asked;
        let began = LastMeasure {
            at: now,
            used,
            took: 0.0,
            sources: Some(sources),
            asked,
        };
        self.begin_measure(began, asked, hour, &why.words(hours));
    }

    /// Begins the measure `began` on a thread of its own, saying so
    /// with `why`, a place resting as `hour` has it.
    fn begin_measure(&mut self, began: LastMeasure, asked: bool, hour: Hour, why: &str) {
        let now = began.at;
        let cleared = self.remeasure.begins(now, self.journal.took());
        let rest = why::rest(self.worst_band(), hour);
        // Said, since restarts closer together than a measure lasts each
        // throw one away.
        if let Some(unfinished) = self.unfinished.take() {
            say!(
                "disk-guard: the measure of what holds the disks begun at {unfinished:.0} \
                 didn't finish, so it begins again"
            );
        }
        self.memory.holders_measured = Some(began);
        // Saved at this step, so a guard restarted while it measures finds
        // it unfinished and says so as it measures again.
        self.saved_at = None;
        let places = crate::holders::places(&self.config);
        let begins = says::begins(now, why, places.len(), rest);
        self.remeasure.says("", &begins);
        let stop = Arc::new(AtomicBool::new(false));
        let handed = Handed {
            state: self.state().to_owned(),
            now,
            cleared,
            rest,
            stop: Arc::clone(&stop),
            measured: Arc::clone(&self.measured),
        };
        let started = std::thread::Builder::new()
            .name("holders".to_owned())
            .spawn(move || handed.measure(places));
        match started {
            Ok(thread) => {
                self.measuring = Some(Measuring {
                    thread,
                    stop,
                    asked,
                });
            }
            // Kept as begun, it stood for its hours' one measure, and
            // the night went by with none.
            Err(error) => {
                self.remeasure.owes(asked);
                self.remeasure.says(WARNING_LEVEL, &says::unbegun(&error));
            }
        }
    }

    /// Journals a measure that ended, begun at the wall time kept or
    /// `now`, with what it `ended` having done, or cut short where it
    /// gives none, when it goes on: at once where a clear `asked` for
    /// it, and in its hours otherwise. Says what it read in the guard's
    /// log, and after a whole one's line journals one for each of the
    /// costliest walks it made.
    fn measure_ended(&mut self, now: f64, asked: bool, walked: Walked, ended: Option<Ended>) {
        let began = self.memory.holders_measured.as_mut();
        // Stamped when it began, as every other walk is, so it sorts
        // beside the pass it ran with rather than at this later step.
        let at = began.as_ref().map_or(now, |began| began.at);
        if ended.is_some() {
            if let Some(began) = began {
                began.took = walked.seconds;
            }
            // Saved at this step, since how long it took spaces the next.
            self.saved_at = None;
        } else {
            // Cut short, it took no time yet, so a guard started again
            // finds it unfinished, and owed as this one has it.
            self.remeasure.owes(asked);
        }
        let goes_on = says::goes_on(asked, self.config.holders.hours);
        let line = says::ended(at, walked, ended.as_ref(), &goes_on);
        self.remeasure.says("", &line);
        let mut lines = vec![Line::Walk {
            at,
            step: "holders",
            seconds: walked.seconds,
            read: walked.read,
            spared: ended.as_ref().map(|ended| ended.spared),
            rested: ended.as_ref().map(|ended| ended.rested),
            // Said where a fault left any so, as the log's line is.
            short: ended
                .as_ref()
                .map(|ended| ended.short)
                .filter(|short| *short > 0),
            cut_short: ended.is_none(),
        }];
        let costliest = ended.map(|ended| ended.costliest).unwrap_or_default();
        lines.extend(
            costliest
                .into_iter()
                .map(|(path, walk)| Line::Sized { at, path, walk }),
        );
        for line in &lines {
            if let Err(error) = self.journal.write(line) {
                say!("disk-guard: journalling a walk: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Again, Handed};
    use crate::anchor::{Counted, Dir};
    use crate::holders::{Clears, Kind, Owner, Place, RESTS};
    use crate::hours::Hours;
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    // Where the measure's thread keeps what it found: a place a fault
    // left short by a folder is said among the holders at what its walk
    // counted, and the ledger keeps that size apart from the whole
    // ones, so a guard started again says it too and no measure reads
    // the hidden folder as growth.
    #[test]
    fn a_measures_thread_keeps_a_size_short_by_a_folder_apart_and_says_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let (state, folder) = (root.join("state"), root.join("src"));
        std::fs::create_dir_all(&state).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        let owner = Owner {
            kind: Kind::Other,
            name: "src".to_owned(),
        };
        let place = Place {
            path: folder.clone(),
            owner,
        };
        let handed = Handed {
            state: state.clone(),
            now: 100.0,
            cleared: Clears::new(),
            rest: Some(RESTS),
            stop: Arc::new(AtomicBool::new(false)),
            measured: Arc::new(Mutex::new(None)),
        };
        let measured = Arc::clone(&handed.measured);
        let size = |_: &Dir, counted: &mut Counted, _: &dyn Fn() -> bool| {
            let answered = std::io::Error::from_raw_os_error(libc::EIO);
            counted.miss(OsStr::new("Caches"), &answered);
            Ok(7)
        };
        let mut log = Vec::new();
        let (_, ended) = handed.measure_by(vec![place.clone()], &size, &mut log);
        assert_eq!(
            ended.map(|ended| ended.short),
            Some(1),
            "the measure's line doesn't count the place a fault left short"
        );
        // The log alone names the place and what its walk left out.
        let said = String::from_utf8(log).unwrap();
        let named = format!("{}: it left out \"Caches\": ", crate::quoted(&folder));
        assert!(
            said.starts_with("disk-guard: the measure of what holds the disks couldn't size 1 ")
                && said.contains(&named)
                && said.lines().count() == 1,
            "the guard's log doesn't say which place was left short, and by what: {said}"
        );
        let said = measured.lock().unwrap().take();
        assert_eq!(
            said.map(|(at, sized, _)| (at, sized)),
            Some((100.0, vec![(place, 7)])),
            "a place short by a folder isn't among the holders at what its walk counted"
        );
        let entries = crate::ledger::load(&state);
        let [entry] = entries.as_slice() else {
            panic!("one measure is one entry of the ledger, not {entries:?}");
        };
        assert_eq!(
            (entry.sizes.get(&folder), entry.short.get(&folder)),
            (None, Some(&7)),
            "the ledger keeps a size short by a folder among the whole, or not at all"
        );
    }

    // A guard's first measure is handed every clear its journal's end
    // holds, days of them. Noted before the old were let go, they
    // reached the most kept, the root stood for them all at the newest
    // one's time, and no place rested at any guard's first measure.
    #[test]
    fn clears_days_old_cost_no_place_its_rest_at_a_guards_first_measure() {
        let now = 10.0 * RESTS;
        let mut again = Again::default();
        let recent = (PathBuf::from("/proc/scratch/recent"), now - 600.0);
        again.took(&recent.0, recent.1);
        // As many as are kept and one, the oldest first as a journal
        // holds them: 6,339 on 10 December. The last is a second short
        // of a day old, and ends a rest still.
        let stale = (0..=most()).rev().map(|index| {
            let path = PathBuf::from(format!("/proc/trees/gone-{index}"));
            (path, now - RESTS - f64::from(index))
        });
        let yesterday = (PathBuf::from("/proc/scratch/yesterday"), now - RESTS + 1.0);
        let earlier = stale.chain([yesterday.clone()]).collect();
        let handed = again.begins(now, earlier);
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            [recent, yesterday],
            "clears a day old or more were noted, the root standing for them, or one \
             within the day wasn't"
        );
    }

    /// The most clears kept, as a count a case counts to.
    fn most() -> u32 {
        u32::try_from(crate::holders::CLEARS).expect("the most kept is a small number")
    }

    /// The path the `index`th clear of a case took from.
    fn gone(index: u32) -> PathBuf {
        PathBuf::from(format!("/proc/trees/gone-{index}"))
    }

    #[test]
    fn folders_coming_to_stand_for_the_clears_beneath_them_is_said_once_in_the_guards_log() {
        let mut again = Again::default();
        let mut log = Vec::new();
        for index in 0..most() {
            again.took_to(&mut log, &gone(index), 100.0);
        }
        // A path kept already is no more to keep.
        again.took_to(&mut log, &gone(0), 101.0);
        assert!(
            log.is_empty() && again.cleared.len() == crate::holders::CLEARS,
            "folders were said to stand for clears within the most kept: {}",
            String::from_utf8_lossy(&log)
        );
        again.took_to(&mut log, &gone(most()), 102.0);
        again.took_to(&mut log, &gone(most() + 1), 103.0);
        let said = String::from_utf8_lossy(&log);
        assert!(
            said.lines().count() == 1
                && said.contains("more than 4096 paths within a day")
                && said.contains("the fullest folders stand for the clears beneath them")
                && said.contains("1 in this fold: \"/proc/trees\"; 2 kept in all")
                && said.ends_with("older than the newest clear beneath it\n"),
            "the log doesn't say once that folders stand for the clears: {said}"
        );
        let trees = PathBuf::from("/proc/trees");
        assert_eq!(
            again.begins(104.0, Vec::new()),
            Clears::from([
                (trees.clone(), 101.0),
                (trees.join("gone-4096"), 102.0),
                (trees.join("gone-4097"), 103.0),
            ]),
            "the folder doesn't stand at the newest of its clears, with the later ones apart"
        );
    }

    // A fold's line is the one sign of what it costs: how many folders
    // came to stand, and the shallowest of them by name.
    #[test]
    fn a_fold_of_many_folders_counts_them_and_names_the_first_few() {
        let mut again = Again::default();
        let mut log = Vec::new();
        // Sixteen folders as full as one another: nine standing bring
        // the count under half.
        for index in 0..=most() {
            let path = format!("/proc/trees-{}/gone-{index}", index % 16);
            again.took_to(&mut log, Path::new(&path), 100.0);
        }
        let said = String::from_utf8_lossy(&log);
        let named = "9 in this fold: \"/proc/trees-0\", \"/proc/trees-1\", \"/proc/trees-10\" \
                     and 6 more; 1802 kept in all";
        assert!(
            said.lines().count() == 1 && said.contains(named),
            "the log doesn't count the folders standing and name three: {said}"
        );
    }

    // A guard that runs on notes its own clears, and lets go of them
    // only as a measure begins. Between two measures the day-old ones
    // counted towards the most kept, so fewer than that within a day
    // had folders stand for them.
    #[test]
    fn clears_a_day_older_than_the_one_noted_count_for_nothing_towards_the_most_kept() {
        let mut again = Again::default();
        let mut log = Vec::new();
        for index in 0..most() {
            again.took_to(&mut log, &gone(index), 100.0);
        }
        let fresh = (PathBuf::from("/proc/scratch/fresh"), 100.0 + RESTS);
        again.took_to(&mut log, &fresh.0, fresh.1);
        assert!(
            log.is_empty(),
            "folders were said to stand for clears a day apart: {}",
            String::from_utf8_lossy(&log)
        );
        let handed = again.begins(fresh.1 + 1.0, Vec::new());
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            [fresh],
            "clears a day older than the newest stood in the way of it"
        );
    }

    // A clear journalled ahead of now, the clock set back since, was
    // kept until the clock passed it by a day, ending every rest of
    // its place at every measure until then.
    #[test]
    fn a_clear_journalled_ahead_of_now_is_noted_as_of_now_and_let_go_a_day_on() {
        let now = 10.0 * RESTS;
        let mut again = Again::default();
        let ahead = PathBuf::from("/proc/scratch/ahead");
        let handed = again.begins(now, vec![(ahead.clone(), now + 5.0 * RESTS)]);
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            [(ahead, now)],
            "a clear from ahead of now isn't noted as of now"
        );
        assert_eq!(
            again.begins(now + RESTS, Vec::new()).len(),
            0,
            "a clear from ahead of now outlived its day"
        );
    }

    #[test]
    fn a_measure_is_handed_each_clear_within_the_day_however_the_one_before_ended() {
        let mut again = Again::default();
        again.took(Path::new("/proc/scratch/old"), 100.0);
        again.asked = true;
        let old = (PathBuf::from("/proc/scratch/old"), 100.0);
        let gone = (PathBuf::from("/proc/trees/gone"), 300.0);
        let journalled = (PathBuf::from("/proc/cache/emptied"), 50.0);
        let handed = again.begins(200.0, vec![journalled.clone()]);
        assert!(!again.asked, "a measure begun is still asked for");
        let both = [journalled.clone(), old.clone()];
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            both,
            "what an earlier run journalled, and this one's clear"
        );
        // Cut short, or its thread never run: the next is handed the
        // same, and what clears took from since.
        again.took(&gone.0, gone.1);
        let next = again.begins(400.0, Vec::new());
        assert_eq!(
            next.into_iter().collect::<Vec<_>>(),
            [journalled, old, gone.clone()],
            "what clears took from before the measure and since"
        );
        let later = again.begins(100.0 + RESTS, Vec::new());
        assert_eq!(
            later.into_iter().collect::<Vec<_>>(),
            [gone],
            "a clear a day old ends no rest: no walk that rests is older"
        );
    }

    // Said at each step, a guard waiting for its hours would write a
    // line every few seconds, all day.
    #[test]
    fn a_measure_kept_waiting_is_said_once_a_day_and_one_begun_owes_nothing_more() {
        let night = Hours::parse("01:30-07:00").unwrap();
        let mut again = Again {
            cut_short: true,
            ..Again::default()
        };
        let said = [0.0, 5.0, RESTS - 1.0, RESTS].map(|after| {
            let line = again.waits(None, night, 1_796_900_000.0 + after);
            line.is_some()
        });
        assert_eq!(
            said,
            [true, false, false, true],
            "a measure never made, waiting for its hours, is said as it first waits and a \
             day on, and at no step between"
        );
        again.begins(1_796_990_000.0, Vec::new());
        assert!(
            !again.cut_short && again.waited.is_none(),
            "a measure begun is still owed for the one cut short, or still said to wait"
        );
    }
}
