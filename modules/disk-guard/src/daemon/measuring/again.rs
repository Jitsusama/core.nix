//! What the next measure of what holds the disks goes by, beside what
//! the guard's memory keeps of one owed: whether the last was cut
//! short, each clear within the day, when a thread that wouldn't start
//! is tried again, and what hears and starts one. The clears asked
//! for that ask for one keep here which of their files stayed, and
//! what lets go of one.

use super::says;
use crate::holders::{Clears, RESTS, Taken};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// What hears each line the guard says of a measure.
pub(super) type Hears = Arc<dyn Fn(&str) + Send + Sync>;

/// What a measure's thread runs.
pub(super) type Job = Box<dyn FnOnce() + Send>;

/// What says whether a disk is pressed, in place of the disks.
pub(super) type Pressed = Arc<dyn Fn() -> bool + Send + Sync>;

/// What lets go of the file of a clear's ask, in place of the guard's
/// own removal of it.
pub(super) type LetsGo = Arc<dyn Fn(&std::path::Path) -> std::io::Result<()> + Send + Sync>;

/// The file of each clear's ask that stayed as it was let go, which
/// the heartbeat reads too: it marks the holders between steps.
pub(in crate::daemon) type Stayed = Arc<Mutex<BTreeSet<PathBuf>>>;

/// What starts a measure's thread on its job. The guard's own names
/// the thread `holders`; a case hands a guard another, to prove what
/// it does where a thread won't start, or ends without a word.
pub(super) type Starts = Arc<dyn Fn(Job) -> std::io::Result<JoinHandle<()>> + Send + Sync>;

/// How long a thread that wouldn't start waits to be tried again, in
/// seconds, the first time. A thread is refused at a limit on tasks,
/// which lasts: tried at each step, the guard wrote a line and saved
/// its memory every few seconds for the rest of the night.
const TRIED_AFTER: f64 = 60.0;

/// The longest a thread that wouldn't start waits to be tried again,
/// in seconds: each refusal doubles the wait up to this.
const TRIED_WITHIN: f64 = 3600.0;

/// What the next measure of what holds the disks goes by.
#[derive(Default)]
pub(in crate::daemon) struct Again {
    /// Whether the last, which no clear asked for, was cut short: it
    /// goes on in its hours.
    pub(super) cut_short: bool,
    /// When a thread last wouldn't start, in wall seconds, and how
    /// long the next try waits from then, in seconds.
    tried: Option<(f64, f64)>,
    /// What hears each line the guard says of a measure, beside the
    /// line being said: what a case listens with.
    pub(super) hears: Option<Hears>,
    /// What starts a measure's thread in place of the guard's own.
    pub(super) starts: Option<Starts>,
    /// What says whether a disk is pressed in place of the disks.
    pub(super) pressed: Option<Pressed>,
    /// What lets go of the file of a clear's ask in place of the
    /// guard's own removal.
    pub(super) lets_go: Option<LetsGo>,
    /// The file of each clear's ask that stayed as it was let go,
    /// until it goes: this guard made its clear, and makes it no
    /// second time.
    pub(in crate::daemon) stayed: Stayed,
    /// The folder each of those files asks cleared, and when the
    /// file was last said to stay, in wall seconds: it is said again
    /// a day on, with its folder.
    stays_said: BTreeMap<PathBuf, (PathBuf, f64)>,
    /// Each path a clear took from within the day, with when. A place
    /// one lies in, or under, is sized whatever rest its last walk
    /// earned where the clear is no older than the walk, so no holder
    /// says for a day what a clear has since taken. Kept until a day
    /// old and not until a measure, so one cut short, or whose thread
    /// never ran, loses none; a guard started again reads them from
    /// its journal.
    cleared: Clears,
}

impl Again {
    /// The files of the clears' asks that stayed, as they are now.
    pub(in crate::daemon) fn stayed(&self) -> MutexGuard<'_, BTreeSet<PathBuf>> {
        self.stayed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets go of `file`, a clear's ask, by the guard's own removal
    /// or by what a case handed it in its place.
    pub(in crate::daemon) fn let_go(&self, file: &Path) -> std::io::Result<()> {
        match &self.lets_go {
            Some(lets_go) => lets_go(file),
            None => crate::clears::done(file),
        }
    }
}

/// How many of the folders a fold left standing its line names, the
/// shallowest first: the rest are counted.
const NAMED: usize = 3;

impl Again {
    /// Says `line` of a measure, or of a clear's ask whose file
    /// stayed, in the guard's log, at `level`, and hands it to what
    /// a case has listen, its level before it: a warning said
    /// plainly is one `journalctl -p warning` doesn't find.
    pub(in crate::daemon) fn says(&self, level: &str, line: &str) {
        say!("{level}disk-guard: {line}");
        if let Some(hears) = &self.hears {
            hears(&format!("{level}{line}"));
        }
    }

    /// Says that the `file` of the ask whose clear of `folder` is
    /// made stays, for `error`, at `now` in wall seconds.
    pub(in crate::daemon) fn says_stays(
        &mut self,
        (folder, file): (&Path, &Path),
        error: &std::io::Error,
        now: f64,
    ) {
        let (level, line) = says::stays(folder, file, error);
        self.says(level, &line);
        let said = (folder.to_owned(), now);
        self.stays_said.insert(file.to_owned(), said);
    }

    /// Says that the `file` of a clear's ask stays still, for the
    /// `error` it gave at `now`, in wall seconds, where a day has
    /// gone since it was last said, or the clock reads before then:
    /// tried at each step, it isn't said at each. It names the
    /// folder the first line did, which has left the journal by the
    /// time a guard started next clears it again. A file never said
    /// to stay is none this guard tries.
    pub(in crate::daemon) fn stays_still(&mut self, file: &Path, error: &std::io::Error, now: f64) {
        let Some((folder, said)) = self.stays_said.get_mut(file) else {
            return;
        };
        if (0.0..RESTS).contains(&(now - *said)) {
            return;
        }
        *said = now;
        let (level, line) = says::stays_still(folder, file, error);
        self.says(level, &line);
    }

    /// Says that the `file` of a clear's ask, which stayed, is gone.
    pub(in crate::daemon) fn says_gone(&mut self, file: &Path) {
        let (level, line) = says::gone(file);
        self.says(level, &line);
        self.stays_said.remove(file);
    }

    /// Notes that a clear took `taken` at `at`, in wall seconds,
    /// and says so in the guard's log once more are noted than are
    /// kept apart: folders then stand for them, and each place in or
    /// over one that was walked before the newest clear beneath it is
    /// walked again, which where the root is one reads gigabytes.
    pub(in crate::daemon) fn took(&mut self, taken: &Taken, at: f64) {
        self.took_to(&mut std::io::stderr(), taken, at);
    }

    /// As `took`, saying its line to `log`.
    fn took_to(&mut self, log: &mut dyn std::io::Write, taken: &Taken, at: f64) {
        if let Some(folded) = crate::holders::took(&mut self.cleared, taken, at) {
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
            // A fold held to its rounds says so, and how many those
            // are, its own count being one past them: the root then
            // stands for every place, which the next measure walks
            // whole.
            let capped = if folded.capped {
                format!(
                    ", the {} a fold goes and one for the root, which stands for what they \
                     left crowded",
                    crate::holders::ROUNDS
                )
            } else {
                String::new()
            };
            crate::tell(
                log,
                format_args!(
                    "disk-guard: clears took from more than {most} paths within a day, so \
                     the fullest folders stand for the clears beneath them, {count} in this \
                     fold (rounds: {}{capped}): {}{more}; {kept} kept in all: no place in or \
                     over such a folder rests on a walk older than the newest clear beneath it",
                    folded.rounds,
                    named.join(", ")
                ),
            );
        }
    }

    /// Each clear within the day of `now`, for the measure beginning
    /// then: those an `earlier` run of the guard journalled among
    /// them, which a guard's first measure takes.
    pub(super) fn clears(&mut self, now: f64, earlier: Vec<(Taken, f64)>) -> Clears {
        // A clear a day old ends no rest, so it is never noted: a
        // journal's end holds thousands, 6,339 on 10 December, which
        // noted before they were let go reached the most kept, and the
        // root stood for them at each guard's first measure, every
        // place walked and 7 GB read.
        let within = |at: f64| now - at < crate::holders::RESTS;
        for (taken, at) in earlier.into_iter().filter(|(_, at)| within(*at)) {
            // One journalled ahead of now, the clock set back since,
            // is noted as of now: it ends each rest there is, and is
            // let go a day on rather than once the clock passes it.
            self.took(&taken, at.min(now));
        }
        crate::holders::forget(&mut self.cleared, now);
        self.cleared.clone()
    }

    /// Whether a measure's thread may be started at `now`, in wall
    /// seconds: not while the last that wouldn't start waits to be
    /// tried again. One noted ahead of now, the clock set back since,
    /// keeps nothing waiting.
    pub(super) fn may_start(&self, now: f64) -> bool {
        self.tried
            .is_none_or(|(at, wait)| !(0.0..wait).contains(&(now - at)))
    }

    /// Starts a measure's thread on `job`: the guard's own, named
    /// `holders`, or what a case handed in its place.
    pub(super) fn start(&self, job: Job) -> std::io::Result<JoinHandle<()>> {
        match &self.starts {
            Some(starts) => starts(job),
            None => std::thread::Builder::new()
                .name("holders".to_owned())
                .spawn(job),
        }
    }

    /// Notes that a measure's thread wouldn't start at `now`, for
    /// `error`, and says the line of it: the next try waits a minute,
    /// and twice as long after each refusal, up to an hour.
    pub(super) fn unbegun(&mut self, now: f64, error: &std::io::Error) -> String {
        let wait = self
            .tried
            .map_or(TRIED_AFTER, |(_, wait)| (2.0 * wait).min(TRIED_WITHIN));
        self.tried = Some((now, wait));
        says::unbegun(error, wait)
    }

    /// Notes that a measure began on a thread of its own: none is cut
    /// short any more, and no thread waits to be tried again.
    pub(super) fn begun(&mut self) {
        (self.cut_short, self.tried) = (false, None);
    }
}

#[cfg(test)]
mod tests {
    use super::Again;
    use crate::holders::{Clears, RESTS, Taken};
    use std::path::{Path, PathBuf};

    // A guard's first measure is handed every clear its journal's end
    // holds, days of them. Noted before the old were let go, they
    // reached the most kept, the root stood for them all at the newest
    // one's time, and no place rested at any guard's first measure.
    #[test]
    fn clears_days_old_cost_no_place_its_rest_at_a_guards_first_measure() {
        let now = 10.0 * RESTS;
        let mut again = Again::default();
        let recent = (PathBuf::from("/proc/scratch/recent"), now - 600.0);
        again.took(&entry(&recent.0), recent.1);
        // As many as are kept and one, the oldest first as a journal
        // holds them: 6,339 on 10 December. The last is a second short
        // of a day old, and ends a rest still.
        let stale = (0..=most()).rev().map(|index| {
            let path = PathBuf::from(format!("/proc/trees/gone-{index}"));
            (path, now - RESTS - f64::from(index))
        });
        let yesterday = (PathBuf::from("/proc/scratch/yesterday"), now - RESTS + 1.0);
        let noted = |(path, at): (PathBuf, f64)| (entry(&path), at);
        let earlier = stale.chain([yesterday.clone()]).map(noted).collect();
        let handed = again.clears(now, earlier);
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

    /// An entry's clear at `path`.
    fn entry(path: &Path) -> Taken {
        Taken::Entry(path.to_owned())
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
            again.took_to(&mut log, &entry(&gone(index)), 100.0);
        }
        // A path kept already is no more to keep.
        again.took_to(&mut log, &entry(&gone(0)), 101.0);
        assert!(
            log.is_empty() && again.cleared.len() == crate::holders::CLEARS,
            "folders were said to stand for clears within the most kept: {}",
            String::from_utf8_lossy(&log)
        );
        again.took_to(&mut log, &entry(&gone(most())), 102.0);
        again.took_to(&mut log, &entry(&gone(most() + 1)), 103.0);
        let said = String::from_utf8_lossy(&log);
        assert!(
            said.lines().count() == 1
                && said.contains("more than 4096 paths within a day")
                && said.contains("the fullest folders stand for the clears beneath them")
                && said.contains("1 in this fold (rounds: 1): \"/proc/trees\"; 2 kept in all")
                && said.ends_with("older than the newest clear beneath it\n"),
            "the log doesn't say once that folders stand for the clears: {said}"
        );
        let trees = PathBuf::from("/proc/trees");
        assert_eq!(
            again.clears(104.0, Vec::new()),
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
            again.took_to(&mut log, &entry(Path::new(&path)), 100.0);
        }
        let said = String::from_utf8_lossy(&log);
        let named = "9 in this fold (rounds: 1): \"/proc/trees-0\", \"/proc/trees-1\", \
                     \"/proc/trees-10\" and 6 more; 1802 kept in all";
        assert!(
            said.lines().count() == 1 && said.contains(named),
            "the log doesn't count the folders standing and name three: {said}"
        );
    }

    // A fold held to its rounds leaves the root standing for every
    // place, and its line read as any other's but for a count one
    // past a figure the reader had to know, and then as that figure.
    #[test]
    fn a_fold_held_to_its_rounds_says_that_is_why_the_root_stands() {
        let mut again = Again::default();
        let mut log = Vec::new();
        // Folders each in the one before, 40 clears straight in each.
        for index in 0..=crate::holders::CLEARS {
            let path = format!("/proc/chain{}/{index}", "/in".repeat(index / 40 + 1));
            again.took_to(&mut log, &entry(Path::new(&path)), 100.0);
        }
        let said = String::from_utf8_lossy(&log);
        let named = "1 in this fold (rounds: 33, the 32 a fold goes and one for the root, \
                     which stands for what they left crowded): \"/\"; 2 kept in all";
        assert!(
            said.lines().count() == 1 && said.contains(named),
            "the log doesn't say a fold was held to its rounds: {said}"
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
            again.took_to(&mut log, &entry(&gone(index)), 100.0);
        }
        let fresh = (PathBuf::from("/proc/scratch/fresh"), 100.0 + RESTS);
        again.took_to(&mut log, &entry(&fresh.0), fresh.1);
        assert!(
            log.is_empty(),
            "folders were said to stand for clears a day apart: {}",
            String::from_utf8_lossy(&log)
        );
        let handed = again.clears(fresh.1 + 1.0, Vec::new());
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
        let handed = again.clears(now, vec![(entry(&ahead), now + 5.0 * RESTS)]);
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            [(ahead, now)],
            "a clear from ahead of now isn't noted as of now"
        );
        assert_eq!(
            again.clears(now + RESTS, Vec::new()).len(),
            0,
            "a clear from ahead of now outlived its day"
        );
    }

    #[test]
    fn a_measure_is_handed_each_clear_within_the_day_however_the_one_before_ended() {
        let mut again = Again::default();
        again.took(&entry(Path::new("/proc/scratch/old")), 100.0);
        let old = (PathBuf::from("/proc/scratch/old"), 100.0);
        let gone = (PathBuf::from("/proc/trees/gone"), 300.0);
        let journalled = (PathBuf::from("/proc/cache/emptied"), 50.0);
        let handed = again.clears(200.0, vec![(entry(&journalled.0), journalled.1)]);
        let both = [journalled.clone(), old.clone()];
        assert_eq!(
            handed.into_iter().collect::<Vec<_>>(),
            both,
            "what an earlier run journalled, and this one's clear"
        );
        // Cut short, or its thread never run: the next is handed the
        // same, and what clears took from since.
        again.took(&entry(&gone.0), gone.1);
        let next = again.clears(400.0, Vec::new());
        assert_eq!(
            next.into_iter().collect::<Vec<_>>(),
            [journalled, old, gone.clone()],
            "what clears took from before the measure and since"
        );
        let later = again.clears(100.0 + RESTS, Vec::new());
        assert_eq!(
            later.into_iter().collect::<Vec<_>>(),
            [gone],
            "a clear a day old ends no rest: no walk that rests is older"
        );
    }

    // A thread is refused at a limit on tasks, which lasts. Tried at
    // each step, the guard said two lines and saved its memory every
    // few seconds for the rest of its hours, one line saying a measure
    // began that never did.
    #[test]
    fn a_thread_that_wont_start_is_tried_a_minute_on_then_twice_as_long_up_to_an_hour() {
        let refused = || std::io::Error::from_raw_os_error(libc::EAGAIN);
        let mut again = Again {
            cut_short: true,
            ..Again::default()
        };
        assert!(
            again.may_start(0.0),
            "nothing tried yet keeps a thread waiting"
        );
        let said = again.unbegun(1000.0, &refused());
        assert!(
            said.starts_with(
                "the measure of what holds the disks couldn't begin, and is tried again \
                 60 s on at the soonest: "
            ),
            "a thread that wouldn't start doesn't say when it is tried again: {said}"
        );
        assert_eq!(
            [1000.0, 1059.0, 1060.0, 900.0].map(|now| again.may_start(now)),
            [false, false, true, true],
            "a thread is tried again within the minute, or not a minute on, or one \
             noted ahead of now keeps it waiting"
        );
        let waits: Vec<f64> = (0..8)
            .map(|_| {
                again.unbegun(2000.0, &refused());
                again.tried.map_or(0.0, |(_, wait)| wait)
            })
            .collect();
        assert_eq!(
            waits,
            [120.0, 240.0, 480.0, 960.0, 1920.0, 3600.0, 3600.0, 3600.0],
            "each refusal doesn't double the wait, up to an hour"
        );
        assert!(
            again.cut_short,
            "a thread that wouldn't start ends what is owed"
        );
        again.begun();
        assert!(
            !again.cut_short && again.may_start(2001.0),
            "a measure begun is still cut short, or still keeps a thread waiting"
        );
    }
}
