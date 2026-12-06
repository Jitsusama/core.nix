//! The socket an ask comes in on. Only root and the config's group may
//! write it, so the kernel decides who may ask. An ask is one line,
//! `update`, or `stop`, which ends an update still fetching or building,
//! or one of the asks that pause updates or hold a commit back
//! (src/held.rs), and anything else is refused. An ask while an update runs
//! joins it and hears it from its first line, so a flood of asks is one
//! update. Once an update has switched, the program starts itself again
//! from the running system's path, so the newest one serves the next. A
//! switch made some other way, by hand or by the system's own tools,
//! doesn't restart it, so it also starts again once the system's path
//! holds another program than it was started as and nothing is running
//! or being heard.
//!
//! Each update's ending is also kept in a file the group reads, so a
//! machine's node can say how the last update ended though the switch
//! restarted it before it heard. While one runs, its latest line is kept
//! in another, so a program can tell an update is running, which an ask
//! over the socket doesn't show in the process list.
//!
//! Long because a quarter of it is the tests of how an ask's words are read
//! and which running update an ask joins, each pinning a private reader
//! here: split, an ask's words and the tests that read them would sit apart.

use crate::config::Config;
use crate::follows::Followed;
use crate::line::{Applied, Line};
use crate::update::{HELD_FOR, SYSTEM};
use crate::{elsewhere, git, held, run, stamped, update};
use std::ffi::CString;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

/// A person's ask.
pub const ASK: &str = "update";

/// What follows a person's ask to name followed inputs' commits, as
/// `update at INPUT COMMIT [INPUT COMMIT ...]`, for main with each input
/// there rather than at its main's head (src/follows.rs says what each
/// commit must be).
pub const AT: &str = "at";

/// The follower's ask: an update like any other, except that once built
/// its switch waits while someone is at the machine. A person asking
/// meanwhile at the same commits joins it and ends the wait. As `follow at
/// INPUT COMMIT ... system PATH`, it names a system built elsewhere at
/// those heads, as a person's `update at` does, so only an ask naming the
/// same system joins it; a plain `update` is refused until it ends, as any
/// ask at other commits is.
pub const FOLLOW: &str = "follow";

/// What a person sends to stop an update still fetching or building, one
/// a hold was given for too: on 11 November a granted switch compiled the
/// kernel on the laptop, and the stop asked of it was refused.
pub const STOP: &str = "stop";

/// What stops an update still fetching or building once main has moved
/// past the head it builds: on 8 November one built a kernel two hours
/// after a revert made it moot, and every ask joined it. One a hold was
/// given for runs on, since someone waits on its switch.
pub const STOP_FOR_NEWER: &str = "stop-for-newer";

/// How long an asker has to say its ask, and the most it may send: room
/// for a few inputs asked for at once, each named and at a full commit.
const ASK_WITHIN: Duration = Duration::from_secs(5);
const ASK_AT_MOST: u64 = 1024;

/// How long a finished update waits for its askers to hear the ending
/// before the program starts itself again.
const HEARD_WITHIN: Duration = Duration::from_secs(10);

/// How often the program checks whether the system's path holds another
/// program than it was started as.
const MOVED_EVERY: Duration = Duration::from_secs(5);

/// One update's answer as it grows, heard by every asker who joined it.
#[derive(Default)]
struct Answer {
    state: Mutex<Said>,
    grew: Condvar,
}

#[derive(Default)]
struct Said {
    lines: Vec<String>,
    ended: Option<Line>,
    hearing: usize,
    /// Whether only the follower has asked for it.
    following: bool,
    /// The followed inputs' commits it was asked at, none for their heads.
    at: Followed,
    /// The thread running the update, whose commands a stop ends.
    worker: Option<thread::ThreadId>,
}

/// Serves asks on the config's socket until the program starts again.
pub fn serve(config: Config) -> Result<(), String> {
    let listener = listen(&config)?;
    let config = Arc::new(config);
    let current: Arc<Mutex<Option<Arc<Answer>>>> = Arc::default();
    if let Some(program) = config.program.clone() {
        let started = fs::canonicalize(&program).ok();
        let current = Arc::clone(&current);
        thread::spawn(move || follow_the_system(&program, started.as_deref(), &current));
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let config = Arc::clone(&config);
        let current = Arc::clone(&current);
        thread::spawn(move || {
            let _ = answer(&config, &current, &stream);
        });
    }
    Ok(())
}

fn listen(config: &Config) -> Result<UnixListener, String> {
    let socket = &config.socket;
    let named = |e: io::Error| format!("{}: {e}", socket.display());
    match fs::remove_file(socket) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(named(e)),
        _ => {}
    }
    // Made under another name and moved into place once it's only the
    // group's, so whoever finds the socket finds it as it stays.
    let making = beside(socket);
    let _ = fs::remove_file(&making);
    let listener = UnixListener::bind(&making).map_err(named)?;
    the_groups(&making, &config.group, 0o660)?;
    fs::rename(&making, socket).map_err(named)?;
    Ok(listener)
}

/// Where a file is made before it's moved into place at `path`.
fn beside(path: &Path) -> PathBuf {
    let mut beside = path.as_os_str().to_owned();
    beside.push(".new");
    PathBuf::from(beside)
}

/// Gives `path` to `group` with `mode`. Only the group changes: the file
/// is its maker's, root's when it serves a machine.
fn the_groups(path: &Path, group: &str, mode: u32) -> Result<(), String> {
    let named = |e: io::Error| format!("{}: {e}", path.display());
    let gid = group_id(group)?;
    let c = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: c is a valid C string.
    if unsafe { libc::chown(c.as_ptr(), libc::uid_t::MAX, gid) } != 0 {
        return Err(named(io::Error::last_os_error()));
    }
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).map_err(named)
}

/// Keeps `ending` in the config's ended file, whole: written beside it,
/// then moved into place, so a reader never finds half of one.
fn keep(config: &Config, ending: &Line) -> Result<(), String> {
    keep_in(config, &config.ended, ending)
}

/// Keeps `line` in `file` for the config's group, whole, as `keep` does.
/// Tells the update's askers `line`, then `keeps` it for other programs:
/// in that order, since a stop asked the moment another program sees the
/// update building reads what the askers were told, to say what it ended.
fn told(heard: &Answer, line: &Line, keeps: impl FnOnce(&Line)) {
    {
        let mut said = heard.state.lock().expect("the answer's lock");
        said.lines.push(line.json());
        heard.grew.notify_all();
    }
    keeps(line);
}

fn keep_in(config: &Config, file: &Path, line: &Line) -> Result<(), String> {
    let making = beside(file);
    let kept = fs::write(&making, format!("{}\n", line.json()))
        .map_err(|e| format!("{}: {e}", making.display()))
        .and_then(|()| the_groups(&making, &config.group, 0o640))
        .and_then(|()| fs::rename(&making, file).map_err(|e| format!("{}: {e}", file.display())));
    if kept.is_err() {
        let _ = fs::remove_file(&making);
    }
    kept
}

fn group_id(name: &str) -> Result<libc::gid_t, String> {
    let c = CString::new(name).map_err(|e| e.to_string())?;
    // SAFETY: c is a valid C string; getgrnam's result is read at once,
    // before anything else could call it.
    let group = unsafe { libc::getgrnam(c.as_ptr()) };
    if group.is_null() {
        return Err(format!("there's no group {name}"));
    }
    // SAFETY: group is non-null and points at getgrnam's static record.
    Ok(unsafe { (*group).gr_gid })
}

fn answer(
    config: &Arc<Config>,
    current: &Arc<Mutex<Option<Arc<Answer>>>>,
    stream: &UnixStream,
) -> io::Result<()> {
    // The account asking, by what the kernel says of the socket's other end.
    let uid = peer_uid(stream);
    let asker = uid.map_or_else(|| "unknown".to_owned(), |uid| uid.to_string());
    stream.set_read_timeout(Some(ASK_WITHIN))?;
    let mut ask = String::new();
    BufReader::new(stream.take(ASK_AT_MOST)).read_line(&mut ask)?;
    let mut out = stream;
    if let Some(said) = held::ask(config, ask.trim(), uid) {
        // A pause stops what the follower alone asked for too, so it
        // switches nothing after it; what a person asked for runs on.
        let why = match said {
            Ok(said) if ask.trim() == held::PAUSE => {
                format!("{}; {said}", stop(current, Asked::ByTheFollower))
            }
            Ok(said) => said,
            Err(why) => why,
        };
        eprintln!("uid {asker} asks to {}: {why}", ask.trim());
        let answered = Line::Refused {
            commit: update::last(config),
            why,
        };
        return writeln!(out, "{}", answered.json());
    }
    if ask.trim() == STOP || ask.trim() == STOP_FOR_NEWER {
        eprintln!("uid {asker} asks to {}", ask.trim());
        let by = if ask.trim() == STOP {
            Asked::ByAPerson
        } else {
            Asked::ForANewerHead
        };
        let stopped = Line::Refused {
            commit: update::last(config),
            why: stop(current, by),
        };
        return writeln!(out, "{}", stopped.json());
    }
    let followed = followed_at(ask.trim());
    let following = followed.is_some();
    let at = if cut_off(&ask) {
        Some(Err(format!("an ask is at most {ASK_AT_MOST} bytes")))
    } else if following {
        followed
    } else {
        asked_at(ask.trim())
    };
    let at = match at {
        Some(Ok(at)) => at,
        Some(Err(why)) => {
            eprintln!("refused an ask from uid {asker}: {why}");
            let refused = Line::Refused {
                commit: update::last(config),
                why,
            };
            return writeln!(out, "{}", refused.json());
        }
        None => {
            eprintln!("refused an ask from uid {asker}: {:?}", ask.trim());
            let refused = Line::Refused {
                commit: update::last(config),
                why: format!(
                    "the only asks are `{ASK}`, `{ASK} {AT} INPUT COMMIT`, `{FOLLOW}`, \
                     `{FOLLOW} {AT} self COMMIT system PATH`, `{STOP}`, \
                     `{STOP_FOR_NEWER}`, `{}`, `{}`, `{} COMMIT` and `{} COMMIT`",
                    held::PAUSE,
                    held::RESUME,
                    held::HOLD,
                    held::LIFT
                ),
            };
            return writeln!(out, "{}", refused.json());
        }
    };
    eprintln!("uid {asker} asks for an update{}", at_said(&at));
    // An asker that stops reading is let go rather than kept waiting on.
    stream.set_write_timeout(Some(HEARD_WITHIN))?;
    let heard = match join(config, current, following, &at) {
        Ok(heard) => heard,
        Err(why) => {
            let refused = Line::Refused {
                commit: update::last(config),
                why,
            };
            return writeln!(out, "{}", refused.json());
        }
    };
    heard.state.lock().expect("the answer's lock").hearing += 1;
    let result = hear(&heard, &mut out);
    heard.state.lock().expect("the answer's lock").hearing -= 1;
    heard.grew.notify_all();
    result
}

/// Writes an answer's lines to an asker as they come, until its ending.
/// The lock is never held while writing, so a slow asker slows only
/// itself.
fn hear(heard: &Answer, out: &mut impl Write) -> io::Result<()> {
    let mut next = 0;
    loop {
        let (pending, ended) = {
            let mut said = heard.state.lock().expect("the answer's lock");
            while next == said.lines.len() && said.ended.is_none() {
                said = heard.grew.wait(said).expect("the answer's lock");
            }
            (said.lines[next..].to_vec(), said.ended.is_some())
        };
        for line in &pending {
            writeln!(out, "{line}")?;
        }
        next += pending.len();
        // The ending is pushed with `ended` set, under one lock, so an
        // answer seen ended was seen whole.
        if ended {
            return Ok(());
        }
    }
}

/// Which updates a stop ends: a person's any, even one a hold was given
/// for; one for a newer head any but those; and a pause only one the
/// follower alone asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    ByAPerson,
    ForANewerHead,
    ByTheFollower,
}

/// Stops the running update while it fetches or builds, saying what it
/// did. One switching runs on, since a switch cut short leaves the machine
/// between two systems.
fn stop(current: &Mutex<Option<Arc<Answer>>>, asked: Asked) -> String {
    let current = current.lock().expect("the current update's lock");
    let Some(running) = current.as_ref() else {
        return "no update is running, so nothing was stopped".to_owned();
    };
    let said = running.state.lock().expect("the answer's lock");
    let (None, Some(worker)) = (&said.ended, said.worker) else {
        return "no update is running, so nothing was stopped".to_owned();
    };
    if asked == Asked::ByTheFollower && !said.following {
        return "the update running was asked for by a person, so it runs on".to_owned();
    }
    let latest = said
        .lines
        .last()
        .and_then(|line| serde_json::from_str::<Line>(line).ok());
    let granted = if asked == Asked::ByAPerson {
        run::Granted::Ends
    } else {
        run::Granted::RunsOn
    };
    let was_granted = run::was_granted(worker);
    let stopped = match latest {
        Some(Line::Switching { commit }) => {
            return format!("the update is switching to {commit}, so it runs on");
        }
        _ if run::stop(worker, granted).is_none() => {
            return "the update switches what a hold was given for, so it runs on".to_owned();
        }
        Some(Line::Building { commit }) => format!("stopped the update building {commit}"),
        _ => "stopped the update".to_owned(),
    };
    if was_granted {
        format!("{stopped}; the hold given for it is spent, so its switch needs one given again")
    } else {
        stopped
    }
}

/// Whether an ask was cut off at the most it may send, which would lose
/// the inputs past the cut while seeming whole, so it's refused rather
/// than half done.
fn cut_off(ask: &str) -> bool {
    u64::try_from(ask.len()).is_ok_and(|len| len >= ASK_AT_MOST) && !ask.ends_with('\n')
}

/// The followed inputs' commits a person's ask names: none for `update`,
/// each pair's for `update at INPUT COMMIT ...`, and why for an `at`
/// without whole pairs, naming an input twice, or naming `held`, which
/// only the follower says (`update::HELD_FOR`); nothing when the ask is
/// another.
fn asked_at(ask: &str) -> Option<Result<Followed, String>> {
    match ask.split_whitespace().collect::<Vec<_>>().as_slice() {
        [ASK] => Some(Ok(Followed::new())),
        [ASK, AT, pairs @ ..] => Some(at_pairs(pairs).and_then(|at| {
            if at.contains_key(HELD_FOR) {
                Err(format!(
                    "`{ASK} {AT}` doesn't name {HELD_FOR}: only the follower says how long \
                     its command held a system, and a person's ask waits its whole time"
                ))
            } else {
                Ok(at)
            }
        })),
        _ => None,
    }
}

/// The heads the follower's ask names: none for `follow`, each pair's for
/// `follow at INPUT COMMIT ... system PATH`, as `asked_at` reads them,
/// which must name a system, since the follower names commits only for
/// one built elsewhere; nothing when the ask is another.
fn followed_at(ask: &str) -> Option<Result<Followed, String>> {
    match ask.split_whitespace().collect::<Vec<_>>().as_slice() {
        [FOLLOW] => Some(Ok(Followed::new())),
        [FOLLOW, AT, pairs @ ..] => Some(at_pairs(pairs).and_then(|at| {
            if at.contains_key(SYSTEM) {
                Ok(at)
            } else {
                Err(format!(
                    "`{FOLLOW} {AT}` names commits only beside {SYSTEM}, a system built elsewhere"
                ))
            }
        })),
        _ => None,
    }
}

/// Each input's commit, from words naming an input, then a commit's full
/// id, in turn, or `system` and a store path, or beside it `held` and
/// whole seconds (`elsewhere::at_value`).
fn at_pairs(words: &[&str]) -> Result<Followed, String> {
    let wrong = || {
        format!(
            "`{ASK} {AT}` takes each followed input's name, or self, once, each with one commit's \
             full id, and {SYSTEM} once with a system's store path, and beside it {HELD_FOR} \
             once with whole seconds"
        )
    };
    let (pairs, unpaired) = words.as_chunks::<2>();
    if pairs.is_empty() || !unpaired.is_empty() {
        return Err(wrong());
    }
    let mut at = Followed::new();
    for [name, word] in pairs {
        let value = elsewhere::at_value(name, word).ok_or_else(wrong)?;
        if at.insert((*name).to_owned(), value).is_some() {
            return Err(wrong());
        }
    }
    if at.contains_key(HELD_FOR) && !at.contains_key(SYSTEM) {
        return Err(wrong());
    }
    Ok(at)
}

/// The commits an update was asked at, as its line in the journal ends,
/// and a system's path whole, since root runs it unfetched and unbuilt.
fn at_said(at: &Followed) -> String {
    let mut said: String = at
        .iter()
        .filter(|(name, _)| *name != HELD_FOR)
        .map(|(name, value)| match name.as_str() {
            crate::update::SYSTEM => format!(" with {name} at {value}"),
            _ => format!(" with {name} at {}", git::short(value)),
        })
        .collect();
    // Said after the system it's beside, though it sorts before it.
    if let Some(seconds) = at.get(HELD_FOR) {
        let before = format!(", {HELD_FOR} {seconds} s before");
        said.push_str(&before);
    }
    said
}

/// What an ask at `at` must match to join another: its commits and
/// system, but not how long the follower's command held it, so a
/// person's ask for the same system joins the follower's and ends its
/// wait, as does the follower's own ask again.
fn joined_by(at: &Followed) -> Followed {
    let mut at = at.clone();
    at.remove(HELD_FOR);
    at
}

/// The update running now, or a new one started for this ask. An ask
/// joins only one asked at the same commits, since joining another would
/// hear it switch to what it didn't ask for; it's refused, saying what
/// runs.
fn join(
    config: &Arc<Config>,
    current: &Arc<Mutex<Option<Arc<Answer>>>>,
    following: bool,
    at: &Followed,
) -> Result<Arc<Answer>, String> {
    let mut current = current.lock().expect("the current update's lock");
    if let Some(running) = current.as_ref() {
        let mut said = running.state.lock().expect("the answer's lock");
        if said.ended.is_none() {
            joins(&said, at)?;
            said.following &= following;
            return Ok(Arc::clone(running));
        }
    }
    let heard = Arc::new(Answer::default());
    {
        let mut said = heard.state.lock().expect("the answer's lock");
        said.following = following;
        said.at = at.clone();
    }
    *current = Some(Arc::clone(&heard));
    let config = Arc::clone(config);
    let growing = Arc::clone(&heard);
    thread::spawn(move || run(&config, &growing));
    Ok(heard)
}

/// Whether an ask at these commits may hear the update running: only
/// one asked at the same commits, so neither asker hears a switch to
/// what it didn't ask for.
fn joins(running: &Said, at: &Followed) -> Result<(), String> {
    if joined_by(&running.at) == joined_by(at) {
        return Ok(());
    }
    let runs = if running.at.is_empty() {
        " at its inputs' heads".to_owned()
    } else {
        at_said(&running.at)
    };
    Err(format!(
        "an update{runs} is running, and an ask joins only one asked at the \
         same commits; `update-to-main {STOP}` ends it"
    ))
}

fn run(config: &Config, heard: &Answer) {
    heard.state.lock().expect("the answer's lock").worker = Some(thread::current().id());
    let push = |line: &Line| {
        told(heard, line, |line| {
            // Not keeping it costs only another program's sight of it.
            if let Err(why) = keep_in(config, &config.running, line) {
                eprintln!("couldn't keep what the update is doing: {why}");
            }
        });
    };
    let following = || heard.state.lock().expect("the answer's lock").following;
    let at = heard.state.lock().expect("the answer's lock").at.clone();
    let ending = update::update_at(config, &following, &at, &mut |line| push(line));
    run::ended();
    // Stamped, since a Mac's log has no time of its own: on 21 November
    // 26 refusals in half an hour could be counted but not timed.
    eprintln!("{}", stamped(&ending.json()));
    let _ = fs::remove_file(&config.running);
    // Kept before the askers hear it, so one that reads the file after the
    // ending finds it there. Not keeping it costs only the node's word.
    if let Err(why) = keep(config, &ending) {
        eprintln!("couldn't keep how the update ended: {why}");
    }
    let switched = matches!(
        ending,
        Line::Done {
            applied: Applied::Now,
            ..
        }
    );
    {
        let mut said = heard.state.lock().expect("the answer's lock");
        said.lines.push(ending.json());
        said.ended = Some(ending);
        heard.grew.notify_all();
    }
    if let (true, Some(program)) = (switched, &config.program) {
        start_again(program, heard);
    }
}

/// Waits for the askers to hear the ending, then becomes the running
/// system's update-to-main, with the same arguments.
fn start_again(program: &Path, heard: &Answer) {
    let said = heard.state.lock().expect("the answer's lock");
    let _ = heard
        .grew
        .wait_timeout_while(said, HEARD_WITHIN, |s| s.hearing > 0);
    eprintln!(
        "starting {} again, from the system it switched to",
        program.display()
    );
    let error = Command::new(program)
        .args(std::env::args_os().skip(1))
        .exec();
    eprintln!(
        "couldn't start {} again ({error}); this one serves on",
        program.display()
    );
}

/// Starts the program again from the system's path once that holds
/// another program than `started`, and no update is running or being
/// heard. The current update's lock is held to the end, so no ask joins
/// between looking and starting. If it can't start, this one serves on and
/// stops looking, rather than trying again every few seconds.
fn follow_the_system(program: &Path, started: Option<&Path>, current: &Mutex<Option<Arc<Answer>>>) {
    loop {
        thread::sleep(MOVED_EVERY);
        if !moved(program, started) {
            continue;
        }
        let current = current.lock().expect("the current update's lock");
        if !current.as_deref().is_none_or(idle) {
            continue;
        }
        eprintln!(
            "{} is another program now, so starting it",
            program.display()
        );
        let error = Command::new(program)
            .args(std::env::args_os().skip(1))
            .exec();
        eprintln!(
            "couldn't start {} again ({error}); this one serves on",
            program.display()
        );
        return;
    }
}

/// Whether the system's path to the program leads to another than
/// `started`. A path that leads nowhere now, as while a system is half
/// made, hasn't moved; one that led nowhere when it started has, once it
/// leads somewhere.
fn moved(program: &Path, started: Option<&Path>) -> bool {
    fs::canonicalize(program).is_ok_and(|now| Some(now.as_path()) != started)
}

/// Whether an update has ended and every asker has heard it.
fn idle(update: &Answer) -> bool {
    let said = update.state.lock().expect("the answer's lock");
    said.ended.is_some() && said.hearing == 0
}

#[cfg(target_os = "linux")]
fn peer_uid(stream: &UnixStream) -> Option<libc::uid_t> {
    use std::os::fd::AsRawFd;
    let mut cred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut len = libc::socklen_t::try_from(std::mem::size_of::<libc::ucred>())
        .expect("a ucred's size fits a socklen_t");
    // SAFETY: cred and len are valid for getsockopt to write.
    let done = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut cred).cast(),
            &raw mut len,
        )
    };
    (done == 0).then_some(cred.uid)
}

#[cfg(not(target_os = "linux"))]
fn peer_uid(stream: &UnixStream) -> Option<libc::uid_t> {
    use std::os::fd::AsRawFd;
    let mut uid = 0;
    let mut gid = 0;
    // SAFETY: uid and gid are valid for getpeereid to write.
    let done = unsafe { libc::getpeereid(stream.as_raw_fd(), &raw mut uid, &raw mut gid) };
    (done == 0).then_some(uid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn an_ask_at_a_commit_names_one_input_and_its_full_id() {
        let commit = "B2BE6AE26C8FCB7F68B687145BAFCBCEEC102640";
        assert_eq!(
            asked_at(&format!("update at core {commit}")),
            Some(Ok(Followed::from([(
                "core".to_owned(),
                commit.to_ascii_lowercase()
            )]))),
            "an ask at core's commit wasn't read as one"
        );
        assert_eq!(
            asked_at("update"),
            Some(Ok(Followed::new())),
            "a plain ask named a commit"
        );
        let other = "a".repeat(40);
        assert_eq!(
            asked_at(&format!("update at core {commit} core/mycelium {other}")),
            Some(Ok(Followed::from([
                ("core".to_owned(), commit.to_ascii_lowercase()),
                ("core/mycelium".to_owned(), other.clone()),
            ]))),
            "an ask at two inputs' commits wasn't read as both"
        );
        let system = format!("/nix/store/{}-nixos-system-A_b+26.11", "n".repeat(32));
        assert_eq!(
            asked_at(&format!("update at self {other} system {system}")),
            Some(Ok(Followed::from([
                ("self".to_owned(), other.clone()),
                (SYSTEM.to_owned(), system.clone()),
            ]))),
            "an ask naming its own commit and a built system's path, as it was, wasn't read"
        );
        let twice = format!("update at core {commit} core {other}");
        let unpaired = format!("update at core {commit} core/mycelium");
        let below = format!("update at self {other} system {system}/bin");
        let system_twice = format!("update at system {system} system {system}");
        let path_as_commit = format!("update at core {system}");
        for ask in [
            "update at",
            "update at core",
            "update at core b2be6ae26c8f",
            &twice,
            &unpaired,
            &below,
            &system_twice,
            &path_as_commit,
            &format!("update at system {other}"),
            &format!("update at self {other} held 60"),
        ] {
            assert!(
                asked_at(ask).is_some_and(|at| at.is_err()),
                "{ask:?} wasn't refused"
            );
        }
        // Only the follower says how long its command held a system.
        assert!(
            asked_at(&format!("update at self {other} system {system} held 60"))
                .is_some_and(|at| at.is_err_and(|why| why.contains("only the follower"))),
            "a person's ask naming how long a system was held wasn't refused for it"
        );
        for ask in ["update /nix/store/something", "follow", "stop"] {
            assert_eq!(asked_at(ask), None, "{ask:?} was taken as an update");
        }
    }

    #[test]
    fn the_followers_ask_may_name_a_system_built_elsewhere() {
        let commit = "a".repeat(40);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        assert_eq!(
            followed_at("follow"),
            Some(Ok(Followed::new())),
            "the follower's plain ask named a commit"
        );
        assert_eq!(
            followed_at(&format!(
                "follow at self {commit} core {commit} system {system}"
            )),
            Some(Ok(Followed::from([
                ("self".to_owned(), commit.clone()),
                ("core".to_owned(), commit.clone()),
                (SYSTEM.to_owned(), system.clone()),
            ]))),
            "the follower's ask at heads with a built system wasn't read as it was said"
        );
        // How long its system was held, in base ten, whatever its zeros.
        assert_eq!(
            followed_at(&format!(
                "follow at self {commit} system {system} held 0900"
            )),
            Some(Ok(Followed::from([
                ("self".to_owned(), commit.clone()),
                (SYSTEM.to_owned(), system.clone()),
                (HELD_FOR.to_owned(), "900".to_owned()),
            ]))),
            "the follower's ask saying how long its system was held wasn't read so"
        );
        // Said after the system it's beside, in seconds.
        assert_eq!(
            at_said(&Followed::from([
                ("self".to_owned(), commit.clone()),
                (SYSTEM.to_owned(), system.clone()),
                (HELD_FOR.to_owned(), "900".to_owned()),
            ])),
            format!(
                " with self at {} with system at {system}, held 900 s before",
                &commit[..12]
            ),
            "how long a system was held wasn't said in seconds after its system"
        );
        // Twelve digits are the most, and nothing but digits.
        for (word, read) in [("999999999999", "999999999999"), ("000", "0")] {
            assert_eq!(
                followed_at(&format!(
                    "follow at self {commit} system {system} held {word}"
                )),
                Some(Ok(Followed::from([
                    ("self".to_owned(), commit.clone()),
                    (SYSTEM.to_owned(), system.clone()),
                    (HELD_FOR.to_owned(), read.to_owned()),
                ]))),
                "held {word} wasn't read as {read}"
            );
        }
        for ask in [
            "follow at",
            &format!("follow at system {system}/bin"),
            &format!("follow at self {commit}"),
            &format!("follow at self {commit} system {system} held -1"),
            &format!("follow at self {commit} system {system} held +1"),
            &format!("follow at self {commit} system {system} held 1e3"),
            &format!("follow at self {commit} system {system} held 1234567890123"),
            &format!("follow at self {commit} system {system} held 1 held 2"),
            &format!("follow at self {commit} held 60"),
        ] {
            assert!(
                followed_at(ask).is_some_and(|at| at.is_err()),
                "{ask:?} wasn't refused"
            );
        }
        for ask in ["update", &format!("update at core {commit}"), "followed"] {
            assert_eq!(
                followed_at(ask),
                None,
                "{ask:?} was taken as the follower's"
            );
        }
    }

    #[test]
    fn an_ask_cut_off_at_the_most_it_may_send_is_told_from_a_whole_one() {
        let commit = "a".repeat(40);
        let four = ["core", "core/mycelium", "core/mycelium/kit", "core/nixpkgs"]
            .map(|input| format!(" {input} {commit}"))
            .concat();
        let whole = format!("update at{four}\n");
        assert!(
            !cut_off(&whole),
            "an ask at four inputs was taken as cut off"
        );
        let long = format!("update at{}", four.repeat(8));
        let cut = &long[..usize::try_from(ASK_AT_MOST).expect("the most fits")];
        assert!(
            cut_off(cut),
            "an ask cut off at {ASK_AT_MOST} bytes was taken as whole"
        );
        assert!(
            !cut_off("update"),
            "a short ask without its newline was taken as cut off"
        );
        let most = usize::try_from(ASK_AT_MOST).expect("the most fits");
        let at_most = format!("{}\n", &long[..most - 1]);
        assert!(
            !cut_off(&at_most),
            "a whole ask of {ASK_AT_MOST} bytes, its newline last, was taken as cut off"
        );
    }

    #[test]
    fn an_ask_joins_only_an_update_asked_at_the_same_commits() {
        let at = |commit: &str| Followed::from([("core".to_owned(), commit.repeat(40))]);
        let running = |asked: Followed| Said {
            at: asked,
            ..Said::default()
        };
        assert!(
            joins(&running(Followed::new()), &Followed::new()).is_ok(),
            "a plain ask didn't join a plain update"
        );
        assert!(
            joins(&running(at("a")), &at("a")).is_ok(),
            "an ask at a commit didn't join one asked at the same"
        );
        let heads = joins(&running(Followed::new()), &at("a"))
            .expect_err("an ask at a commit joined an update at the heads");
        assert!(
            heads.contains("at its inputs' heads") && heads.contains("update-to-main stop"),
            "the refusal didn't say what runs and how to end it: {heads}"
        );
        let other = joins(&running(at("a")), &at("b"))
            .expect_err("an ask at one commit joined an update at another");
        assert!(
            other.contains("with core at aaaaaaaa"),
            "the refusal didn't name the commit running: {other}"
        );
        assert!(
            joins(&running(at("a")), &Followed::new()).is_err(),
            "a plain ask joined an update at a named commit"
        );
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let built = Followed::from([
            ("self".to_owned(), "a".repeat(40)),
            ("system".to_owned(), system.clone()),
        ]);
        assert!(
            joins(&running(built.clone()), &built).is_ok(),
            "an ask for a system built elsewhere didn't join one for the same"
        );
        // How long the follower's command held it is no part of what
        // joins, so a person's ask for the same system ends its wait.
        let mut held = built.clone();
        held.insert(HELD_FOR.to_owned(), "900".to_owned());
        let mut held_again = built.clone();
        held_again.insert(HELD_FOR.to_owned(), "960".to_owned());
        for (running_at, asked, who) in [
            (&held, &built, "a person's ask"),
            (&held, &held_again, "the follower's ask again"),
            (&built, &held, "the follower's ask"),
        ] {
            assert!(
                joins(&running(running_at.clone()), asked).is_ok(),
                "{who} for the same system didn't join an update for it held another while"
            );
        }
        let plain = joins(&running(built), &Followed::new())
            .expect_err("a plain ask joined the follower's ask for a system built elsewhere");
        assert!(
            plain.contains(&format!("with system at {system}")),
            "the refusal didn't name the system running: {plain}"
        );
    }

    #[test]
    fn the_program_moves_when_the_systems_path_leads_to_another() {
        let dir = tempfile::tempdir().unwrap();
        let (old, new, path) = (
            dir.path().join("old"),
            dir.path().join("new"),
            dir.path().join("path"),
        );
        fs::write(&old, "").unwrap();
        fs::write(&new, "").unwrap();
        symlink(&old, &path).unwrap();
        let started = fs::canonicalize(&path).unwrap();
        assert!(
            !moved(&path, Some(&started)),
            "still the one it was started as"
        );
        fs::remove_file(&path).unwrap();
        assert!(
            !moved(&path, Some(&started)),
            "a path leading nowhere hasn't moved"
        );
        symlink(&new, &path).unwrap();
        assert!(
            moved(&path, Some(&started)),
            "a switch made by hand moves it"
        );
        assert!(
            moved(&path, None),
            "one that led nowhere at the start moves once it leads somewhere"
        );
    }

    #[test]
    fn what_an_update_does_is_told_before_another_program_can_see_it() {
        // On 12 November a person's stop, asked the moment the running
        // file said building, once answered as though nothing were built.
        let update = Answer::default();
        let building = Line::Building {
            commit: "one".to_owned(),
        };
        told(&update, &building, |line| {
            let said = update.state.lock().unwrap();
            assert_eq!(
                said.lines.last(),
                Some(&line.json()),
                "another program saw what the update does before its askers were told"
            );
        });
    }

    #[test]
    fn only_an_update_ended_and_heard_lets_the_program_start_again() {
        let update = Answer::default();
        assert!(!idle(&update), "running");
        update.state.lock().unwrap().ended = Some(Line::Refused {
            commit: None,
            why: String::new(),
        });
        update.state.lock().unwrap().hearing = 1;
        assert!(!idle(&update), "ended, but an asker is still hearing it");
        update.state.lock().unwrap().hearing = 0;
        assert!(idle(&update), "ended and heard");
    }
}
