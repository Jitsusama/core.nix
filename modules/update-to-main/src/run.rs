//! Running the programs an update needs, with nothing of the environment
//! root was started in: no git configuration but what's given here, no
//! prompts, and a fixed path, so what runs depends only on the config.

use std::collections::HashMap;
use std::ffi::{CStr, CString, OsStr};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use crate::progress;
use crate::system;

/// By the thread running each update, the process groups of the commands
/// it runs now and whether it's being stopped, so a stop can end what runs
/// and start nothing more. An update runs its commands on its own thread,
/// or on a helper's, which a stop of the update stops too.
static RUNNING: LazyLock<Mutex<HashMap<ThreadId, Running>>> = LazyLock::new(Mutex::default);

#[derive(Default)]
struct Running {
    groups: Vec<libc::pid_t>,
    stopping: bool,
    granted: bool,
    /// The threads that run commands for this update beside its own.
    helpers: Vec<ThreadId>,
}

fn running() -> MutexGuard<'static, HashMap<ThreadId, Running>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a stop ends an update a hold was given for too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Granted {
    Ends,
    RunsOn,
}

/// Ends every command the update on `thread` runs now, each with its
/// whole process group, and lets it start none until it has `ended`, so
/// the update fails at once. Says how many it ended; none when a hold was
/// given for it and `granted` lets it run on.
pub fn stop(thread: ThreadId, granted: Granted) -> Option<usize> {
    stop_in(&mut running(), thread, granted)
}

fn stop_in(
    running: &mut HashMap<ThreadId, Running>,
    thread: ThreadId,
    granted: Granted,
) -> Option<usize> {
    let update = running.entry(thread).or_default();
    if update.granted && granted == Granted::RunsOn {
        return None;
    }
    update.stopping = true;
    for group in &update.groups {
        // SAFETY: kill only sends a signal; a group already gone is ESRCH.
        unsafe { libc::kill(-group, libc::SIGTERM) };
    }
    let mut ended = update.groups.len();
    for helper in update.helpers.clone() {
        ended += stop_in(running, helper, granted).unwrap_or_default();
    }
    Some(ended)
}

/// Makes this thread a helper of the update on `update`, running commands
/// beside it, so a stop of the update stops it too; stopped already if
/// the update is. Its own stop, by its thread's id, stops it alone.
pub fn helps(update: ThreadId) {
    let me = thread::current().id();
    let mut running = running();
    let owner = running.entry(update).or_default();
    owner.helpers.push(me);
    let stopping = owner.stopping;
    running.entry(me).or_default().stopping |= stopping;
}

/// Forgets a helper of the update on `update` once it has ended.
pub fn helped(update: ThreadId, helper: ThreadId) {
    let mut running = running();
    running.remove(&helper);
    if let Some(owner) = running.get_mut(&update) {
        owner.helpers.retain(|h| *h != helper);
    }
}

/// Marks this thread's update as one a hold was given for, which a stop
/// for a newer head or a pause leaves to run, since someone waits on its
/// switch and a newer head would only start it over. A person's stop
/// still ends it.
pub fn granted() {
    running().entry(thread::current().id()).or_default().granted = true;
}

/// Whether a hold was given for the update on `thread`.
pub fn was_granted(thread: ThreadId) -> bool {
    running().get(&thread).is_some_and(|update| update.granted)
}

/// Whether this thread's update is being stopped.
pub fn stopping() -> bool {
    running()
        .get(&thread::current().id())
        .is_some_and(|update| update.stopping)
}

/// Forgets this thread's update once it has ended.
pub fn ended() {
    running().remove(&thread::current().id());
}

/// The path every command starts with: the system's own programs.
pub const PATH: &str = "/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin";

/// How many of a failed command's last lines an answer carries.
pub const TAIL: usize = 20;

/// A command that didn't succeed: what it was, and the end of what it said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub why: String,
    pub lines: Vec<String>,
}

impl Failure {
    pub fn new(why: impl Into<String>) -> Failure {
        Failure {
            why: why.into(),
            lines: Vec::new(),
        }
    }
}

/// A command with a clean environment: `home` for programs that want one,
/// and a path that finds the system's own programs.
pub fn command(program: &Path, home: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("HOME", home)
        .env("PATH", PATH)
        .env("LANG", "C.UTF-8")
        // Nix builds through the machine's daemon, as anyone else's do, so
        // a build takes its builders, its place and its limits, rather than
        // root building beside it.
        .env("NIX_REMOTE", "daemon")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null());
    // The system's certificates, where both NixOS and nix-darwin keep
    // them, for git's and Nix's fetches over HTTPS.
    if Path::new(CERTIFICATES).exists() {
        command
            .env("SSL_CERT_FILE", CERTIFICATES)
            .env("NIX_SSL_CERT_FILE", CERTIFICATES);
    }
    command
}

const CERTIFICATES: &str = "/etc/ssl/certs/ca-certificates.crt";

/// An account a command runs as.
#[derive(Clone, Debug)]
pub struct Account {
    name: CString,
    uid: libc::uid_t,
    gid: libc::gid_t,
    home: PathBuf,
}

impl Account {
    pub fn uid(&self) -> libc::uid_t {
        self.uid
    }

    pub fn gid(&self) -> libc::gid_t {
        self.gid
    }
}

/// Looks an account up by its name.
pub fn account(name: &str) -> Result<Account, Failure> {
    let unknown = || Failure::new(format!("there's no account named {name}"));
    let c_name = CString::new(name).map_err(|_| unknown())?;
    let mut record = zeroed_passwd();
    let mut buffer = vec![0 as libc::c_char; 16 * 1024];
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: every pointer is to memory this frame owns, sized as given,
    // and the record's strings point into `buffer`, read before it goes.
    let status = unsafe {
        libc::getpwnam_r(
            c_name.as_ptr(),
            &raw mut record,
            buffer.as_mut_ptr(),
            buffer.len(),
            &raw mut found,
        )
    };
    if status != 0 || found.is_null() {
        return Err(unknown());
    }
    // SAFETY: getpwnam_r found the account, so pw_dir is a C string in
    // `buffer`.
    let home = unsafe { CStr::from_ptr(record.pw_dir) };
    Ok(Account {
        name: c_name,
        uid: record.pw_uid,
        gid: record.pw_gid,
        home: PathBuf::from(home.to_string_lossy().into_owned()),
    })
}

fn zeroed_passwd() -> libc::passwd {
    // SAFETY: passwd is plain data, for which all zeroes is a valid value:
    // null pointers and zero numbers, all overwritten by getpwnam_r.
    unsafe { std::mem::zeroed() }
}

/// A command run as `account` in `dir`: its own groups, its own home, so
/// its own logins, `path` to find programs in, and nothing else of root's
/// environment.
pub fn command_as(program: &OsStr, account: &Account, path: &[PathBuf], dir: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("HOME", &account.home)
        .env("USER", account.name.to_string_lossy().as_ref())
        .env("LOGNAME", account.name.to_string_lossy().as_ref())
        .env("PATH", std::env::join_paths(path).unwrap_or_default())
        .env("LANG", "C.UTF-8")
        .env("NIX_REMOTE", "daemon")
        .env("GIT_TERMINAL_PROMPT", "0")
        .current_dir(dir)
        .stdin(Stdio::null());
    if Path::new(CERTIFICATES).exists() {
        command
            .env("SSL_CERT_FILE", CERTIFICATES)
            .env("NIX_SSL_CERT_FILE", CERTIFICATES);
    }
    let runtime = PathBuf::from(format!("/run/user/{}", account.uid));
    if runtime.is_dir() {
        command.env("XDG_RUNTIME_DIR", runtime);
    }
    // Root becomes the account, its groups first, as a login would; anyone
    // else runs it as themselves, which is all they can do.
    let (name, uid, gid) = (account.name.clone(), account.uid, account.gid);
    // SAFETY: what runs between fork and exec is geteuid and the calls a
    // child makes to change who it is, with nothing allocated; initgroups
    // reads the group database, as login programs do at this point.
    unsafe {
        command.pre_exec(move || {
            if libc::geteuid() != 0 || uid == 0 {
                return Ok(());
            }
            #[cfg(target_os = "macos")]
            let gid_arg = gid.cast_signed();
            #[cfg(not(target_os = "macos"))]
            let gid_arg = gid;
            if libc::initgroups(name.as_ptr(), gid_arg) != 0
                || libc::setgid(gid) != 0
                || libc::setuid(uid) != 0
            {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
}

/// Runs a command to its end, giving what it printed, or a failure naming
/// `what` with the last lines of everything it said.
pub fn output<I, S>(command: Command, what: &str, args: I) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    ran(command, what, args, Streams::Piped { errors_too: false })
}

/// Runs a command to its end as `output` does, but giving everything it
/// said on both its streams, for one that reports on its error stream.
pub fn said<I, S>(command: Command, what: &str, args: I) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    ran(command, what, args, Streams::Piped { errors_too: true })
}

/// Runs a command to its end as `said` does, but with both its streams
/// written to `log` rather than to pipes, so it outlives this process: a
/// Mac's activation reloads the daemon running it when the daemon's own
/// definition changed, and on 17 November one died writing to the pipes
/// the stopped daemon had read, before it moved the running system. The
/// command holds a lock on the log for as long as it runs, so one a
/// stopped daemon left is waited for, not run beside; and each adds to
/// the log rather than clearing it, so a switch back keeps what the
/// failed switch said, and a log past `LOG_MOST` bytes keeps its last
/// `LOG_KEPT`.
pub fn logged<I, S>(command: Command, what: &str, args: I, log: &Path) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    ran(command, what, args, Streams::Logged(log))
}

/// How long a log `logged` writes may grow before it's cut back to its
/// last `LOG_KEPT` bytes, more than a switch and its switch back say.
const LOG_MOST: u64 = 1 << 20;
const LOG_KEPT: u64 = 1 << 16;

/// How long a command `logged` runs waits for one an earlier daemon left
/// holding its log, far longer than a Mac's activation takes: past it,
/// what holds the log is taken for something activation left running,
/// which inherited the log as it would its output, and the command runs
/// without the lock, saying so, rather than every switch failing while
/// that lives.
const LOCK_WAITS_AT_MOST: Duration = Duration::from_mins(30);

/// Where a command's streams go: to pipes this process reads, with what
/// it gives taking the error stream too or not, or both to a file.
#[derive(Clone, Copy)]
enum Streams<'a> {
    Piped { errors_too: bool },
    Logged(&'a Path),
}

/// `log` opened to add to and locked, once no command holds it, with
/// where this command's part of it begins. A stop while it waits ends
/// the wait; past `LOCK_WAITS_AT_MOST` it runs on unlocked.
fn locked(log: &Path, what: &str) -> Result<(fs::File, u64), Failure> {
    use std::io::{Seek, SeekFrom, Write};
    use std::os::fd::AsRawFd;
    let opened = |e: std::io::Error| Failure::new(format!("{what}: {}: {e}", log.display()));
    let began = Instant::now();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(log)
        .map_err(opened)?;
    let mut told = false;
    // SAFETY: flock only reads the descriptor, which `file` keeps open.
    while unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::EWOULDBLOCK) {
            return Err(opened(error));
        }
        if stopping() {
            return Err(Failure::new(format!("{what}: the update was stopped")));
        }
        if began.elapsed() > LOCK_WAITS_AT_MOST {
            eprintln!(
                "{what}: {} has been held for {} minutes, so this runs without waiting for it",
                log.display(),
                LOCK_WAITS_AT_MOST.as_secs() / 60
            );
            break;
        }
        if !told {
            eprintln!("{what}: waiting for what an earlier one still runs");
            told = true;
        }
        thread::sleep(Duration::from_secs(1));
    }
    let mut length = file.metadata().map_err(opened)?.len();
    if length > LOG_MOST {
        let mut kept = Vec::new();
        file.seek(SeekFrom::Start(length - LOG_KEPT))
            .and_then(|_| file.read_to_end(&mut kept))
            .and_then(|_| file.set_len(0))
            .and_then(|()| file.write_all(&kept))
            .map_err(opened)?;
        length = kept.len() as u64;
    }
    Ok((file, length))
}

fn ran<I, S>(mut command: Command, what: &str, args: I, streams: Streams) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    // Each runs in a process group of its own, so a stop ends what it
    // started too. Its input is what the caller gave, or the daemon's own,
    // which systemd and launchd make empty.
    command.args(args).process_group(0);
    let mut began = 0;
    match streams {
        Streams::Piped { .. } => {
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        Streams::Logged(log) => {
            // The command's copies of the descriptor hold the lock, so it
            // lasts as long as the command does, even past this process.
            let (file, at) = locked(log, what)?;
            let copy = file
                .try_clone()
                .map_err(|e| Failure::new(format!("{what}: {}: {e}", log.display())))?;
            command.stdout(copy).stderr(file);
            began = at;
        }
    }
    let me = thread::current().id();
    let stopped = || Failure::new(format!("{what}: the update was stopped"));
    let child = {
        let mut running = running();
        let update = running.entry(me).or_default();
        if update.stopping {
            return Err(stopped());
        }
        let child = command
            .spawn()
            .map_err(|e| Failure::new(format!("{what}: {e}")))?;
        update.groups.push(child.id().cast_signed());
        child
    };
    let group = child.id().cast_signed();
    let out = child.wait_with_output();
    {
        let mut running = running();
        let update = running.entry(me).or_default();
        update.groups.retain(|g| *g != group);
        if update.stopping {
            return Err(stopped());
        }
    }
    let out = out.map_err(|e| Failure::new(format!("{what}: {e}")))?;
    let (mut said, errors, errors_too) = match streams {
        Streams::Piped { errors_too } => (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            errors_too,
        ),
        Streams::Logged(log) => (
            fs::read(log).map_or_else(
                |e| format!("{}: {e}", log.display()),
                |read| {
                    let began = usize::try_from(began).map_or(read.len(), |b| b.min(read.len()));
                    String::from_utf8_lossy(&read[began..]).into_owned()
                },
            ),
            String::new(),
            true,
        ),
    };
    if out.status.success() {
        if errors_too {
            said.push_str(&errors);
        }
        return Ok(said.trim().to_owned());
    }
    said.push_str(&errors);
    Err(Failure {
        why: format!("{what} failed ({})", out.status),
        lines: tail(&said),
    })
}

/// Runs a build to its end as `said` does, but stops it, with its process
/// group, once it has said nothing for `silent`, giving a failure that
/// says so. Given `-L`, nix says each build's log as it goes, so a build
/// that goes quiet that long is one waiting on a builder that doesn't
/// answer: on 8 November one waited 20 minutes on a lent builder whose
/// tunnel reset every 15 seconds, with the machine idle. The log's own
/// lines, which nix starts with the piece's name and `> `, count as
/// something said but are left out of what's given, which only needs
/// nix's own. While nix's newest line says it is copying a path back
/// from a builder, or building a piece, it may stay quiet `COPYING` times
/// as long, since a copy says nothing until it ends and a compile may
/// say nothing for minutes as it works: on 8 November a switch was
/// stopped four minutes into copying two pieces back, and on 9 November
/// another 84 minutes in, while ONNX Runtime compiled quietly. Quiet
/// alone isn't stuck, so a build past its limit is stopped only if its
/// pieces did no work since the last look either (`progress::done`), and
/// never runs quiet past `PATIENT_MOST` limits whatever they did, since a
/// builder's figures count other builds than this one's. A builder that
/// says nothing of its builds, as one nix-offload doesn't lend, leaves
/// its pieces unseen, so the build may then stay quiet as long as a copy
/// back at its most, an hour for a four-minute limit.
pub fn built<I, S>(
    command: Command,
    what: &str,
    args: I,
    silent: Duration,
) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let roots = progress::Roots::machine();
    built_watching(command, what, args, silent, &|group| {
        progress::done(group, &roots)
    })
}

/// `built`, reading the work its pieces have done with `done`, given
/// the build's process group.
fn built_watching<I, S>(
    mut command: Command,
    what: &str,
    args: I,
    silent: Duration,
    done: &dyn Fn(libc::pid_t) -> Option<u64>,
) -> Result<String, Failure>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    command
        .args(args)
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let me = thread::current().id();
    let stopped = || Failure::new(format!("{what}: the update was stopped"));
    let mut child = {
        let mut running = running();
        let update = running.entry(me).or_default();
        if update.stopping {
            return Err(stopped());
        }
        let child = command
            .spawn()
            .map_err(|e| Failure::new(format!("{what}: {e}")))?;
        update.groups.push(child.id().cast_signed());
        child
    };
    let group = child.id().cast_signed();
    let heard: Heard = Arc::new(Mutex::new((Instant::now(), String::new(), false)));
    let readers: Vec<_> = [
        child
            .stdout
            .take()
            .map(|out| Box::new(out) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|err| Box::new(err) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .flatten()
    .map(|stream| {
        let heard = Arc::clone(&heard);
        thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let mut heard = heard.lock().unwrap_or_else(PoisonError::into_inner);
                heard.0 = Instant::now();
                if !is_log(&line) {
                    heard.2 = is_copy_back(&line) || is_building(&line);
                    heard.1.push_str(&line);
                    heard.1.push('\n');
                }
            }
        })
    })
    .collect();
    let (status, quiet) = watched(&mut child, &heard, silent, done, what);
    for reader in readers {
        let _ = reader.join();
    }
    {
        let mut running = running();
        let update = running.entry(me).or_default();
        update.groups.retain(|g| *g != group);
        if update.stopping {
            return Err(stopped());
        }
    }
    let said = std::mem::take(&mut heard.lock().unwrap_or_else(PoisonError::into_inner).1);
    let status = status.map_err(|e| Failure::new(format!("{what}: {e}")))?;
    if let Some((quiet, pieces)) = quiet {
        return Err(Failure {
            why: format!(
                "{what} said nothing for {} minutes{}, so it was stopped",
                quiet.as_secs() / 60,
                match pieces {
                    Pieces::Worked => "",
                    Pieces::Idle => " and its pieces did no work",
                    Pieces::Unseen => " and its builders can't say what its pieces did",
                }
            ),
            lines: tail(&said),
        });
    }
    if status.success() {
        return Ok(said.trim().to_owned());
    }
    Err(Failure {
        why: format!("{what} failed ({status})"),
        lines: tail(&said),
    })
}

/// What nix has said, as `built` hears it: when it last said anything,
/// what it said of its own, and whether its newest line has it building
/// or copying back.
type Heard = Arc<Mutex<(Instant, String, bool)>>;

/// What a quiet build's pieces were seen doing when it was stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pieces {
    /// They worked, but it had been quiet the most it may be.
    Worked,
    /// They did nothing since the last look.
    Idle,
    /// A builder they used doesn't say, so they may have worked unseen.
    Unseen,
}

/// Waits for `child` to end, stopping its group once it is quiet past
/// its limit with its pieces doing no work, or past the most whatever
/// they do. A build whose pieces can't be seen may be quiet as long as
/// the most a copy back may, since its quiet can't be told from a stuck
/// one's. Gives how it ended and, if it was stopped, how long it had
/// been quiet and what its pieces were seen doing.
fn watched(
    child: &mut std::process::Child,
    heard: &Heard,
    silent: Duration,
    done: &dyn Fn(libc::pid_t) -> Option<u64>,
    what: &str,
) -> (
    std::io::Result<std::process::ExitStatus>,
    Option<(Duration, Pieces)>,
) {
    let group = child.id().cast_signed();
    let started = Instant::now();
    let mut quiet = None;
    let mut seen = 0;
    // When the pieces' work last started the clock again.
    let mut working: Option<Instant> = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return (Ok(status), quiet),
            Ok(None) => {}
            Err(e) => return (Err(e), quiet),
        }
        let (last, patient) = {
            let heard = heard.lock().unwrap_or_else(PoisonError::into_inner);
            (heard.0, heard.2)
        };
        let limit = if patient { silent * COPYING } else { silent };
        let clock = working.map_or(last, |working| working.max(last));
        if quiet.is_none() && clock.elapsed() >= limit {
            let pieces = match done(group) {
                None => Pieces::Unseen,
                Some(now) if now != seen => {
                    seen = now;
                    Pieces::Worked
                }
                Some(_) => Pieces::Idle,
            };
            let most = match pieces {
                Pieces::Unseen => silent * COPYING * PATIENT_MOST,
                Pieces::Worked | Pieces::Idle => limit * PATIENT_MOST,
            };
            if pieces != Pieces::Idle && last.elapsed() < most {
                // Its pieces work, or may, so the clock starts again, but
                // the quiet spell it is in still counts towards the most.
                working = Some(Instant::now());
                let piece = building_now(&heard.lock().unwrap_or_else(PoisonError::into_inner).1);
                eprintln!(
                    "{}",
                    working_on(
                        what,
                        piece.as_deref(),
                        started.elapsed(),
                        last.elapsed(),
                        pieces
                    )
                );
            } else {
                // SAFETY: kill only sends a signal; a group already gone is ESRCH.
                unsafe { libc::kill(-group, libc::SIGTERM) };
                quiet = Some((last.elapsed(), pieces));
            }
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// How many times as long a copy back from a builder may stay quiet as a
/// build may.
const COPYING: u32 = 3;

/// How many limits a build may run quiet, its pieces working, before it
/// is stopped all the same: an hour for a twelve-minute limit, where a
/// kernel or a browser says something every few seconds.
const PATIENT_MOST: u32 = 5;

/// The piece nix last said it started building, and where, as
/// `system::built_where` names it.
fn building_now(said: &str) -> Option<String> {
    said.lines()
        .rev()
        .find(|line| is_building(line))
        .and_then(system::built_where)
}

/// What's said each time a quiet build runs on because its pieces work or
/// may: the piece it's on, how long it has run and how long it has been
/// quiet. On 1 December a Mac's build said nothing for 12 minutes, and
/// nothing in the journal named the piece it was on.
fn working_on(
    what: &str,
    piece: Option<&str>,
    took: Duration,
    quiet: Duration,
    pieces: Pieces,
) -> String {
    let piece = piece.map_or_else(
        || "its pieces".to_owned(),
        |piece| format!("building {piece}"),
    );
    let seen = match pieces {
        Pieces::Unseen => ", its builder saying nothing of it",
        Pieces::Worked | Pieces::Idle => "",
    };
    format!(
        "{what}: {piece}{seen}, {}s in, quiet {}s",
        took.as_secs(),
        quiet.as_secs()
    )
}

/// Whether a line is nix starting to copy a path back from a builder,
/// as in `copying path '/nix/store/...' from 'ssh-ng://...'...`.
fn is_copy_back(line: &str) -> bool {
    line.starts_with("copying path ") && line.contains(" from '")
}

/// Whether a line is nix starting to build a piece, here or on a builder,
/// as in `building '/nix/store/...drv' on 'ssh-ng://...'...`.
fn is_building(line: &str) -> bool {
    line.starts_with("building '/nix/store/")
}

/// Whether a line is a build's own log, as nix's `-L` gives it: the
/// piece's name, then `> `.
fn is_log(line: &str) -> bool {
    line.split_once("> ").is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-._".contains(c))
    })
}

/// The lines of what a command said that tell why it failed, blank ones
/// left out: from Nix's first error that is a piece's own, or else the
/// last lines.
pub fn tail(said: &str) -> Vec<String> {
    let lines: Vec<&str> = said.lines().filter(|l| !l.trim().is_empty()).collect();
    let from = first_cause(&lines).unwrap_or_else(|| lines.len().saturating_sub(TAIL));
    lines[from..]
        .iter()
        .take(TAIL)
        .map(|l| (*l).to_owned())
        .collect()
}

/// Where the first error that isn't only another piece's failing starts.
/// Nix gives each error as an `error:` line and the indented lines under
/// it, the piece that failed first and then every piece waiting on it, so
/// on 9 November a system's last 20 lines named five waiting pieces and
/// never the one that failed, for ten updates in a row.
fn first_cause(lines: &[&str]) -> Option<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("error:"))
        .map(|(start, _)| start)
        .find(|&start| {
            let under = lines[start + 1..]
                .iter()
                .take_while(|line| line.starts_with(char::is_whitespace));
            !std::iter::once(&lines[start])
                .chain(under)
                .copied()
                .any(is_waiting)
        })
}

/// Whether a line of a Nix error says its piece failed only because one
/// it needs did, in the words of Nix before 2.29 and after.
fn is_waiting(line: &str) -> bool {
    let line = line.trim();
    (line.starts_with("Reason:") && line.contains(" failed") && line.contains("dependenc"))
        || (line.starts_with("error:") && line.contains("dependencies of derivation"))
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
