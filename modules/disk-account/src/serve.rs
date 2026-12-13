//! `disk-account serve`: the daemon. It holds each disk's account ready
//! on the socket systemd holds for it, in the shell's daemon interface
//! (docs/daemons.md), one record a disk, keyed by where it's mounted:
//! what `disk-guard account --json` answers, made by the guard's own
//! function, less what names a place (`told`), with when it was read.
//! Health tells no path either but the mounts it was started to serve.
//!
//! What it costs is what's asked of it:
//!
//! - Before a get, a list or a watch that names a disk it serves is
//!   answered it reads each disk whole, as the command does, though no
//!   more than once a second, so a page asking in a loop makes it no
//!   reader of the disk. An ask that names none of them reads nothing.
//!   What the guards kept that says the same whichever disk is asked
//!   about, the quests' READMEs among it, is read once a read of every
//!   disk, by the first disk that is a mount and reads.
//! - While a watch is open it looks once a minute: one `statvfs` a disk,
//!   the kernel's list of mounts and which mount each path reaches
//!   where it serves a disk that isn't the root (`mounts`), its list
//!   of swap files, the time, size and identity of
//!   each file the answer reads, and since when the guard's memory
//!   says a measure is owed. It reads whole again only where one of
//!   those files or that figure moved, what a disk or swap holds moved
//!   a tenth of a GiB from the last whole read, or a disk that answers
//!   the look didn't answer that read.
//! - With nobody watching it sleeps on its channel, and reads nothing.
//!
//! A file a guard keeps is so seen at the next look rather than as it's
//! written: they move a few times a day. The guard's memory doesn't:
//! it is saved every five minutes whatever changed, and at every step
//! that passed, so watched as a file it brought a whole read of every
//! disk each time. The one figure the answer takes from it is read at
//! each look in its place. A look reads no Btrfs chunk
//! either, so a record's chunk lines are as they were at the last whole
//! read, which health dates: chunks cut or given back while under a
//! tenth of a GiB moved show at the next one.

use std::cell::OnceCell;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared, Wanted};
use disk_guard::cli::{self, Env};
use serde_json::{Map, Value, json};
use terminal_kit::{Exit, Failure, flags};

/// The one kind it holds, a record a disk.
const KIND: &str = "disk-account";

/// The daemon as its clients know it.
const DOMAIN: Domain = Domain {
    name: "disk-account",
    kinds: &[KIND],
    sole: &[],
    named_only: &[],
};

/// How often it looks while a watch is open.
const PACE: Duration = Duration::from_secs(60);

/// How far what a disk or swap holds must move from the last whole read
/// before it's read whole again: a tenth of a GiB.
const MOVED: u64 = (1 << 30) / 10;

/// How many seconds after a whole read ended another is answered from
/// it, so asks in a burst read the disk once.
const BURST: f64 = 1.0;

/// Why a disk gave a whole read nothing, as health says it: the kind of
/// failure and the kernel's number for it, never the guard's words,
/// which may name a kept file or a folder and reach whoever asks health.
fn unread(why: &io::Error) -> String {
    let kind = match why.kind() {
        io::ErrorKind::NotFound => "isn't there",
        io::ErrorKind::PermissionDenied => "may not be read",
        io::ErrorKind::InvalidData => "says no account",
        _ => "couldn't be read",
    };
    numbered(kind, why)
}

/// `kind` with the kernel's number for `why`, where it has one.
fn numbered(kind: &str, why: &io::Error) -> String {
    match why.raw_os_error() {
        Some(number) => format!("{kind} (os error {number})"),
        None => kind.to_owned(),
    }
}

/// Why a disk gave a whole read nothing: as health says it, and as the
/// daemon's own log does, which may name a file or a folder.
struct Silent {
    said: String,
    logged: String,
}

/// The key of the record of the disk mounted at `disk`.
fn key(disk: &Path) -> String {
    format!("{KIND}:{}", disk.display())
}

/// The flags its unit, or a hand, may give it.
const FLAGS: [&str; 1] = ["--socket"];

/// What reads a disk's account whole, as the command answers it,
/// asking for what the guards kept once the disk has read.
type Whole =
    dyn for<'asks, 'kept> Fn(&Env, &Path, Asked<'asks, 'kept>) -> io::Result<Value> + Send + Sync;

/// What a disk's read asks for what the guards kept by.
type Asked<'asks, 'kept> = &'asks (dyn Fn() -> &'kept cli::AccountBeside + 'asks);

/// What reads what the guards kept, which every disk's account says.
type Beside = dyn Fn(&Env) -> cli::AccountBeside + Send + Sync;

/// What reads how much a disk holds, at a glance.
type Used = dyn Fn(&Path) -> io::Result<u64> + Send + Sync;

/// What reads a disk and the time, and what its log is said on: the
/// guard's own, the kernel's, the wall's and its unit's, but for a
/// case, which sets them.
struct Reads {
    whole: Box<Whole>,
    beside: Box<Beside>,
    used: Box<Used>,
    mounts: Box<mounts::Mounts>,
    reaches: Box<mounts::Reaches>,
    /// The time, in seconds since the epoch.
    clock: Box<dyn Fn() -> f64 + Send + Sync>,
    /// How long it has run, by a clock that only runs on and stops
    /// while the machine sleeps: what a read under way is timed by.
    awake: Box<dyn Fn() -> Duration + Send + Sync>,
    /// A line of its log.
    says: Box<dyn Fn(&str) + Send + Sync>,
}

impl Reads {
    /// As the daemon reads: by the guard's own code and the kernel's
    /// list of mounts under `env`'s processes, timed by the wall and
    /// logged where its unit's journal reads.
    fn own(env: &Env) -> Reads {
        let mounts = env.processes.join("self/mountinfo");
        let began = Instant::now();
        Reads {
            whole: Box::new(cli::account_answer_beside),
            beside: Box::new(cli::AccountBeside::of),
            used: Box::new(cli::used_at_a_glance),
            mounts: Box::new(move || std::fs::read(&mounts)),
            reaches: Box::new(disk_guard::linux::mount_reached),
            clock: Box::new(wall),
            awake: Box::new(move || began.elapsed()),
            says: Box::new(|line| disk_guard::tell(&mut io::stderr(), format_args!("{line}"))),
        }
    }
}

/// What a look marks of a kept file: when it was written, its size, and
/// which file it is. The machine's config is a link into a store, where
/// every file is dated the same, so one of the same size put in its
/// place shows by being another file alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    modified: SystemTime,
    size: u64,
    device: u64,
    inode: u64,
}

/// What one look takes: each kept file's mark, none where it isn't
/// there; what each disk holds at a glance, or what kind of nothing
/// it gives, as health would say it; how much swapped memory the swap
/// files hold; and since when the guard's memory says a measure is
/// owed, as the bits of its seconds, none where none is.
#[derive(Clone, Debug, Default, PartialEq)]
struct Glance {
    files: Vec<Option<Mark>>,
    used: Vec<Result<u64, String>>,
    swapped: u64,
    owed: Option<u64>,
}

impl Glance {
    /// Whether a whole read made at `self` no longer says what `now`
    /// shows: a kept file moved, a measure came to be owed or no
    /// longer is, a disk began or stopped answering or gives nothing
    /// for another reason, or a disk or swap holds a tenth of a GiB
    /// more or less.
    fn moved_to(&self, now: &Glance) -> bool {
        type Held = Result<u64, String>;
        let moved = |(then, now): (&Held, &Held)| match (then, now) {
            (Ok(then), Ok(now)) => then.abs_diff(*now) >= MOVED,
            // The whole read says why a disk gives nothing, on health
            // and in the log, so another why is read whole to be said.
            (Err(then), Err(now)) => then != now,
            _ => true,
        };
        self.files != now.files
            || self.owed != now.owed
            || self.used.iter().zip(&now.used).any(moved)
            || self.swapped.abs_diff(now.swapped) >= MOVED
    }

    /// Whether a disk that says what it holds here is one of those that
    /// `silent` says the last whole read got no account from.
    fn answers_past(&self, silent: &[Option<String>]) -> bool {
        let unread = |(used, silent): (&Result<u64, String>, &Option<String>)| {
            used.is_ok() && silent.is_some()
        };
        self.used.iter().zip(silent).any(unread)
    }
}

/// What the last whole read left. It's held locked throughout a whole
/// read, so two asks never read at once.
#[derive(Default)]
struct Last {
    /// What a look showed as it began.
    glance: Option<Glance>,
    /// When it ended, by the clock: an ask within a second of that is
    /// answered from it.
    ended: Option<f64>,
    /// The records it handed on.
    records: Vec<Value>,
    /// Why each disk gave it no account, as the log said it, in the
    /// order served: none where one did.
    silent: Vec<Option<String>>,
}

/// When it last read whole and last looked, as health says them: kept
/// apart from `Last` and held a moment, so health answers while a disk
/// is being read.
#[derive(Clone, Copy, Default)]
struct Stamps {
    read_at: Option<f64>,
    looked_at: Option<f64>,
    /// When the read of its disks under way began, a glance at them
    /// or a whole read, none while none is: an ask that waits on a
    /// read stuck on a disk that went shows here as a read minutes
    /// old, where a daemon nobody asks says none.
    reading_since: Option<f64>,
    /// The same by the clock that only runs on, for how long it has
    /// been under way: the wall may say no time, or be set meanwhile.
    /// It stops while the machine sleeps, so a read a night's sleep
    /// fell into is timed by the seconds it had to run in.
    reading_from: Option<Duration>,
}

/// Says on health that the disks are being read, from when it's made
/// until it's dropped, however the read ends: one that unwinds mustn't
/// go on being said as under way.
struct Reading<'a>(&'a Mutex<Stamps>);

impl Drop for Reading<'_> {
    fn drop(&mut self) {
        let mut stamps = locked(self.0);
        (stamps.reading_since, stamps.reading_from) = (None, None);
    }
}

fn locked<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The accounts held ready: which disks, read through which places, and
/// what serves them.
struct Holder {
    env: Env,
    disks: Vec<PathBuf>,
    shared: Arc<Shared>,
    reads: Reads,
    last: Mutex<Last>,
    stamps: Mutex<Stamps>,
}

impl Holder {
    /// What a look shows now.
    fn glance(&self) -> Glance {
        let mounts = self.mounts_now(&self.disks);
        let marked = |file: PathBuf| {
            // A file that isn't there, as a guard that never ran keeps
            // none, is marked as none: this is a look, and the whole
            // read says what each file's absence means.
            let said = std::fs::metadata(file).ok()?;
            Some(Mark {
                modified: said.modified().ok()?,
                size: said.len(),
                device: said.dev(),
                inode: said.ino(),
            })
        };
        Glance {
            files: cli::account_kept_files(&self.env)
                .into_iter()
                .map(marked)
                .collect(),
            // A disk that won't say gives nothing here, and the whole
            // read says why. One that is no mount now would say the
            // disk beneath it, so it's asked nothing and gives nothing
            // too, as does one hidden under another mount and one
            // whose mount can't be checked: mounted again, it answers
            // past the read that gave it no account. Which kind of
            // nothing is kept, so one that turns into another is seen.
            used: self
                .disks
                .iter()
                .map(|disk| {
                    let held = mounts::held(&mounts, &*self.reads.reaches, disk);
                    held.map_err(|silent| silent.said)?;
                    (self.reads.used)(disk).map_err(|why| unread(&why))
                })
                .collect(),
            swapped: cli::swapped_at_a_glance(&self.env),
            owed: cli::owed_at_a_glance(&self.env).map(f64::to_bits),
        }
    }

    /// The kernel's list of mounts as it is now, for holding `disks`
    /// to: a glance reads it once for every disk, and a whole read
    /// once for each, since by the time a disk is held the ones
    /// before it were read whole, which takes as long as they do. The
    /// root is a mount wherever it is, so a daemon that serves it
    /// alone, as the unit's does, reads no list.
    fn mounts_now(&self, disks: &[PathBuf]) -> io::Result<Vec<u8>> {
        if disks.iter().all(|disk| disk == Path::new("/")) {
            return Ok(Vec::new());
        }
        (self.reads.mounts)()
    }

    /// Says on health that the disks are read from `now` on, until what
    /// it answers is dropped.
    fn reading(&self, now: f64) -> Reading<'_> {
        let mut stamps = locked(&self.stamps);
        (stamps.reading_since, stamps.reading_from) = (Some(now), Some((self.reads.awake)()));
        Reading(&self.stamps)
    }

    /// Whether `wanted` names a disk it serves: by its key or, where it
    /// names no key, by the kind, in every place or in the place the
    /// disk is mounted at. A key wins over a kind and a place, as it
    /// does where the ask is answered. An ask that names none has no
    /// record to be answered with, whatever is read.
    fn wants(&self, wanted: &Wanted<'_>) -> bool {
        let of_kind = wanted.kinds.iter().any(|kind| kind == KIND);
        let named = |disk: &PathBuf| match (wanted.keys, wanted.places) {
            (Some(keys), _) => keys.contains(&key(disk)),
            (None, Some(places)) => of_kind && places.contains(&disk.display().to_string()),
            (None, None) => of_kind,
        };
        self.disks.iter().any(named)
    }

    /// Reads each disk's account whole and hands on what it read, unless
    /// a whole read ended within the last second, which then stands. A
    /// clock set back since reads again.
    fn read(&self) {
        let mut last = locked(&self.last);
        // The clock is read once the lock is held, so asks that raced
        // for it are timed in the order they read, and a read that took
        // seconds isn't followed by one for each ask that waited on it.
        let now = (self.reads.clock)();
        let burst = |ended: f64| (0.0..BURST).contains(&(now - ended));
        if !last.ended.is_some_and(burst) {
            // Said before the glance: its `statvfs` is the first thing
            // to wait on a disk that went.
            let _reading = self.reading(now);
            let seen = self.glance();
            self.read_whole(&mut last, now, seen);
        }
    }

    /// Looks once, and reads whole where what it saw moved from the last
    /// whole read, where a disk that says what it holds gave that read
    /// no account, or where nothing was read yet. Answers whether it
    /// read.
    fn look(&self) -> bool {
        let mut last = locked(&self.last);
        let now = (self.reads.clock)();
        locked(&self.stamps).looked_at = Some(now);
        let _reading = self.reading(now);
        let seen = self.glance();
        let moved = match &last.glance {
            Some(read) => read.moved_to(&seen) || seen.answers_past(&last.silent),
            None => true,
        };
        if moved {
            self.read_whole(&mut last, now, seen);
        }
        moved
    }

    /// The whole read, begun at `now`, with `last` locked throughout.
    /// `seen` is a glance taken before it: a file that moves while the
    /// disks are read then shows as moved at the next look.
    fn read_whole(&self, last: &mut Last, now: f64, seen: Glance) {
        let reaches = &*self.reads.reaches;
        let mut records = Vec::new();
        let mut sources = Map::new();
        let mut silent = Vec::new();
        last.silent.resize(self.disks.len(), None);
        // Read as the first disk that reads asks for it and kept for
        // the rest: it reads the README of each quest the account's
        // config names a folder of, and says the same of every disk.
        let beside = OnceCell::new();
        let kept = || beside.get_or_init(|| (self.reads.beside)(&self.env));
        for (index, disk) in self.disks.iter().enumerate() {
            let name = disk.display().to_string();
            let key = key(disk);
            let before = last.records.iter().find(|record| record["key"] == *key);
            let mounts = self.mounts_now(std::slice::from_ref(disk));
            // Held to its mount before it's read and after: one that
            // went between the two was read as the disk beneath.
            let read = mounts::held(&mounts, reaches, disk).and_then(|mount| {
                let record = self.record(disk, &key, now, before, &kept);
                let record = record.map_err(|why| Silent {
                    said: unread(&why),
                    logged: why.to_string(),
                })?;
                mounts::kept(reaches, disk, mount).map(|()| record)
            });
            // The log says why a disk gives nothing when that moves,
            // and not at each read: a drive left unplugged for days is
            // an ordinary thing, read whole about as often as a page
            // asks. It says when the disk answers again, too.
            let was = last.silent.get(index).and_then(Option::as_ref);
            let says = |what: &str| {
                let quoted = disk_guard::quoted(disk);
                (self.reads.says)(&format!("disk-account: {quoted}: {what}"));
            };
            match read {
                Ok(record) => {
                    if was.is_some() {
                        says("answers again");
                        // Kept as it's said, as a reason is below.
                        last.silent[index] = None;
                    }
                    records.push(record);
                    sources.insert(name, json!("answering"));
                    silent.push(None);
                }
                // The guard's words may name a file or a folder, so
                // they go to the daemon's own log, which its account
                // alone reads, and health says what kind they are.
                Err(Silent { said, logged }) => {
                    if was != Some(&logged) {
                        says(&logged);
                        // Kept as it's said: a read of a later disk
                        // that unwinds leaves this one's line said,
                        // and it isn't said again at each read after.
                        last.silent[index] = Some(logged.clone());
                    }
                    sources.insert(name, json!({"state": "not answering", "reason": said}));
                    silent.push(Some(logged));
                }
            }
        }
        *last = Last {
            glance: Some(seen),
            ended: Some((self.reads.clock)()),
            records: records.clone(),
            silent,
        };
        locked(&self.stamps).read_at = Some(now);
        self.shared.change(records, Value::Object(sources));
    }

    /// One disk's record: what a record tells of the account as the
    /// guard's command answers it, which is no path and no folder's
    /// name, with its key, its kind and when it was read. A disk that
    /// says to the byte what `before`, its record until now, says keeps
    /// that record's time, so a whole read that found nothing moved
    /// tells no watch the record again; health says when the last one
    /// was.
    fn record(
        &self,
        disk: &Path,
        key: &str,
        now: f64,
        before: Option<&Value>,
        beside: Asked<'_, '_>,
    ) -> io::Result<Value> {
        let answer = (self.reads.whole)(&self.env, disk, beside)?;
        let mut answer = told::told(&answer, &told::ACCOUNT);
        let Value::Object(fields) = &mut answer else {
            let unshaped = "its account is no object";
            return Err(io::Error::new(io::ErrorKind::InvalidData, unshaped));
        };
        fields.insert("key".to_owned(), json!(key));
        fields.insert("kind".to_owned(), json!(KIND));
        let stood = before.and_then(Value::as_object).and_then(|before| {
            let same = before.len() == fields.len() + 1
                && fields
                    .iter()
                    .all(|(name, said)| before.get(name) == Some(said));
            before.get("read_at").filter(|_| same).cloned()
        });
        fields.insert("read_at".to_owned(), stood.unwrap_or_else(|| json!(now)));
        Ok(answer)
    }

    /// Whether a watch of a disk it serves is open: of the kind, in
    /// every place or in the disk's, which is where it's mounted, or
    /// of the disk's key. A key of a disk it doesn't serve is none: it
    /// has no record to tell, and looked each minute for it all the
    /// same.
    fn watched(&self) -> bool {
        let by_kind = |disk: &PathBuf| self.shared.watches(KIND, &disk.display().to_string());
        if self.disks.iter().any(by_kind) {
            return true;
        }
        // Asked only where no watch of the kind is open: it copies
        // every key every watch names, at each health ask and each wake.
        let keys = self.shared.keys_watched();
        self.disks.iter().any(|disk| keys.contains(&key(disk)))
    }

    /// What health says beside daemon-serve's own: when the records were
    /// last read whole, since when a read of its disks is under way
    /// and for how many seconds, when it last looked, whether a watch
    /// is open and the disks it serves.
    fn health(&self) -> Value {
        let stamps = *locked(&self.stamps);
        let run = |from: Duration| (self.reads.awake)().saturating_sub(from).as_secs_f64();
        let reading_for = stamps.reading_from.map(run);
        json!({
            "read_at": stamps.read_at,
            "reading_since": stamps.reading_since,
            "reading_for": reading_for,
            "looked_at": stamps.looked_at,
            "watched": self.watched(),
            "disks": self.disks,
        })
    }
}

/// The wall's time now, in seconds since the epoch, as the account's
/// own times are.
fn wall() -> f64 {
    // A wall set before the epoch names no time: it's said as none, and
    // no read is within a second of it, so each ask then reads whole.
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(f64::NAN, |since| since.as_secs_f64())
}

/// What serves `disks` as `env` and `reads` read them, wired as the
/// daemon runs it: a whole read before each answer, its own fields on
/// health, and a channel that hears each watch begin or end.
fn serving(
    env: Env,
    disks: Vec<PathBuf>,
    reads: Reads,
) -> (Arc<Shared>, Arc<Holder>, Receiver<()>) {
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let holder = Arc::new(Holder {
        env,
        disks,
        shared: Arc::clone(&shared),
        reads,
        last: Mutex::new(Last::default()),
        stamps: Mutex::new(Stamps::default()),
    });
    let (woken, wakes) = mpsc::channel();
    // Told with the records locked, so it only passes the word on.
    shared.on_watches(Box::new(move || {
        // With the loop gone nothing is left to wake.
        let _ = woken.send(());
    }));
    let fresh = Arc::clone(&holder);
    shared.fresh(Box::new(move |wanted| {
        if fresh.wants(wanted) {
            fresh.read();
        }
    }));
    let healthy = Arc::clone(&holder);
    shared.health_too(Box::new(move || healthy.health()));
    (shared, holder, wakes)
}

/// Takes `socket` for what `shared` serves, and says on `log` that it's
/// ready once asks are accepted on it, `took` saying how long the start
/// has run by then. Health times a restart to that line, and to the
/// unit's start alone where a daemon says none. The line says the
/// daemon accepts and no more: the first get, list or watch of a disk
/// it serves still waits on a whole read of each, which no line times.
fn listening(
    shared: Arc<Shared>,
    socket: &Path,
    took: impl FnOnce() -> Duration,
    log: &mut dyn io::Write,
) -> Result<(), Failure> {
    let listener = serve::listen(socket).map_err(|why| {
        let socket = socket.display();
        Failure::new(Exit::Failed, format!("it couldn't listen on {socket}"))
            .because(why.to_string())
    })?;
    serve::accept(shared, listener);
    let took = took().as_millis();
    disk_guard::tell(log, format_args!("disk-account: ready in {took} ms"));
    Ok(())
}

/// Holds each disk's account ready for as long as it runs.
pub fn run(args: &[String]) -> Result<(), Failure> {
    let started = Instant::now();
    let env = Env::from_environment();
    let reads = Reads::own(&env);
    let (socket, disks) = named(args, &*reads.mounts)?;
    let (shared, holder, wakes) = serving(env, disks, reads);
    listening(shared, &socket, || started.elapsed(), &mut io::stderr())?;
    looking(&holder, &wakes, PACE);
    Ok(())
}

/// Looks once a `pace` for as long as a watch is open, and sleeps on
/// `wakes` while none is, until nothing is left to wake it.
fn looking(holder: &Holder, wakes: &Receiver<()>, pace: Duration) {
    let mut due = Instant::now() + pace;
    loop {
        if !holder.watched() {
            if wakes.recv().is_err() {
                return;
            }
            // The watch that woke it was answered from a whole read, so
            // the first look comes a pace on.
            due = Instant::now() + pace;
            continue;
        }
        match wakes.recv_timeout(due.saturating_duration_since(Instant::now())) {
            Err(RecvTimeoutError::Timeout) => {
                holder.look();
                due = Instant::now() + pace;
            }
            // A watch began or ended: whether one is still open is asked
            // again, and the look stays due when it was.
            Ok(()) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Where `args` have it serve and the disks they name, each a mount
/// as `mounts` lists them.
fn named(args: &[String], mounts: &mounts::Mounts) -> Result<(PathBuf, Vec<PathBuf>), Failure> {
    let (socket, words) = asked(args)?;
    Ok((socket, mounts::served(words, mounts)?))
}

/// Where it serves and the words after that, each to name a mount it
/// serves: the socket named first, and no option among the words.
fn asked(args: &[String]) -> Result<(PathBuf, &[String]), Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("disk-account --help");
    let (socket, named) = match args {
        [flag, path, rest @ ..] if flag == "--socket" => (PathBuf::from(path), rest),
        [flag] if flag == "--socket" => return Err(wrongly("--socket needs a value".to_owned())),
        // No socket is taken as meant: started by hand beside its unit,
        // the runtime folder's would be put in the place of the one
        // systemd holds, and every page would ask a daemon that goes
        // with the terminal.
        _ => {
            let needs = "disk-account serve needs --socket SOCKET first: its unit names the \
                         one systemd holds, and a hand one of its own";
            return Err(wrongly(needs.to_owned()));
        }
    };
    match named.iter().find(|word| word.starts_with('-')) {
        Some(word) => Err(flags::unknown("option", word, &FLAGS)),
        None => Ok((socket, named)),
    }
}

mod mounts;
mod told;

#[cfg(test)]
mod tests;
