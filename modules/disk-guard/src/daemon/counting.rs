//! Counting the machine's disks for their account: the machine's
//! guard, by night, on a thread of its own, and standing down as a
//! writers' hold begins, the night's hours end, the charger goes, power
//! comes to be saved or a disk comes to be nearly full.

use super::routine::Moment;
use super::{Guard, Senses};

pub(super) use by_night::Counts;
pub use by_night::{Counter, Hears, Lost, Moving, Placing};

impl Guard {
    /// Reads what the guard reads of its disks by itself, each on a
    /// thread of its own: who holds them, and the count for their
    /// account, which begins only while the power `senses` reads can
    /// spare it, or the three days' bound of `moment` lets it go.
    pub(super) fn read_disks(&mut self, now: f64, senses: &Senses, moment: Moment) {
        self.measure_holders(now);
        self.count_disks(now, self.count_powered(senses, moment, now));
    }
}

mod lock;
mod night;
mod one;
mod roots;
mod says;
mod store;

mod by_night {
    use super::Guard;
    use super::lock::{self, Under};
    use super::night::{Ended, Night};
    use super::one::{One, count_one};
    use super::roots::{reads_there, roots, untried};
    use super::says;
    use crate::accounting::Counted;
    use crate::band::Band;
    use crate::config::{Class, Scope};
    #[cfg(target_os = "linux")]
    use crate::counting::disk as trees;
    use crate::counting::stalls::{BothRests, RestsFor};
    use crate::daemon::routine::Powered;
    use crate::disk_reads::Walk;
    use crate::journal::Line;
    use crate::pool::placed;
    use std::collections::{BTreeMap, BTreeSet};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::JoinHandle;

    /// What counts one disk, as `crate::counting::of_any_kind` does:
    /// asked of a path on it, the classes declared, the swap files the
    /// kernel lists, the state folder and whether to stop.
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

    /// The guard's own count of one disk: of either kind where the
    /// night `walks`, and of a Btrfs disk's trees alone where it
    /// doesn't, a disk of another kind then answered as one no count
    /// reads and passed by.
    pub(super) fn own(walks: bool) -> Counter {
        if walks {
            Arc::new(crate::counting::of_any_kind)
        } else {
            Arc::new(trees)
        }
    }

    /// A count of a disk's trees on a Mac, whose disks keep none a
    /// count could read: each is answered as a disk of another kind.
    #[cfg(target_os = "macos")]
    fn trees(
        path: &Path,
        _declared: &BTreeMap<String, Class>,
        _swaps: &[PathBuf],
        _state: &Path,
        _stop: &dyn Fn() -> bool,
    ) -> io::Result<Option<Counted>> {
        Err(crate::counting::said::another_kind(path))
    }

    /// Puts the calling thread at idle priority for the processor and
    /// the disk, as each kind of machine lowers one thread.
    pub(super) fn lowered() {
        #[cfg(target_os = "linux")]
        crate::commands::idle();
        #[cfg(target_os = "macos")]
        crate::commands::idle_thread();
    }

    /// What names the operation moving the disk a path is on, where one
    /// is, as `crate::moving::moving` does.
    pub type Moving = Arc<dyn Fn(&Path) -> Option<String> + Send + Sync>;

    /// What hears each line the guard says of a count, beside the line
    /// being said.
    pub type Hears = Arc<dyn Fn(&str) + Send + Sync>;

    /// What says whether a root lies where a count reads, as
    /// `crate::linux::lies_where_counted` has it: asked of a root on no
    /// disk, or a link in a root's place, to learn whether it is lost
    /// to a count, and of a root a pass comes to, to learn whether the
    /// pass reads there and so says that it begins.
    pub type Lost = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

    /// What says which disk a root is on where a count may go through
    /// it, and none for a link, as `crate::linux::placed` does, and
    /// `crate::pool::placed` on a Mac.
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
        /// What was said of each root passed over, as a link or as
        /// on a mount served from elsewhere: each said once.
        passed_over: BTreeSet<String>,
        /// The disks whose count a stop cut short, as the last pass
        /// left them, for the night that begins after it however that
        /// one ended. A guard started again knows of none.
        short: Vec<u64>,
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

    /// What a night's count is made with: what counts a disk, what says
    /// whether a root lies where a count reads, what says which disk a
    /// root is on, whether to stop, what hears each line said, the lock it
    /// reads under where its machine names one, whether it has said
    /// that it began, and whether it walks a disk of another kind.
    pub(super) struct With<'a> {
        pub(super) by: &'a Counter,
        pub(super) lost: &'a Lost,
        pub(super) placing: &'a Placing,
        pub(super) stop: &'a dyn Fn() -> bool,
        pub(super) hears: Option<&'a Hears>,
        pub(super) under: Option<(&'a Path, &'a Under)>,
        pub(super) began: &'a std::cell::Cell<bool>,
        pub(super) walks: bool,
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
            let Some((root, disk)) = untried(&found.placed, &passed, &night.short) else {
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
                let begins = says::begins(now, night.began, with.under, with.walks);
                said(with.hears, &begins);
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
                One::Kept { disk: kept, spared } => {
                    night.done.insert(kept);
                    // By the look's name for it too, which is the
                    // one a count cut short was noted under.
                    night.kept(disk, kept);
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
                if spared.is_none() {
                    night.cut_short(disk);
                }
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
        /// names where it does, resting for what `rests` names, a
        /// lock or a stall. The lock is the thread's own, let go as
        /// its pass ends, and the pass says what it read as it ends
        /// where it said that it began.
        fn starts(
            &mut self,
            classes: BTreeMap<String, Class>,
            (swaps, state): (PathBuf, PathBuf),
            now: f64,
            night: Night,
            (under, walks, rests): (Option<(PathBuf, Under)>, bool, RestsFor),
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
                    // At idle priority, as a Linux machine's measure of
                    // the holders is.
                    lowered();
                    let counter = counter.unwrap_or_else(|| own(walks));
                    let lost =
                        lost.unwrap_or_else(|| Arc::new(move |root| reads_there(root, walks)));
                    let placing = placing.unwrap_or_else(|| Arc::new(placed));
                    let began = std::cell::Cell::new(false);
                    // The kernel's list of locks, and beside it its
                    // word of stalls and its list of swap files.
                    let listing = swaps.with_file_name("locks");
                    let tells = |line: &str| said(hears.as_ref(), line);
                    let rests = BothRests::through(&rests, &listing, &tells);
                    let with = With {
                        by: &counter,
                        lost: &lost,
                        placing: &placing,
                        stop: &|| rests.stops(&|| stop.load(Ordering::Relaxed)),
                        hears: hears.as_ref(),
                        under: under.as_ref().map(|(path, under)| (path.as_path(), under)),
                        walks,
                        began: &began,
                    };
                    let (lines, ended, night) =
                        count_each(&classes, &swaps, &state, &with, now, night);
                    if began.get() {
                        let over = ended.over(&night);
                        said(
                            with.hears,
                            &says::ended(now, &lines, ended, over, with.walks),
                        );
                    }
                    (lines, ended, night)
                })
        }
    }

    impl Guard {
        /// Has `counter` count each disk in place of the guard's own
        /// count, which only root can make of a Btrfs disk's trees:
        /// what a case hands a guard to prove when it counts.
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
            let real: Placing = Arc::new(placed);
            let found = roots(classes, self.counts.placing.as_ref().unwrap_or(&real));
            let first = found.first();
            let linked = found.linked.iter().map(|root| {
                format!(
                    "disk-guard: {} is reached through a link, so by night the disk it \
                     leads to isn't counted through it: declare the path the link leads to",
                    root.display()
                )
            });
            // A root on a share nobody meant counted is refused as one
            // on a program's mount is, which a walk may have counted
            // until the night this refused it: unsaid, that root's
            // class held nothing from then on, with no line of why.
            let away = found.away.iter().map(|(root, why)| {
                format!(
                    "disk-guard: {} isn't counted by night: {why}",
                    root.display()
                )
            });
            for passed_over in linked.chain(away) {
                if self.counts.passed_over.insert(passed_over.clone()) {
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
                    let keeps = says::keeps(self.config.account.walks);
                    let stands_down = format!(
                        "disk-guard: the count of the disks for their account stands down \
                         for {why}, {keeps}"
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
            // A disk whose count a stop cut short goes last on the
            // nights after too.
            let night = left.unwrap_or_else(|| Night::beginning(now, self.counts.short.clone()));
            self.counts.began = night.began;
            let unstarted = night.clone();
            let account = &self.config.account;
            let asked = (under, account.walks, RestsFor::of(account));
            match self.counts.starts(classes, places, now, night, asked) {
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
            self.counts.short.clone_from(&night.short);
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

// No case runs a night on a Mac, so its night is held only as far as
// its own two answers go: this one, and where a root lies.
#[cfg(all(test, target_os = "macos"))]
mod on_a_mac {
    use crate::counting::said::{Answer, answer};
    use std::collections::BTreeMap;
    use std::path::Path;

    #[test]
    fn a_mac_s_night_unasked_answers_every_disk_as_one_of_another_kind() {
        let count = super::by_night::own(false);
        let asked = count(
            Path::new("/"),
            &BTreeMap::new(),
            &[],
            Path::new("/"),
            &|| false,
        );
        assert_eq!(
            asked.err().as_ref().and_then(answer),
            Some(Answer::AnotherKind),
            "so a night passes the disk by, and says nothing was amiss"
        );
    }
}
