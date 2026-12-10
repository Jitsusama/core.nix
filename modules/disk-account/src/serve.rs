//! `disk-account serve`: the daemon. It holds each disk's account ready
//! on the socket systemd holds for it, in the shell's daemon interface
//! (docs/daemons.md), one record a disk, keyed by the mount it was asked
//! of: every field `disk-guard account --json` answers, made by the
//! guard's own function, with when it was read.
//!
//! What it costs is what's asked of it:
//!
//! - Before a get, a list or a watch is answered it reads each disk
//!   whole, as the command does, though no more than once a second, so
//!   a page asking in a loop makes it no reader of the disk.
//! - While a watch is open it looks once a minute: one `statvfs` a disk
//!   and the time and size of each file the answer reads. It reads whole
//!   again only where one of those files moved, or what a disk holds
//!   moved a tenth of a GiB from the last whole read. A look reads no
//!   Btrfs chunk.
//! - With nobody watching it sleeps on its channel, and reads nothing.
//!
//! A file a guard keeps is so seen at the next look rather than as it's
//! written: they move a few times a day.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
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

/// How far what a disk holds must move from the last whole read before
/// it's read whole again: a tenth of a GiB.
const MOVED: u64 = (1 << 30) / 10;

/// How many seconds after a whole read another is answered from it, so
/// asks in a burst read the disk once.
const BURST: f64 = 1.0;

/// What says the time of a read, in seconds since the epoch: the wall,
/// but for a case, which sets it.
type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;

/// The flags its unit, or a hand, may give it.
const FLAGS: [&str; 1] = ["--socket"];

/// What one look takes: each kept file's time and size, none where it
/// isn't there, and what each disk holds at a glance, none where it
/// won't say.
#[derive(Clone, Debug, Default, PartialEq)]
struct Glance {
    files: Vec<Option<(SystemTime, u64)>>,
    used: Vec<Option<u64>>,
}

impl Glance {
    /// Whether a whole read made at `self` no longer says what `now`
    /// shows: a kept file moved, a disk began or stopped answering, or
    /// one holds a tenth of a GiB more or less.
    fn moved_to(&self, now: &Glance) -> bool {
        let moved = |(then, now): (&Option<u64>, &Option<u64>)| match (then, now) {
            (Some(then), Some(now)) => then.abs_diff(*now) >= MOVED,
            (None, None) => false,
            _ => true,
        };
        self.files != now.files || self.used.iter().zip(&now.used).any(moved)
    }
}

/// What the daemon remembers between reads.
#[derive(Default)]
struct Held {
    /// What a look showed as the last whole read began.
    glance: Option<Glance>,
    /// When the records were last read whole, by the wall.
    read_at: Option<f64>,
    /// When it last looked.
    looked_at: Option<f64>,
}

/// The accounts held ready: which disks, read through which places, and
/// what serves them.
struct Holder {
    env: Env,
    disks: Vec<PathBuf>,
    shared: Arc<Shared>,
    held: Mutex<Held>,
}

impl Holder {
    /// What a look shows now.
    fn glance(&self) -> Glance {
        let marked = |file: PathBuf| {
            // A file that isn't there, as a guard that never ran keeps
            // none, is marked as none: this is a look, and the whole
            // read says what each file's absence means.
            let said = std::fs::metadata(file).ok()?;
            Some((said.modified().ok()?, said.len()))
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
                .map(|disk| cli::used_at_a_glance(disk).ok())
                .collect(),
        }
    }

    /// Reads each disk's account whole at `now` and hands on what it
    /// read, unless one was read within the last second, which then
    /// stands. A clock set back since reads again.
    fn read(&self, now: f64) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let burst = |read: f64| (0.0..BURST).contains(&(now - read));
        if !held.read_at.is_some_and(burst) {
            self.read_whole(&mut held, now);
        }
    }

    /// Looks once at `now`, and reads whole where what it saw moved from
    /// the last whole read, or nothing was read yet. Answers whether it
    /// read.
    fn look(&self, now: f64) -> bool {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.looked_at = Some(now);
        let moved = match &held.glance {
            Some(read) => read.moved_to(&self.glance()),
            None => true,
        };
        if moved {
            self.read_whole(&mut held, now);
        }
        moved
    }

    /// The whole read, with `held` locked throughout, so two asks never
    /// read at once. The glance is taken first: a file that moves while
    /// the disks are read then shows as moved at the next look.
    fn read_whole(&self, held: &mut Held, now: f64) {
        held.glance = Some(self.glance());
        let mut records = Vec::new();
        let mut sources = Map::new();
        for disk in &self.disks {
            let name = disk.display().to_string();
            match record(&self.env, disk, now) {
                Ok(record) => {
                    records.push(record);
                    sources.insert(name, json!("answering"));
                }
                Err(why) => {
                    sources.insert(name, json!({"state": "not answering", "reason": why}));
                }
            }
        }
        held.read_at = Some(now);
        self.shared.change(records, Value::Object(sources));
    }

    /// Whether any watch is open, by the kind or by a disk's key.
    fn watched(&self) -> bool {
        self.shared.watches(KIND, "") || !self.shared.keys_watched().is_empty()
    }

    /// What health says beside daemon-serve's own: when the records were
    /// last read whole, when it last looked, whether a watch is open and
    /// the disks it serves.
    fn health(&self) -> Value {
        let watched = self.watched();
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        json!({
            "read_at": held.read_at,
            "looked_at": held.looked_at,
            "watched": watched,
            "disks": self.disks,
        })
    }
}

/// One disk's record: the account as the guard's command answers it,
/// with its key, its kind and when it was read.
fn record(env: &Env, disk: &Path, now: f64) -> Result<Value, String> {
    let mut answer =
        cli::account_answer(env, disk).map_err(|why| format!("{}: {why}", disk.display()))?;
    let Value::Object(fields) = &mut answer else {
        return Err(format!("{}: its account is no object", disk.display()));
    };
    fields.insert(
        "key".to_owned(),
        json!(format!("{KIND}:{}", disk.display())),
    );
    fields.insert("kind".to_owned(), json!(KIND));
    fields.insert("read_at".to_owned(), json!(now));
    Ok(answer)
}

/// The wall's time now, in seconds since the epoch, as the account's
/// own times are.
fn wall() -> f64 {
    // A wall set before the epoch names no time; nothing is read by it
    // but the burst, which then reads each ask whole.
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64())
}

/// What serves `disks` as `env` reads them, wired as the daemon runs it:
/// a whole read before each answer, its own fields on health, and a
/// channel that hears each watch begin or end. `clock` says the time of
/// a read an ask brings on.
fn serving(
    env: Env,
    disks: Vec<PathBuf>,
    clock: Clock,
) -> (Arc<Shared>, Arc<Holder>, Receiver<()>) {
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let holder = Arc::new(Holder {
        env,
        disks,
        shared: Arc::clone(&shared),
        held: Mutex::new(Held::default()),
    });
    let (woken, wakes) = mpsc::channel();
    // Told with the records locked, so it only passes the word on.
    shared.on_watches(Box::new(move || {
        // With the loop gone nothing is left to wake.
        let _ = woken.send(());
    }));
    let fresh = Arc::clone(&holder);
    shared.fresh(Box::new(move |_| fresh.read(clock())));
    let healthy = Arc::clone(&holder);
    shared.health_too(Box::new(move || healthy.health()));
    (shared, holder, wakes)
}

/// Holds each disk's account ready for as long as it runs.
pub fn run(args: &[String]) -> Result<(), Failure> {
    let (socket, disks) = asked(args)?;
    let clock: Clock = Arc::new(wall);
    let (shared, holder, wakes) = serving(Env::from_environment(), disks, Arc::clone(&clock));
    let listener = serve::listen(&socket).map_err(|why| {
        let socket = socket.display();
        Failure::new(Exit::Failed, format!("it couldn't listen on {socket}"))
            .because(why.to_string())
    })?;
    serve::accept(shared, listener);
    looking(&holder, &wakes, PACE, &clock);
    Ok(())
}

/// Looks once a `pace` for as long as a watch is open, and sleeps on
/// `wakes` while none is, until nothing is left to wake it.
fn looking(holder: &Holder, wakes: &Receiver<()>, pace: Duration, clock: &Clock) {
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
                holder.look(clock());
                due = Instant::now() + pace;
            }
            // A watch began or ended: whether one is still open is asked
            // again, and the look stays due when it was.
            Ok(()) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Whether `path` is where a disk is mounted: the root, or a folder on
/// another device than the one holding it. A folder within a mount, as
/// one in a home is, names no disk of its own, and its path is never a
/// key.
fn mounted(path: &Path) -> std::io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let Some(parent) = path.parent() else {
        return Ok(path.is_absolute());
    };
    let own = std::fs::metadata(path)?;
    Ok(own.is_dir() && own.dev() != std::fs::metadata(parent)?.dev())
}

/// Where it serves and which disks: the socket named, else the runtime
/// folder's, as every client looks there; and each mount named after
/// it, or `/` alone.
fn asked(args: &[String]) -> Result<(PathBuf, Vec<PathBuf>), Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("disk-account --help");
    let (socket, named) = match args {
        [flag, path, rest @ ..] if flag == "--socket" => (Some(PathBuf::from(path)), rest),
        [flag] if flag == "--socket" => return Err(wrongly("--socket needs a value".to_owned())),
        rest => (None, rest),
    };
    let socket = match socket {
        Some(socket) => socket,
        None => std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|folder| !folder.is_empty())
            .map(|folder| PathBuf::from(folder).join("daemons/disk-account.sock"))
            .ok_or_else(|| {
                wrongly("disk-account serve needs --socket, with no runtime folder".to_owned())
            })?,
    };
    let mut disks = Vec::new();
    for word in named {
        if word.starts_with('-') {
            return Err(flags::unknown("option", word, &FLAGS));
        }
        let disk = PathBuf::from(word);
        // One that can't be looked at is no mount this daemon can say.
        if !mounted(&disk).unwrap_or(false) {
            return Err(wrongly(format!(
                "{word} is no mount: disk-account serves a disk by where it's mounted"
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

#[cfg(test)]
mod tests;
