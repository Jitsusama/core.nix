//! A parked program frozen where it stands, in place of quit, and
//! thawed at its wake.
//!
//! A program that parks has saved all it holds and quits, so a wake
//! starts it anew, which for pi is seconds. Where its holder can, the
//! program asks its node to be frozen once it has said it parks
//! (`<id>.parked`): the node sends the holder the frame
//! [`Said::Freeze`](super::super::said::Said::Freeze), and the holder
//! stops every process of its scope but itself, in a control group
//! made below the scope for as long as they are stopped
//! ([`CHILD`]). The hold is then parked as after a quit, to every
//! reader: its record says `parked` and no `pid`, and names the
//! stopped program in a key of its own, `frozen_pid`. At a wake the
//! holder lets the program run again in place of starting one.
//!
//! All a park keeps is written before the freeze, so the stopped
//! program holds nothing that is not on disk, and ending it at any
//! instant leaves a plain parked hold: its holder ends it where a
//! claim is answered, where another command is named for the wake,
//! and as the hold ends, and anything may end it for the memory it
//! keeps ([`end`]). It is thawed only where what a wake would start
//! is what was to start as it froze ([`Freezing::thawed`]).
//!
//! A holder freezes only in a scope of its own that its service
//! manager says it delegated to it ([`super::delegated`]), and says so
//! in its record's `honours` ([`FREEZE`]): moving processes below a
//! scope that isn't delegated is a write the manager may undo. No process ever runs in the
//! control group below: it is frozen while empty, then filled, and
//! emptied to thaw.

use std::fs;
use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use serde::Deserialize;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::{mpsc, oneshot, watch};

use super::super::journal::How;
use super::super::said::Said;
use super::super::{Held, socket};
use super::record::Record;
use super::{Files, Holding, Resuming, Terminal};

/// The one name of a freeze: what a record's `honours` holds of it.
pub const FREEZE: &str = "freeze";

/// What the holder answers its node once the program is frozen.
pub const FROZEN: &str = "Frozen";

/// The control group made below a hold's scope while its program is
/// frozen.
const CHILD: &str = "frozen";

/// How long the processes of a scope have to be moved and to stop, and
/// those killed to go: the kernel takes a few thousandths of a second.
const WITHIN: Duration = Duration::from_secs(2);

/// How long a node waits for its holder's answer to a freeze.
pub const ANSWERED_WITHIN: Duration = Duration::from_secs(5);

/// Where a holder stops its program and lets it run again.
pub(super) trait Freezer: Send + Sync {
    /// Stops every process of the hold but its holder, the program
    /// `program` among them, leaving none stopped where it fails.
    fn freeze(&self, program: u32) -> io::Result<()>;
    /// Lets what [`Self::freeze`] stopped run again.
    fn thaw(&self) -> io::Result<()>;
    /// Ends what [`Self::freeze`] stopped.
    fn kill(&self) -> io::Result<()>;
}

/// The wait status of a program stopped and not ended, which is how a
/// frozen run is told from one that exited: it has no code and no
/// signal that ended it, so nothing reads it as a quit of any kind.
fn stopped() -> ExitStatus {
    ExitStatus::from_raw(0x137f)
}

/// Says in the journal of `holding` that the run `pid` of `command`
/// ended as `how`, its wait having answered `status`: of every run
/// but one frozen where it stands ([`or_ended`]), which has not
/// ended. Its end is said when it does end ([`dying`], [`thawed`]).
pub(super) fn ended(
    status: ExitStatus,
    holding: &Holding<'_>,
    pid: u32,
    command: &[String],
    how: How,
) {
    if status.stopped_signal().is_none() {
        super::ended(holding, pid, command, how);
    }
}

/// A program frozen where it stands.
struct Frozen {
    /// The process its holder started it as.
    pid: u32,
    /// What a wake was to start as it froze.
    starts: Vec<String>,
}

/// What asks a freeze of the holder's one wait on its program, and the
/// answer's way back.
type Ask = oneshot::Sender<Result<(), String>>;

/// A holder's freezing of its program: where it freezes, what asks it,
/// and the program frozen now.
pub(super) struct Freezing {
    /// Where it stops its program; none where this holder can't.
    freezer: Option<Arc<dyn Freezer>>,
    asks: mpsc::Sender<Ask>,
    asked: tokio::sync::Mutex<mpsc::Receiver<Ask>>,
    frozen: Mutex<Option<Frozen>>,
}

impl Freezing {
    /// The freezing of the hold `id` whose record is at `record`: in
    /// the scope this process runs in, where it is that hold's own and
    /// delegated.
    pub(super) fn beside(record: &Path, id: &str) -> Self {
        let (asks, asked) = mpsc::channel(1);
        Self {
            freezer: freezer(record, id),
            asks,
            asked: tokio::sync::Mutex::new(asked),
            frozen: Mutex::new(None),
        }
    }

    /// Whether this holder freezes, which its record's `honours` says.
    pub(super) fn can(&self) -> bool {
        self.freezer.is_some()
    }

    fn frozen(&self) -> std::sync::MutexGuard<'_, Option<Frozen>> {
        self.frozen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The program frozen now, as its record names it.
    pub(super) fn pid(&self) -> Option<u32> {
        self.frozen().as_ref().map(|frozen| frozen.pid)
    }

    /// Ends the program frozen now, if any, saying `why` on the log of
    /// the hold `id`: all it holds is on disk, so nothing is lost.
    /// Answers whether one was frozen.
    pub(super) fn ends(&self, id: &str, why: &str) -> bool {
        let Some(frozen) = self.frozen().take() else {
            return false;
        };
        let ended = self.freezer.as_ref().map(|freezer| freezer.kill());
        let how = match ended {
            Some(Err(error)) => format!(", which its holder couldn't end: {error}"),
            _ => String::new(),
        };
        said!(
            "hold {id}'s frozen program (pid {}) is ended, {why}{how}",
            frozen.pid
        );
        true
    }
}

/// What a node's [`Said::Freeze`] on a holder's socket is answered,
/// in the answer's own words: [`FROZEN`] once the program of `record`
/// is frozen and its hold parked, or why it isn't. The holder's one
/// wait on its program does the freezing ([`or_ended`]), so a program
/// that isn't running, as one parked or starting, is refused here.
pub(super) async fn asked(record: &Record, terminal: &Terminal) -> String {
    let freezing = &record.freezing;
    if !freezing.can() {
        return "this holder can't freeze its program, so park instead".to_owned();
    }
    if terminal.running.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        return "no program of this hold runs now to freeze, so park instead".to_owned();
    }
    let (answer, answered) = oneshot::channel();
    if freezing.asks.send(answer).await.is_err() {
        return "this holder waits on no program to freeze, so park instead".to_owned();
    }
    match tokio::time::timeout(ANSWERED_WITHIN, answered).await {
        Ok(Ok(Ok(()))) => FROZEN.to_owned(),
        Ok(Ok(Err(why))) => why,
        Ok(Err(_)) | Err(_) => {
            "its holder didn't freeze its program in time, so park instead".to_owned()
        }
    }
}

/// Waits for `child`, the program of `record` running as `command`,
/// to end, answering how; or, where its node asks a freeze meanwhile
/// and it can be frozen, freezes it and answers a status that says
/// stopped ([`stopped`]), on which its holder parks the hold as
/// after a quit. A freeze is made only where the program has said it
/// parks, by the mark at `files.parked`: the mark is what makes any
/// end of the frozen program a park.
pub(super) async fn or_ended(
    child: &mut tokio::process::Child,
    record: &Record,
    files: &Files,
    command: &[String],
) -> io::Result<ExitStatus> {
    let freezing = &record.freezing;
    let mut asked = freezing.asked.lock().await;
    loop {
        let answer = tokio::select! {
            status = child.wait() => return status,
            Some(answer) = asked.recv() => answer,
        };
        let froze = freezes(child.id(), record, files, command);
        let frozen = froze.is_ok();
        // A node that hung up is answered nothing, and the freeze stands.
        let _ = answer.send(froze);
        if frozen {
            return Ok(stopped());
        }
    }
}

/// Freezes the program running as `pid`, or says why not.
fn freezes(
    pid: Option<u32>,
    record: &Record,
    files: &Files,
    command: &[String],
) -> Result<(), String> {
    let freezing = &record.freezing;
    let id = record.kept().held.id.clone();
    let (Some(freezer), Some(pid)) = (&freezing.freezer, pid) else {
        return Err("this holder can't freeze its program, so park instead".to_owned());
    };
    if files.parked.symlink_metadata().is_err() {
        return Err(
            "its program hasn't said it parks, so nothing is frozen: park first".to_owned(),
        );
    }
    // What a wake would start, read and left where it is for the wake.
    let named = [&files.chosen, &files.naming, &files.resuming];
    let [chosen, its_own, resumes] = named.map(|path| super::standing(path));
    let starts = (chosen.or(its_own).or(resumes)).unwrap_or_else(|| command.to_vec());
    if let Err(error) = freezer.freeze(pid) {
        said!("hold {id}'s program couldn't be frozen, so it parks by quitting: {error}");
        return Err(format!(
            "its program couldn't be frozen ({error}), so park instead"
        ));
    }
    *freezing.frozen() = Some(Frozen { pid, starts });
    record.changes(|kept| {
        kept.held.pid = 0;
        kept.held.parked = true;
    });
    said!("hold {id} is parked with its program frozen where it stands");
    Ok(())
}

/// Waits for `waking`, a parked hold's wait for its wake, and
/// meanwhile for `child` to end where it is frozen: a frozen program
/// that dies, or is ended for the memory it keeps, leaves a plain
/// parked hold, which the journal of `holding` says once, as it says
/// any run's end.
pub(super) async fn dying<T>(
    waking: impl Future<Output = T>,
    child: &mut tokio::process::Child,
    holding: &Holding<'_>,
    record: &Record,
    command: &[String],
) -> T {
    let mut watched = record.freezing.pid();
    tokio::pin!(waking);
    loop {
        let status = tokio::select! {
            woke = &mut waking => return woke,
            status = child.wait(), if watched.is_some() => status,
        };
        let pid = watched.take().unwrap_or_default();
        dead(holding, record, command, pid, status.ok());
    }
}

/// Says that the program frozen as `pid` ended as `status` while
/// frozen, and leaves the hold of `record` plain parked.
fn dead(
    holding: &Holding<'_>,
    record: &Record,
    command: &[String],
    pid: u32,
    status: Option<ExitStatus>,
) {
    let freezing = &record.freezing;
    // What it left stopped goes with it, and the group made for them.
    if freezing.frozen().take().is_some()
        && let Some(freezer) = &freezing.freezer
    {
        let _ = freezer.kill();
    }
    if let Some(status) = status {
        super::ended(holding, pid, command, How::of(status));
    }
    said!(
        "hold {}'s frozen program ended while frozen, so it is parked with none",
        holding.id
    );
    record.changes(|_| {});
}

/// Lets the frozen program of `record` run again, as `child`, where a
/// wake is to start `command` and that is what was to start as it
/// froze; answers whether it runs, its `resuming` timed to what it
/// draws next as `drawn` hears it. One that can't be thawed, as where
/// another command is named for the wake or it has ended, is ended,
/// and the holder starts the wake's command as from any park. A
/// thawed program finds its terminal's echo off, as every program
/// started after a hold's first does.
pub(super) async fn thawed(
    child: &mut tokio::process::Child,
    holding: &Holding<'_>,
    (record, terminal): (&Record, &Arc<Terminal>),
    command: &[String],
    resuming: &mut Option<Resuming>,
    drawn: &watch::Receiver<u64>,
) -> bool {
    let freezing = &record.freezing;
    let id = holding.id;
    let Some(frozen) = freezing.frozen().take() else {
        return false;
    };
    let Some(freezer) = &freezing.freezer else {
        return false;
    };
    if let Ok(Some(status)) = child.try_wait() {
        *freezing.frozen() = Some(frozen);
        dead(
            holding,
            record,
            command,
            child.id().unwrap_or_default(),
            Some(status),
        );
        return false;
    }
    let pid = frozen.pid;
    let thaws = if frozen.starts == command {
        freezer.thaw().map_err(|error| error.to_string())
    } else {
        Err("another command is named for its wake".to_owned())
    };
    if let Err(why) = thaws {
        let ended = freezer.kill();
        said!(
            "hold {id}'s frozen program (pid {pid}) is ended and its wake starts anew: {why}{}",
            ended.err().map_or_else(String::new, |error| format!(
                "; and its holder couldn't end it: {error}"
            ))
        );
        if let Ok(status) = child.wait().await {
            super::ended(holding, pid, command, How::of(status));
        }
        return false;
    }
    terminal.runs(pid);
    said!("hold {id}'s frozen program is thawed");
    // Timed as a resume is, to the program's first drawing after.
    if let Some(mut resuming) = resuming.take() {
        resuming.finished("thaw");
        super::times_resume(holding, command, resuming, Some(drawn.clone()));
    }
    // It is told its size anew and draws itself whole: its windows
    // were shown the holder's lines over its last frame, and may have
    // changed their size while it stood stopped. Nothing waits on it.
    let terminal = terminal.clone();
    tokio::spawn(async move { terminal.resize(terminal.size(), true).await });
    true
}

/// The freezer of the hold `id` whose record is at `record`; none
/// where this holder can't freeze.
fn freezer(record: &Path, id: &str) -> Option<Arc<dyn Freezer>> {
    #[cfg(test)]
    if let Some(stood) = stand_in::of(record) {
        return Some(stood);
    }
    let _ = record;
    scope::own(id).filter(|_| super::delegated::by_its_manager(id))
}

/// What a hold's record says of freezing.
#[derive(Deserialize)]
struct Recorded {
    /// Only a holder's own record is taken.
    #[serde(flatten)]
    held: Held,
    /// The marks and asks its holder goes by.
    #[serde(default)]
    honours: Vec<String>,
    /// The program its holder holds frozen.
    #[serde(default)]
    frozen_pid: Option<u32>,
}

/// What the record of the hold `id` in `dir` says of freezing.
fn recorded(dir: &Path, id: &str) -> Option<Recorded> {
    let (record, _) = super::super::read_whole(&dir.join(format!("{id}.json")))?;
    serde_json::from_slice(&record).ok()
}

/// Whether the holder of the hold `id` in `dir` says in its record
/// that it freezes its program when asked. One whose record doesn't,
/// as a holder from before this writes none and one in a scope that
/// isn't delegated, is never asked.
#[must_use]
pub fn honoured(dir: &Path, id: &str) -> bool {
    recorded(dir, id).is_some_and(|said| said.honours.iter().any(|ask| ask == FREEZE))
}

/// The process the hold `id` in `dir` holds frozen, as its record
/// says, where it stands parked.
#[must_use]
pub fn frozen_pid(dir: &Path, id: &str) -> Option<u32> {
    let said = recorded(dir, id)?;
    said.frozen_pid.filter(|_| said.held.parked)
}

/// Asks the holder of the hold `id` in `dir` to freeze its program,
/// as its node does: the frame, first and alone on a connection of
/// its own, and the last line the holder writes there read as its
/// answer, [`FROZEN`] being yes.
///
/// # Errors
///
/// Why the program isn't frozen, in the holder's words where it
/// answered, each ending on what to do in its place.
pub async fn ask(dir: &Path, id: &str) -> Result<(), String> {
    let unanswered = |error: &dyn std::fmt::Display| {
        format!("its holder answered no freeze ({error}), so park instead")
    };
    let asking = async {
        let mut stream = tokio::net::UnixStream::connect(socket(dir, id)).await?;
        stream.write_all(&Said::Freeze.encode()).await?;
        let mut said = Vec::new();
        stream.read_to_end(&mut said).await?;
        io::Result::Ok(said)
    };
    // The holder bounds its own answer; twice that covers a holder
    // that answers at its bound.
    let said = match tokio::time::timeout(ANSWERED_WITHIN * 2, asking).await {
        Ok(Ok(said)) => said,
        Ok(Err(error)) => return Err(unanswered(&error)),
        Err(elapsed) => return Err(unanswered(&elapsed)),
    };
    // What a joining terminal is shown comes first, and is passed over.
    let said = String::from_utf8_lossy(&said);
    let last = said
        .trim_end_matches('\n')
        .rsplit('\n')
        .next()
        .unwrap_or("");
    match last {
        FROZEN => Ok(()),
        why if why.ends_with("instead") || why.ends_with("first") => Err(why.to_owned()),
        _ => Err("its holder answered no freeze, so park instead".to_owned()),
    }
}

/// The line a holder answers a freeze with on its node's connection.
pub(super) fn answer(said: &str) -> Vec<u8> {
    format!("\n{said}\n").into_bytes()
}

/// Ends the program the hold `id` in `dir` holds frozen, by the
/// control group it is stopped in, answering whether one was ended:
/// for whoever ends the hold where its holder was killed, and for
/// its node where the machine needs the memory it keeps. The holder,
/// where it runs, reads the program's end and stands plain parked.
/// Nothing is ended but what stands stopped below that hold's own
/// scope, as the kernel says of the process the record names.
pub fn end(dir: &Path, id: &str) -> bool {
    let Some(pid) = frozen_pid(dir, id) else {
        return false;
    };
    #[cfg(test)]
    if let Some(ended) = stand_in::ended(&dir.join(format!("{id}.json")), pid) {
        return ended;
    }
    scope::end(pid, id)
}

/// A hold that stands parked with its program frozen, as whoever
/// would end it for its memory reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The hold.
    pub id: String,
    /// When its program was frozen, as the kernel dates the group it
    /// stands stopped in; none where the kernel doesn't say.
    pub since: Option<SystemTime>,
    /// The bytes its end would give back ([`keeps`]).
    pub keeps: Option<u64>,
}

/// Each hold kept in `dir` that stands parked with its program
/// frozen, the one frozen longest first, and before it any whose
/// time the kernel doesn't say.
#[must_use]
pub fn standing(dir: &Path) -> Vec<Standing> {
    let parked = super::super::held(dir).into_iter().filter(|one| one.parked);
    let mut frozen: Vec<Standing> = parked.filter_map(|one| stood(dir, one.id)).collect();
    frozen.sort_by(|one, other| (one.since, &one.id).cmp(&(other.since, &other.id)));
    frozen
}

/// The hold `id` in `dir` as one whose record names a program frozen.
fn stood(dir: &Path, id: String) -> Option<Standing> {
    let pid = frozen_pid(dir, &id)?;
    let (since, keeps) = (scope::since(pid, &id), scope::keeps(pid, &id));
    Some(Standing { id, since, keeps })
}

/// Each hold in `dir` whose record names a program frozen and whose
/// holder serves it no longer, as a holder killed outright leaves
/// one that takes no hang-up: no listing of what is held names it,
/// so nothing wakes or ends its program but who asks this ([`end`]).
#[must_use]
pub fn left(dir: &Path) -> Vec<Standing> {
    let records = super::super::records(dir).into_iter();
    let ids = records.filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()));
    let named: Vec<Standing> = ids.filter_map(|id| stood(dir, id)).collect();
    if named.is_empty() {
        return named;
    }
    let held = super::super::held(dir);
    let served = |one: &Standing| held.iter().any(|held| held.id == one.id);
    named.into_iter().filter(|one| !served(one)).collect()
}

/// The bytes of memory the frozen program of the hold `id` in `dir`
/// keeps that its end would give back, as the kernel counts them for
/// the hold's scope; none where nothing is frozen there or the
/// kernel doesn't say.
#[must_use]
pub fn keeps(dir: &Path, id: &str) -> Option<u64> {
    frozen_pid(dir, id).and_then(|pid| scope::keeps(pid, id))
}

#[cfg(target_os = "linux")]
mod scope {
    //! A hold's scope as the kernel shows it: the control group its
    //! holder runs in, and the one below it that holds what is frozen.

    use super::super::delegated::named;
    use super::{
        Arc, CHILD, Duration, Freezer, Instant, Path, PathBuf, SystemTime, WITHIN, fs, io,
    };

    /// Where control groups are mounted.
    const MOUNTED: &str = "/sys/fs/cgroup";

    /// How often what is moved, stopped or killed is looked at again.
    const LOOKS_EVERY: Duration = Duration::from_millis(1);

    /// The scope a holder runs in, its own and delegated.
    struct Scope {
        dir: PathBuf,
    }

    /// The control group the process `pid` is in, as a path where
    /// groups are mounted; none where the kernel doesn't say, or says
    /// a path that climbs.
    fn group_of(pid: &str) -> Option<PathBuf> {
        let said = fs::read_to_string(Path::new("/proc").join(pid).join("cgroup")).ok()?;
        let group = said.lines().find_map(|line| line.strip_prefix("0::/"))?;
        let group = Path::new(group);
        let below =
            (group.components()).all(|part| matches!(part, std::path::Component::Normal(_)));
        below.then(|| Path::new(MOUNTED).join(group))
    }

    /// The freezer of this process, the holder of `id`: none where it
    /// runs in no scope of that hold's own.
    pub(super) fn own(id: &str) -> Option<Arc<dyn Freezer>> {
        let dir = group_of("self")?;
        let its_own = dir.file_name()? == named(id).as_str();
        its_own.then(|| Arc::new(Scope { dir }) as Arc<dyn Freezer>)
    }

    /// The group below the scope of the hold `id` that the process
    /// `pid` stands stopped in; none where it stands anywhere else.
    fn frozen_in(pid: u32, id: &str) -> Option<PathBuf> {
        let child = group_of(&pid.to_string())?;
        let scope = child.parent()?.file_name()?;
        (child.file_name()? == CHILD && scope == named(id).as_str()).then_some(child)
    }

    /// Ends what stands stopped with the process `pid` below the
    /// scope of the hold `id`.
    pub(super) fn end(pid: u32, id: &str) -> bool {
        frozen_in(pid, id).is_some_and(|child| fs::write(child.join("cgroup.kill"), "1").is_ok())
    }

    /// The bytes of memory no file backs that the scope of the hold
    /// `id` keeps, the process `pid` standing stopped below it.
    pub(super) fn keeps(pid: u32, id: &str) -> Option<u64> {
        let scope = frozen_in(pid, id)?.parent()?.to_owned();
        let said = fs::read_to_string(scope.join("memory.stat")).ok()?;
        let anon = said.lines().find_map(|line| line.strip_prefix("anon "))?;
        anon.trim().parse().ok()
    }

    /// When the group the process `pid` stands stopped in, below the
    /// scope of the hold `id`, was made.
    pub(super) fn since(pid: u32, id: &str) -> Option<SystemTime> {
        fs::metadata(frozen_in(pid, id)?).ok()?.modified().ok()
    }

    /// The processes the group at `dir` holds.
    fn processes(dir: &Path) -> io::Result<Vec<u32>> {
        let said = fs::read_to_string(dir.join("cgroup.procs"))?;
        Ok(said.lines().filter_map(|pid| pid.parse().ok()).collect())
    }

    /// Moves every process of `from` but `keep` to `to`, until `from`
    /// holds none other: one started as they are moved is moved at the
    /// next look, and one that has ended since is passed over.
    fn moves(from: &Path, to: &Path, keep: Option<u32>, until: Instant) -> io::Result<()> {
        loop {
            let others = processes(from)?
                .into_iter()
                .filter(|pid| Some(*pid) != keep);
            let mut any = false;
            for pid in others {
                any = true;
                let moved = fs::write(to.join("cgroup.procs"), pid.to_string());
                if let Err(error) = moved
                    && error.raw_os_error() != Some(rustix::io::Errno::SRCH.raw_os_error())
                {
                    return Err(error);
                }
            }
            if !any {
                return Ok(());
            }
            past(until, "its processes didn't all move")?;
        }
    }

    /// An error saying `what` where `until` has passed, after a pause.
    fn past(until: Instant, what: &str) -> io::Result<()> {
        if Instant::now() > until {
            return Err(io::Error::new(io::ErrorKind::TimedOut, what.to_owned()));
        }
        std::thread::sleep(LOOKS_EVERY);
        Ok(())
    }

    impl Scope {
        fn child(&self) -> PathBuf {
            self.dir.join(CHILD)
        }

        /// Fills the frozen group and waits until the kernel says
        /// every process in it has stopped.
        fn fills(&self, until: Instant) -> io::Result<()> {
            let child = self.child();
            fs::write(child.join("cgroup.freeze"), "1")?;
            moves(&self.dir, &child, Some(std::process::id()), until)?;
            loop {
                let said = fs::read_to_string(child.join("cgroup.events"))?;
                if said.lines().any(|line| line == "frozen 1") {
                    return Ok(());
                }
                past(until, "its processes didn't all stop")?;
            }
        }
    }

    impl Freezer for Scope {
        fn freeze(&self, _program: u32) -> io::Result<()> {
            match fs::create_dir(self.child()) {
                Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
                _ => {}
            }
            let filled = self.fills(Instant::now() + WITHIN);
            if filled.is_err() {
                let _ = self.thaw();
            }
            filled
        }

        fn thaw(&self) -> io::Result<()> {
            let child = self.child();
            moves(&child, &self.dir, None, Instant::now() + WITHIN)?;
            fs::remove_dir(child)
        }

        fn kill(&self) -> io::Result<()> {
            let child = self.child();
            match fs::write(child.join("cgroup.kill"), "1") {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                killed => killed?,
            }
            let until = Instant::now() + WITHIN;
            while !processes(&child)?.is_empty() {
                past(until, "what it stopped didn't all end")?;
            }
            fs::remove_dir(child)
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod scope {
    //! No scope is frozen where the kernel has no such control groups.

    use super::{Arc, Freezer, SystemTime};

    pub(super) fn own(_id: &str) -> Option<Arc<dyn Freezer>> {
        None
    }

    pub(super) fn since(_pid: u32, _id: &str) -> Option<SystemTime> {
        None
    }

    pub(super) fn end(_pid: u32, _id: &str) -> bool {
        false
    }

    pub(super) fn keeps(_pid: u32, _id: &str) -> Option<u64> {
        None
    }
}

#[cfg(test)]
pub(crate) mod stand_in {
    //! The freezer a test gives the holder of one record, in place of
    //! a scope no test runs in, and what it has end a frozen program
    //! out of its holder.

    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, LazyLock, Mutex, PoisonError};

    use super::Freezer;

    static GIVEN: LazyLock<Mutex<HashMap<PathBuf, Arc<dyn Freezer>>>> =
        LazyLock::new(Mutex::default);

    /// Gives the holder whose record is at `record` the freezer
    /// `stood`, before that holder starts.
    pub(in super::super) fn give(record: &Path, stood: Arc<dyn Freezer>) {
        GIVEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(record.to_owned(), stood);
    }

    /// What ends the frozen program of a record, out of its holder.
    type Ends = Arc<dyn Fn(u32) -> bool + Send + Sync>;

    static ENDED: LazyLock<Mutex<HashMap<PathBuf, Ends>>> = LazyLock::new(Mutex::default);

    /// Has `ends` asked in place of the kernel wherever the frozen
    /// program of the record at `record` is ended out of its holder.
    pub(crate) fn ends_by(record: &Path, ends: Ends) {
        ENDED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(record.to_owned(), ends);
    }

    /// What [`ends_by`] gave for `record` says of ending `pid`.
    pub(super) fn ended(record: &Path, pid: u32) -> Option<bool> {
        let ended = ENDED.lock().unwrap_or_else(PoisonError::into_inner);
        ended.get(record).map(|ends| ends(pid))
    }

    /// The freezer given for the record at `record`, taken.
    pub(super) fn of(record: &Path) -> Option<Arc<dyn Freezer>> {
        GIVEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(record)
    }
}
