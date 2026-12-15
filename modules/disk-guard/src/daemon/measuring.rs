//! Measuring what holds the disks: a thread of its own sizes every
//! holder, and stands down as a writers' hold begins.

use super::{Guard, Watched, held_off};
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::disk_reads::{Walk, Walked};
use crate::holders::owed::AsRead;
use crate::holders::{Asking, Clears, LastMeasure, LastWalk};
use crate::hours::Hours;
use crate::journal::Line;
use crate::ledger::Noted;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

mod again;
mod says;
mod waits;
mod why;
pub(super) use again::Again;
use again::{Hears, Job, LetsGo, Pressed, Starts};
use waits::Waiting;
use why::{Asks, Hour, Why};

/// What a whole measure did: of how many places, how many it walked,
/// how many it spared the walk, how many it rested, how many a fault
/// left short or with no size, how many of those wouldn't open, and
/// the costliest of the walks it made.
struct Ended {
    places: usize,
    walks: usize,
    spared: usize,
    rested: usize,
    short: usize,
    unopened: usize,
    costliest: Vec<(PathBuf, LastWalk)>,
}

/// What a measure's thread gives: how long it took and what it read
/// from disk, with what it did, or none where it was cut short.
type Gave = (Walked, Option<Ended>);

/// Where a measure's thread leaves what it gives, for the guard to
/// take once the thread has ended: nothing there, it ended without a
/// word.
type Given = Arc<Mutex<Option<Gave>>>;

/// When the measures the last guard left began, in wall seconds, for
/// this one's first steps to act on.
pub(super) struct Left {
    /// The one it left unfinished, said as this one measures again,
    /// so `plan` and `explain`, which build a guard on the daemon's
    /// state and never measure, don't say it.
    pub(super) unfinished: Option<f64>,
    /// The last whole one the ledger holds, until the guard's first
    /// step settles what it owes by it: a guard starting knows no
    /// clock to hold that time to.
    pub(super) settles: Option<f64>,
    /// Whether the guard's first step has yet to settle what the
    /// last guard left owed, a whole measure in the ledger or none.
    pub(super) unsettled: bool,
    /// The one it left with no end noted that the ledger holds whole,
    /// kept as made, until the guard's first step says so: the log
    /// said that it began and nothing after.
    pub(super) made: Option<f64>,
}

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
            unopened: whole.unopened,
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
    thread: JoinHandle<()>,
    /// What its thread gave, once it has ended.
    gave: Given,
    /// Set as a writers' hold begins, for it to stop at the next folder.
    stop: Arc<AtomicBool>,
    /// Whether a clear asked for it: cut short, it goes on at any hour.
    asked: bool,
    /// Whether no disk was pressed at a step of its own, the one it
    /// began at or one since.
    eased: bool,
    /// Whether a disk was pressed at a step of its own, and when one
    /// first was after a step that found none so: one that fills as
    /// it reads is owed one more, from then.
    read: AsRead,
}

impl Guard {
    /// Has `hears` hear each line the guard says of a measure of what
    /// holds the disks, and of a clear's ask whose file stayed, beside
    /// saying it: what a case hands a guard to prove what it says of
    /// one, and when.
    pub fn measure_heard_by(&mut self, hears: Hears) {
        self.remeasure.hears = Some(hears);
    }

    /// Has `pressed` say whether a disk is pressed in place of the
    /// disks: what a case hands a guard to prove what it owes where a
    /// disk fills and eases as a measure reads, which the disk a case
    /// runs on does at no moment of the case's choosing.
    pub fn measure_pressed_by(&mut self, pressed: Pressed) {
        self.remeasure.pressed = Some(pressed);
    }

    /// Has `starts` start each measure's thread in place of the
    /// guard's own: what a case hands a guard to prove what it does
    /// where a thread won't start, or ends without a word.
    pub fn measure_started_by(&mut self, starts: Starts) {
        self.remeasure.starts = Some(starts);
    }

    /// Has `lets_go` let go of the file of each clear's ask in place
    /// of the guard's own removal of it: what a case hands a guard to
    /// prove what is kept by the moment the file goes, which a guard
    /// stopped just after shows and no case can stage.
    pub fn clear_let_go_by(&mut self, lets_go: LetsGo) {
        self.remeasure.lets_go = Some(lets_go);
    }

    /// Tells `status` what holds the disks, as the last whole measure
    /// sized them and by `home`, when that measure began, and since
    /// when one is owed.
    pub(super) fn tell_holders(&self, status: &mut super::status::Status, home: Option<&Path>) {
        // One owed for a clear alone is said by its folder's mark and
        // is no debt to warn of: told, healthy disks warned daily of
        // a clear made by hand once the machine slept through two of
        // its nights.
        let owed = &self.memory.holders_owed;
        status.holders_owed_since = owed.since.filter(|_| !owed.for_clear);
        let measured = self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, measured, noted)) = &*measured {
            let (offered, kept) = (self.offered.as_ref(), &self.kept);
            status.holders = crate::holders::holders(measured, offered, kept, noted, home);
            status.holders_at = Some(*at);
        }
    }

    /// When the last measure to end whole began, in wall seconds: this
    /// guard's, or the one before's as its ledger kept it.
    fn measured_whole(&self) -> Option<f64> {
        let measured = self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        measured.as_ref().map(|(at, ..)| *at)
    }

    /// Whether a disk is below healthy or holds more than its budget:
    /// only one so pressed is owed a measure of what holds the disks.
    /// One this step couldn't measure is judged by its last measure.
    fn pressed(&self) -> bool {
        if let Some(pressed) = &self.remeasure.pressed {
            return pressed();
        }
        let budget = self.config.budget;
        self.watched.values().any(|watched| {
            watched.band != Band::Healthy
                || budget
                    .zip(watched.known_room())
                    .is_some_and(|(budget, space)| {
                        space.total.saturating_sub(space.free) > budget.of(space.total)
                    })
        })
    }

    /// The bytes each watched disk holds, which a measure of what
    /// holds the disks is spaced by: as last measured where this step
    /// couldn't. Left out, the disk read as emptied since the last
    /// measure and as filled again at the next, each a move that
    /// makes a walk of every holder due.
    fn used(&self) -> std::collections::BTreeMap<u64, u64> {
        let held = |(disk, watched): (&u64, &Watched)| {
            let space = watched.known_room()?;
            Some((*disk, space.total.saturating_sub(space.free)))
        };
        self.watched.iter().filter_map(held).collect()
    }

    /// Starts measuring what holds the disks, where a measure is owed
    /// and one begins (`why`): the first in its hours, or one a clear
    /// asked for, unless one still runs. One is owed from the step a
    /// disk is below healthy, or holds more than its budget, until one
    /// ends whole, as the memory keeps: a disk that fills by day and is
    /// healthy again by its hours is measured in them once all the
    /// same.
    pub(super) fn measure_holders(&mut self, now: f64) {
        let held = held_off(self.writers_held, self.worst_band());
        let hours = self.config.holders.hours;
        let pressed = self.pressed();
        let settled = self.settle_left(now);
        if let Some(measuring) = &mut self.measuring
            && !measuring.thread.is_finished()
        {
            // Under way as a hold begins, it stands down: begun before a
            // call it read on through it, a quarter of an hour at 70 MB
            // a second on 8 December.
            if held && !measuring.stop.swap(true, Ordering::Relaxed) {
                let goes_on = says::goes_on(measuring.asked, hours);
                self.remeasure.says("", &says::stood_down(&goes_on));
            }
            // A disk that fills as it reads is owed one more, from
            // then. Kept with the measure and not the memory: a guard
            // stopped as it reads cuts it short, and it is owed still.
            // The one exception is a guard stopped in the step
            // between its thread's end and the next, whose measure is
            // kept as made (`settle_left`): a disk that filled and
            // eased as that one read is owed nothing, where one still
            // pressed at the next guard's first step is owed anew.
            // A clear asked for as that one read goes the same way:
            // on a disk pressed then and eased by that first step it
            // waits for the hours, as one on healthy disks does.
            if pressed && measuring.eased {
                measuring.read.filled.get_or_insert(now);
            }
            measuring.read.pressed |= pressed;
            measuring.eased |= !pressed;
            return;
        }
        let joined = self.measuring.take().map(|measuring| {
            self.measure_joined(measuring, now);
        });
        let asked = self.memory.holders_owed.asked;
        let noted = self.memory.holders_owed.notes(pressed, now);
        let hour = Hour::at(hours, now);
        // A clear's ask that ended at this step, for the hours or
        // the spacing to read what it changed.
        let ended = asked && !self.memory.holders_owed.asked;
        if let Some(hours) = hours
            && hour == Hour::Outside
            && ended
        {
            self.remeasure.says("", &says::cleared_waits(hours));
        }
        // Kept here where a measure ended or what is owed changed,
        // and not at the step's end: a pass later in the step that the
        // guard's own end stops leaves the step before its save, and
        // the guard started next owed nothing, or measured again what
        // had ended whole.
        if joined.is_some() || noted || settled {
            self.kept_or_told();
        }
        if self.memory.holders_owed.since.is_none() {
            return;
        }
        let used = self.used();
        let sources: std::collections::BTreeSet<String> =
            self.config.sources.keys().cloned().collect();
        let last = self.memory.holders_measured.as_ref();
        let owed = &self.memory.holders_owed;
        let asks = Asks {
            asked: owed.asked,
            cleared: owed.clear_unread(),
            kept: owed.clear_kept(),
            // One the last guard left unfinished is cut short too.
            cut_short: self.remeasure.cut_short || self.left.unfinished.is_some(),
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
        let spaced = last.map(|last| last.at + crate::holders::spacing(last));
        let Some(why) = asks.why(hour, now) else {
            match (hours, spaced) {
                (Some(hours), _) => self.says_waiting(hours, now),
                (None, Some(spaced)) if ended => {
                    self.remeasure.says("", &says::cleared_spaced(spaced));
                }
                (None, _) => {}
            }
            return;
        };
        // It keeps for the hold's end: it sizes every holder whole, 23 GB
        // read in seventeen minutes on 8 December, begun three minutes
        // into a call. A thread that wouldn't start waits its while.
        if held || !self.remeasure.may_start(now) {
            return;
        }
        let began = LastMeasure {
            at: now,
            used,
            took: 0.0,
            sources: Some(sources),
            asked: why == Why::Asked,
        };
        self.begin_measure(began, hour, &why.words(hours));
    }

    /// Settles at a guard's first step, at `now`, what the last guard
    /// left, and says whether that changed what is owed. One owed
    /// since before the last whole measure began is owed no more: a
    /// guard from before what is owed was kept carries it through its
    /// own nights untouched. Settled at the first step and not as the
    /// guard starts, where no clock is known: a whole measure the
    /// ledger dates ahead of now, made while the clock ran ahead, let
    /// go of all that was owed at every start until the clock passed
    /// it. A folder left cleared with nothing owed or asked is asked
    /// for whatever the ledger gave (`Owed::asks_for_kept`). A
    /// measure kept as made is said here, once: what its end
    /// would have journalled, how long it took and what it read, went
    /// with the guard that stopped.
    fn settle_left(&mut self, now: f64) -> bool {
        if let Some(made) = self.left.made.take() {
            self.remeasure.says("", &says::made(made));
        }
        if !std::mem::take(&mut self.left.unsettled) {
            return false;
        }
        let (whole, owed) = (self.left.settles.take(), &mut self.memory.holders_owed);
        let settled = whole.is_some_and(|whole| whole <= now && owed.settles(whole));
        // Whatever the ledger gave: a folder left cleared with no
        // measure to come needs no whole one to be seen.
        owed.asks_for_kept() || settled
    }

    /// Takes what the thread of `measuring`, which has ended, gave,
    /// and has the measure end with it at `now`. A thread that gave
    /// nothing failed, and no line would say that the measure the log
    /// saw begin ever ended: it says so.
    fn measure_joined(&mut self, measuring: Measuring, now: f64) {
        let joined = measuring.thread.join();
        let gave = measuring.gave.lock();
        let gave = gave.unwrap_or_else(PoisonError::into_inner).take();
        if let (Ok(()), Some((walked, ended))) = (joined, gave) {
            let (asked, read) = (measuring.asked, measuring.read);
            self.measure_ended(now, asked, read, walked, ended);
            return;
        }
        let began = self.memory.holders_measured.as_ref();
        let at = began.map_or(now, |began| began.at);
        let unheard = says::unheard(at, self.config.holders.hours);
        self.remeasure.says(WARNING_LEVEL, &unheard);
        // Kept, so the warning of a measure long owed says this and
        // not that a hold cut it short: its caller keeps the memory
        // as a measure ends.
        self.memory.holders_owed.fails(now);
    }

    /// Says in the guard's log, once a day, that its `hours` keep a
    /// measure owed at `now` waiting (`Waiting::says`), and keeps that
    /// it said so, so a guard started again within the day says
    /// nothing more.
    fn says_waiting(&mut self, hours: Hours, now: f64) {
        let waiting = Waiting {
            owed: &self.memory.holders_owed,
            // By the last to end whole: the last begun says nothing
            // of how old the sizes are where each since was cut short.
            whole: self.measured_whole(),
            hours,
        };
        if let Some((level, line)) = waiting.says(now) {
            self.remeasure.says(level, &line);
            self.memory.holders_owed.waits_said(now);
            self.kept_or_told();
        }
    }

    /// Begins the measure `began` on a thread of its own, saying so
    /// with `why` once the thread is held, a place resting as `hour`
    /// has it. Where the thread won't start nothing is kept as begun,
    /// so what asked for the measure asks still, once the wait
    /// `Again::unbegun` notes is over: kept as begun, it stood for its
    /// hours' one measure, and the night went by with none.
    fn begin_measure(&mut self, began: LastMeasure, hour: Hour, why: &str) {
        let (now, asked) = (began.at, began.asked);
        let cleared = self.remeasure.clears(now, self.journal.took());
        if let Some(line) = says::passed_over(&self.journal.passed_over(), now) {
            self.remeasure.says("", &line);
        }
        let rest = why::rest(self.worst_band(), hour);
        let places = crate::holders::places(&self.config);
        let begins = says::begins(now, why, places.len(), rest);
        let stop = Arc::new(AtomicBool::new(false));
        let handed = Handed {
            state: self.state().to_owned(),
            now,
            cleared,
            rest,
            stop: Arc::clone(&stop),
            measured: Arc::clone(&self.measured),
        };
        let gave = Given::default();
        let into = Arc::clone(&gave);
        // The thread waits for the guard to have said that it begins,
        // which the channel's end tells it, so no line of its own comes
        // first.
        let (said, waits) = std::sync::mpsc::channel::<()>();
        let job: Job = Box::new(move || {
            waits.recv().unwrap_or_default();
            let found = handed.measure(places);
            *into.lock().unwrap_or_else(PoisonError::into_inner) = Some(found);
        });
        let thread = match self.remeasure.start(job) {
            Ok(thread) => thread,
            Err(error) => {
                let line = self.remeasure.unbegun(now, &error);
                self.remeasure.says(WARNING_LEVEL, &line);
                self.memory.holders_owed.fails(now);
                self.kept_or_told();
                return;
            }
        };
        // Said, since restarts closer together than a measure lasts each
        // throw one away.
        if let Some(unfinished) = self.left.unfinished.take() {
            say!(
                "disk-guard: the measure of what holds the disks begun at {unfinished:.0} \
                 didn't finish, so it begins again"
            );
        }
        self.remeasure.begun();
        self.memory.holders_owed.begins(now);
        self.memory.holders_measured = Some(began);
        // Kept at once, so a guard restarted while it measures, or
        // stopped later in this step, finds it unfinished and says so
        // as it measures again.
        self.kept_or_told();
        self.remeasure.says("", &begins);
        drop(said);
        let pressed = self.pressed();
        self.measuring = Some(Measuring {
            thread,
            gave,
            stop,
            asked,
            eased: !pressed,
            read: AsRead {
                pressed,
                filled: None,
            },
        });
    }

    /// Journals a measure that ended, begun at the wall time kept or
    /// `now`, with what it `ended` having done, or cut short where it
    /// gives none, when it goes on: at once where a clear `asked` for
    /// it, and in its hours otherwise. Says what it read in the guard's
    /// log, and after a whole one's line journals one for each of the
    /// costliest walks it made. A whole one leaves one owed by what
    /// the disks did as it `read`, where one filled or a clear was
    /// asked for.
    fn measure_ended(
        &mut self,
        now: f64,
        asked: bool,
        read: AsRead,
        walked: Walked,
        ended: Option<Ended>,
    ) {
        let began = self.memory.holders_measured.as_mut();
        // Stamped when it began, as every other walk is, so it sorts
        // beside the pass it ran with rather than at this later step.
        let at = began.as_ref().map_or(now, |began| began.at);
        if ended.is_some() {
            if let Some(began) = began {
                began.took = walked.seconds;
            }
            // None is owed until a disk is next pressed, but the one a
            // clear asked for while this read, or a disk that filled
            // then. Saved at this step, since how long it took spaces
            // the next.
            self.memory.holders_owed.ends(now, read);
            self.saved_at = None;
        } else if asked {
            // Cut short, it took no time yet, so a guard started again
            // finds it unfinished. A clear asks for it still, which the
            // memory keeps whatever restarts follow.
            self.memory.holders_owed.asked = true;
            self.saved_at = None;
        } else {
            self.remeasure.cut_short = true;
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
    use super::Handed;
    use crate::anchor::{Counted, Dir};
    use crate::band::{Band, Space};
    use crate::daemon::tests::{watched_at, watching};
    use crate::holders::{Clears, Kind, Owner, Place, RESTS};
    use std::ffi::OsStr;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    // A step that can't measure a disk holds it as last measured, and
    // so do the two things that weigh the disks for a measure of what
    // holds them. Judged by the step's own room alone, a disk over
    // its budget was owed no measure for the one failed read, and
    // read as emptied to the spacing of the next. One nothing has
    // measured yet has no room to weigh.
    #[test]
    fn a_disk_a_step_couldnt_measure_is_weighed_for_a_holders_measure_as_last_measured() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        guard.config.budget = Some(crate::units::Size::Percent(50.0));
        let room = Space {
            total: 1000,
            free: 300,
            btrfs: None,
        };
        let mut weighed = |stepped: Option<Space>, left: Option<Space>| {
            let mut disk = watched_at("/one", Band::Healthy, stepped);
            disk.left = left.map(|room| (room, Band::Healthy));
            guard.watched = std::collections::BTreeMap::from([(7, disk)]);
            (
                guard.pressed(),
                guard.used().into_iter().collect::<Vec<_>>(),
            )
        };
        // What a pass of this step left after the step measured.
        let freed = Space { free: 600, ..room };
        assert_eq!(
            (
                weighed(None, Some(room)),
                weighed(None, None),
                weighed(Some(room), Some(freed))
            ),
            (
                (true, vec![(7, 700)]),
                (false, Vec::new()),
                (true, vec![(7, 700)])
            ),
            "a disk its step couldn't measure, last left holding 700 of its 1000 over a \
             budget of half, wasn't owed a measure of what holds the disks, or wasn't \
             counted as holding what it last did; or one nothing has measured was; or \
             one its step measured was weighed by what a pass of that step left, and \
             not by the step's own room"
        );
    }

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
        // A place that is a file won't open, for a fault: it is
        // counted apart, as one that is there.
        let shut = Place {
            path: root.join("shut"),
            owner: place.owner.clone(),
        };
        std::fs::write(&shut.path, b"").unwrap();
        let mut log = Vec::new();
        let (_, ended) = handed.measure_by(vec![place.clone(), shut], &size, &mut log);
        assert_eq!(
            ended.map(|ended| (ended.short, ended.unopened)),
            Some((2, 1)),
            "the measure's line doesn't count the place a fault left short, or the one \
             a fault kept shut"
        );
        // The log alone names the place and what its walk left out.
        let said = String::from_utf8(log).unwrap();
        let named = format!("{}: it left out \"Caches\": ", crate::quoted(&folder));
        assert!(
            said.starts_with("disk-guard: the measure of what holds the disks couldn't size 2 ")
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
}
