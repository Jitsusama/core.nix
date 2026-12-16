//! Counting the machine's Btrfs disks for their account: the machine's
//! guard, by night, on a thread of its own, and standing down as a
//! writers' hold begins, the night's hours end, the charger goes, power
//! comes to be saved or a disk comes to be nearly full.

use super::routine::Moment;
use super::{Guard, Senses};

#[cfg(target_os = "linux")]
pub(super) use by_night::Counts;
#[cfg(target_os = "linux")]
pub use by_night::{Counter, Hears, Lost, Moving, Placing};

impl Guard {
    /// Reads what the guard reads of its disks by itself, each on a
    /// thread of its own: who holds them, and the count for their
    /// account, which begins only while the power `senses` reads can
    /// spare it, or the three days' bound of `moment` lets it go.
    pub(super) fn read_disks(&mut self, now: f64, senses: &Senses, moment: Moment) {
        self.measure_holders(now);
        // Anywhere but Linux no disk keeps trees a count could read.
        #[cfg(target_os = "linux")]
        self.count_disks(now, self.count_powered(senses, moment, now));
        #[cfg(not(target_os = "linux"))]
        let _ = (senses, moment);
    }
}

#[cfg(target_os = "linux")]
mod lock;
#[cfg(target_os = "linux")]
mod night;
#[cfg(target_os = "linux")]
mod roots;
#[cfg(target_os = "linux")]
mod says;
#[cfg(target_os = "linux")]
mod store;

#[cfg(target_os = "linux")]
mod by_night {
    use super::Guard;
    use super::lock::{self, Under};
    use super::night::{Ended, Night};
    use super::roots::{roots, untried};
    use super::says;
    use crate::accounting::Counted;
    use crate::band::Band;
    use crate::config::{Class, Scope};
    use crate::daemon::routine::Powered;
    use crate::disk_reads::Walk;
    use crate::journal::Line;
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

    /// What says whether a root lies where a count reads, as
    /// `crate::linux::lies_on_btrfs` has it: asked of a root on no
    /// disk, or a link in a root's place, to learn whether it is lost
    /// to a count, and of a root a pass comes to, to learn whether the
    /// pass reads there and so says that it begins.
    pub type Lost = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

    /// What says which disk a root is on where a count may go through
    /// it, and none for a link, as `crate::linux::placed` does.
    pub type Placing = Arc<dyn Fn(&Path) -> io::Result<Option<u64>> + Send + Sync>;

    /// Says `line` of a count, and hands it to `hears` where a case
    /// listens.
    pub(super) fn said(hears: Option<&Hears>, line: &str) {
        say!("{line}");
        if let Some(hears) = hears {
            hears(line);
        }
    }

    /// What a pass of a night's count gives: the journal's lines for
    /// what it read, how it ended, and the night as far as it got.
    type Pass = (Vec<Line>, Ended, Night);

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
        thread: Option<JoinHandle<Pass>>,
        /// The night a pass left for the next, a disk of it held by
        /// another count.
        night: Option<Night>,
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
        /// When the wait for the lock a count reads under was last
        /// said, in wall seconds, while another holds it.
        locked_out: Option<f64>,
        /// The roots passed over as links, each said once.
        linked: BTreeSet<PathBuf>,
        /// The reads of what keeps the store, one owed as a night ends.
        store: super::store::Reads,
        /// What counts a disk, where a case gave its own.
        counter: Option<Counter>,
        /// What says a disk is being moved, where a case gave its own.
        moving: Option<Moving>,
        /// What hears each line said of a count, where a case listens.
        hears: Option<Hears>,
        /// What says whether a root on no disk is lost, and which disk
        /// a root is on, where a case gave its own.
        lost: Option<Lost>,
        placing: Option<Placing>,
    }

    /// How the count of one disk ended.
    enum One {
        /// Counted and kept: the disk it counted, and how many
        /// subvolumes it spared a read.
        Kept { disk: u64, spared: usize },
        /// Of another kind than a count reads.
        Other,
        /// Moved by an operation as it was read.
        Moved,
        /// Held by another count of it: left for the night's next
        /// pass, with nothing read.
        Held,
        /// Not counted through this root, which is none to count a
        /// disk through: its disk is left to the next root on it.
        Unrooted,
        /// Failed, told to stop, or counted and not kept.
        Unkept,
    }

    /// What a night's count is made with: what counts a disk, what says
    /// whether a root lies where a count reads, what says which disk a
    /// root is on, whether to stop, what hears each line said, the lock it
    /// reads under where its machine names one, and whether it has
    /// said that it began.
    struct With<'a> {
        by: &'a Counter,
        lost: &'a Lost,
        placing: &'a Placing,
        stop: &'a dyn Fn() -> bool,
        hears: Option<&'a Hears>,
        under: Option<(&'a Path, &'a Under)>,
        began: &'a std::cell::Cell<bool>,
    }

    /// Says what a count through `root` failed with, and gives how it
    /// ended for the night.
    fn failed(root: &Path, error: &io::Error, hears: Option<&Hears>) -> One {
        use crate::counting::said::Answer;
        let on = root.display();
        let (line, one) = match crate::counting::said::answer(error) {
            // A disk of another kind is none a count reads: by what
            // the count says of it, not by the kind of error, which a
            // call the kernel doesn't offer gives too.
            Some(Answer::AnotherKind) => return One::Other,
            Some(Answer::NoRoot) => (
                format!(
                    "disk-guard: the disk that {on} was found on is left to another root \
                     on it by night: {error}"
                ),
                One::Unrooted,
            ),
            // Said by the night, once.
            Some(Answer::UnderWay) => return One::Held,
            None if error.kind() == io::ErrorKind::ResourceBusy => (
                format!(
                    "disk-guard: the count of the disk that {on} is on stands down, to \
                     begin again once the disk is still: {error}"
                ),
                One::Moved,
            ),
            None => {
                // The path as a shell reads it back, since the line
                // names a command to run as root.
                let typed = crate::cli::shell_path(root);
                let failed = format!(
                    "disk-guard: counting the disk that {on} is on, which is tried \
                     again tomorrow, or now by `sudo disk-guard account --count {typed}`: \
                     {error}"
                );
                (failed, One::Unkept)
            }
        };
        said(hears, &line);
        one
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
                let disk = counted.disk;
                // Only a count kept is one made: one that never
                // reached the account is journalled as cut short and
                // leaves the night to a guard started after, as a
                // count that failed does.
                match crate::accounting::keep(state, counted) {
                    Ok(()) => One::Kept { disk, spared },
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
            Err(error) => failed(root, &error, hears),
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
    /// A disk is done by what its count answered and not by the look:
    /// the disk a count kept, whichever the look named, and none where
    /// the root was none to count through or answered as on a disk of
    /// another kind, so one root refused, or aimed at another disk
    /// since the look, leaves its disk to the next root on it. A disk
    /// another count holds is left out of the pass, and the `night`
    /// goes on from it at the next.
    /// Whether a root is lost is read at the last look, the one that
    /// found no further disk, so a root removed during the night isn't
    /// taken as there.
    ///
    /// The pass says that it begins, at `now`, as it comes to the
    /// first root that lies where a count reads, before the count
    /// through it reads anything.
    fn count_each(
        classes: &BTreeMap<String, Class>,
        swaps: &Path,
        state: &Path,
        with: &With,
        now: f64,
        mut night: Night,
    ) -> Pass {
        // A machine that swaps to no file has none to place.
        let listed = std::fs::read_to_string(swaps).unwrap_or_default();
        let swaps: Vec<_> = crate::accounting::swap_files(&listed)
            .into_iter()
            .map(|swap| swap.path)
            .collect();
        let mut lines = Vec::new();
        // The disks another count holds, left out of this pass.
        let mut waiting = BTreeSet::new();
        night.resumes();
        let (lost, declared) = loop {
            let found = roots(classes, with.placing);
            let passed = |root: &Path, disk: u64| {
                night.done.contains(&disk) || waiting.contains(&disk) || night.asked.contains(root)
            };
            let Some((root, disk)) = untried(&found.placed, &passed) else {
                // A root on no disk, or a link in a root's place, may
                // be all there is of a disk a count reads.
                break (found.lost(with.lost), found.declared());
            };
            night.asked.insert(root.clone());
            // Said at the first root that lies where a count reads:
            // a machine with no such disk has a pass each night that
            // reads nothing, and says nothing night after night.
            if !with.began.get() && (with.lost)(root) {
                with.began.set(true);
                said(with.hears, &says::begins(now, night.began, with.under));
            }
            let walk = Walk::start();
            let one = count_one(root, classes, &swaps, state, with);
            let walked = walk.end();
            let spared = match one {
                One::Unrooted => {
                    night.tried.unrooted += 1;
                    continue;
                }
                One::Other => {
                    night.tried.disks += 1;
                    night.tried.other += 1;
                    continue;
                }
                One::Held => {
                    waiting.insert(disk);
                    night.holds(root, with.hears);
                    continue;
                }
                One::Kept { disk, spared } => {
                    night.done.insert(disk);
                    night.tried.any = true;
                    Some(spared)
                }
                One::Moved | One::Unkept => None,
            };
            night.tried.disks += 1;
            lines.push(Line::Walk {
                at: now,
                step: "account",
                seconds: walked.seconds,
                read: walked.read,
                spared,
                rested: None,
                short: None,
                cut_short: spared.is_none(),
            });
            let (moved, stopped) = (matches!(one, One::Moved), (with.stop)());
            match spared {
                Some(_) => {}
                // Not counted, and for no failure: the pass that goes
                // on from this one asks through its root again.
                None if moved || stopped => drop(night.asked.remove(root)),
                None => drop(night.done.insert(disk)),
            }
            if moved {
                return (lines, Ended::Moved, night);
            }
            if stopped {
                return (lines, Ended::Short, night);
            }
        };
        let ended = night.ended(lost, declared);
        (lines, ended, night)
    }

    impl Counts {
        /// Starts the thread a pass of `night` reads on from `now`: the
        /// `classes`' disks, with the kernel's list of swap files and
        /// the state folder at `places`, `under` the lock the machine
        /// names where it does. The lock is the thread's own, let go as
        /// its pass ends, and the pass says what it read as it ends
        /// where it said that it began.
        fn starts(
            &mut self,
            classes: BTreeMap<String, Class>,
            (swaps, state): (PathBuf, PathBuf),
            now: f64,
            night: Night,
            under: Option<(PathBuf, Under)>,
        ) -> io::Result<JoinHandle<Pass>> {
            let stop = Arc::new(AtomicBool::new(false));
            self.stop = Arc::clone(&stop);
            let counter = self.counter.clone();
            let hears = self.hears.clone();
            let lost = self.lost.clone();
            let placing = self.placing.clone();
            std::thread::Builder::new()
                .name("account".to_owned())
                .spawn(move || {
                    // At idle priority, as the measure of the holders is.
                    crate::commands::idle();
                    let counter = counter.unwrap_or_else(|| Arc::new(crate::counting::disk));
                    let lost = lost.unwrap_or_else(|| Arc::new(crate::linux::lies_on_btrfs));
                    let placing = placing.unwrap_or_else(|| Arc::new(crate::linux::placed));
                    let began = std::cell::Cell::new(false);
                    let with = With {
                        by: &counter,
                        lost: &lost,
                        placing: &placing,
                        stop: &|| stop.load(Ordering::Relaxed),
                        hears: hears.as_ref(),
                        under: under.as_ref().map(|(path, under)| (path.as_path(), under)),
                        began: &began,
                    };
                    let (lines, ended, night) =
                        count_each(&classes, &swaps, &state, &with, now, night);
                    if began.get() {
                        let over = ended.over(&night);
                        said(with.hears, &says::ended(now, &lines, ended, over));
                    }
                    (lines, ended, night)
                })
        }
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

        /// Has `lost` say whether a root on no disk, or a link, lies
        /// where a count reads, in place of asking the folder above
        /// it: what a case hands a guard to prove which nights say
        /// that nothing was counted.
        pub fn count_lost_with(&mut self, lost: Lost) {
            self.counts.lost = Some(lost);
        }

        /// Has `placing` say which disk a root is on, in place of the
        /// look at it: what a case hands a guard to prove what a root
        /// that names another disk at each look costs a night.
        pub fn count_placed_with(&mut self, placing: Placing) {
            self.counts.placing = Some(placing);
        }

        /// Whether a count is under way, or has ended and isn't yet
        /// taken up, or the read of the store its night owes isn't
        /// over: what a case asks after a step, since each runs on a
        /// thread of its own when the machine gives it a turn.
        pub fn counting(&self) -> bool {
            self.counts.thread.is_some() || self.counts.store.busy()
        }

        /// Moves the read of what keeps the store on, which a night's
        /// count owes as it ends: one under way stands down as a count
        /// does, for a hold, the hours' end, no power to spare or a nearly full
        /// disk, and is read again once the guard may. Says whether one
        /// is under way, so no count begins beside it.
        fn reads_store(&mut self, may: bool, powered: bool) -> bool {
            let roomy = self.worst_band() < Band::NearlyFull;
            let why = (!(may && powered && roomy))
                .then(|| crate::counting::said::stands_down_for(self.writers_held, may, powered));
            let state = self.state().to_owned();
            let (nix, account) = (&self.config.nix, &self.config.account);
            let asked = move || {
                let asked = super::store::Asked {
                    nix: nix.bin.clone(),
                    store: nix.store.clone(),
                    declared: account.store.clone(),
                };
                (asked, state)
            };
            let hears = self.counts.hears.as_ref();
            let (line, under_way) = self.counts.store.step(why, asked, hears);
            if let Some(line) = line
                && let Err(error) = self.journal.write(&line)
            {
                let unwritten = format!("disk-guard: journalling a walk: {error}");
                said(self.counts.hears.as_ref(), &unwritten);
            }
            under_way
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
            let real: Placing = Arc::new(crate::linux::placed);
            let found = roots(classes, self.counts.placing.as_ref().unwrap_or(&real));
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

        /// Whether what's kept has been looked up, and when the last
        /// count that ended its night began, counting nothing included.
        pub(in crate::daemon) fn count_last_ended(&self) -> (bool, Option<f64>) {
            (self.counts.looked, self.counts.last)
        }

        /// Starts a count of the disks its classes' roots are on, when the
        /// machine declares classes, the night's hours hold, no writers' hold
        /// stands, the last count is most of a day old, the power can
        /// spare a `count` (`Guard::count_powered`),
        /// no disk is nearly full, since a count keeps its runs on one, and
        /// none is being moved, as by a balance, or was seen so in the last
        /// five minutes, which the guard asks only once the rest holds, so
        /// a count begun straight after a move it never saw is stood down
        /// by its own watch; one under way is stopped as a hold begins, the
        /// hours end, the charger goes, power comes to be saved or a disk
        /// comes to be nearly full,
        /// stops itself when its disk is moved, and goes on from the
        /// subvolumes it finished the next time one may start.
        pub(super) fn count_disks(&mut self, now: f64, Powered { count, store }: Powered) {
            let asked = &self.config.account;
            if self.config.scope != Scope::System {
                return;
            }
            if self.counts.store.drops(&asked.store) {
                super::store::drop_kept(self.state(), self.counts.hears.as_ref());
            }
            if asked.classes.is_empty() {
                return;
            }
            let may = crate::counting::may_go(asked.hours.as_ref(), now, self.writers_held);
            let classes = asked.classes.clone();
            self.lost_to_its_lock(now);
            if let Some(thread) = &self.counts.thread
                && !thread.is_finished()
            {
                let roomy = self.worst_band() < Band::NearlyFull;
                let goes_on = may && count && roomy;
                if !goes_on && !self.counts.stop.load(Ordering::Relaxed) {
                    let why = crate::counting::said::stands_down_for(self.writers_held, may, count);
                    let stands_down = format!(
                        "disk-guard: the count of the disks for their account stands down \
                         for {why}, keeping what it read"
                    );
                    said(self.counts.hears.as_ref(), &stands_down);
                    // Told to stop only once that is said: the count's
                    // own thread says its end as it stops, and the log
                    // reads in the order things came about.
                    self.counts.stop.store(true, Ordering::Relaxed);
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
            let begins = may && count && roomy && crate::counting::due(self.counts.last, now);
            if begins {
                self.counts.store.left_to_the_count();
            }
            if self.reads_store(may, store) || !begins {
                return;
            }
            // Asked last, and only of a count that would begin.
            if self.waits_for_stillness(&classes, now) {
                return;
            }
            self.counts.waited = None;
            let Ok(under) = self.reads_under(now) else {
                return;
            };
            // Looked for once more with the lock in hand: a night's job
            // that only asks the lock lays its mark and then asks, so
            // one that came between this step's look and the lock found
            // the lock free, and only a look made under the lock finds
            // its mark. The lock goes with this, and the next step says
            // the hold.
            if self.a_mark_holds(now) {
                return;
            }
            let places = (self.processes.join("swaps"), self.state().to_owned());
            // The night a pass left goes on, but one begun most of a
            // day ago or after now, by a clock since set back.
            let left = self.counts.night.take().filter(|night| !night.stale(now));
            let night = left.unwrap_or_else(|| Night::beginning(now));
            self.counts.began = night.began;
            let unstarted = night.clone();
            match self.counts.starts(classes, places, now, night, under) {
                Ok(thread) => self.counts.thread = Some(thread),
                Err(error) => {
                    self.counts.night = Some(unstarted);
                    let failed = format!("disk-guard: counting the disks: {error}");
                    said(self.counts.hears.as_ref(), &failed);
                }
            }
        }

        /// Says, as the count's hours end at `now` with it waiting
        /// for its lock still, that the night's count wasn't made for
        /// that: the wait's own lines come an hour apart and say
        /// nothing of a night lost, and what never lets the lock go
        /// would cost every night so with no other word.
        fn lost_to_its_lock(&mut self, now: f64) {
            let asked = &self.config.account;
            let over = asked
                .hours
                .as_ref()
                .is_some_and(|hours| !hours.hold_at(now));
            let (Some(path), true) = (&asked.reads_lock, over) else {
                return;
            };
            if self.counts.locked_out.take().is_some() {
                said(self.counts.hears.as_ref(), &says::lost_to(path));
            }
        }

        /// The lock a pass that would begin at `now` reads under, where
        /// the machine names one, or that another holds it: the pass
        /// then waits, which is said as the wait begins and each hour
        /// it goes on, with no end but its hours'. Whoever may read
        /// the file can hold a count off so, since a lock needs the
        /// file open and no more: a wider set than a writers' hold's,
        /// where the file lies outside a folder closed to others.
        fn reads_under(&mut self, now: f64) -> Result<Option<(PathBuf, Under)>, lock::Busy> {
            let Some(path) = &self.config.account.reads_lock else {
                return Ok(None);
            };
            match lock::ask(path) {
                Ok(under) => {
                    self.counts.locked_out = None;
                    Ok(Some((path.clone(), under)))
                }
                Err(busy) => {
                    let last = self.counts.locked_out;
                    if !last.is_some_and(|last| (0.0..SAID_EVERY).contains(&(now - last))) {
                        self.counts.locked_out = Some(now);
                        said(self.counts.hears.as_ref(), &says::waits(path));
                    }
                    Err(busy)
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

        /// Says that a night counted no disk, and leaves it until
        /// tomorrow.
        fn counted_nothing(&mut self) {
            let nothing = crate::counting::said::NOTHING_COUNTED;
            said(self.counts.hears.as_ref(), nothing);
            self.counts.last = Some(self.counts.began);
        }

        /// Ends `night`, which found a disk held by another count at
        /// as many passes as it makes: each such disk is said, and the
        /// night ends as the disks it did count have it.
        fn gives_up(&mut self, night: &Night) {
            for left in night.left() {
                said(self.counts.hears.as_ref(), &left);
            }
            if night.tried.any {
                self.ran_whole();
            } else {
                self.counted_nothing();
            }
        }

        /// Journals what a count that ended at `now` did, and keeps when
        /// it began where it ran to its end, so the next waits most of a
        /// day, or that a disk was moved under it, so the next waits for
        /// the disk to be still.
        fn count_ended(&mut self, thread: JoinHandle<Pass>, now: f64) {
            let hears = self.counts.hears.clone();
            let Ok((lines, ended, night)) = thread.join() else {
                let wordless =
                    "disk-guard: the count of the disks ended without saying what it did";
                said(hears.as_ref(), wordless);
                // Not tried again until tomorrow by this guard, as one
                // that counted nothing.
                self.counts.last = Some(self.counts.began);
                return;
            };
            // The store is read where the night's count is over, once
            // what the count did is kept and journalled below.
            if ended.over(&night) {
                self.counts.store.owe(&self.config.account.store);
            }
            match ended {
                Ended::Whole => self.ran_whole(),
                Ended::Nothing => self.counted_nothing(),
                Ended::OtherKinds => self.counts.last = Some(self.counts.began),
                Ended::Held if night.spent() => self.gives_up(&night),
                // A disk held is tried again as one moved is, five
                // minutes on, by the night as far as it got.
                Ended::Moved | Ended::Held => {
                    self.counts.moved = Some(now);
                    self.counts.night = Some(night);
                }
                Ended::Short => self.counts.night = Some(night),
            }
            for line in &lines {
                if let Err(error) = self.journal.write(line) {
                    let unwritten = format!("disk-guard: journalling a walk: {error}");
                    said(hears.as_ref(), &unwritten);
                }
            }
        }
    }
}
