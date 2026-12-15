//! Deleting at a pace the disk can take, however busy the machine is.
//!
//! Btrfs frees what was unlinked only when its transaction commits, and
//! the commit writes out all of a delete's metadata while saves on the
//! filesystem can wait behind it. On a disk with no I/O scheduler and no
//! I/O cost model, neither an I/O class nor a cgroup weight reaches that
//! write, and the metadata is charged to no cgroup, so the only way to
//! delete without holding up others is to delete less at once. A
//! pass that can wait therefore deletes in batches and rests after each,
//! long enough for the filesystem's own commit to carry the batch, and
//! longer while the disk is strained. It feels the strain with its own
//! probe: a small write beside its state, synced once a second while it
//! rests, the kind of sync an editor or git makes. It never gives up, so a
//! machine that's always busy still gets cleaned, but it stops resting
//! once the disk is nearly full, where room matters more than pace, or
//! once the guard is asked to stop, which a pass can't keep waiting. Each
//! item waits on strain only so long in all, since strain others make
//! never ends for the guard's waiting.

use crate::config::Pacing;
use crate::giving_way::GivingWay;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

/// How often a resting pacer probes the disk and beats.
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// How often a pacer says it's alive, in seconds. The desktop calls a
/// guard silent after two minutes without a heartbeat.
const BEAT_EVERY: f64 = 10.0;
/// How often a pacer waiting on work looks whether it has ended.
const WAIT_LOOK: Duration = Duration::from_millis(100);
/// A sync this slow means the disk is holding writers up.
const SLOW: Duration = Duration::from_millis(100);
/// More than this many slow syncs within `WINDOW` strain the disk, and it
/// stays strained until `WINDOW` passes with none.
const SLOW_SYNCS: usize = 3;
const WINDOW: f64 = 120.0;
/// The longest one item waits on a strained disk, over all its rests,
/// before it rests only its pacing's rest. On 16 November builds kept the
/// disk strained for two hours, and one install of 40,000 files rested
/// about 370 s after each of its twenty batches, so a pass on a filling
/// disk spent 7,432 s on 424 MiB. Four minutes is two of the strain's own
/// windows: a delete's own commit has settled by then, so what strains the
/// disk after is someone else's.
const STRAIN_PER_ITEM: f64 = 240.0;

/// How the disk has felt to the guard's own syncs lately.
#[derive(Debug, Default)]
pub struct Strain {
    /// When each slow sync within the window came back, oldest first.
    slow: VecDeque<f64>,
    strained: bool,
}

impl Strain {
    /// A sync that came back at `at`, in monotonic seconds, after `took`.
    pub fn felt(&mut self, at: f64, took: Duration) {
        if took >= SLOW {
            self.slow.push_back(at);
        }
        self.forget(at);
    }

    /// Whether the disk is strained at `at`: more than three slow syncs in
    /// two minutes, and from then until two minutes pass without one.
    pub fn strained(&mut self, at: f64) -> bool {
        self.forget(at);
        if self.slow.len() > SLOW_SYNCS {
            self.strained = true;
        } else if self.slow.is_empty() {
            self.strained = false;
        }
        self.strained
    }

    fn forget(&mut self, at: f64) {
        while self.slow.front().is_some_and(|&slow| at - slow > WINDOW) {
            self.slow.pop_front();
        }
    }
}

/// What a pacer did over its pass, so the pace can be judged from what
/// a pass says: on 13 December an upkeep rested 1,142 of its 1,252
/// seconds, and nothing said how many rests that was, over how many
/// unlinks, or whether strain had lengthened any.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paced {
    /// The seconds it rested in all.
    pub rested: f64,
    /// The seconds of those it waited on a strained disk, counted from
    /// the end of each rest's own length. Only a sync feels strain, so
    /// with none answered this is nothing, and is said as unknown.
    pub strained: f64,
    /// The rests it slept in, a rest a hurry or a stop cut among them;
    /// one ended at its first look is none.
    pub rests: usize,
    /// The entries it unlinked, whether or not it rested after any.
    pub unlinks: usize,
    /// The middle and the slowest of its probe's syncs, in seconds, where
    /// one answered at all: only a rest probes, and an even count's
    /// middle is the slower of its two.
    pub synced: Option<(f64, f64)>,
}

impl Paced {
    /// What follows how long the pass rested, in its line and its row
    /// alike, each saying seconds as `span` does.
    pub fn said(&self, span: impl Fn(f64) -> String) -> String {
        let counted = |count: usize, one: &str| match count {
            1 => format!("1 {one}"),
            count => format!("{count} {one}s"),
        };
        // With no sync answered nothing felt the disk: a wait on strain
        // of nothing would read as a disk felt and found calm.
        let strain = self.synced.map_or_else(String::new, |(middle, slowest)| {
            format!(
                " ({} of it waiting out strain, a sync taking {:.1} ms at the middle and \
                 {:.1} ms at worst)",
                span(self.strained),
                middle * 1e3,
                slowest * 1e3
            )
        });
        format!(
            " in {} over {}{strain}",
            counted(self.rests, "rest"),
            counted(self.unlinks, "unlink")
        )
    }
}

/// How a pass waits for what it deleted to show as free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settling {
    /// Until the filesystem commits in its own time, asking nothing of it,
    /// for a pass that can wait.
    Patient,
    /// Asking the filesystem to commit now, for a pass that can't.
    Hurried,
}

/// The time a pacer rests by.
pub trait Clock {
    /// Monotonic seconds.
    fn now(&self) -> f64;
    fn sleep(&mut self, how_long: Duration);
}

/// A sync the pacer times to feel the disk.
pub trait Probe {
    /// How long one small synced write took, or `None` when it failed.
    fn sync(&mut self) -> Option<Duration>;
}

/// Paces one pass's deletes. Every unlink is counted, and a pass that can
/// wait rests once a batch is done; one that can't only keeps its
/// heartbeat. Before each measurement a pass that can wait settles
/// patiently instead (`Settling::Patient`), which spaces its measures by
/// the filesystem's own commits.
pub struct Pacer {
    pacing: Pacing,
    hurried: bool,
    unlinked: usize,
    strain: Strain,
    clock: Box<dyn Clock>,
    probe: Option<Box<dyn Probe>>,
    /// Says the guard is alive while a pass holds it.
    beat: Box<dyn FnMut()>,
    /// Whether the disk is nearly full.
    pressed: Box<dyn FnMut() -> bool>,
    /// What its pass gives way to, looked for at each look of a rest.
    giving: Option<Rc<GivingWay>>,
    beaten: f64,
    /// What it has done so far, but for its probe's syncs.
    done: Paced,
    /// How long each of its probe's syncs took.
    synced: Vec<Duration>,
    /// How long the item being reclaimed has waited on strain.
    strained_for: f64,
}

impl Pacer {
    /// A pacer for a pass that can wait, which rests as `pacing` says.
    pub fn paced(
        pacing: Pacing,
        clock: Box<dyn Clock>,
        probe: Option<Box<dyn Probe>>,
        beat: Box<dyn FnMut()>,
        pressed: Box<dyn FnMut() -> bool>,
    ) -> Pacer {
        let beaten = clock.now();
        Pacer {
            pacing,
            hurried: false,
            unlinked: 0,
            strain: Strain::default(),
            clock,
            probe,
            beat,
            pressed,
            giving: None,
            beaten,
            done: Paced::default(),
            synced: Vec::new(),
            strained_for: 0.0,
        }
    }

    /// A pacer for a pass that can't wait, which never rests.
    pub fn hurried(clock: Box<dyn Clock>, beat: Box<dyn FnMut()>) -> Pacer {
        let mut pacer = Pacer::paced(Pacing::default(), clock, None, beat, Box::new(|| true));
        pacer.hurried = true;
        pacer
    }

    /// Has the pacer rest no more once `giving` finds what its pass
    /// gives way to.
    pub fn gives_way(&mut self, giving: Rc<GivingWay>) {
        self.giving = Some(giving);
    }

    /// A new item begins, with its own time to wait on strain.
    pub fn begin(&mut self) {
        self.strained_for = 0.0;
    }

    /// One entry was just unlinked.
    pub fn unlinked(&mut self) {
        self.unlinked += 1;
        self.done.unlinks += 1;
        if !self.hurried && self.unlinked >= self.pacing.files {
            self.rest();
        } else {
            self.beat_when_due();
        }
    }

    /// Rests after a batch: for the pacing's rest, then for as long as
    /// the disk is strained, until the item has waited `STRAIN_PER_ITEM` on
    /// strain, unless the disk becomes nearly full, the pass gives way
    /// or a stop comes meanwhile, after which the pacer never rests
    /// again. A stop
    /// waits, blocked, for the guard to take it once the pass ends, and
    /// systemd kills a guard that keeps it waiting past its stop timeout:
    /// a rest on a disk a repack strained kept one resting until it did.
    pub fn rest(&mut self) {
        if self.hurried {
            return;
        }
        self.unlinked = 0;
        let began = self.clock.now();
        let rest = self.pacing.rest.0.as_secs_f64();
        // Whether strain kept it going once the rest's own length was over,
        // and whether it slept at all.
        let (mut strained, mut slept) = (false, false);
        loop {
            let at = self.clock.now();
            let waited = at - began - rest;
            if waited >= 0.0
                && (!self.strain.strained(at) || self.strained_for + waited >= STRAIN_PER_ITEM)
            {
                self.strained_for += waited;
                break;
            }
            let gives_way = (self.giving.as_ref()).is_some_and(|giving| giving.looks().is_some());
            if gives_way || (self.pressed)() || crate::commands::stop_waiting() {
                self.hurried = true;
                break;
            }
            strained |= waited >= 0.0;
            slept = true;
            self.clock.sleep(LOOK_EVERY);
            if let Some(took) = self.probe.as_mut().and_then(|probe| probe.sync()) {
                self.strain.felt(self.clock.now(), took);
                self.synced.push(took);
            }
            self.beat_when_due();
        }
        let ended = self.clock.now();
        // A rest a hurry or a stop ended at its first look slept none,
        // and counted as one would pull the length of a rest down. By
        // whether it slept, since a machine's clock moves between any
        // two reads of it: every such rest counted as one before, and
        // its look's own moment as resting.
        self.done.rests += usize::from(slept);
        if slept {
            self.done.rested += ended - began;
        }
        // From the rest's own length, as the item's four minutes are
        // counted, and not from the look that found it over: a look is a
        // second and a sync, which is slowest on a strained disk.
        if strained {
            self.done.strained += ended - began - rest;
        }
    }

    /// Runs `work` on a thread of its own and waits for it, beating while
    /// it waits. A step that blocks, such as a commit waited for, a
    /// command or an answer from the system daemon, otherwise left the
    /// guard silent: a garbage pass of many batches, each waiting out a
    /// Btrfs commit, went minutes without a heartbeat, and the user guard
    /// asking for it went as long.
    ///
    /// A stop waiting ends the wait at the next look, and the work is left
    /// to end with the guard: a stop waited on an answer from the system
    /// daemon for a minute, and the session's shell, which stops and
    /// starts with the guard, was gone for that minute. A command the work
    /// runs is ended by the stop itself.
    ///
    /// # Errors
    ///
    /// `Stopped` when a stop came before the work ended.
    ///
    /// # Panics
    ///
    /// With `work`'s own panic, when it panics.
    pub fn waiting<T: Send + 'static>(
        &mut self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Stopped> {
        let worker = std::thread::spawn(work);
        while !worker.is_finished() {
            if crate::commands::stop_waiting() {
                return Err(Stopped);
            }
            self.clock.sleep(WAIT_LOOK);
            self.beat_when_due();
        }
        Ok(worker
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    }

    /// What this pacer has done so far.
    pub fn so_far(&self) -> Paced {
        let mut synced = self.synced.clone();
        synced.sort_unstable();
        let middle = synced.get(synced.len() / 2);
        Paced {
            synced: middle
                .zip(synced.last())
                .map(|(middle, slowest)| (middle.as_secs_f64(), slowest.as_secs_f64())),
            ..self.done
        }
    }

    fn beat_when_due(&mut self) {
        let now = self.clock.now();
        if now - self.beaten >= BEAT_EVERY {
            (self.beat)();
            self.beaten = now;
        }
    }
}

/// Work a pacer stopped waiting for, since the guard is stopping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped;

/// The machine's own monotonic clock.
pub struct Monotonic(std::time::Instant);

impl Monotonic {
    pub fn new() -> Monotonic {
        Monotonic(std::time::Instant::now())
    }
}

impl Default for Monotonic {
    fn default() -> Monotonic {
        Monotonic::new()
    }
}

impl Clock for Monotonic {
    fn now(&self) -> f64 {
        self.0.elapsed().as_secs_f64()
    }

    fn sleep(&mut self, how_long: Duration) {
        std::thread::sleep(how_long);
    }
}

/// A probe file in a directory on the filesystem being reclaimed, rewritten
/// in place and synced, so it never grows and syncs only its own data.
pub struct SyncedWrite(std::fs::File);

/// What each probe writes: one page.
const PAGE: [u8; 4096] = [0; 4096];

impl SyncedWrite {
    /// Opens or makes the probe file `name` in `dir`.
    pub fn open(dir: &std::path::Path, name: &str) -> std::io::Result<SyncedWrite> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join(name))?;
        Ok(SyncedWrite(file))
    }
}

impl SyncedWrite {
    /// How long one small synced write took.
    pub fn sync(&mut self) -> std::io::Result<Duration> {
        use std::os::unix::fs::FileExt;
        let began = std::time::Instant::now();
        self.0.write_all_at(&PAGE, 0)?;
        self.0.sync_data()?;
        Ok(began.elapsed())
    }
}
