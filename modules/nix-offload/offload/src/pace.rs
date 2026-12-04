//! The pace every copy up from this machine keeps, all of them together.
//!
//! On 4 December a relay on the home line saw one gate's start send 11.9
//! MB up in a minute, 10.1 MB of it by the `nix copy` child of a `there
//! --run --copy source`, and two gates starting at once send 11.5 MB,
//! while Joel was at the machine and a call might share the line. Those
//! bytes leave by the ssh Nix starts for an `ssh-ng://` store, which no
//! count of nix-offload's own ssh sees. So each copy up runs its `nix`
//! with this program first on its `PATH` under the name `ssh`, standing
//! in for the real one ([`pacing`]). It passes what Nix writes on to the
//! real ssh no faster than one ledger, kept for the whole account, allows
//! every copy at once: [`HERE_PER_MINUTE`] while Joel is at the machine,
//! [`AWAY_PER_MINUTE`] while not. Only what goes up is paced, since what
//! comes back from a builder costs the home line's uplink nothing.
//!
//! He is at the machine, as session-backup's pace reads it, while
//! swayidle-away's mark is there, while rhythm's last minute of him is
//! within [`SEEN_WITHIN`], or while the call program says a call is on.
//! Each read that can't tell counts him there, so a doubt keeps the line
//! his.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::{Exit, Failure};

/// The most every copy up sends together in a minute while Joel is at the
/// machine: the figure set for his home uplink on 4 December.
pub const HERE_PER_MINUTE: u64 = 6_000_000;

/// The most every copy up sends together in a minute while he isn't.
pub const AWAY_PER_MINUTE: u64 = 40_000_000;

/// The name this program stands in for ssh by.
const STANDS_IN_AS: &str = "ssh";

/// The real ssh a stand-in runs, set where [`pacing`] puts it in place.
const REAL_SSH: &str = "NIX_OFFLOAD_PACED_SSH";

/// The `PATH` the real ssh runs with: the copy's own, without the stand-in,
/// so an ssh it starts for a jump host isn't paced twice.
const REAL_PATH: &str = "NIX_OFFLOAD_PACED_PATH";

/// Bytes a minute that stand for both of the pace's figures, for a test.
const PER_MINUTE_GIVEN: &str = "NIX_OFFLOAD_PACE_PER_MINUTE";

/// The most passed on at once: at [`HERE_PER_MINUTE`], about two thirds
/// of a second's worth.
const STEP: usize = 64 * 1024;

/// How long after rhythm last saw him he still counts as there.
const SEEN_WITHIN: u64 = 600;

/// How often the mark and rhythm's minutes are read again.
const READ_EVERY: Duration = Duration::from_secs(1);

/// How often the call program is asked, by every copy together, while
/// nothing cheaper says he's there.
const CALL_ASKED_EVERY: Duration = Duration::from_secs(30);

/// How long the call program may take before it counts as a call and is
/// stopped.
const CALL_ANSWERS_WITHIN: Duration = Duration::from_secs(10);

/// The farthest ahead the ledger may stand: one further on was written by
/// a clock that has since moved back, or a pace since lowered, and is
/// read as now.
const AHEAD_AT_MOST: Duration = Duration::from_mins(10);

/// Whether this process was started as the stand-in for ssh: by that name,
/// with the real one to run.
#[must_use]
pub fn stands_in() -> bool {
    std::env::args_os()
        .next()
        .is_some_and(|name| Path::new(&name).file_name() == Some(STANDS_IN_AS.as_ref()))
        && std::env::var_os(REAL_SSH).is_some()
}

/// Puts the stand-in first on `copy`'s `PATH`, so the ssh its Nix starts
/// is paced. On Linux alone, where Joel's presence is read; elsewhere, and
/// where the stand-in can't be put in place, the copy goes as it did, and
/// says so.
pub fn pacing(copy: &mut Command) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let standing = crate::there::turns_folder()
        .ok_or_else(|| "it has no folder for its ledger".to_owned())
        .and_then(|folder| {
            let real = real_ssh(&path).ok_or("no ssh is on its PATH")?;
            let folder = standing_in_at(&folder)?;
            Ok((real, folder))
        });
    match standing {
        Ok((real, folder)) => {
            let mut first = OsString::from(&folder);
            first.push(":");
            first.push(&path);
            copy.env("PATH", first)
                .env(REAL_SSH, real)
                .env(REAL_PATH, &path);
        }
        Err(why) => eprintln!("nix-offload: this copy goes up unpaced, since {why}"),
    }
}

/// The first ssh on `path`.
fn real_ssh(path: &std::ffi::OsStr) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    std::env::split_paths(path)
        .map(|folder| folder.join(STANDS_IN_AS))
        .find(|ssh| {
            fs::metadata(ssh)
                .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
        })
}

/// The folder in `turns` holding the stand-in, a link named ssh to this
/// program, put there by rename when it's missing or names another, so a
/// copy starting beside never finds it half made.
fn standing_in_at(turns: &Path) -> Result<PathBuf, String> {
    let folder = turns.join("paced");
    let program =
        std::env::current_exe().map_err(|error| format!("it can't find itself: {error}"))?;
    fs::create_dir_all(&folder)
        .map_err(|error| format!("{} can't be made: {error}", folder.display()))?;
    let link = folder.join(STANDS_IN_AS);
    if fs::read_link(&link).is_ok_and(|names| names == program) {
        return Ok(folder);
    }
    let made = folder.join(format!(".{STANDS_IN_AS}-{}", std::process::id()));
    // One left by a process that died between its link and its rename.
    let _ = fs::remove_file(&made);
    std::os::unix::fs::symlink(&program, &made)
        .and_then(|()| fs::rename(&made, &link))
        .map_err(|error| format!("{} can't be put in place: {error}", link.display()))?;
    Ok(folder)
}

/// Runs the real ssh on `words`, passing what comes in on to it at the
/// pace, and ends as it ended: its own code, or 255, ssh's own for a
/// failure, where a signal ended it.
pub fn ssh(words: Vec<OsString>) -> Result<(), Failure> {
    let real = std::env::var_os(REAL_SSH).ok_or_else(|| {
        Failure::new(Exit::Bug, "the ssh stand-in was started with no ssh to run")
    })?;
    let mut command = Command::new(&real);
    command
        .args(words)
        .env_remove(REAL_SSH)
        .env_remove(REAL_PATH)
        .stdin(Stdio::piped());
    if let Some(path) = std::env::var_os(REAL_PATH) {
        command.env("PATH", path);
    }
    crate::there::dies_with_run(&mut command);
    let mut running = command.spawn().map_err(|error| {
        Failure::new(
            Exit::Unavailable,
            format!("couldn't run {}: {error}", real.to_string_lossy()),
        )
    })?;
    if let Some(into) = running.stdin.take() {
        let ledger = crate::there::turns_folder().map(|folder| folder.join("paced-ledger"));
        // It ends with this process once ssh has, as Nix's ssh closes its
        // side when it has nothing more to send.
        std::thread::spawn(move || {
            let mut pace = Pace::machine(ledger);
            let _ = passed_on(io::stdin().lock(), into, &mut pace);
        });
    }
    let status = running.wait().map_err(|error| {
        Failure::new(Exit::Failed, format!("ssh couldn't be waited on: {error}"))
    })?;
    crate::ended::status(status.code().unwrap_or(255), || "ssh failed".to_owned())
}

/// Passes everything `from` holds on to `into`, waiting on `pace` before
/// each step, and closes `into` at the end; the bytes passed on.
fn passed_on(mut from: impl Read, mut into: impl Write, pace: &mut impl Paces) -> io::Result<u64> {
    let mut step = vec![0; STEP];
    let mut passed = 0;
    loop {
        let read = match from.read(&mut step) {
            Ok(0) => return Ok(passed),
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let bytes = u64::try_from(read).unwrap_or(u64::MAX);
        pace.before(bytes);
        into.write_all(step.get(..read).unwrap_or_default())?;
        into.flush()?;
        passed += bytes;
    }
}

/// What waits before each step goes on.
trait Paces {
    /// Waits until `bytes` may go up.
    fn before(&mut self, bytes: u64);
}

/// The whole account's pace: its ledger, and whether Joel is there.
struct Pace {
    ledger: Option<PathBuf>,
    presence: AtTheMachine,
}

impl Pace {
    /// The pace every copy keeps through the ledger at `ledger`; none
    /// paces nothing, since no copy could share it.
    fn machine(ledger: Option<PathBuf>) -> Self {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/state")));
        let call_asked = ledger
            .as_ref()
            .and_then(|ledger| ledger.parent().map(|folder| folder.join("paced-call")));
        Pace {
            ledger,
            presence: AtTheMachine {
                mark: runtime.map(|runtime| runtime.join("someone-at-the-machine")),
                seen: state.map(|state| state.join("rhythm/seen")),
                call: "a-call-is-on".into(),
                call_asked,
                read_at: None,
                here: true,
            },
        }
    }
}

impl Paces for Pace {
    fn before(&mut self, bytes: u64) {
        let Some(ledger) = &self.ledger else {
            return;
        };
        let per_minute = given_per_minute().unwrap_or_else(|| {
            if self.presence.here() {
                HERE_PER_MINUTE
            } else {
                AWAY_PER_MINUTE
            }
        });
        // A ledger that can't be kept paces nothing: the copy goes as it
        // did before there was one, and the turns still bound it.
        if let Ok(wait) = reserved_in(ledger, bytes, per_minute) {
            std::thread::sleep(wait);
        }
    }
}

/// The bytes a minute a test gives both figures, if it does.
fn given_per_minute() -> Option<u64> {
    std::env::var(PER_MINUTE_GIVEN)
        .ok()?
        .parse()
        .ok()
        .filter(|given| *given > 0)
}

/// How long `bytes` must wait to go up at `per_minute`, booked in the
/// ledger at `ledger` under its lock, so every copy's steps follow one
/// another's: it holds when the last booked step's time ends.
fn reserved_in(ledger: &Path, bytes: u64, per_minute: u64) -> io::Result<Duration> {
    use std::os::fd::AsRawFd;
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(ledger)?;
    // SAFETY: a lock on a file this process holds open; it's let go when
    // the file closes.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut held = String::new();
    file.read_to_string(&mut held)?;
    let now = since_1970();
    let (wait, next) = booked(held.trim().parse().ok(), now, bytes, per_minute);
    file.rewind()?;
    file.set_len(0)?;
    write!(file, "{}", next.as_millis())?;
    Ok(wait)
}

/// When a step of `bytes` may go at `per_minute`, as a wait from `now`,
/// and when the next may, after the ledger's `next` in milliseconds since
/// 1970: at once where nothing is booked past now, and after what's
/// booked where something is.
fn booked(next: Option<u64>, now: Duration, bytes: u64, per_minute: u64) -> (Duration, Duration) {
    let next = next
        .map(Duration::from_millis)
        .filter(|next| *next <= now + AHEAD_AT_MOST)
        .unwrap_or(now);
    let starts = next.max(now);
    let takes = u128::from(bytes) * 60_000 / u128::from(per_minute.max(1));
    let takes = Duration::from_millis(u64::try_from(takes).unwrap_or(u64::MAX));
    (starts.saturating_sub(now), starts + takes)
}

/// The time since 1970.
fn since_1970() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// Joel at the machine, by swayidle-away's mark, rhythm's minutes and the
/// call program, each read that can't tell counting him there.
struct AtTheMachine {
    mark: Option<PathBuf>,
    seen: Option<PathBuf>,
    call: PathBuf,
    /// Where every copy keeps the call program's last answer, so it's
    /// asked once a [`CALL_ASKED_EVERY`] by all of them, not by each.
    call_asked: Option<PathBuf>,
    read_at: Option<Instant>,
    here: bool,
}

impl AtTheMachine {
    /// Whether he's there, read again at most once a [`READ_EVERY`].
    fn here(&mut self) -> bool {
        if self.read_at.is_some_and(|at| at.elapsed() < READ_EVERY) {
            return self.here;
        }
        self.here = marked(self.mark.as_deref())
            || seen_within(self.seen.as_deref(), since_1970().as_secs())
            || self.call_on();
        self.read_at = Some(Instant::now());
        self.here
    }

    /// Whether a call is on, by the answer every copy keeps when it's
    /// fresh, and asked of the call program when it isn't.
    fn call_on(&self) -> bool {
        let kept = self.call_asked.as_ref().and_then(|kept| {
            let asked = fs::metadata(kept).and_then(|found| found.modified()).ok()?;
            if !asked.elapsed().is_ok_and(|age| age < CALL_ASKED_EVERY) {
                return None;
            }
            // An answer kept but unreadable is asked of the program again.
            fs::read_to_string(kept).ok()
        });
        if let Some(kept) = kept {
            return kept.trim() != "none";
        }
        let on = call_on(&self.call);
        if let Some(kept) = &self.call_asked {
            // An answer that can't be kept is asked again by the next copy.
            let _ = fs::write(kept, if on { "on" } else { "none" });
        }
        on
    }
}

/// Whether swayidle-away's mark at `mark` says he's there: it's there, or
/// can't be looked at.
fn marked(mark: Option<&Path>) -> bool {
    mark.is_some_and(|mark| match fs::symlink_metadata(mark) {
        Ok(_) => true,
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    })
}

/// Whether rhythm's minutes at `seen`, the last line the latest in
/// seconds since 1970, saw him within [`SEEN_WITHIN`] of `now`, or can't
/// be read or read as a time. Minutes never kept say nothing of him.
fn seen_within(seen: Option<&Path>, now: u64) -> bool {
    let Some(seen) = seen else {
        return false;
    };
    // Minutes unreadable but there count him there; never kept, not.
    match fs::read_to_string(seen) {
        Ok(text) => text
            .lines()
            .last()
            .and_then(|line| line.trim().parse::<u64>().ok())
            .is_none_or(|last| now.saturating_sub(last) <= SEEN_WITHIN),
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    }
}

/// Whether the call program `call` says a call is on: anything but its
/// plain no, 1, counts as one, a program that won't start or answer
/// within [`CALL_ANSWERS_WITHIN`] too. It runs in a group of its own, all
/// of it stopped when it won't answer.
fn call_on(call: &Path) -> bool {
    use std::os::unix::process::CommandExt;
    let Ok(mut asked) = Command::new(call)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
    else {
        return true;
    };
    let began = Instant::now();
    while began.elapsed() < CALL_ANSWERS_WITHIN {
        match asked.try_wait() {
            Ok(Some(status)) => return status.code() != Some(1),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => break,
        }
    }
    if let Ok(group) = libc::pid_t::try_from(asked.id()) {
        // SAFETY: a signal to the group of our own child, not yet waited on.
        unsafe { libc::kill(-group, libc::SIGKILL) };
    }
    let _ = asked.wait();
    true
}

#[cfg(test)]
mod tests;
