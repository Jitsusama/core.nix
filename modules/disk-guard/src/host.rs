//! The guard's hold on this machine: what its processes are doing, read
//! from `/proc`, and reclaiming what a survey offered.

use crate::activity::{self, Process, Use};
use crate::anchor::Dir;
use crate::band::{Band, DELETE_PAYS, Thresholds};
use crate::commands::{self, Job, Output, Ran};
use crate::pace::{Pacer, Stopped};
use crate::pass::{Outcome, Reclaimer};
use crate::plan::Candidate;
use crate::reclaim::{self, Looker};
use crate::replaced::Uses;
use crate::survey::{Action, Offer};
use crate::vouch::{self, Answer};
use crate::{garbage, socket, workspaces};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

/// How long a scan of every process is trusted for, from when it ended.
/// One takes about 117 ms on a desktop of 285 processes, so judging
/// thousands of entries one scan each would take minutes.
pub const FRESH: Duration = Duration::from_secs(1);

/// Every process as last scanned, read again once something has been
/// moved aside or the scan is older than its freshness: the judgement
/// after a move has to see a process that arrived just before it.
///
/// A scan's age counts from its end. On 12 November one of 1,900
/// processes took 1.8 s, so counted from its start it was stale before
/// its first use, and every entry paid for two. Trusting it from its end
/// risks only what the judgement before a move sees, and that judgement
/// can only send something to be moved: the one after the move always
/// scans afresh, and puts back what a process came to use.
pub struct Scan {
    proc: PathBuf,
    locks: PathBuf,
    me: u32,
    fresh: Duration,
    seen: Option<(Instant, Vec<Process>)>,
    /// What each target was judged against the processes in `seen`, so a
    /// pass taking many builds from one target walks every process's
    /// files once a reading rather than once a build. Cleared with it.
    judged: Vec<(PathBuf, Option<PathBuf>, Use)>,
    voucher: Option<Voucher>,
    /// Whether the system daemon couldn't be asked at some point in this
    /// scan's life, so what it judged then may have been kept for want of
    /// an answer.
    went_unheard: bool,
}

/// The system daemon, asked about the processes this account can't read.
struct Voucher {
    socket: PathBuf,
    roots: Vec<PathBuf>,
    /// The last answer, or the failure to get one, and when.
    heard: Option<(Instant, Result<Answer, String>)>,
    /// The processes it was asked about, by pid and start.
    asked_about: Vec<(u32, u64)>,
}

/// How long to wait for the system daemon, which scans every process to
/// answer, one ask at a time. A scan of 1,900 processes took 1.8 s, and
/// more at background weight on a loaded machine, so at 2 s the ask failed
/// in spells: every process this account can't read then counted as maybe
/// using every target, and nothing short of critically full was freed.
/// On 14 November 27 targets were kept at nearly full for "process 1
/// can't be read" while one build filled cargo's filesystem.
const ASK_TIMEOUT: Duration = Duration::from_secs(10);

/// How long to go without asking a system daemon that didn't answer, so
/// one that hangs costs a pass its wait now and then, not every scan.
const ASK_AGAIN: Duration = Duration::from_secs(30);

impl Scan {
    pub fn new(proc: &Path, locks: &Path, me: u32, fresh: Duration) -> Self {
        Scan {
            proc: proc.to_owned(),
            locks: locks.to_owned(),
            me,
            fresh,
            seen: None,
            judged: Vec::new(),
            voucher: None,
            went_unheard: false,
        }
    }

    /// Whether the system daemon couldn't be asked at some point since the
    /// scan began.
    pub fn went_unheard(&self) -> bool {
        self.went_unheard
    }

    /// Asks the system daemon at `socket` about the processes this account
    /// can't read, for what they touch beneath `roots`. Its answer is kept
    /// as long as a scan is, even across a move, unless a process it wasn't
    /// asked about has started since: one it couldn't vouch for stays
    /// unknown without its being asked again.
    #[must_use]
    pub fn vouched_by(mut self, socket: &Path, roots: &[PathBuf]) -> Self {
        self.voucher = Some(Voucher {
            socket: socket.to_owned(),
            roots: roots.to_vec(),
            heard: None,
            asked_about: Vec::new(),
        });
        self
    }

    /// Why the system daemon last couldn't be asked, if it couldn't.
    pub fn unheard(&self) -> Option<&str> {
        match &self.voucher.as_ref()?.heard {
            Some((_, Err(why))) => Some(why),
            _ => None,
        }
    }

    fn vouched(&mut self, local: Vec<Process>) -> Vec<Process> {
        let fresh = self.fresh;
        let Some(voucher) = &mut self.voucher else {
            return local;
        };
        let unread: Vec<(u32, u64)> = local
            .iter()
            .filter(|process| !process.readable)
            .map(|process| (process.pid, process.start_ticks))
            .collect();
        if unread.is_empty() {
            return local;
        }
        let current = match &voucher.heard {
            Some((at, Ok(_))) => {
                at.elapsed() < fresh
                    && unread
                        .iter()
                        .all(|process| voucher.asked_about.contains(process))
            }
            Some((at, Err(_))) => at.elapsed() < ASK_AGAIN,
            None => false,
        };
        if !current {
            // Only those it couldn't read: the system's guard reads no
            // more processes than it's asked about.
            let request = socket::Request::Processes {
                roots: voucher.roots.clone(),
                pids: unread.iter().map(|&(pid, _)| pid).collect(),
            };
            let ask = || match socket::ask(&voucher.socket, &request, ASK_TIMEOUT) {
                Ok(socket::Reply::Answer(answer)) => Ok(answer),
                Ok(other) => Err(format!("the system daemon answered {other:?}")),
                Err(error) => Err(error.to_string()),
            };
            // Another of the account's askers, a plan beside the daemon,
            // may have just asked: the daemon allows one ask in a moment.
            let heard = match ask() {
                Err(why) if why == socket::TOO_SOON => {
                    std::thread::sleep(socket::ASK_EVERY);
                    ask()
                }
                heard => heard,
            };
            self.went_unheard |= heard.is_err();
            voucher.heard = Some((Instant::now(), heard));
            voucher.asked_about = unread;
        }
        match &voucher.heard {
            Some((_, Ok(answer))) => vouch::merge(local, answer),
            _ => local,
        }
    }

    pub fn processes(&mut self) -> io::Result<&[Process]> {
        let stale = match &self.seen {
            Some((taken, _)) => taken.elapsed() >= self.fresh,
            None => true,
        };
        if stale {
            let local = crate::sys::processes(&self.proc)?;
            let mut processes = self.vouched(local);
            // A process the system couldn't vouch for may have exited before
            // it looked, as most of a build's do within a second, and one
            // that's gone holds nothing. Kept, it would keep every candidate.
            processes.retain(|process| {
                process.readable
                    || crate::sys::started(&self.proc, process.pid) == Some(process.start_ticks)
            });
            self.seen = Some((Instant::now(), processes));
            self.judged.clear();
        }
        Ok(self.seen.as_ref().map_or(&[], |(_, processes)| processes))
    }
}

impl Looker for Scan {
    fn judge(&mut self, target: &Path, checkout: Option<&Path>) -> io::Result<Use> {
        let me = self.me;
        let within = crate::discover::enclosing(target);
        // Read afresh when stale first, which forgets what was judged.
        self.processes()?;
        if let Some((_, _, used)) = self
            .judged
            .iter()
            .find(|(path, place, _)| path == target && place.as_deref() == checkout)
        {
            return Ok(*used);
        }
        let processes = self
            .seen
            .as_ref()
            .map_or(&[][..], |(_, seen)| seen.as_slice());
        let used = activity::judge_within(processes, me, target, checkout, within.as_deref());
        self.judged
            .push((target.to_owned(), checkout.map(Path::to_owned), used));
        Ok(used)
    }

    fn moved(&mut self) {
        self.seen = None;
        self.judged.clear();
    }

    fn waiters(&mut self, inodes: &[u64]) -> io::Result<Vec<i32>> {
        crate::sys::lock_waiters(&self.locks, self.me, inodes)
    }
}

/// What the journal says of a reclaim the guard's stop cut short, whether
/// it was a command or a wait.
pub(crate) const STOPPED: &str = "it was stopped with the guard";

/// A reclaim the guard's stop cut short is kept, not failed: the stop was
/// asked for, by a switch or a shutdown, and the next pass tries again. As
/// a failure it said a pass while filling freed nothing.
fn stopped() -> Outcome {
    Outcome::Kept(STOPPED.to_owned())
}

/// What a reclaim that waited on work came to: done, failed saying why, or
/// cut short by the guard's stop.
fn ended(waited: Result<Result<(), String>, Stopped>) -> Outcome {
    match waited {
        Ok(Ok(())) => Outcome::Reclaimed,
        Ok(Err(why)) => Outcome::Failed(why),
        Err(Stopped) => stopped(),
    }
}

/// Reclaims what a survey offered, each as its action says, anchored to
/// the root it was found beneath. Anything no offer names is refused.
pub struct Reclaim<'a> {
    actions: HashMap<PathBuf, Action>,
    scan: &'a mut Scan,
    notes: Vec<String>,
    gentle: bool,
    /// Whether a delete this pass met garbage come alive since the listing.
    /// Builds root again what a listing called dead, hundreds of paths a
    /// batch here, so its other batches would meet the same, each refused
    /// whole for a look for roots, and are kept for a fresh listing.
    stale: bool,
    /// The store's paths the system refused to let a delete change.
    refused: Vec<String>,
    deletes: Deletes,
    /// Whether the system daemon this asked kept the store's garbage for
    /// its rest or a writer, so a pass reaching for room waits with it.
    /// Apart from `deletes`, whose wait has this guard look again itself.
    system_waits: bool,
    band: Band,
    pacer: Option<Rc<RefCell<Pacer>>>,
    /// The other filesystems the guard watches, which this pass gives way
    /// to once one grows short of room.
    elsewhere: Vec<Elsewhere>,
    /// When `elsewhere` was last measured.
    looked: Cell<Option<Instant>>,
    /// What the guard heard opened, read again before a live quest's
    /// scratch entry goes, when it hears.
    hearing: Option<Arc<Mutex<Uses>>>,
}

/// What a pass's deletes of Nix's garbage came to. Nix ends each delete
/// it runs by reading every entry of its links folder, minutes whatever it
/// deleted, so short of nearly full a pass makes one and the guard rests
/// after it, and nearly full too once the last freed too little.
#[derive(Clone, Copy, Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a fact of its own about a pass's deletes; `little` and `goes_on` qualify \
              `spaced`"
)]
pub struct Deletes {
    /// How long the last delete Nix ran this pass took, in seconds: the
    /// one a rest follows, as a pass nearly full runs them back to back
    /// and a sum of those would hold the next for hours.
    pub last: Option<f64>,
    /// Whether garbage was kept for the rest or for another process
    /// writing Nix's database, so it's looked at again once that's over:
    /// a pass of another kind may meet it, and nothing else would.
    pub again: bool,
    /// What the listing sized the garbage this pass's deletes took at, when
    /// Nix ran and took some: a delete that failed, was refused, put off or
    /// held whole by temporary roots takes none, and so says nothing of
    /// what the store's garbage frees.
    pub listed: Option<u64>,
    /// Whether garbage was kept for another process writing Nix's
    /// database, which ends a pass reaching for room whatever spaced it:
    /// the garbage waits for a lock, not for having freed too little.
    writer_kept: bool,
    /// Whether the guard's rest after the last delete still ran as the
    /// pass began, so it makes none short of nearly full.
    resting: bool,
    /// Whether the store's disk read short of nearly full as the guard
    /// last measured it, so this pass spaces its deletes and waits for
    /// other writers. It's the disk's own band, not the one a pass aims
    /// for or a user daemon's ask names: a garbage pass aims for healthy
    /// whatever the disk reads, and any account may ask in any band.
    spaced: bool,
    /// Whether they're spaced only as the deletes before took too little on
    /// a nearly full disk, so a batch the listing sizes at [`DELETE_PAYS`]
    /// or more isn't spaced at all, since it isn't the little the rest is
    /// for, whoever asked.
    little: bool,
    /// Whether garbage kept for that rest for little doesn't end a pass
    /// reaching for room: what else it would take is what the disk needs
    /// when its garbage frees so little. An account's ask keeps none of
    /// this, as it reads any answer but `waiting` as its garbage taken.
    goes_on: bool,
}

/// How a pass's deletes meet a nearly full disk's rest for little.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForLittle {
    /// They aren't spaced only for little: short of nearly full, or not
    /// spaced at all.
    No,
    /// Spaced only for little, garbage kept for it still ends a pass
    /// reaching for room, as an account's ask does.
    Waits,
    /// Spaced only for little, a pass reaching for room goes on past the
    /// garbage kept for it, as the guard's own passes do.
    GoesOn,
}

/// Another filesystem the guard watches, as it was when a pass began.
/// Passes run one after another, and on 14 November two on the system
/// disk took 11 minutes each while a cargo build image beside it filled to
/// its last 16 KiB, unmeasured until they ended.
pub struct Elsewhere {
    pub path: PathBuf,
    pub thresholds: Thresholds,
    pub band: Band,
}

/// How often a pass measures the other filesystems it gives way to.
const LOOK_ELSEWHERE: Duration = Duration::from_secs(5);

/// How long the system daemon may take over the garbage a user daemon asks
/// it to collect: a pass of many batches, each measured, and a delete that
/// runs to its own half-hour limit with room for one more. A disk nearly
/// full deletes back to back and may take longer; the user daemon then
/// counts its ask failed and goes on while the system daemon's pass does.
const COLLECT_TIMEOUT: Duration = Duration::from_hours(1);

impl<'a> Reclaim<'a> {
    pub fn new(offers: &[Offer], scan: &'a mut Scan) -> Self {
        let actions = offers
            .iter()
            .map(|offer| (offer.candidate.path.clone(), offer.action.clone()))
            .collect();
        Reclaim {
            actions,
            scan,
            notes: Vec::new(),
            gentle: false,
            stale: false,
            refused: Vec::new(),
            deletes: Deletes::default(),
            system_waits: false,
            band: Band::Healthy,
            pacer: None,
            elsewhere: Vec::new(),
            looked: Cell::new(None),
            hearing: None,
        }
    }

    /// Reads what the guard heard opened before a live quest's scratch
    /// entry goes: a pass can reach it hours after its survey, and a
    /// script a timer runs is opened every minute, never written.
    #[must_use]
    pub fn hearing(mut self, uses: Arc<Mutex<Uses>>) -> Self {
        self.hearing = Some(uses);
        self
    }

    /// Whether something in the scratch entry at `path` was heard opened
    /// or run after `written`, the date its survey gave it.
    fn opened_since(&self, path: &Path, written: Option<f64>) -> bool {
        let (Some(uses), Some(written)) = (&self.hearing, written) else {
            return false;
        };
        let opened = uses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .scratch_opened(path);
        opened.is_some_and(|opened| opened > written)
    }

    /// Gives way, ending the pass before its next candidate, once one of
    /// `elsewhere` reads a worse band than it did as the pass began and
    /// than this pass's own, so the next step passes there first.
    #[must_use]
    pub fn giving_way(mut self, elsewhere: Vec<Elsewhere>) -> Self {
        self.elsewhere = elsewhere;
        self
    }

    /// The filesystem of `elsewhere` grown short of room, measured at most
    /// every [`LOOK_ELSEWHERE`].
    fn worse_elsewhere(&self) -> Option<&Path> {
        if self
            .looked
            .get()
            .is_some_and(|at| at.elapsed() < LOOK_ELSEWHERE)
        {
            return None;
        }
        self.looked.set(Some(Instant::now()));
        self.elsewhere
            .iter()
            .find(|other| {
                crate::sys::space(&other.path).is_ok_and(|space| {
                    let now = other.thresholds.band(&space, other.band);
                    now > other.band && now > self.band
                })
            })
            .map(|other| other.path.as_path())
    }

    /// Tells `pacer` of every entry a removal unlinks, so it can rest
    /// between batches.
    #[must_use]
    pub fn paced(mut self, pacer: Rc<RefCell<Pacer>>) -> Self {
        self.pacer = Some(pacer);
        self
    }

    /// For a pass in `band`, which what it asks of the system daemon says.
    #[must_use]
    pub fn during(mut self, band: Band) -> Self {
        self.band = band;
        self
    }

    /// For a pass on a store whose disk the guard last measured short of
    /// nearly full, or nearly full after a delete that freed too little,
    /// `spaced`, which spaces its deletes, and begun while the guard rests
    /// after its last delete, `resting`; `little` says how it meets a rest
    /// only for deletes that took too little.
    #[must_use]
    pub fn spacing_deletes(mut self, spaced: bool, resting: bool, little: ForLittle) -> Self {
        self.deletes.spaced = spaced;
        self.deletes.resting = resting;
        self.deletes.little = spaced && little != ForLittle::No;
        self.deletes.goes_on = spaced && little == ForLittle::GoesOn;
        self
    }

    /// For a pass that can wait: the commands it runs do so at idle
    /// priority, so a collection never slows the work it makes room for.
    #[must_use]
    pub fn gently(mut self) -> Self {
        self.gentle = true;
        self
    }

    /// Deletes a batch of Nix's garbage, unless one this pass was refused
    /// for garbage come alive, which its listing's others would meet too.
    /// A path holding a file a running program has by its hard link alone
    /// is left for a later pass, as Nix can't tell it's held. Short of
    /// nearly full a pass deletes once, and none while the guard rests
    /// after the last; and none while another process writes Nix's
    /// database, which would wait on it and keep that writer waiting.
    /// Nearly full and past, room comes first, unless the last delete freed
    /// too little and the batch of `size` is small too.
    fn collect(
        &mut self,
        nix: PathBuf,
        roots: PathBuf,
        database: &Path,
        (paths, size): (Vec<String>, u64),
        links: &BTreeSet<crate::held::File>,
    ) -> Outcome {
        if self.stale {
            return Outcome::Kept("its listing was found stale this pass".to_owned());
        }
        let spaced = self.deletes.spaced && !(self.deletes.little && size >= DELETE_PAYS);
        if spaced {
            if self.deletes.resting || self.deletes.last.is_some() {
                self.deletes.again = true;
                return Outcome::Kept("Nix's deletes rest, each reading all its links".to_owned());
            }
            if crate::nix_database::database_written(database) {
                self.deletes.again = true;
                self.deletes.writer_kept = true;
                return Outcome::Kept("another process is writing Nix's database".to_owned());
            }
        }
        let free: Vec<String> = paths
            .into_iter()
            .filter(|path| !crate::held::holds_linked(Path::new(path), links))
            .collect();
        if free.is_empty() {
            return Outcome::Kept("running programs hold all of it".to_owned());
        }
        let gentle = self.gentle;
        let tried = free.len();
        let began = Instant::now();
        let database = database.to_owned();
        let writing = move || spaced && crate::nix_database::database_written(&database);
        let deleting = self.waiting(move || garbage::delete(&nix, &roots, &free, gentle, writing));
        if !matches!(
            deleting,
            Ok(Ok(garbage::Deleted { ran: false, .. })) | Err(Stopped)
        ) {
            self.deletes.last = Some(began.elapsed().as_secs_f64());
        }
        let outcome = match deleting {
            Ok(Ok(deleted)) if deleted.put_off => {
                self.refused.extend(deleted.refused);
                self.deletes.again = true;
                self.deletes.writer_kept = true;
                Outcome::Kept("another process is writing Nix's database".to_owned())
            }
            Ok(Ok(deleted)) => {
                let all = deleted.refused.len() == tried;
                self.refused.extend(deleted.refused);
                if all {
                    return Outcome::Kept("the system refuses to let it go".to_owned());
                }
                // Credited at the batch's whole listed size, though Nix may
                // have left some as come alive: a delete reports no more.
                if deleted.ran {
                    let listed = self.deletes.listed.unwrap_or(0).saturating_add(size);
                    self.deletes.listed = Some(listed);
                }
                Outcome::Reclaimed
            }
            Ok(Err(why)) => Outcome::Failed(why),
            Err(Stopped) => stopped(),
        };
        self.stale = matches!(&outcome, Outcome::Failed(why) if garbage::stale(why));
        outcome
    }

    /// The store's paths the system refused to let go this pass, which no
    /// later pass need try.
    pub fn take_refused(&mut self) -> Vec<String> {
        std::mem::take(&mut self.refused)
    }

    /// What this pass's deletes came to.
    pub fn deletes(&self) -> Deletes {
        self.deletes
    }

    /// What went wrong after a reclaim that freed its space anyway.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Runs `work`, which blocks, through the pacer when there is one, so
    /// the guard keeps beating while a command or the system daemon takes
    /// its time, until a stop comes.
    fn waiting<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Stopped> {
        match &self.pacer {
            Some(pacer) => pacer.borrow_mut().waiting(work),
            None => Ok(work()),
        }
    }

    /// Asks the system daemon at `socket` to collect the garbage of the
    /// store at `root`. Its deletes waiting, for its rest or a writer, keep
    /// the garbage and have this pass wait with it, rather than take what
    /// costs more to lose while the store's garbage stays.
    fn ask(&mut self, root: PathBuf, socket: PathBuf) -> Outcome {
        let collect = socket::Request::Collect {
            path: root,
            band: self.band,
        };
        match self.waiting(move || socket::ask(&socket, &collect, COLLECT_TIMEOUT)) {
            Ok(Ok(socket::Reply::Collected(end))) if end == crate::pass::WAITING => {
                self.system_waits = true;
                Outcome::Kept("the system daemon's deletes wait".to_owned())
            }
            Ok(Ok(socket::Reply::Collected(_))) => Outcome::Reclaimed,
            Ok(Ok(other)) => Outcome::Failed(format!("the system daemon answered {other:?}")),
            Ok(Err(error)) => Outcome::Failed(format!("asking the system daemon: {error}")),
            Err(Stopped) => stopped(),
        }
    }

    /// What each unlink of a new item tells the pacer, which gives the
    /// item its own time to wait on strain.
    fn unlinking(&self) -> impl FnMut() + 'static {
        let pacer = self.pacer.clone();
        if let Some(pacer) = &pacer {
            pacer.borrow_mut().begin();
        }
        move || {
            if let Some(pacer) = &pacer {
                pacer.borrow_mut().unlinked();
            }
        }
    }
}

impl Reclaimer for Reclaim<'_> {
    fn stopping(&self) -> bool {
        if commands::stop_waiting() {
            return true;
        }
        let Some(path) = self.worse_elsewhere() else {
            return false;
        };
        say!(
            "disk-guard: {} grew short of room, so this pass gives way to it",
            path.display()
        );
        true
    }

    fn waiting(&self) -> bool {
        (self.deletes.again && (!self.deletes.goes_on || self.deletes.writer_kept))
            || self.system_waits
    }

    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        let Some(action) = self.actions.get(&candidate.path) else {
            return Outcome::Failed("no source offered it".to_owned());
        };
        let root_path = action.root();
        let root = match Dir::open(root_path) {
            Ok(root) => root,
            Err(error) => {
                return Outcome::Failed(format!("opening {}: {error}", root_path.display()));
            }
        };
        let mut unlinked = self.unlinking();
        match action {
            Action::Target { .. } => {
                let checkout = candidate.checkout.clone();
                reclaim::target(
                    &root,
                    root_path,
                    candidate,
                    checkout.as_deref(),
                    self.scan,
                    &mut unlinked,
                )
            }
            Action::Variant { .. } => {
                reclaim::variant(&root, root_path, candidate, SystemTime::now())
            }
            Action::Build { target, .. } => {
                reclaim::build(&root, root_path, target, candidate, self.scan)
            }
            Action::Entry { .. } | Action::LiveEntry { .. }
                if self.opened_since(&candidate.path, action.surveyed_write()) =>
            {
                Outcome::Kept("opened or run since it was surveyed".to_owned())
            }
            Action::Entry { .. } | Action::LiveEntry { .. } => {
                let written = action.surveyed_write();
                reclaim::live_entry(
                    &root,
                    root_path,
                    candidate,
                    written,
                    self.scan,
                    &mut unlinked,
                )
            }
            Action::CacheEntry { .. } => {
                reclaim::cache_entry(&root, root_path, candidate, &mut unlinked)
            }
            Action::Trash { .. } => reclaim::trashed(&root, root_path, candidate, &mut unlinked),
            Action::Run { argv, timeout, .. } => {
                let (argv, timeout, gentle) = (argv.clone(), *timeout, self.gentle);
                self.waiting(move || run(&argv, timeout, gentle))
                    .unwrap_or_else(|Stopped| stopped())
            }
            // Nix judges liveness itself, under its own lock.
            // What it freed is measured, like any command's.
            Action::Ask { socket, .. } => {
                let (root_path, socket) = (root_path.to_owned(), socket.clone());
                self.ask(root_path, socket)
            }
            Action::Expire {
                nix,
                profile,
                numbers,
                ..
            } => {
                let (nix, profile, numbers) = (nix.clone(), profile.clone(), numbers.clone());
                let gentle = self.gentle;
                ended(
                    self.waiting(move || {
                        crate::generations::expire(&nix, &profile, &numbers, gentle)
                    }),
                )
            }
            Action::Collect {
                nix,
                roots,
                database,
                paths,
                links,
                ..
            } => {
                let (nix, roots, paths) = (nix.clone(), roots.clone(), paths.clone());
                let (database, links) = (database.clone(), links.clone());
                self.collect(nix, roots, &database, (paths, candidate.size), &links)
            }
            Action::Trim { .. } => reclaim::trimmed(&root, root_path, candidate),
            Action::Workspace { .. } => {
                // Read before it goes: its .git files name the repositories.
                let linked = workspaces::linked(&candidate.path);
                let outcome = reclaim::entry(&root, root_path, candidate, self.scan, &mut unlinked);
                self.pruned(&outcome, linked);
                outcome
            }
        }
    }
}

impl Reclaim<'_> {
    /// Prunes the repositories a reclaimed workspace's trees were linked to,
    /// so none still lists a tree that's gone; a failure is only noted.
    fn pruned(&mut self, outcome: &Outcome, linked: Vec<PathBuf>) {
        if *outcome != Outcome::Reclaimed {
            return;
        }
        for common in linked {
            if let Err(error) = workspaces::prune(&common) {
                self.notes
                    .push(format!("pruning {}: {error}", common.display()));
            }
        }
    }
}

/// How much of a command's output is kept, of which its last line of
/// errors is told.
const OUTPUT_LIMIT: usize = 64 << 10;

/// Runs a source's command; anything but a clean exit is a failure, told
/// with the last thing it said on its errors, as the guard tells Nix's
/// (`garbage::last_words`), since its own `nix store gc --max` runs here.
fn run(argv: &[String], timeout: Duration, idle: bool) -> Outcome {
    let job = Job {
        argv: argv.iter().map(Into::into).collect(),
        cwd: None,
        env: Vec::new(),
        timeout,
        limit: OUTPUT_LIMIT,
        idle,
    };
    match commands::run(&job) {
        Ok(Ran::Finished(Output {
            status: Some(0), ..
        })) => Outcome::Reclaimed,
        Ok(Ran::Finished(output)) => {
            let said = crate::garbage::last_words(&String::from_utf8_lossy(&output.stderr));
            let how = match output.status {
                Some(code) => format!("it exited {code}"),
                None => "a signal ended it".to_owned(),
            };
            Outcome::Failed(match said {
                Some(said) => format!("{how}: {}", said.trim()),
                None => how,
            })
        }
        Ok(Ran::TimedOut) => Outcome::Failed(format!("it ran past its {timeout:?} and was killed")),
        Ok(Ran::Stopped) => stopped(),
        // A stop waiting before the command could start.
        Err(error) if error.kind() == io::ErrorKind::Interrupted => stopped(),
        Err(error) => Outcome::Failed(format!("starting it: {error}")),
    }
}
