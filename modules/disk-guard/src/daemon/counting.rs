//! Counting the machine's Btrfs disks for their account: the machine's
//! guard, by night, on a thread of its own, and standing down as a
//! writers' hold begins, the night's hours end, power runs low or a
//! disk comes to be nearly full.

use super::Guard;

#[cfg(target_os = "linux")]
pub(super) use by_night::Counts;
#[cfg(target_os = "linux")]
pub use by_night::{Counter, Hears, Lies, Moving};

impl Guard {
    /// Reads what the guard reads of its disks by itself, each on a
    /// thread of its own: who holds them, and the count for their
    /// account, which begins only while the machine is `powered`.
    pub(super) fn read_disks(&mut self, now: f64, powered: bool) {
        self.measure_holders(now);
        // Anywhere but Linux no disk keeps trees a count could read.
        #[cfg(target_os = "linux")]
        self.count_disks(now, powered);
        #[cfg(not(target_os = "linux"))]
        let _ = powered;
    }
}

#[cfg(target_os = "linux")]
mod by_night {
    use super::Guard;
    use crate::accounting::Counted;
    use crate::band::Band;
    use crate::config::{Class, Scope};
    use crate::disk_reads::Walk;
    use crate::journal::Line;
    use crate::linux::Rooted;
    use std::collections::{BTreeMap, BTreeSet};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::JoinHandle;

    /// What counts one disk, as `crate::counting::disk` does: asked of a
    /// path on it, the classes declared, the swap files the kernel
    /// lists, the state folder and whether to stop.
    pub type Counter = Arc<
        dyn Fn(
                &Path,
                &BTreeMap<String, Class>,
                &[PathBuf],
                &Path,
                &dyn Fn() -> bool,
            ) -> io::Result<Option<Counted>>
            + Send
            + Sync,
    >;

    /// What names the operation moving the disk a path is on, where one
    /// is, as `crate::moving::moving` does.
    pub type Moving = Arc<dyn Fn(&Path) -> Option<String> + Send + Sync>;

    /// What hears each line the guard says of a count, beside the line
    /// being said.
    pub type Hears = Arc<dyn Fn(&str) + Send + Sync>;

    /// What says whether a root on no disk, or a link in a root's place,
    /// lies where a count reads, as `lies_on_btrfs` does.
    pub type Lies = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

    /// Whether the nearest folder there above `root` is on Btrfs, the
    /// one kind of disk a count reads: where a root that isn't there
    /// would lie, and where a link does. False where no folder above
    /// answers.
    fn lies_on_btrfs(root: &Path) -> bool {
        let above = root.ancestors().skip(1);
        let mut asked = above.filter_map(|folder| rustix::fs::statfs(folder).ok());
        asked
            .next()
            .is_some_and(|stats| crate::linux::is_btrfs(&stats))
    }

    /// Says `line` of a count, and hands it to `hears` where a case
    /// listens.
    fn said(hears: Option<&Hears>, line: &str) {
        say!("{line}");
        if let Some(hears) = hears {
            hears(line);
        }
    }

    /// How a count of the disks ended.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(super) enum Ended {
        /// Every disk was tried and one at least counted, the rest
        /// failed as another try tonight wouldn't mend: the next count
        /// waits most of a day, whichever guard makes it.
        Whole,
        /// No disk was counted, and one at least could have been: a
        /// count failed or wasn't kept, or no root was there to count
        /// a disk through. This guard leaves it until tomorrow, and
        /// one started after tries at once, so starting the guard
        /// again is how a mended cause is counted.
        Nothing,
        /// Every disk a root is on is of another kind than a count
        /// reads, so there is none to count and nothing to mend: left
        /// until tomorrow without a word, night after night.
        OtherKinds,
        /// The guard told it to stop, for a writers' hold, the end of
        /// its hours, low power or a nearly full disk: it goes on at
        /// the next step it may.
        Short,
        /// An operation moved a disk as it was read: it begins again
        /// once the disk has been still.
        Moved,
    }

    /// Where the guard keeps when the last count it ran to its end
    /// began, beneath its state folder and its own: the account kept
    /// beside it is also written by a count asked for by hand, and says
    /// nothing of a count that stood down before its last disk, so
    /// neither may cost a night's count.
    const LAST: &str = "account/last.json";

    /// How long a disk has to have been still before a count of it
    /// begins: a night's balance is a dozen short ones a moment apart,
    /// and a count begun between two is read for nothing. Measured in
    /// wall seconds from when the guard last saw the disk moved, which
    /// it asks only while a count is due.
    const STILL_FOR: f64 = 300.0;

    /// How long a wait for a disk to be still goes on before it is said
    /// again, so a wait of nights leaves a line in each.
    const SAID_EVERY: f64 = 3600.0;

    /// The guard's counts of its disks.
    #[derive(Default)]
    pub struct Counts {
        /// The thread counting, while it does: it gives the journal's lines
        /// for what it did, and how it ended.
        thread: Option<JoinHandle<(Vec<Line>, Ended)>>,
        /// Set for it to stop at the next file's runs.
        stop: Arc<AtomicBool>,
        /// When the count under way began, and when the last one that ran to
        /// its end did, in wall seconds; looked up once from what's kept.
        began: f64,
        last: Option<f64>,
        looked: bool,
        /// When a disk was last found being moved, and when the wait for
        /// it was last said, in wall seconds.
        moved: Option<f64>,
        waited: Option<f64>,
        /// The roots passed over as links, each said once.
        linked: BTreeSet<PathBuf>,
        /// What counts a disk, where a case gave its own.
        counter: Option<Counter>,
        /// What says a disk is being moved, where a case gave its own.
        moving: Option<Moving>,
        /// What hears each line said of a count, where a case listens.
        hears: Option<Hears>,
        /// What says where a root on no disk lies, where a case gave
        /// its own.
        lies: Option<Lies>,
    }

    /// The `classes`' roots as a count finds them now.
    struct Roots<'a> {
        /// Each that is on a disk, in the classes' order, with the disk.
        placed: Vec<(&'a PathBuf, u64)>,
        /// Those passed over as links.
        linked: Vec<&'a PathBuf>,
        /// Those on no disk: one that isn't there, as on a disk not
        /// mounted yet.
        absent: Vec<&'a PathBuf>,
    }

    impl<'a> Roots<'a> {
        /// The first root on each disk.
        fn first(&self) -> Vec<(&'a PathBuf, u64)> {
            let mut seen = BTreeSet::new();
            let placed = self.placed.iter().copied();
            placed.filter(|(_, disk)| seen.insert(*disk)).collect()
        }

        /// How many roots are on no disk, or are links, where a count
        /// reads, as `lies` has it: each may be all there is of a disk
        /// to count. On a disk of another kind neither is, as the roots
        /// a machine declares for folders it never made are.
        fn lost(&self, lies: &Lies) -> usize {
            let unplaced = self.linked.iter().chain(&self.absent);
            unplaced.filter(|root| lies(root)).count()
        }
    }

    /// Where each of the `classes`' roots is. One that stands as a link,
    /// or is reached through one, is no root, so a disk no other root is
    /// on isn't counted by night: a count marks nothing for a link
    /// (`crate::counting`), and a path whoever owns a folder on the way
    /// aims elsewhere names no disk the machine declared. A mount point
    /// left as an empty folder names the disk under it, which this
    /// can't tell from a root there.
    fn roots(classes: &BTreeMap<String, Class>) -> Roots<'_> {
        let mut found = Roots {
            placed: Vec::new(),
            linked: Vec::new(),
            absent: Vec::new(),
        };
        for root in classes.values().flat_map(|class| &class.roots) {
            if matches!(crate::linux::rooted(root), Ok(Rooted::Linked)) {
                found.linked.push(root);
                continue;
            }
            match crate::pool::pool(root) {
                Ok(disk) => found.placed.push((root, disk)),
                Err(_) => found.absent.push(root),
            }
        }
        found
    }

    /// The first of the roots `placed` to count a disk through next:
    /// one whose disk isn't `done` and that wasn't `asked` through
    /// this night, so a root that names another disk at each look is
    /// asked through once, and a disk it comes to name is counted
    /// through the next root on it.
    fn untried<'a>(
        placed: &[(&'a PathBuf, u64)],
        done: &BTreeSet<u64>,
        asked: &BTreeSet<&PathBuf>,
    ) -> Option<(&'a PathBuf, u64)> {
        let mut left = placed.iter().copied();
        left.find(|(root, disk)| !done.contains(disk) && !asked.contains(root))
    }

    /// How the count of one disk ended.
    enum One {
        /// Counted and kept, sparing this many subvolumes a read.
        Kept(usize),
        /// Of another kind than a count reads.
        Other,
        /// Moved by an operation as it was read.
        Moved,
        /// Failed, told to stop, or counted and not kept.
        Unkept,
    }

    /// What a night's count is made with: what counts a disk, what says
    /// where a root on no disk lies, whether to stop, and what hears
    /// each line said.
    struct With<'a> {
        by: &'a Counter,
        lies: &'a Lies,
        stop: &'a dyn Fn() -> bool,
        hears: Option<&'a Hears>,
    }

    /// Counts the disk `root` is on, keeps the count, and says what
    /// went wrong where something did.
    fn count_one(
        root: &Path,
        classes: &BTreeMap<String, Class>,
        swaps: &[PathBuf],
        state: &Path,
        with: &With,
    ) -> One {
        let on = root.display();
        let hears = with.hears;
        match (with.by)(root, classes, swaps, state, with.stop) {
            Ok(Some(counted)) => {
                let spared = counted.subvolumes.saturating_sub(counted.read);
                // Only a count kept is one made: one that never
                // reached the account is journalled as cut short and
                // leaves the night to a guard started after, as a
                // count that failed does.
                match crate::accounting::keep(state, counted) {
                    Ok(()) => One::Kept(spared),
                    Err(error) => {
                        let unkept = format!(
                            "disk-guard: keeping the disks' account, so this count of \
                             the disk that {on} is on is as none made: {error}"
                        );
                        said(hears, &unkept);
                        One::Unkept
                    }
                }
            }
            Ok(None) => One::Unkept,
            // A disk of another kind is none a count reads: by what
            // the count says of it, not by the kind of error, which a
            // call the kernel doesn't offer gives too.
            Err(error) if crate::counting::said::is_another_kind(&error) => One::Other,
            Err(error) if error.kind() == io::ErrorKind::ResourceBusy => {
                let stands_down = format!(
                    "disk-guard: the count of the disk that {on} is on stands down, to \
                     begin again once the disk is still: {error}"
                );
                said(hears, &stands_down);
                One::Moved
            }
            Err(error) => {
                // The path as a shell reads it back, since the line
                // names a command to run as root.
                let typed = crate::cli::shell_path(root);
                let failed = format!(
                    "disk-guard: counting the disk that {on} is on, which is tried \
                     again tomorrow, or now by `sudo disk-guard account --count {typed}`: \
                     {error}"
                );
                said(hears, &failed);
                One::Unkept
            }
        }
    }

    /// Counts the disk each of the `classes`' roots is on, once each,
    /// and gives the journal's lines for what it read and how it ended.
    /// A count that failed is said, to what hears too, and journalled
    /// as cut short, and the next disk is counted; one whose disk an
    /// operation moved ends the count there, to begin again once the
    /// disk is still.
    ///
    /// The root a disk is counted through is looked for as its count
    /// begins, not as the night's does: the counts before it take
    /// minutes, and a first root its owner removed or made a link since
    /// would fail its whole disk's count where the next root on that
    /// disk counts it. One changed in the instant between the look and
    /// the count still fails that night's. Each root is asked through
    /// once a night at most, whatever disk it comes to name: whoever
    /// owns a folder above one can have it name a new disk at each
    /// look, and a night that went on while it did would never end.
    /// Whether a root is lost is read at the last look, the one that
    /// found no further disk, so a root removed during the night isn't
    /// taken as there.
    fn count_each(
        classes: &BTreeMap<String, Class>,
        swaps: &Path,
        state: &Path,
        with: &With,
        now: f64,
    ) -> (Vec<Line>, Ended) {
        // A machine that swaps to no file has none to place.
        let listed = std::fs::read_to_string(swaps).unwrap_or_default();
        let swaps: Vec<_> = crate::accounting::swap_files(&listed)
            .into_iter()
            .map(|swap| swap.path)
            .collect();
        let mut lines = Vec::new();
        // Whether a disk was counted, and how many were tried and how
        // many of those were of another kind.
        let mut any = false;
        let (mut tried, mut other) = (0_usize, 0_usize);
        let (mut done, mut asked) = (BTreeSet::new(), BTreeSet::new());
        let lost = loop {
            let found = roots(classes);
            let Some((root, disk)) = untried(&found.placed, &done, &asked) else {
                // A root on no disk, or a link in a root's place, may
                // be all there is of a disk a count reads.
                break found.lost(with.lies);
            };
            done.insert(disk);
            asked.insert(root);
            tried += 1;
            let walk = Walk::start();
            let one = count_one(root, classes, &swaps, state, with);
            let walked = walk.end();
            let spared = match one {
                One::Other => {
                    other += 1;
                    continue;
                }
                One::Kept(spared) => {
                    any = true;
                    Some(spared)
                }
                One::Moved | One::Unkept => None,
            };
            lines.push(Line::Walk {
                at: now,
                step: "account",
                seconds: walked.seconds,
                read: walked.read,
                spared,
                cut_short: spared.is_none(),
            });
            if matches!(one, One::Moved) {
                return (lines, Ended::Moved);
            }
            if (with.stop)() {
                return (lines, Ended::Short);
            }
        };
        let ended = match (any, tried > 0 && other == tried && lost == 0) {
            (true, _) => Ended::Whole,
            (false, true) => Ended::OtherKinds,
            (false, false) => Ended::Nothing,
        };
        (lines, ended)
    }

    impl Guard {
        /// Has `counter` count each disk in place of the search of its
        /// trees, which only root on Btrfs can make: what a case hands a
        /// guard to prove when it counts.
        pub fn count_with(&mut self, counter: Counter) {
            self.counts.counter = Some(counter);
        }

        /// Has `moving` say whether a disk is being moved in place of the
        /// kernel's own line for it: what a case hands a guard to prove
        /// what a count waits out.
        pub fn moving_with(&mut self, moving: Moving) {
            self.counts.moving = Some(moving);
        }

        /// Has `hears` hear each line the guard says of a count, beside
        /// saying it: what a case hands a guard to prove what it says
        /// of one, and when.
        pub fn count_heard_by(&mut self, hears: Hears) {
            self.counts.hears = Some(hears);
        }

        /// Has `lies` say whether a root on no disk, or a link, lies
        /// where a count reads, in place of asking the folder above
        /// it: what a case hands a guard to prove which nights say
        /// that nothing was counted.
        pub fn count_lies_with(&mut self, lies: Lies) {
            self.counts.lies = Some(lies);
        }

        /// Whether a count is under way, or has ended and isn't yet
        /// taken up: what a case asks after a step, since the count's
        /// own thread runs when the machine gives it a turn.
        pub fn counting(&self) -> bool {
            self.counts.thread.is_some()
        }

        /// Whether a count has to wait at `now` for a disk that is being
        /// moved, or was seen so within the last few minutes, saying as
        /// the wait begins and each hour it goes on which disk and what
        /// moves it. A clock set back ends the wait: the count's own
        /// watch then stands it down where the disk still moves.
        fn waits_for_stillness(&mut self, classes: &BTreeMap<String, Class>, now: f64) -> bool {
            let real: Moving = Arc::new(crate::moving::moving);
            let moving = self.counts.moving.as_ref().unwrap_or(&real);
            let hears = self.counts.hears.as_ref();
            let found = roots(classes);
            let first = found.first();
            for root in found.linked {
                if self.counts.linked.insert(root.clone()) {
                    let passed_over = format!(
                        "disk-guard: {} is reached through a link, so by night the disk \
                         it leads to isn't counted through it: declare the path the link \
                         leads to",
                        root.display()
                    );
                    said(hears, &passed_over);
                }
            }
            let found = first
                .into_iter()
                .find_map(|(root, _)| Some((root, moving(root)?)));
            if let Some((root, operation)) = found {
                self.counts.moved = Some(now);
                let last = self.counts.waited;
                if !last.is_some_and(|last| (0.0..SAID_EVERY).contains(&(now - last))) {
                    self.counts.waited = Some(now);
                    let waits = format!(
                        "disk-guard: the count of the disks for their account waits for the \
                         {operation} of the disk that {} is on to end, and for the disk to \
                         have been still five minutes",
                        root.display()
                    );
                    said(hears, &waits);
                }
            }
            self.counts
                .moved
                .is_some_and(|moved| (0.0..STILL_FOR).contains(&(now - moved)))
        }

        /// Starts a count of the disks its classes' roots are on, when the
        /// machine declares classes, the night's hours hold, no writers' hold
        /// stands, the last count is most of a day old, the machine is
        /// `powered`, on the charger or well charged and not saving power,
        /// no disk is nearly full, since a count keeps its runs on one, and
        /// none is being moved, as by a balance, or was seen so in the last
        /// five minutes, which the guard asks only once the rest holds, so
        /// a count begun straight after a move it never saw is stood down
        /// by its own watch; one under way is stopped as a hold begins, the
        /// hours end, power runs low or a disk comes to be nearly full,
        /// stops itself when its disk is moved, and goes on from the
        /// subvolumes it finished the next time one may start.
        pub(super) fn count_disks(&mut self, now: f64, powered: bool) {
            let asked = &self.config.account;
            if self.config.scope != Scope::System || asked.classes.is_empty() {
                return;
            }
            let may = crate::counting::may_go(asked.hours.as_ref(), now, self.writers_held);
            let classes = asked.classes.clone();
            if let Some(thread) = &self.counts.thread
                && !thread.is_finished()
            {
                let roomy = self.worst_band() < Band::NearlyFull;
                let goes_on = may && powered && roomy;
                if !goes_on && !self.counts.stop.swap(true, Ordering::Relaxed) {
                    let why =
                        crate::counting::said::stands_down_for(self.writers_held, may, powered);
                    let stands_down = format!(
                        "disk-guard: the count of the disks for their account stands down \
                         for {why}, keeping what it read"
                    );
                    said(self.counts.hears.as_ref(), &stands_down);
                }
                return;
            }
            if let Some(thread) = self.counts.thread.take() {
                self.count_ended(thread, now);
            }
            if !self.counts.looked {
                // A guard started again counts again only once the last
                // count a guard ran to its end is most of a day old. A
                // note that won't read is as none.
                let noted = crate::state::load::<f64>(&self.state().join(LAST));
                self.counts.last = noted.ok().flatten();
                self.counts.looked = true;
            }
            let roomy = self.worst_band() < Band::NearlyFull;
            if !may || !powered || !roomy || !crate::counting::due(self.counts.last, now) {
                return;
            }
            // Asked last, and only of a count that would begin.
            if self.waits_for_stillness(&classes, now) {
                return;
            }
            self.counts.waited = None;
            let state = self.state().to_owned();
            let swaps = self.processes.join("swaps");
            let stop = Arc::new(AtomicBool::new(false));
            self.counts.stop = Arc::clone(&stop);
            self.counts.began = now;
            let counter = self.counts.counter.clone();
            let hears = self.counts.hears.clone();
            let lies = self.counts.lies.clone();
            let started = std::thread::Builder::new()
                .name("account".to_owned())
                .spawn(move || {
                    // At idle priority, as the measure of the holders is.
                    crate::commands::idle();
                    let counter = counter.unwrap_or_else(|| Arc::new(crate::counting::disk));
                    let lies = lies.unwrap_or_else(|| Arc::new(lies_on_btrfs));
                    let with = With {
                        by: &counter,
                        lies: &lies,
                        stop: &|| stop.load(Ordering::Relaxed),
                        hears: hears.as_ref(),
                    };
                    count_each(&classes, &swaps, &state, &with, now)
                });
            match started {
                Ok(thread) => self.counts.thread = Some(thread),
                Err(error) => {
                    let unstarted = format!("disk-guard: counting the disks: {error}");
                    said(self.counts.hears.as_ref(), &unstarted);
                }
            }
        }

        /// Keeps when the count that just ended began, as the last that
        /// ran to its end, for this guard and the one started after it.
        fn ran_whole(&mut self) {
            use std::os::unix::fs::DirBuilderExt;
            self.counts.last = Some(self.counts.began);
            let note = self.state().join(LAST);
            // The folder the runs are kept in, root's alone as a count
            // makes it, where this is the first to.
            let mut closed = std::fs::DirBuilder::new();
            closed.recursive(true).mode(0o700);
            let made = note.parent().map_or(Ok(()), |folder| closed.create(folder));
            if let Err(error) = made.and_then(|()| crate::state::save(&note, &self.counts.began)) {
                let unkept =
                    format!("disk-guard: keeping when the disks were last counted: {error}");
                said(self.counts.hears.as_ref(), &unkept);
            }
        }

        /// Journals what a count that ended at `now` did, and keeps when
        /// it began where it ran to its end, so the next waits most of a
        /// day, or that a disk was moved under it, so the next waits for
        /// the disk to be still.
        fn count_ended(&mut self, thread: JoinHandle<(Vec<Line>, Ended)>, now: f64) {
            let hears = self.counts.hears.clone();
            let Ok((lines, ended)) = thread.join() else {
                let wordless =
                    "disk-guard: the count of the disks ended without saying what it did";
                said(hears.as_ref(), wordless);
                // Not tried again until tomorrow by this guard, as one
                // that counted nothing.
                self.counts.last = Some(self.counts.began);
                return;
            };
            match ended {
                Ended::Whole => self.ran_whole(),
                Ended::Nothing => {
                    let nothing = crate::counting::said::NOTHING_COUNTED;
                    said(self.counts.hears.as_ref(), nothing);
                    self.counts.last = Some(self.counts.began);
                }
                Ended::OtherKinds => self.counts.last = Some(self.counts.began),
                Ended::Moved => self.counts.moved = Some(now),
                Ended::Short => {}
            }
            for line in &lines {
                if let Err(error) = self.journal.write(line) {
                    let unwritten = format!("disk-guard: journalling a walk: {error}");
                    said(hears.as_ref(), &unwritten);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::untried;
        use std::collections::BTreeSet;
        use std::path::PathBuf;

        /// What only a root whose disk changes between two looks shows,
        /// which no case can make without mounting one.
        #[test]
        fn a_root_that_names_a_new_disk_at_each_look_is_asked_through_once() {
            let (shifting, steady) = (PathBuf::from("/shifting"), PathBuf::from("/steady"));
            let (mut done, mut asked) = (BTreeSet::new(), BTreeSet::new());
            let first = untried(&[(&shifting, 1), (&steady, 2)], &done, &asked);
            assert_eq!(first, Some((&shifting, 1)), "the first root there");
            done.insert(1);
            asked.insert(&shifting);
            // It names the next root's disk now: that disk is counted
            // through the root after it, not passed over with it.
            let second = untried(&[(&shifting, 2), (&steady, 2)], &done, &asked);
            assert_eq!(second, Some((&steady, 2)), "through the next root");
            done.insert(2);
            asked.insert(&steady);
            let third = untried(&[(&shifting, 3), (&steady, 2)], &done, &asked);
            assert_eq!(third, None, "and a disk never seen ends the night");
        }
    }
}
