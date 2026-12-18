//! Ending a held session for good, as its own session, its starter or
//! the person asks: its holder and its program's process group are told to end, are
//! given a grace to save what they hold, and are killed past it, and the
//! hold's record and socket go with them.
//!
//! The program's whole group is told first, so what it started on its
//! terminal ends with it, and it has the whole grace: its holder, told
//! to end, would give it only its own few seconds. The holder is told
//! once the program has gone, or its grace is over. A record whose holder
//! no longer answers on its socket is stale, its pids perhaps another's
//! by now, so nothing it names is signalled. A record longer than is
//! read names nothing that can be told either, so its hold is ended by
//! its holder alone, the process the kernel says listens at its socket.
//!
//! Long because its tests, over half of it, each end a hold that
//! processes started for it stand in for.

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags};
use rustix::process::{Pid, Signal};
use serde::{Deserialize, Serialize};

use super::named::seat;
use super::{
    Held, RECORD_MOST, again, ending, fenced, gone, held, next, reached, resume, socket, steers,
    wake,
};

/// How long a held program and its holder have, once told to end, to
/// save what they hold and go before they are killed.
pub const GRACE: Duration = Duration::from_secs(10);

/// How long what is killed is waited on to be gone, as the kernel takes
/// it away and its parent waits on it.
const KILLED_WITHIN: Duration = Duration::from_secs(2);

/// How often an end looks at whether they have gone.
const LOOKS_EVERY: Duration = Duration::from_millis(50);

/// Who asks an end, as the node it was first asked of judged them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Asker {
    /// The person's own login.
    Person,
    /// The session going by this address, as the node proved it asks.
    Session(String),
    /// The cell going by this address, as the node proved it asks, whose
    /// start the hold is, as that node's book of starts names it: sent
    /// across a link, so the machine holding it ends it only where it
    /// started it as relayed from that node's machine, for an agent.
    Starter(String),
    /// The cell that led a start's starter that has ended. Read, so
    /// that such an asker from a node from before this is refused in
    /// words; no node makes one, and none ends a hold for one.
    Orphaned(Orphaned),
}

impl std::fmt::Display for Asker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Person => f.write_str("the person"),
            Self::Session(address) | Self::Starter(address) => f.write_str(address),
            Self::Orphaned(orphaned) => orphaned.fmt(f),
        }
    }
}

impl std::fmt::Display for Orphaned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Each word but the tree's came over a link, so it is quoted and
        // escaped, never let break the log line it is written in.
        write!(
            f,
            "{:?}, for {:?} that started it and has ended, its tree {}; its work returns to {:?}",
            self.ender, self.starter, self.tree, self.hypha
        )
    }
}

/// An end asked for the cell that led a start's starter, once that
/// starter has ended. It is read as a node from before this says it,
/// at the socket and over a link, and refused; no node makes one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Orphaned {
    /// The cell whose start the hold is, by its address, which has ended.
    pub starter: String,
    /// The starter's orchestrator, by its address, that asks the end.
    pub ender: String,
    /// The quest the starter worked on, which the hold's work returns to.
    pub hypha: String,
    /// What the ender says of the tree the hold worked in.
    pub tree: Tree,
}

/// What an ender may say of the tree a hold worked in. It is read, at
/// the socket and in an [`Orphaned`], and nothing is judged or kept by
/// it: the node can't read a hold's tree, which is the harness's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tree {
    /// Its work went back as a patch in the store, named on the mesh, as a
    /// World lane's does, so it may stay dirty.
    HandedBack,
    /// Its work is pushed.
    Pushed,
    /// It holds no work.
    Clean,
    /// Its work is let go with it.
    Drop,
}

impl std::fmt::Display for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::HandedBack => "handed back",
            Self::Pushed => "pushed",
            Self::Clean => "clean",
            Self::Drop => "dropped",
        })
    }
}

/// How a hold ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ending {
    /// Its holder and its program went within their grace.
    Gently,
    /// They were killed once their grace was over.
    Killed,
}

/// Ends the session held as `id` in `dir`: tells its program's process
/// group to end and waits as long as `grace` for it to go, tells its
/// holder to end, kills whatever is left, and takes away its record and
/// socket.
///
/// # Errors
///
/// When nothing is held as `id`, when its holder no longer answers (its
/// record and socket are then taken away, nothing signalled), when its
/// record is longer than is read and the system doesn't say who
/// listens at its socket (nothing is then signalled or taken away), or
/// when its record or socket can't be taken away.
pub fn end(dir: &Path, id: &str, grace: Duration) -> io::Result<Ending> {
    match answering(dir, id)? {
        Answers::Read(one) => ended(dir, &one, grace),
        Answers::Unread {
            holder: Some(holder),
            ..
        } => ended_by_holder(dir, id, holder, grace),
        Answers::Unread { long, holder: None } => Err(io::Error::other(format!(
            "the record of {id} is {long} bytes, longer than the {RECORD_MOST} read of one, \
             its holder still answers, and this system doesn't say which process that is, \
             so nothing is signalled and nothing of it is taken away: end the process that \
             listens at {}, and ask again",
            socket(dir, id).display()
        ))),
    }
}

/// Whether what is held as `id` in `dir` is in no list of what is held
/// there only because its record is longer than is read: [`end`] still
/// ends it, by its holder, where whoever asks may end a hold whose
/// record says nothing of who runs in it.
#[must_use]
pub fn unread(dir: &Path, id: &str) -> bool {
    left_behind(dir, id) && longer(dir, id).is_some()
}

/// Ends the session held as `id` in `dir` as [`end`] does, but only one
/// that stands parked, with no wake standing beside it ([`wake`]), as
/// it is read here, last: whoever judged it parked did so earlier.
/// None where it is kept. Only a wake not yet taken keeps it: a holder
/// takes one within a second and its record says parked until the
/// program it starts has had its turn, and a key or a steer wakes one
/// with no file at all. One woken so, or after this read, is still
/// ended: a holder told to end before its program started starts
/// none, and a program just started goes as its holder ends it or as
/// its terminal goes.
///
/// # Errors
///
/// As [`end`], and when its record is longer than is read, since
/// whether it stands parked then can't be told: it is kept.
pub fn end_parked(dir: &Path, id: &str) -> io::Result<Option<Ending>> {
    let one = match answering(dir, id)? {
        Answers::Read(one) => one,
        Answers::Unread { long, .. } => {
            return Err(io::Error::other(format!(
                "the record of {id} is {long} bytes, longer than the {RECORD_MOST} read of \
                 one, so whether it stands parked can't be told and it is kept: \
                 `mycelium holds {id} end` ends it, by the holder at its socket"
            )));
        }
    };
    if !one.parked || wake(dir, id).symlink_metadata().is_ok() {
        return Ok(None);
    }
    ended(dir, &one, GRACE).map(Some)
}

/// What is held as an id by a holder that answers ([`answering`]).
enum Answers {
    /// Its record, as read.
    Read(Held),
    /// Its record is `long` bytes, longer than is read, so nothing it
    /// names can be told; its `holder` is the process the kernel says
    /// listens at its socket, where the system says one.
    Unread { long: u64, holder: Option<Pid> },
}

/// What is held as `id` in `dir` by a holder that answers, or what
/// [`end`] says of a hold it signals nothing of.
fn answering(dir: &Path, id: &str) -> io::Result<Answers> {
    let Some(one) = held(dir).into_iter().find(|one| one.id == id) else {
        // A holder killed outright is no longer listed, but what it
        // left still says it holds the session.
        if left_behind(dir, id) {
            // Nor is one whose record is longer than is read, which may
            // well run: what it names can't be told, and its record and
            // socket gone would leave its program where nothing finds it.
            // Who answers at its socket is its holder, whatever it names,
            // where that socket is its own ([`its_own`]).
            if let Some(long) = longer(dir, id)
                && its_own(&socket(dir, id))
                && let Ok(answers) = std::os::unix::net::UnixStream::connect(socket(dir, id))
            {
                let holder = listens(answers);
                return Ok(Answers::Unread { long, holder });
            }
            take_away(dir, id)?;
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "the holder of {id} has gone, so nothing is signalled; what it left is \
                     taken away"
                ),
            ));
        }
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("nothing is held as {id}; `mycelium holds` lists what is"),
        ));
    };
    // The probe joins the holder as a window that sends nothing and
    // leaves at once.
    if std::os::unix::net::UnixStream::connect(socket(dir, id)).is_err() {
        take_away(dir, id)?;
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "the holder of {id} no longer answers, so nothing it named is signalled; \
                 its stale record is taken away"
            ),
        ));
    }
    Ok(Answers::Read(one))
}

/// Whether what stands at `socket`, a hold's, is a socket itself and
/// under that one name, as the one its holder bound there is: asked of
/// the name and through no link. A connection follows a link, and a
/// second name of another's socket reaches that one, so either laid
/// there beside an over-long record would have whoever listens
/// elsewhere named as the holder to end (HBZALA 91bc0037 on #1707).
/// Such a one is as a holder gone. What stands there may still change
/// between this look and the connection after it, for whoever writes
/// in the folder of holds, which is its account's alone.
fn its_own(socket: &Path) -> bool {
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
    fs::symlink_metadata(socket)
        .is_ok_and(|found| found.file_type().is_socket() && found.nlink() == 1)
}

/// The process that listens at the far end of `answers`, a connection
/// just made to a hold's socket, as the kernel says it: none where
/// this system says no process of a socket's far end. The connection
/// joined the holder as a window that sends nothing, and leaves here.
fn listens(answers: std::os::unix::net::UnixStream) -> Option<Pid> {
    answers.set_nonblocking(true).ok()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .ok()?;
    let _within = runtime.enter();
    let answers = tokio::net::UnixStream::from_std(answers).ok()?;
    Pid::from_raw(answers.peer_cred().ok()?.pid()?)
}

/// Ends the hold `id` in `dir`, whose record is longer than is read,
/// by `holder` alone, whom the kernel named at its socket
/// ([`listens`]): nothing its record names is signalled. A holder told
/// to end tells its program itself and gives it its own few seconds,
/// so it is waited on as long as `grace` and killed past it, which
/// hangs up its program's terminal. The end is marked as asked of no
/// run, which a holder whose program is parked takes as asked; one
/// whose program runs keeps it as the signal it was, as where no mark
/// could be written.
fn ended_by_holder(dir: &Path, id: &str, holder: Pid, grace: Duration) -> io::Result<Ending> {
    mark(dir, id, None);
    tell(Some(holder), None, Signal::TERM);
    let ending = if gone_within(Some(holder), None, grace) {
        Ending::Gently
    } else {
        tell(Some(holder), None, Signal::KILL);
        if !gone_within(Some(holder), None, KILLED_WITHIN) {
            return Err(io::Error::other(format!(
                "what holds {id} was killed but hasn't gone within {KILLED_WITHIN:?}"
            )));
        }
        Ending::Killed
    };
    take_away(dir, id)?;
    Ok(ending)
}

/// Ends the hold `one` in `dir`, which [`answering`] read, as [`end`]
/// says.
fn ended(dir: &Path, one: &Held, grace: Duration) -> io::Result<Ending> {
    let id = one.id.as_str();
    let holder = pid(one.holder);
    // A parked program runs no process.
    let program = if one.parked { None } else { pid(one.pid) };
    // Marked first, so the holder, which hears its program end before it
    // is told itself, keeps the end as asked rather than as a signal.
    // Where it can't be, the hold still ends, kept as the signal it was.
    mark(dir, id, program);
    tell(None, program, Signal::TERM);
    let gently = gone_within(None, program, grace);
    if gently {
        // A holder whose program has gone ends as soon as it's told.
        tell(holder, None, Signal::TERM);
    }
    let ending = if gently && gone_within(holder, None, KILLED_WITHIN) {
        Ending::Gently
    } else {
        tell(holder, program, Signal::KILL);
        if !gone_within(holder, program, KILLED_WITHIN) {
            return Err(io::Error::other(format!(
                "what holds {id} was killed but hasn't gone within {KILLED_WITHIN:?}"
            )));
        }
        Ending::Killed
    };
    take_away(dir, id)?;
    Ok(ending)
}

/// Marks the end of the hold `id` in `dir` as asked, naming the `program`
/// it tells, or none where it's parked, so a mark another run left isn't
/// taken for this one's. Nothing waits on what is there: a pipe in its
/// place is passed over, never written to, and a link isn't followed.
fn mark(dir: &Path, id: &str, program: Option<Pid>) {
    let marking = OFlags::WRONLY
        | OFlags::CREATE
        | OFlags::TRUNC
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::CLOEXEC;
    let Ok(file) = rustix::fs::open(ending(dir, id), marking, Mode::RUSR | Mode::WUSR) else {
        return;
    };
    let regular = rustix::fs::fstat(&file).is_ok_and(|stat| {
        rustix::fs::FileType::from_raw_mode(stat.st_mode) == rustix::fs::FileType::RegularFile
    });
    if regular && let Some(program) = program {
        let _ = rustix::io::write(&file, program.as_raw_nonzero().to_string().as_bytes());
    }
}

/// Whether a hold no holder runs for left its record or socket as `id`
/// in `dir`, `id` being one a holder could have
/// ([`super::is_an_id`]), so it names nothing outside the folder.
fn left_behind(dir: &Path, id: &str) -> bool {
    super::is_an_id(id) && (dir.join(format!("{id}.json")).exists() || socket(dir, id).exists())
}

/// How long the record of the hold `id` in `dir` is, where it is a
/// plain file longer than is read of one; `id` being one
/// [`left_behind`] took.
fn longer(dir: &Path, id: &str) -> Option<u64> {
    let record = fs::symlink_metadata(dir.join(format!("{id}.json"))).ok()?;
    (record.is_file() && record.len() > RECORD_MOST).then_some(record.len())
}

/// Takes away the record and socket of the hold `id` in `dir`, and every
/// file its program spoke through or its node said of it or laid on it,
/// which a holder that ended removed and one killed left: a wake written
/// after would land where nothing reads it. Each is tried, each stuck named.
fn take_away(dir: &Path, id: &str) -> io::Result<()> {
    // No program outlives its hold frozen: one a killed holder left is ended.
    super::holder::frozen::end(dir, id);
    let stuck: Vec<String> = [
        dir.join(format!("{id}.json")),
        socket(dir, id),
        wake(dir, id),
        again(dir, id),
        next(dir, id),
        dir.join(format!(".{id}.next")),
        resume(dir, id),
        dir.join(format!(".{id}.resume")),
        steers(dir, id),
        gone(dir, id),
        reached(dir, id),
        ending(dir, id),
        fenced(dir, id),
        super::stood::stood(dir, id),
        super::holder::claimed::mark(dir, id),
        seat(dir, id),
        dir.join(format!(".{id}.seat")),
    ]
    .iter()
    .filter_map(|left| match fs::remove_file(left) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Some(format!("{}: {error}", left.display()))
        }
        _ => None,
    })
    .collect();
    if stuck.is_empty() {
        return Ok(());
    }
    let left = "what the hold left couldn't all be taken away";
    Err(io::Error::other(format!("{left}: {}", stuck.join("; "))))
}

/// The process `raw` names, if it names one.
fn pid(raw: u32) -> Option<Pid> {
    i32::try_from(raw).ok().and_then(Pid::from_raw)
}

/// Sends `signal` to the holder, then to the program's process group, or
/// the program alone where it leads none.
fn tell(holder: Option<Pid>, program: Option<Pid>, signal: Signal) {
    // One already gone has nothing to be told.
    if let Some(holder) = holder {
        let _ = rustix::process::kill_process(holder, signal);
    }
    if let Some(program) = program
        && rustix::process::kill_process_group(program, signal).is_err()
    {
        let _ = rustix::process::kill_process(program, signal);
    }
}

/// Whether the holder and the program, its group included, have both
/// gone by the end of `grace`, looking every [`LOOKS_EVERY`].
fn gone_within(holder: Option<Pid>, program: Option<Pid>, grace: Duration) -> bool {
    let until = Instant::now() + grace;
    loop {
        let holds = holder.is_some_and(|it| rustix::process::test_kill_process(it).is_ok());
        let runs = program.is_some_and(|it| {
            rustix::process::test_kill_process_group(it).is_ok()
                || rustix::process::test_kill_process(it).is_ok()
        });
        if !holds && !runs {
            return true;
        }
        let now = Instant::now();
        if now >= until {
            return false;
        }
        std::thread::sleep(LOOKS_EVERY.min(until - now));
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    use super::*;
    use crate::hold::Held;
    use crate::stand_in::Process;

    /// `program` run through `sh` in a process group of its own, as a
    /// holder starts its program on a terminal, once it says it's ready.
    fn program(program: &str) -> Process {
        let mut child = Command::new("sh")
            .args(["-c", program])
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .expect("the program starts");
        let output = child.stdout.take().expect("its output");
        let running = Process::of(child);
        let mut said = String::new();
        BufReader::new(output)
            .read_line(&mut said)
            .expect("it says it's ready");
        assert_eq!(said.trim(), "ready");
        running
    }

    /// A holder that ends as it's told to.
    fn holder() -> Process {
        Process::start(Command::new("sleep").arg("1000"))
    }

    /// Writes the record and socket of a hold `id` in `dir`, held by
    /// `holder` and running `pid`, with the socket answering while what
    /// this gives back is kept.
    fn holds(dir: &Path, id: &str, holder: u32, pid: u32) -> UnixListener {
        let record = Held {
            id: id.to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.to_owned(),
            holder,
            pid,
            parked: false,
            since: "2026-11-16T15:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        };
        fs::write(
            dir.join(format!("{id}.json")),
            serde_json::to_vec(&record).expect("a record"),
        )
        .expect("the record is written");
        UnixListener::bind(socket(dir, id)).expect("its socket answers")
    }

    /// Waits until nothing answers on `socket`. A process another test
    /// forks carries every open file until it runs its program, so a
    /// listener dropped here can answer a moment longer.
    fn unanswered(socket: &Path) {
        let until = Instant::now() + GRACE;
        while std::os::unix::net::UnixStream::connect(socket).is_ok() {
            assert!(Instant::now() < until, "{} still answers", socket.display());
            std::thread::sleep(LOOKS_EVERY);
        }
    }

    fn runs(pid: u32) -> bool {
        self::pid(pid).is_some_and(|it| rustix::process::test_kill_process(it).is_ok())
    }

    // Council F42 and F53 on #609: how a tree stands crosses spelled as
    // PROTOCOL.md says, and an orphan's words from a link never break
    // the log line they're written in.
    #[test]
    fn an_orphans_end_crosses_spelled_as_the_protocol_says_and_logs_escaped() {
        let spelled = [
            (Tree::HandedBack, "handed_back"),
            (Tree::Pushed, "pushed"),
            (Tree::Clean, "clean"),
            (Tree::Drop, "drop"),
        ];
        for (tree, word) in spelled {
            assert_eq!(
                serde_json::to_value(tree).expect("it is JSON"),
                serde_json::json!(word),
                "{tree} crosses as {word}"
            );
        }
        let orphaned = Orphaned {
            starter: "KESTRL\nended HARBOR".to_owned(),
            ender: "OSPHT4".to_owned(),
            hypha: "QEST-20261120-KESTRL".to_owned(),
            tree: Tree::Pushed,
        };
        assert_eq!(
            orphaned.to_string(),
            "\"OSPHT4\", for \"KESTRL\\nended HARBOR\" that started it and has ended, its \
             tree pushed; its work returns to \"QEST-20261120-KESTRL\"",
            "a line break from a link stays escaped"
        );
    }

    #[test]
    fn a_hold_told_to_end_ends_gently_and_leaves_nothing_behind() {
        let dir = tempfile::tempdir().expect("a folder");
        let told = dir.path().join("told");
        let program = program(&format!(
            "trap 'echo TERM > {}; exit 0' TERM; echo ready; while :; do sleep 0.05; done",
            told.display()
        ));
        let holding = holder();
        let (holder, program) = (holding.pid(), program.pid());
        let _answers = holds(dir.path(), "ending1", holder, program);
        // What its node said of it would be read for a hold as that id
        // after it.
        let fenced = dir.path().join("ending1.fenced");
        fs::write(&fenced, "\"fence\"").expect("its fence is said");

        assert_eq!(
            end(dir.path(), "ending1", GRACE).expect("it ends"),
            Ending::Gently
        );
        assert_eq!(
            fs::read_to_string(&told)
                .expect("the program was told")
                .trim(),
            "TERM",
            "the program was told to end, not killed"
        );
        assert!(
            !runs(holder) && !runs(program),
            "its holder and its program are gone"
        );
        assert!(
            held(dir.path()).is_empty()
                && !dir.path().join("ending1.json").exists()
                && !socket(dir.path(), "ending1").exists()
                && !fenced.exists(),
            "its record and socket, and what its node said of it, are taken away"
        );
    }

    // Round council-20261202T074457221-000004: the program's own signal
    // reached its holder before the holder was told, so a hold ended as
    // asked was kept as killed by signal 15.
    #[test]
    fn a_hold_told_to_end_is_marked_as_asked_before_its_program_is_told() {
        let dir = tempfile::tempdir().expect("a folder");
        let told = dir.path().join("told");
        let marked = ending(dir.path(), "ending2");
        let program = program(&format!(
            "trap 'cat {} > {}; exit 0' TERM; echo ready; \
             while :; do sleep 0.05; done",
            marked.display(),
            told.display()
        ));
        let holding = holder();
        let (holder, program) = (holding.pid(), program.pid());
        let _answers = holds(dir.path(), "ending2", holder, program);

        end(dir.path(), "ending2", GRACE).expect("it ends");
        // Round council-20261202T130025555-000013: the mark names the
        // run it ends, so one left from another run isn't taken for it.
        assert_eq!(
            fs::read_to_string(&told).unwrap_or_default().trim(),
            program.to_string(),
            "the end was marked, naming its program, before the program was told"
        );
    }

    // Round council-20261202T130025555-000013: a pipe where the mark goes
    // held its end, and the node's thread running it, waiting forever.
    #[test]
    fn a_pipe_where_the_mark_goes_holds_no_end_back() {
        let dir = tempfile::tempdir().expect("a folder");
        let made = Command::new("mkfifo")
            .arg(ending(dir.path(), "ending3"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the pipe is made");
        let program = program("echo ready; while :; do sleep 0.05; done");
        let holding = holder();
        let (holder, program) = (holding.pid(), program.pid());
        let _answers = holds(dir.path(), "ending3", holder, program);
        let (ended, ending) = std::sync::mpsc::channel();
        let folder = dir.path().to_owned();
        std::thread::spawn(move || {
            let _ = ended.send(end(&folder, "ending3", GRACE).is_ok());
        });
        assert_eq!(
            ending.recv_timeout(Duration::from_secs(30)),
            Ok(true),
            "it ends, passing the pipe over"
        );
    }

    #[test]
    fn a_program_that_wont_end_is_killed_past_its_grace() {
        let dir = tempfile::tempdir().expect("a folder");
        let running = program("trap '' TERM; echo ready; while :; do sleep 1; done");
        let holding = holder();
        let program = running.pid();
        let _answers = holds(dir.path(), "stubborn", holding.pid(), program);

        assert_eq!(
            end(dir.path(), "stubborn", Duration::from_millis(200)).expect("it ends"),
            Ending::Killed
        );
        assert!(!runs(program), "the program that ignored its end is killed");
        assert!(
            !dir.path().join("stubborn.json").exists() && !socket(dir.path(), "stubborn").exists(),
            "its record and socket go"
        );
    }

    #[test]
    fn a_stale_record_and_every_file_it_spoke_through_go_signalling_nothing() {
        let dir = tempfile::tempdir().expect("a folder");
        let (holding, running) = (holder(), program("echo ready; sleep 1000 & wait"));
        let (holder, program) = (holding.pid(), running.pid());
        drop(holds(dir.path(), "stale", holder, program));
        unanswered(&socket(dir.path(), "stale"));
        // A holder that no longer answers leaves what its program said
        // as it parked, and a wake written for it.
        let said = [
            wake(dir.path(), "stale"),
            again(dir.path(), "stale"),
            next(dir.path(), "stale"),
            steers(dir.path(), "stale"),
            gone(dir.path(), "stale"),
            reached(dir.path(), "stale"),
        ];
        for file in &said {
            fs::write(file, b"[]").expect("it is written");
        }

        let error = end(dir.path(), "stale", GRACE).expect_err("its holder doesn't answer");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(
            runs(holder) && runs(program),
            "what its pids name now is left alone"
        );
        assert!(
            !dir.path().join("stale.json").exists(),
            "its stale record goes"
        );
        assert!(
            said.iter().all(|file| !file.exists()),
            "and every file it spoke through, so none is found as though it were held"
        );
    }

    #[test]
    fn a_hold_whose_holder_was_killed_outright_leaves_nothing_once_ended() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut ran = Command::new("true").spawn().expect("it starts");
        let holder = ran.id();
        ran.wait().expect("it ends");
        drop(holds(dir.path(), "killed1", holder, 0));
        let left = [
            dir.path().join("killed1.json"),
            wake(dir.path(), "killed1"),
            again(dir.path(), "killed1"),
            next(dir.path(), "killed1"),
            dir.path().join(".killed1.next"),
            resume(dir.path(), "killed1"),
            dir.path().join(".killed1.resume"),
            seat(dir.path(), "killed1"),
            dir.path().join(".killed1.seat"),
            steers(dir.path(), "killed1"),
            gone(dir.path(), "killed1"),
            reached(dir.path(), "killed1"),
        ];
        for file in &left[1..] {
            fs::write(file, b"[]").expect("it is written");
        }
        assert!(
            socket(dir.path(), "killed1").exists() && held(dir.path()).is_empty(),
            "its socket is left, and nothing lists it as held"
        );

        let error = end(dir.path(), "killed1", GRACE).expect_err("its holder has gone");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(
            left.iter().all(|file| !file.exists()) && !socket(dir.path(), "killed1").exists(),
            "what a holder killed outright left goes once it is ended"
        );
    }

    // The mark that a hold began with no tree is the node's word of
    // it, which a holder that ended takes away with its other files:
    // one killed outright leaves it, and the end of its hold takes it.
    #[test]
    fn a_hold_whose_holder_was_killed_outright_leaves_no_mark_that_it_began_with_no_tree() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut ran = Command::new("true").spawn().expect("it starts");
        let holder = ran.id();
        ran.wait().expect("it ends");
        drop(holds(dir.path(), "killed2", holder, 0));
        let stood = dir.path().join("killed2.stood");
        fs::write(&stood, b"").expect("it is marked");

        let error = end(dir.path(), "killed2", GRACE).expect_err("its holder has gone");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!stood.exists(), "its mark goes once it is ended");
    }

    // Round council-20261205T185859974-000004 (F10, F16) on #1098: a
    // record past what is read is in no list, so its end took a running
    // hold's record and socket away as a gone holder's, and its program
    // ran on where nothing could find it. The mend refused its end, and
    // left the person no way to end it (Joel, 7 December: "NO BLOCKS
    // UNLESS THEY PROVIDE VALUE! PERIOD!"): its holder is the one the
    // kernel names at its socket, whatever its record says.
    #[test]
    fn a_hold_whose_record_is_longer_than_is_read_ends_by_the_holder_at_its_socket() {
        const TEST: &str =
            "a_hold_whose_record_is_longer_than_is_read_ends_by_the_holder_at_its_socket";
        if crate::stand_in::listening() {
            return;
        }
        let test = format!("{}::{TEST}", module_path!());
        let dir = tempfile::tempdir().expect("a folder");
        // What its record names runs on, and is another's for all an
        // end can tell.
        let (named, running) = (holder(), program("echo ready; sleep 1000 & wait"));
        // A whole record, then spaces, as JSON lets one be, until it is
        // a byte past the most that is read of one.
        let lengthened = |id: &str| {
            let record = dir.path().join(format!("{id}.json"));
            let mut long = fs::read(&record).expect("its record");
            long.resize((8 << 20) + 1, b' ');
            fs::write(&record, long).expect("it is written longer");
            record
        };
        for (id, deaf, ending) in [
            ("long1", false, Ending::Gently),
            ("long2", true, Ending::Killed),
        ] {
            drop(holds(dir.path(), id, named.pid(), running.pid()));
            fs::remove_file(socket(dir.path(), id)).expect("its socket is its holder's to bind");
            let holding = crate::stand_in::listens(&socket(dir.path(), id), &test, deaf);
            let record = lengthened(id);
            assert!(held(dir.path()).is_empty(), "nothing lists it");

            // Whether it stands parked can't be told, so it is kept by
            // what lets a parked hold go, which says what ends it.
            let kept = end_parked(dir.path(), id).expect_err("it is kept");
            assert!(
                kept.to_string().contains(&format!("holds {id} end")),
                "it says what ends it: {kept}"
            );
            assert!(runs(holding.pid()), "and its holder is told nothing");

            let ended = end(dir.path(), id, Duration::from_secs(1)).expect("it ends");
            assert_eq!(ended, ending, "{id} ends by its holder");
            assert!(!runs(holding.pid()), "the holder at its socket has gone");
            assert!(
                !record.exists() && !socket(dir.path(), id).exists(),
                "its record and socket are taken away"
            );
            assert!(
                runs(named.pid()) && runs(running.pid()),
                "nothing its unread record names is signalled"
            );
        }

        // Its holder gone, what it left goes as any other's does.
        drop(holds(dir.path(), "long3", named.pid(), running.pid()));
        let record = lengthened("long3");
        unanswered(&socket(dir.path(), "long3"));
        let error = end(dir.path(), "long3", GRACE).expect_err("its holder has gone");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(
            !record.exists() && !socket(dir.path(), "long3").exists(),
            "what it left goes once nothing answers"
        );
        assert!(
            runs(named.pid()) && runs(running.pid()),
            "and what its pids name now is left alone"
        );

        // A record that is read, of a holder that runs no more, goes
        // as it did though something answers at its socket: only one
        // too long to read is ended by who answers there.
        let mut ran = Command::new("true").spawn().expect("it starts");
        let gone = ran.id();
        ran.wait().expect("it ends");
        let _answers = holds(dir.path(), "short1", gone, 0);
        let error = end(dir.path(), "short1", GRACE).expect_err("its holder has gone");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(
            !dir.path().join("short1.json").exists(),
            "a record that reads goes, whatever answers"
        );
    }

    // HBZALA 91bc0037 on #1707, 8 December 2026: a connection follows a
    // link, so an over-long record beside a link to any socket had the
    // next end of it signal whatever listens where the link leads. Only
    // a socket that stands there itself, under that one name, is its
    // holder's.
    #[test]
    fn a_hold_whose_record_is_longer_than_is_read_ends_no_listener_a_link_leads_to() {
        const TEST: &str =
            "a_hold_whose_record_is_longer_than_is_read_ends_no_listener_a_link_leads_to";
        if crate::stand_in::listening() {
            return;
        }
        let test = format!("{}::{TEST}", module_path!());
        let dir = tempfile::tempdir().expect("a folder");
        let elsewhere = tempfile::tempdir().expect("another's folder");
        let anothers = elsewhere.path().join("anothers.sock");
        let listening = crate::stand_in::listens(&anothers, &test, false);
        let (named, running) = (holder(), program("echo ready; sleep 1000 & wait"));

        let symbolic: fn(&Path, &Path) -> io::Result<()> =
            |to, at| std::os::unix::fs::symlink(to, at);
        let hard: fn(&Path, &Path) -> io::Result<()> = |to, at| fs::hard_link(to, at);
        for (id, linked) in [("linked1", symbolic), ("linked2", hard)] {
            drop(holds(dir.path(), id, named.pid(), running.pid()));
            let record = dir.path().join(format!("{id}.json"));
            let mut long = fs::read(&record).expect("its record");
            long.resize((8 << 20) + 1, b' ');
            fs::write(&record, long).expect("it is written longer");
            fs::remove_file(socket(dir.path(), id)).expect("its socket goes");
            linked(&anothers, &socket(dir.path(), id)).expect("a link stands in its place");

            let error = end(dir.path(), id, Duration::from_secs(1))
                .expect_err("no holder answers at a socket of its own");
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{id}: {error}");
            assert!(
                runs(listening.pid()),
                "{id}: what listens where the link leads is told nothing"
            );
            assert!(
                !record.exists() && fs::symlink_metadata(socket(dir.path(), id)).is_err(),
                "{id}: its record and the link go as a gone holder's"
            );
            assert!(anothers.exists(), "{id}: and the socket it led to stands");
            assert!(
                runs(named.pid()) && runs(running.pid()),
                "{id}: nothing its unread record names is signalled"
            );
        }
    }

    // The usual end of a pi's hold: it parks, leaving its command and its
    // steers, and is then ended while it waits to be woken.
    #[test]
    fn a_parked_hold_ended_leaves_what_its_program_said_nowhere() {
        let dir = tempfile::tempdir().expect("a folder");
        let holding = holder();
        let holder = holding.pid();
        let _answers = holds(dir.path(), "parked1", holder, 0);
        let record = dir.path().join("parked1.json");
        let mut parked: Held =
            serde_json::from_slice(&fs::read(&record).expect("read")).expect("a record");
        parked.parked = true;
        fs::write(&record, serde_json::to_vec(&parked).expect("a record")).expect("written");
        let said = [again(dir.path(), "parked1"), steers(dir.path(), "parked1")];
        for file in &said {
            fs::write(file, b"[]").expect("it is written");
        }

        end(dir.path(), "parked1", GRACE).expect("it ends");
        assert!(!runs(holder), "its holder is gone");
        assert!(
            said.iter().all(|file| !file.exists()) && !record.exists(),
            "what it said as it parked goes with its record"
        );
    }

    #[test]
    fn an_id_naming_a_path_reaches_nothing_outside_the_folder() {
        let dir = tempfile::tempdir().expect("a folder");
        let folder = dir.path().join("work.held");
        fs::create_dir(&folder).expect("made");
        let outside = dir.path().join("kept.json");
        fs::write(&outside, b"{}").expect("it is written");
        let error = end(&folder, "../kept", GRACE).expect_err("no hold has that id");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(outside.exists(), "a file outside the folder is left");
    }

    #[test]
    fn nothing_held_is_said_to_be_so() {
        let dir = tempfile::tempdir().expect("a folder");
        let error = end(dir.path(), "nobody", GRACE).expect_err("nothing to end");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    // A holder takes its files away as it goes, so a fence said of its
    // hold after that stayed beside nothing for good (the owner's round
    // on #778). It stands here, beside the ends that leave nothing, and
    // not with what says a fence: that file is of this change's making,
    // and a test in it can't be shown to fail on the code before.
    #[test]
    fn a_fence_left_beside_no_record_goes_when_the_next_is_said() {
        use crate::declared::Kind;
        use crate::hold::{fenced_in, say_fenced};
        let dir = tempfile::tempdir().expect("a temporary folder");
        say_fenced(dir.path(), "gone1", Kind::Strict).expect("said as its holder went");
        // Its own word is never what a fence said takes away, so one
        // said again keeps the stricter with its record or without.
        say_fenced(dir.path(), "gone1", Kind::Fence).expect("it is said again");
        assert_eq!(
            fenced_in(dir.path(), "gone1"),
            Some(Kind::Strict),
            "what is said of a hold only tightens"
        );
        // What else stands beside no record stays: how a hold ended, and
        // a record its holder is part way through writing.
        let kept =
            ["gone1.ended", ".held1.json.tmp", "gone1.sock"].map(|name| dir.path().join(name));
        for beside in &kept {
            fs::write(beside, "{}").expect("a file beside the holds");
        }
        // A record that can't be looked at, as a link to itself can't,
        // may stand, so its fence is left (the second round here).
        std::os::unix::fs::symlink("loop1.json", dir.path().join("loop1.json"))
            .expect("a record that can't be looked at");
        say_fenced(dir.path(), "loop1", Kind::Fence).expect("it is said");
        for held in ["held1", "held2"] {
            fs::write(dir.path().join(format!("{held}.json")), "{}").expect("a hold's record");
            say_fenced(dir.path(), held, Kind::Fence).expect("it is said");
        }
        assert_eq!(
            ["held1", "held2", "loop1", "gone1"].map(|id| fenced_in(dir.path(), id)),
            [
                Some(Kind::Fence),
                Some(Kind::Fence),
                Some(Kind::Fence),
                None
            ],
            "each hold that stands keeps its word, and the one that went has none"
        );
        assert!(
            fenced(dir.path(), "gone1").symlink_metadata().is_err(),
            "nothing is left of it"
        );
        assert!(
            kept.iter().all(|beside| beside.exists()),
            "and nothing but a fence is taken"
        );
    }
}
