//! `disk-account serve`: the daemon. It holds each disk's account ready
//! on the socket systemd holds for it, in the shell's daemon interface
//! (docs/daemons.md), one record a disk, keyed by where it's mounted:
//! what `disk-guard account --json` answers, made by the guard's own
//! function, less what names a place (`told`), with when it was read.
//! Health tells no path either but the mounts it was started to serve.
//!
//! What it costs is what's asked of it:
//!
//! - Before a get, a list or a watch is answered it reads each disk
//!   whole, as the command does, though no more than once a second, so
//!   a page asking in a loop makes it no reader of the disk.
//! - While a watch is open it looks once a minute: one `statvfs` a disk,
//!   the kernel's list of swap files, the time, size and identity of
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

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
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
    match why.raw_os_error() {
        Some(number) => format!("{kind} (os error {number})"),
        None => kind.to_owned(),
    }
}

/// The key of the record of the disk mounted at `disk`.
fn key(disk: &Path) -> String {
    format!("{KIND}:{}", disk.display())
}

/// The flags its unit, or a hand, may give it.
const FLAGS: [&str; 1] = ["--socket"];

/// What reads a disk's account whole, as the command answers it.
type Whole = dyn Fn(&Env, &Path) -> io::Result<Value> + Send + Sync;

/// What reads how much a disk holds, at a glance.
type Used = dyn Fn(&Path) -> io::Result<u64> + Send + Sync;

/// What reads a disk and the time: the guard's own and the wall's, but
/// for a case, which sets them.
struct Reads {
    whole: Box<Whole>,
    used: Box<Used>,
    /// The time, in seconds since the epoch.
    clock: Box<dyn Fn() -> f64 + Send + Sync>,
}

impl Reads {
    /// As the daemon reads: by the guard's own code, timed by the wall.
    fn own() -> Reads {
        Reads {
            whole: Box::new(cli::account_answer),
            used: Box::new(cli::used_at_a_glance),
            clock: Box::new(wall),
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
/// there; what each disk holds at a glance, none where it won't say;
/// how much swapped memory the swap files hold; and since when the
/// guard's memory says a measure is owed, as the bits of its seconds,
/// none where none is.
#[derive(Clone, Debug, Default, PartialEq)]
struct Glance {
    files: Vec<Option<Mark>>,
    used: Vec<Option<u64>>,
    swapped: u64,
    owed: Option<u64>,
}

impl Glance {
    /// Whether a whole read made at `self` no longer says what `now`
    /// shows: a kept file moved, a measure came to be owed or no
    /// longer is, a disk began or stopped answering, or a disk or swap
    /// holds a tenth of a GiB more or less.
    fn moved_to(&self, now: &Glance) -> bool {
        let moved = |(then, now): (&Option<u64>, &Option<u64>)| match (then, now) {
            (Some(then), Some(now)) => then.abs_diff(*now) >= MOVED,
            (None, None) => false,
            _ => true,
        };
        self.files != now.files
            || self.owed != now.owed
            || self.used.iter().zip(&now.used).any(moved)
            || self.swapped.abs_diff(now.swapped) >= MOVED
    }

    /// Whether a disk that says what it holds here is one of those that
    /// `answered` says the last whole read got no account from.
    fn answers_past(&self, answered: &[bool]) -> bool {
        let unread = |(used, answered): (&Option<u64>, &bool)| used.is_some() && !answered;
        self.used.iter().zip(answered).any(unread)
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
    /// Which disks gave it an account, in the order served.
    answered: Vec<bool>,
}

/// When it last read whole and last looked, as health says them: kept
/// apart from `Last` and held a moment, so health answers while a disk
/// is being read.
#[derive(Clone, Copy, Default)]
struct Stamps {
    read_at: Option<f64>,
    looked_at: Option<f64>,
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
    /// The time now, which only whoever holds the last whole read may
    /// ask: asks that raced for it are so timed in the order they
    /// read, and a read that took seconds isn't followed by one for
    /// each ask that waited on it. Read before the lock was held, an
    /// ask that waited was timed from before the read it waited on,
    /// and read the disk again; no case can hold an ask at the lock,
    /// so the order is held here, by what the time is asked with.
    fn now(&self, _held: &Last) -> f64 {
        (self.reads.clock)()
    }

    /// What a look shows now.
    fn glance(&self) -> Glance {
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
            // A disk that won't say is none here, and the whole read
            // says why.
            used: self
                .disks
                .iter()
                .map(|disk| (self.reads.used)(disk).ok())
                .collect(),
            swapped: cli::swapped_at_a_glance(&self.env),
            owed: cli::owed_at_a_glance(&self.env).map(f64::to_bits),
        }
    }

    /// Reads each disk's account whole and hands on what it read, unless
    /// a whole read ended within the last second, which then stands. A
    /// clock set back since reads again.
    fn read(&self) {
        let mut last = locked(&self.last);
        let now = self.now(&last);
        let burst = |ended: f64| (0.0..BURST).contains(&(now - ended));
        if !last.ended.is_some_and(burst) {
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
        let now = self.now(&last);
        locked(&self.stamps).looked_at = Some(now);
        let seen = self.glance();
        let moved = match &last.glance {
            Some(read) => read.moved_to(&seen) || seen.answers_past(&last.answered),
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
        let mut records = Vec::new();
        let mut sources = Map::new();
        let mut answered = Vec::new();
        for disk in &self.disks {
            let name = disk.display().to_string();
            let key = key(disk);
            let before = last.records.iter().find(|record| record["key"] == *key);
            let read = self.record(disk, &key, now, before);
            answered.push(read.is_ok());
            match read {
                Ok(record) => {
                    records.push(record);
                    sources.insert(name, json!("answering"));
                }
                Err(why) => {
                    // The guard's words may name a file or a folder, so
                    // they go to the daemon's own log, which its account
                    // alone reads, and health says what kind they are.
                    let quoted = disk_guard::quoted(disk);
                    disk_guard::tell(
                        &mut io::stderr(),
                        format_args!("disk-account: {quoted}: {why}"),
                    );
                    let reason = unread(&why);
                    sources.insert(name, json!({"state": "not answering", "reason": reason}));
                }
            }
        }
        *last = Last {
            glance: Some(seen),
            ended: Some(self.now(last)),
            records: records.clone(),
            answered,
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
    ) -> io::Result<Value> {
        let answer = (self.reads.whole)(&self.env, disk)?;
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
        let keys = self.shared.keys_watched();
        let of_it = |disk: &PathBuf| {
            self.shared.watches(KIND, &disk.display().to_string()) || keys.contains(&key(disk))
        };
        self.disks.iter().any(of_it)
    }

    /// What health says beside daemon-serve's own: when the records were
    /// last read whole, when it last looked, whether a watch is open and
    /// the disks it serves.
    fn health(&self) -> Value {
        let stamps = *locked(&self.stamps);
        json!({
            "read_at": stamps.read_at,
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
    shared.fresh(Box::new(move |_| fresh.read()));
    let healthy = Arc::clone(&holder);
    shared.health_too(Box::new(move || healthy.health()));
    (shared, holder, wakes)
}

/// Takes `socket` for what `shared` serves, and says on `log` that it's
/// ready once asks are accepted on it, `took` saying how long the start
/// has run by then. Health times a restart to that line, and to the
/// unit's start alone where a daemon says none. The line says the
/// daemon accepts and no more: the first get, list or watch after it
/// still waits on a whole read of each disk, which no line times.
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
    // A kernel that lists no mounts names none but the root, which is
    // one wherever it is: another named is then refused as no mount.
    let mounts = std::fs::read_to_string(env.processes.join("self/mountinfo")).unwrap_or_default();
    let (socket, disks) = asked(args, &mounts)?;
    let (shared, holder, wakes) = serving(env, disks, Reads::own());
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

/// The mount `word` names, as `mounts`, the kernel's list of them
/// (`/proc/self/mountinfo`), spells where it is: the root, or a line's
/// fifth field. A folder within a mount names none, as one in a home
/// doesn't, nor does a Btrfs subvolume that isn't mounted of itself, a
/// link to a mount, or a path that isn't whole. What's served, and so
/// the record's key, is the kernel's spelling rather than the word.
fn mounted(mounts: &str, word: &str) -> Option<PathBuf> {
    let (asked, root) = (Path::new(word), Path::new("/"));
    if asked == root {
        return Some(root.to_owned());
    }
    mounts
        .lines()
        .filter_map(|line| line.split(' ').nth(4))
        .map(|point| PathBuf::from(disk_guard::accounting::unescaped(point)))
        .find(|point| point == asked)
}

/// Where it serves and which disks: the socket named, and each mount
/// named after it, or `/` alone. `mounts` is the kernel's list of them.
fn asked(args: &[String], mounts: &str) -> Result<(PathBuf, Vec<PathBuf>), Failure> {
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
    let mut disks = Vec::new();
    for word in named {
        if word.starts_with('-') {
            return Err(flags::unknown("option", word, &FLAGS));
        }
        let Some(disk) = mounted(mounts, word) else {
            return Err(wrongly(format!(
                "{word} is no mount: disk-account serves a disk by where it's mounted"
            )));
        };
        // A key's place ends at its second `:` to whoever reads keys
        // (daemon-serve's `place_of`), so a watch of such a mount's
        // place was looked for and never told.
        if disk.to_string_lossy().contains(':') {
            return Err(wrongly(format!(
                "{word} holds a `:`, where a record's key ends its place: disk-account \
                 serves no disk mounted there"
            )));
        }
        if !disks.contains(&disk) {
            disks.push(disk);
        }
    }
    if disks.is_empty() {
        disks.push(PathBuf::from("/"));
    }
    Ok((socket, disks))
}

mod told;

#[cfg(test)]
mod tests;
