//! The claim a node lays on a parked hold, and how its holder goes
//! by it.
//!
//! A node that is to pack a session where it lies, with no program
//! started, has to know that the session's holder starts nothing
//! while it packs: a parked hold's starts are its holder's own, at a
//! key, its wake file, a steer or, its pi host gone, a pause of its
//! own, so a node that only writes no wake stops none of them. The
//! node lays a mark beside the hold's record, `<id>.claimed`, naming
//! the carry, its run and the process that claims with when that
//! started ([`lay`]), and packs only once the record answers the run
//! ([`answered`]). The mark says too when the claim was made: a time
//! saved for the program that settles the carry, which is given it,
//! and nothing a holder goes by.
//!
//! A holder says in its record, from its first writing, that it goes
//! by such a mark (`honours`), and a node claims no hold whose
//! record doesn't ([`honoured`]). While its program is parked, and
//! only then, a holder that finds a mark whose claimer runs answers
//! it: its record says `claimed`, the run. From then it starts
//! nothing while the mark stands. What comes to wake it is kept, its
//! wake file left where it is, its windows are told once, and it
//! acts on what came once, as the mark goes; where nothing came it
//! stays parked. An end asked of it is taken all the same.
//!
//! No clock lifts a mark: its node takes it away ([`lift`]). A mark
//! whose claimer runs no more is no claim, read when the mark is
//! first found and once more at each wake that reaches the holder
//! under it, never between. A mark that stands and can't be read
//! holds, and is answered by nothing, since it names no run. The
//! holder takes a mark away only with its own record: one left from
//! before its first writing, and the one that stands as it ends.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use super::super::Held;
use super::Shown;
use super::record::Record;

/// The one name of a claim: the extension of its mark, the record's
/// key that answers it, and what a record's `honours` holds.
pub const CLAIMED: &str = "claimed";

/// The most bytes read of a mark: many times what a carry's id and a
/// run's name come to. One longer can't be read, and holds.
const MARK_MOST: u64 = 4096;

/// What every joined window is told once, as what woke its parked
/// program is kept under a claim.
const KEPT_LINE: &[u8] = b"\r\nBeing moved to another machine, so nothing starts it here. \
    What woke it is kept, and starts it here if the move is given up.\r\n";

/// What a mark says: who claims the hold, for what, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// The id of the carry the hold is claimed for.
    pub carry: String,
    /// The name of the run that claims it, which its holder answers.
    pub run: String,
    /// The process that claims it.
    pub pid: u32,
    /// When that process started, as the kernel counts it
    /// ([`crate::receptor::started_at`]).
    pub pid_started: u64,
    /// When the claim was made, an RFC 3339 time off the clock of the
    /// process that made it. None where the mark says none or what
    /// is no string; a string is kept as it stands, a time or not.
    #[serde(default, deserialize_with = "said_at")]
    pub at: Option<String>,
}

/// What a mark says of when its claim was made: the string it holds
/// and none for anything else, so no mark is unread for its time.
/// It is read as any word another program said is
/// ([`crate::heard::word`]), which costs a mark nothing for a word
/// that can't be read at all.
fn said_at<'de, D: serde::Deserializer<'de>>(mark: D) -> Result<Option<String>, D::Error> {
    let said = crate::heard::word(mark)?;
    Ok(said.as_str().map(str::to_owned))
}

impl Claim {
    /// The claim of `run` for `carry` by the process that asks,
    /// made as it asks by that process's clock.
    ///
    /// # Errors
    ///
    /// Where the system doesn't say when this process started: a
    /// claim that names no start is one no holder could hold to its
    /// claimer.
    pub fn of_this_process(carry: &str, run: &str) -> io::Result<Self> {
        let pid = std::process::id();
        let pid_started = crate::receptor::started_at(pid)
            .ok_or_else(|| io::Error::other("this system doesn't say when this process started"))?;
        Ok(Self {
            carry: carry.to_owned(),
            run: run.to_owned(),
            pid,
            pid_started,
            at: Some(jiff::Timestamp::now().to_string()),
        })
    }

    /// Whether its claimer runs: the process it names started when
    /// it says, as whoever asks reads it, so a number another process
    /// has taken since is no claimer.
    #[must_use]
    pub fn lives(&self) -> bool {
        crate::receptor::started_at(self.pid) == Some(self.pid_started)
    }
}

/// The mark of a claim on the hold `id` in `dir`.
#[must_use]
pub fn mark(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.{CLAIMED}"))
}

/// Whether a mark stands on the hold `id` in `dir`, read or not: one
/// look at its name, through no link.
#[must_use]
pub fn stands(dir: &Path, id: &str) -> bool {
    mark(dir, id).symlink_metadata().is_ok()
}

/// The claim the mark on the hold `id` in `dir` says; none where no
/// mark stands or the one that does can't be read.
#[must_use]
pub fn laid(dir: &Path, id: &str) -> Option<Claim> {
    match stood(&mark(dir, id))? {
        Stands::Read(said) => said_by(&said),
        Stands::Unread => None,
    }
}

/// Lays `claim` on the hold `id` in `dir`, over any mark that
/// stands: written whole under another name and renamed in, so a
/// holder reads all of it or none.
///
/// # Errors
///
/// When the mark can't be written or renamed in.
pub fn lay(dir: &Path, id: &str, claim: &Claim) -> io::Result<()> {
    let staged = dir.join(format!(".{id}.{CLAIMED}.tmp"));
    fs::write(
        &staged,
        serde_json::to_vec(claim).map_err(io::Error::other)?,
    )?;
    fs::rename(&staged, mark(dir, id))
}

/// Takes the mark on the hold `id` in `dir` away, answering whether
/// one stood.
///
/// # Errors
///
/// When a mark stands and can't be taken away.
pub fn lift(dir: &Path, id: &str) -> io::Result<bool> {
    match fs::remove_file(mark(dir, id)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// What the record of a hold says of claims.
#[derive(Deserialize)]
struct Said {
    /// Only a holder's own record is taken.
    #[serde(flatten)]
    held: Held,
    /// The marks its holder goes by.
    #[serde(default)]
    honours: Vec<String>,
    /// The run whose claim its holder answers.
    #[serde(default)]
    claimed: Option<String>,
}

/// What the record of the hold `id` in `dir` says of claims, read as
/// [`super::super::recorded`] reads it.
fn said(dir: &Path, id: &str) -> Option<Said> {
    let (record, _) = super::super::read_whole(&dir.join(format!("{id}.json")))?;
    serde_json::from_slice(&record).ok()
}

/// Whether the holder of the hold `id` in `dir` says in its record
/// that it goes by a claim. One whose record doesn't, as a holder
/// from before this writes none, starts its program under any mark,
/// so it is never claimed.
#[must_use]
pub fn honoured(dir: &Path, id: &str) -> bool {
    said(dir, id).is_some_and(|said| said.honours.iter().any(|mark| mark == CLAIMED))
}

/// What a hold's record says of a claim laid on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Its holder answers the claim of this run, and starts nothing
    /// while that run's mark stands. A run other than the one that
    /// asks is an earlier claim's answer, not this one's.
    Run(String),
    /// It stands parked and answers no claim. Its holder may answer
    /// at its next look, or never: one that is starting says parked
    /// until its program runs, and one killed leaves its record.
    Waits,
    /// It answers none and won't while it stands so: its record
    /// isn't there, can't be read, or says its program isn't parked.
    Never,
}

/// What the record of the hold `id` in `dir` says of a claim laid on
/// it.
#[must_use]
pub fn answered(dir: &Path, id: &str) -> Answer {
    match said(dir, id) {
        Some(said) if said.held.parked => said.claimed.map_or(Answer::Waits, Answer::Run),
        _ => Answer::Never,
    }
}

/// What stands where a mark is laid.
#[derive(PartialEq, Eq)]
enum Stands {
    /// What the mark holds, read whole.
    Read(Vec<u8>),
    /// A mark that can't be read.
    Unread,
}

/// What stands at `mark`: nothing; or what it holds, read without
/// waiting, through no link and only from a plain file of at most
/// [`MARK_MOST`] bytes, and unread where it is none of those.
fn stood(mark: &Path) -> Option<Stands> {
    use std::io::Read as _;
    let Ok(file) = super::super::open_small(mark) else {
        return mark.symlink_metadata().is_ok().then_some(Stands::Unread);
    };
    let plain = file.metadata().is_ok_and(|looked| looked.is_file());
    let mut said = Vec::new();
    let read = file.take(MARK_MOST + 1).read_to_end(&mut said);
    let whole = read.is_ok_and(|read| u64::try_from(read).is_ok_and(|read| read <= MARK_MOST));
    Some(if plain && whole {
        Stands::Read(said)
    } else {
        Stands::Unread
    })
}

/// The claim the bytes of a mark say, where they say one.
fn said_by(mark: &[u8]) -> Option<Claim> {
    serde_json::from_slice(mark).ok()
}

/// How a holder judged the mark it last read.
enum Judged {
    /// It holds every start back: the claim of this run, answered in
    /// the record, or, with no run, a mark that can't be read.
    Holds(Option<String>),
    /// Its claimer runs no more, so it is no claim.
    Ended,
}

/// What a watch of the folder of holds hears of one hold's mark.
type Heard = (notify::RecommendedWatcher, mpsc::UnboundedReceiver<()>);

/// A parked holder's reading of the mark on its hold, for one wait.
pub(super) struct Honoured {
    /// Where the mark is laid.
    mark: PathBuf,
    /// What stood as the mark when it was last looked at, and how it
    /// was judged; nothing while no mark stands.
    seen: Option<(Stands, Judged)>,
    /// Whether its windows were told that a wake is kept under the
    /// mark that stands.
    told: bool,
    /// What hears the mark laid, laid again or taken away, where the
    /// system gives a watch; the wait's own look finds it otherwise.
    heard: Option<Heard>,
}

impl Honoured {
    /// The reading of the mark beside `record`, none read yet.
    pub(super) fn beside(record: &Record) -> Self {
        let mark = record.path.with_extension(CLAIMED);
        Self {
            heard: hearing(&mark),
            mark,
            seen: None,
            told: false,
        }
    }

    /// Resolves as the mark is laid, laid again or taken away; never
    /// where the system gave no watch.
    pub(super) async fn moved(&mut self) {
        if let Some((_, heard)) = &mut self.heard
            && heard.recv().await.is_some()
        {
            return;
        }
        std::future::pending::<()>().await;
    }

    /// Looks at the mark, and answers whether it holds back a start
    /// now. A mark found for the first time, or laid again, is judged
    /// by whether its claimer runs; one judged before is judged again
    /// only where `woken` says a wake has just reached the holder, so
    /// a claimer that ended is found out once a wake, and at no other
    /// time. The record of the hold `id` answers the run of a mark
    /// that holds, and no run otherwise.
    pub(super) fn holds(&mut self, record: &Record, id: &str, woken: bool) -> bool {
        let Some(mark) = stood(&self.mark) else {
            self.seen = None;
            self.told = false;
            record.answers(None);
            return false;
        };
        let known = self.seen.as_ref().is_some_and(|(was, _)| *was == mark);
        let judged = match &self.seen {
            Some((_, Judged::Ended)) if known => Judged::Ended,
            Some((_, Judged::Holds(run))) if known && !woken => Judged::Holds(run.clone()),
            _ => judge(&mark, id),
        };
        self.told = self.told && known;
        let holds = match &judged {
            Judged::Holds(run) => {
                record.answers(run.as_deref());
                true
            }
            Judged::Ended => {
                record.answers(None);
                false
            }
        };
        self.seen = Some((mark, judged));
        holds
    }

    /// Tells every joined window, once for a mark, that what woke
    /// the program is kept, and says so on the log of the hold `id`.
    pub(super) fn keeps(&mut self, shown: &Shown, id: &str) {
        if std::mem::replace(&mut self.told, true) {
            return;
        }
        shown.says(KEPT_LINE);
        let claim = match &self.seen {
            Some((_, Judged::Holds(Some(run)))) => format!("its claim by the run {run}"),
            _ => "a claim it can't read".to_owned(),
        };
        said!("hold {id} keeps what woke it under {claim}, and starts nothing until the mark goes");
    }
}

/// Judges what stands as a mark, `mark`: one that can't be read or
/// names no claim holds; one whose claimer runs holds for its run;
/// one whose claimer runs no more is no claim, said on the log of
/// the hold `id`.
fn judge(mark: &Stands, id: &str) -> Judged {
    let claim = match mark {
        Stands::Read(said) => said_by(said),
        Stands::Unread => None,
    };
    let Some(claim) = claim else {
        return Judged::Holds(None);
    };
    if claim.lives() {
        return Judged::Holds(Some(claim.run));
    }
    said!(
        "hold {id}'s claim by the run {} names a process that runs no more (pid {}), so it \
         holds nothing back; its node alone takes the mark away",
        claim.run,
        claim.pid
    );
    Judged::Ended
}

/// A watch of the folder `mark` is laid in that tells only of that
/// mark: its laying, which is a rename in, and its going. None where
/// the system gives no watch.
fn hearing(mark: &Path) -> Option<Heard> {
    use notify::Watcher as _;
    let (folder, name) = (mark.parent()?, mark.file_name()?.to_owned());
    let (tell, heard) = mpsc::unbounded_channel();
    let mut watcher = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
        // A watch that failed or missed events may have missed the
        // mark, so the holder looks.
        let its = event.map_or(true, |event| {
            event.need_rescan()
                || event
                    .paths
                    .iter()
                    .any(|path| path.file_name() == Some(name.as_os_str()))
        });
        if its {
            // The holder stops listening as its wait ends.
            let _ = tell.send(());
        }
    })
    .ok()?;
    watcher
        .watch(folder, notify::RecursiveMode::NonRecursive)
        .ok()?;
    Some((watcher, heard))
}
