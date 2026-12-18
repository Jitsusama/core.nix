//! A run at a commit asked of this node ([`crate::run::at_commit`]):
//! taken, judged, placed, counted and kept as any run is, and forked
//! from one in three places alone. It says its command beside its
//! commit, so it is read as the run of that command before it is
//! judged and written back so where a link carries it on. Whoever
//! asks, it is taken as a strictly fenced agent's. And on the
//! machine that runs it the folder it begins in is none its asker
//! named: the node makes a scratch for the run alone, has the words
//! this machine declares for the repository lay the commit in a
//! folder there ([`crate::repositories`]), and begins the run in
//! that folder, told the scratch around it as its temporary folder.
//!
//! The node runs no git of its own and reads nothing of what was
//! laid. What a run leaves there is kept past its end, for whoever
//! reads what it built, and let go by no clock: as a later run at a
//! commit begins here, those that ended longer ago than
//! [`KEPT`] go, and the oldest past [`KEPT_MOST`].
//!
//! A stranger's run that names no commit is told a scratch made
//! for it alone too, and begins there ([`Shared::strangers_own`]):
//! it began where every run asked from its machine begins, and
//! wrote there, so a later run of the person's own code began
//! beside what it left. Nothing of that scratch is kept: it goes as
//! the run ends, and one a node that stopped left goes as the next
//! stranger's run begins.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::sync::mpsc;

use super::{Shared, refused, temporary_of};
use crate::declared::{Kept, Kind};
use crate::placement::Need;
use crate::run::at_commit::{self, Commit, KEPT, KEPT_MOST, LAID_WITHIN};
use crate::store::Store;
use crate::wire::{By, Ran, Run};
use crate::{repositories, run};

/// What opens the name of a scratch made for a run at a commit, in
/// the quests' scratch: the nanosecond it began follows. No quest's
/// id holds a dot, so none is a quest's scratch.
const SCRATCH: &str = "commit.";

/// What opens the name of a scratch made for a stranger's run that
/// names no commit, the nanosecond it began after it: no quest's id
/// either.
const STRANGERS: &str = "stranger.";

/// The most of the last line the words that lay a commit said that
/// a refusal says after them.
const LAST_SAID: usize = 240;

/// The scratches of the runs at a commit going in this process: none
/// of them is let go, however long its run has gone.
static GOING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// A commit laid here for a run, held until that run ends. Dropping
/// it marks the scratch as its run's end, which is what its keeping
/// is counted from, and lets a later run let it go.
pub(super) struct Laid {
    /// This machine, as the run's last line names it.
    machine: String,
    /// The scratch made for the run.
    scratch: PathBuf,
    /// The folder in it the commit was laid in; none where it was
    /// made for a stranger's run that names no commit, of which
    /// nothing is kept.
    folder: Option<PathBuf>,
}

impl Laid {
    /// Counts the scratch `scratch` as one whose run goes.
    fn going(machine: String, scratch: PathBuf, folder: Option<PathBuf>) -> Self {
        let mut going = GOING.lock().unwrap_or_else(PoisonError::into_inner);
        going.insert(scratch.clone());
        Self {
            machine,
            scratch,
            folder,
        }
    }
}

impl Drop for Laid {
    fn drop(&mut self) {
        if self.folder.is_some() {
            // Its end, where the scratch is still there to keep one.
            let ended = std::fs::File::open(&self.scratch);
            let _ = ended.and_then(|scratch| scratch.set_modified(SystemTime::now()));
        } else {
            gone(&self.scratch);
        }
        let mut going = GOING.lock().unwrap_or_else(PoisonError::into_inner);
        going.remove(&self.scratch);
    }
}

/// Takes away `scratch`, one made for a stranger's run that names
/// no commit, whole; one that can't be is said on the node's log,
/// and goes as a later stranger's run begins.
fn gone(scratch: &Path) {
    match std::fs::remove_dir_all(scratch) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => said!(
            "a stranger's run has ended, but its scratch at {} couldn't be taken away: {error}",
            scratch.display().to_string().escape_debug()
        ),
    }
}

/// Lets go every scratch under `scratch` made for a stranger's run
/// that goes in this process no more, whatever its age: what a node
/// that stopped while one ran left, which no run reads after.
fn strangers_let_go(scratch: &Path) {
    let Ok(held) = std::fs::read_dir(scratch) else {
        return;
    };
    let going = GOING.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let left = |entry: std::fs::DirEntry| {
        let strangers = entry.file_name().to_str()?.starts_with(STRANGERS);
        let path = entry.path();
        (strangers && !going.contains(&path)).then_some(path)
    };
    for path in held.filter_map(|entry| left(entry.ok()?)) {
        gone(&path);
    }
}

/// Lets go what ended runs at a commit laid under `scratch`, as one
/// more begins at `now`: each that ended longer ago than [`KEPT`],
/// and the oldest of the rest until one fewer than [`KEPT_MOST`] are
/// kept, which leaves room for the run that begins. One that can't
/// be removed is said on the node's log and counted again next time.
fn let_go(scratch: &Path, now: SystemTime) {
    let Ok(held) = std::fs::read_dir(scratch) else {
        return;
    };
    let going = GOING.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let ended = |entry: std::fs::DirEntry| {
        let began = entry
            .file_name()
            .to_str()?
            .strip_prefix(SCRATCH)?
            .parse()
            .ok()?;
        let ended = entry.metadata().and_then(|folder| folder.modified()).ok();
        let path = entry.path();
        (!going.contains(&path)).then_some((began, ended, path))
    };
    let mut kept: Vec<(u128, Option<SystemTime>, PathBuf)> =
        held.filter_map(|entry| ended(entry.ok()?)).collect();
    kept.sort();
    let spare = (kept.len() + 1).saturating_sub(KEPT_MOST);
    for (nth, (_, ended, path)) in kept.into_iter().enumerate() {
        let since = ended.and_then(|ended| now.duration_since(ended).ok());
        if nth >= spare && since.is_none_or(|since| since <= KEPT) {
            continue;
        }
        if let Err(error) = std::fs::remove_dir_all(&path) {
            said!(
                "what a run at a commit laid at {} is past its keeping and couldn't be \
                 removed: {error}",
                path.display().to_string().escape_debug()
            );
        }
    }
}

/// The last line of `said`, what the words that lay a commit wrote,
/// as a refusal says it: its last [`LAST_SAID`] characters, escaped
/// so they break no line.
fn last_line(said: &[u8]) -> String {
    let said = String::from_utf8_lossy(said);
    let Some(line) = said.lines().rev().find(|line| !line.trim().is_empty()) else {
        return "nothing".to_owned();
    };
    let line: Vec<char> = line.trim().chars().collect();
    let from = line.len().saturating_sub(LAST_SAID);
    let line: String = line[from..].iter().collect();
    line.escape_debug().to_string()
}

/// Runs `words`, those a machine declares to lay a commit with the
/// commit's id and its folder after them, as an act's are run
/// ([`run::declared`]), to their end or for [`LAID_WITHIN`], which
/// stops them.
///
/// # Errors
///
/// With how they ended where they didn't end well, as
/// [`at_commit::unlaid`] says it after "what it declares to lay one".
async fn lay(words: Vec<String>) -> Result<(), String> {
    let (ran, mut said) = mpsc::channel(run::BACKLOG);
    tokio::spawn(run::declared(words, None, ran));
    let mut last = Vec::new();
    let ending = async {
        loop {
            match said.recv().await {
                Some(Ran::Out(piece) | Ran::Err(piece)) => {
                    last.extend(run::bytes(&piece).unwrap_or_default());
                    // What it says is kept to twice its last line.
                    let spare = last.len().saturating_sub(8 * LAST_SAID);
                    last.drain(..spare);
                }
                Some(Ran::Exited(code)) => return Ok(code),
                Some(Ran::Failed(why)) => return Err(why),
                None => return Err("ended without saying how".to_owned()),
            }
        }
    };
    match tokio::time::timeout(LAID_WITHIN, ending).await {
        Ok(Ok(0)) => Ok(()),
        Ok(Ok(code)) => Err(format!("ended {code}, saying last: {}", last_line(&last))),
        Ok(Err(why)) => Err(format!("didn't run: {why}")),
        // Letting go of what they say stops them.
        Err(_) => Err(format!(
            "hadn't ended after {} seconds, so it was stopped, saying last: {}",
            LAID_WITHIN.as_secs(),
            last_line(&last)
        )),
    }
}

/// Hands on what a run at a commit says, from `said`, and before it
/// says how it ended says on its standard error where what it laid
/// is kept and when that goes ([`at_commit::kept_line`]). It holds
/// `laid` until then, or until its reader lets go, which lets `said`
/// go and so stops the run; any other run's `said` is handed back as
/// it is. Of a stranger's run that names no commit nothing is kept,
/// so no such line is said of it.
pub(super) fn ends(laid: Option<Laid>, mut said: mpsc::Receiver<Ran>) -> mpsc::Receiver<Ran> {
    let Some(laid) = laid else {
        return said;
    };
    let (ran, heard) = mpsc::channel(run::BACKLOG);
    tokio::spawn(async move {
        let handing = async {
            while let Some(next) = said.recv().await {
                if next.ends() {
                    return Some(next);
                }
                ran.send(next).await.ok()?;
            }
            None
        };
        let ended = tokio::select! {
            ended = handing => ended,
            () = ran.closed() => None,
        };
        drop(said);
        let until = jiff::Timestamp::now() + KEPT;
        let kept = laid.folder.as_deref();
        let line = kept.map(|folder| at_commit::kept_line(&laid.machine, folder, until));
        // Its end is marked, and a stranger's own scratch is gone,
        // before its asker reads of it; removing one reads a disk.
        let _ = tokio::task::spawn_blocking(move || drop(laid)).await;
        if let Some(ended) = ended {
            if let Some(line) = line {
                let _ = ran.send(Ran::Err(STANDARD.encode(line))).await;
            }
            let _ = ran.send(ended).await;
        }
    });
    heard
}

/// Makes `asked` what a link carries on, answering whether it is a
/// run at a commit: such a run names its command beside its commit
/// alone again, as it came.
pub(super) fn carried(asked: &mut Run) -> bool {
    let at_commit = asked.commit.is_some();
    if at_commit {
        asked.command.clear();
    }
    at_commit
}

/// What `said`, a run at a commit asked of `machine` over a link,
/// says, as its asker hears it: all of it as it comes, but for the
/// one refusal a node from before the word makes of it, said as
/// what it is ([`at_commit::older`]).
pub(super) fn heard_from(said: mpsc::Receiver<Ran>, machine: &str) -> mpsc::Receiver<Ran> {
    let older = at_commit::older(&format!("{machine}'s"));
    super::acted::heard_from(said, machine, older, ())
}

/// Keeps in a run's record `started` the commit `asked` runs at,
/// where it runs at one, on each machine it crosses: its repository
/// and its id, its command being kept as any run's is. And that it
/// is a stranger's, where it says so.
pub(super) fn noted(asked: &Run, started: &mut serde_json::Value) {
    if let Some(commit) = asked.commit.as_deref() {
        started["commit"] = serde_json::json!({"repository": commit.repository, "id": commit.id});
    }
    if asked.stranger.is_strangers() {
        started["stranger"] = serde_json::json!(true);
    }
}

/// How `asked`, taken as `by` whoever asked it, is fenced: a run at
/// a commit as a strictly fenced agent's, whoever asks, since what a
/// commit holds is whatever was pushed there, and a stranger's run
/// ([`run::stranger`]) so too; any other as it was taken. Who asked it stays who the node judged, so the one judge
/// of what leaves a machine is asked of them: the person's own run
/// at a commit is no session's words, and a session's goes where a
/// run of that session's would ([`Shared::run_may_leave`]).
pub(super) fn fenced(asked: &Run, by: By) -> By {
    if asked.commit.is_some() || asked.stranger.is_strangers() {
        By::Agent(Kind::Strict)
    } else {
        by
    }
}

impl<S: Store> Shared<S> {
    /// Runs `asked`, a run at a commit, as [`Self::run`] runs any
    /// other, once it is read as the run of the command it names
    /// beside its commit ([`Self::commit_taken`]).
    pub(super) async fn at_commit(
        &self,
        mut asked: Run,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        (self.commit_taken(&mut asked)).inspect_err(|why| refused(why))?;
        let running = self.run_placed(asked, None).await;
        running.map_err(at_commit::strictly)
    }

    /// Reads `asked`, a run at a commit, as the run of the command
    /// its commit names, which is then fenced strictly whoever asks
    /// it ([`fenced`]).
    ///
    /// # Errors
    ///
    /// Before anything is judged or laid: when it says more than its
    /// commit or names no command there ([`at_commit::says_more`]),
    /// when its repository's name or its commit's id is in no shape,
    /// and when, asked here, it names no machine or several, since
    /// it is never placed. One a link's end hands on runs where that
    /// end pinned it, as any run it hands on does.
    fn commit_taken(&self, asked: &mut Run) -> Result<(), String> {
        if let Some(more) = at_commit::says_more(asked) {
            return Err(at_commit::said_more(more));
        }
        let Some(commit) = asked.commit.as_deref() else {
            return Ok(());
        };
        if !(at_commit::named(&commit.repository) && at_commit::whole(&commit.id)) {
            return Err(at_commit::unshaped(&self.machine));
        }
        let named = |need: &&Need| matches!(need, Need::Machine(_));
        if asked.from.is_none() && asked.work.needs.iter().filter(named).count() != 1 {
            return Err(at_commit::names_no_one_machine());
        }
        asked.command.clone_from(&commit.command);
        Ok(())
    }

    /// The temporary folder a run `asked` here as `by` is told, as
    /// [`Self::temporary`] says it of any run but one at a commit.
    /// Such a run is told a scratch made for it alone, where this
    /// machine lays its commit first: it then names the folder laid,
    /// as its record `started` keeps, and what this answers beside
    /// the scratch is held until the run ends ([`ends`]). One a
    /// worker machine `beside` asked is laid so too, in a scratch of
    /// its own and never the one of the quest it names, and enters
    /// the folder laid or nothing ([`super::run_beside::strays`]).
    /// Where the repository is one others push to, `asked` is a
    /// stranger's run from here on, whatever it said. A stranger's
    /// run that names no commit is told a scratch made for it alone
    /// too, held as a commit laid is ([`Self::strangers_own`]), and
    /// begins there whatever folder it named.
    ///
    /// # Errors
    ///
    /// Of a run at a commit, in words that name this machine first:
    /// when this
    /// machine declares no such repository or keeps no scratch, and
    /// when the commit isn't laid, nothing of it left behind; and
    /// before anything is laid, when it is a stranger's run and
    /// this machine takes no words for one
    /// ([`Self::strangers_launcher`]). Of a stranger's run that
    /// names none, when this machine takes no words for one or
    /// keeps no scratch.
    pub(super) async fn laid_or_told(
        &self,
        by: By,
        asked: &mut Run,
        beside: bool,
        started: &mut serde_json::Value,
    ) -> Result<(Option<PathBuf>, Option<Laid>), String> {
        let Some(commit) = asked.commit.as_deref().cloned() else {
            if asked.stranger.is_strangers() {
                let own = (self.strangers_own(asked)).await;
                let (temporary, own) = own.inspect_err(|why| refused(why))?;
                // It begins there whatever folder it named, as one
                // at a commit begins in the folder laid.
                started["folder"] = serde_json::json!(temporary);
                started["temporary"] = serde_json::json!(temporary);
                asked.folder = None;
                return Ok((Some(temporary), Some(own)));
            }
            let told = self.temporary(by, asked, beside, started).await;
            return Ok((told, None));
        };
        let laid = (self.lays(&commit, asked)).await;
        let (temporary, laid) = laid.inspect_err(|why| refused(why))?;
        started["folder"] = serde_json::json!(laid.folder);
        started["temporary"] = serde_json::json!(temporary);
        asked.folder.clone_from(&laid.folder);
        Ok((Some(temporary), Some(laid)))
    }

    /// Makes a scratch for `asked` alone, a stranger's run that
    /// names no commit, answering its temporary folder, which the
    /// run is told and begins in, and what holds the scratch until
    /// the run ends, when all of it goes. Scratches a node that
    /// stopped left of such runs go first ([`strangers_let_go`]).
    ///
    /// # Errors
    ///
    /// Before anything is made, when this machine takes no words
    /// for a stranger's run ([`Self::strangers_launcher`]); and
    /// when it keeps no scratch ([`run::stranger::no_scratch`]) or
    /// the folder can't be made, nothing of it left behind.
    async fn strangers_own(&self, asked: &Run) -> Result<(PathBuf, Laid), String> {
        let machine = self.machine.clone();
        self.strangers_launcher(asked.from.as_deref().unwrap_or(&machine))?;
        let scratch = self.scratch.clone();
        let scratch = scratch.ok_or_else(|| run::stranger::no_scratch(&machine))?;
        let own = format!("{STRANGERS}{}", jiff::Timestamp::now().as_nanosecond());
        let whose = machine.clone();
        let made = tokio::task::spawn_blocking(move || {
            strangers_let_go(&scratch);
            // Counted as going before it is there, so no other run
            // beginning lets it go; dropped where it can't be made.
            let held = Laid::going(whose, scratch.join(&own), None);
            temporary_of(&scratch, &own).map(|temporary| (temporary, held))
        });
        // Why is kept to what a laying's last line is.
        let unmade = |why: &dyn std::fmt::Display| {
            run::stranger::unmade(&machine, &last_line(why.to_string().as_bytes()))
        };
        (made.await)
            .map_err(|error| unmade(&error))?
            .map_err(|why| unmade(&why))
    }

    /// Lays `commit` here in a scratch made for its run, answering
    /// that scratch's temporary folder and what holds the commit
    /// laid, in a folder there named for its repository. Ended runs'
    /// scratches past their keeping are let go first ([`let_go`]).
    /// It marks `asked` a stranger's run where the repository is one
    /// others push to, and lays nothing for a stranger's run this
    /// machine has no words for.
    async fn lays(&self, commit: &Commit, asked: &mut Run) -> Result<(PathBuf, Laid), String> {
        let machine = &self.machine;
        let (name, id) = (commit.repository.as_str(), commit.id.as_str());
        let declarers = &self.runs.declarers;
        let declared = repositories::asked(&self.declared, name, declarers, machine)?;
        if declared.others_push == Kept::Yes {
            asked.stranger = run::stranger::Whose::Strangers;
        }
        if asked.stranger.is_strangers() {
            self.strangers_launcher(asked.from.as_deref().unwrap_or(machine))?;
        }
        let scratch = self.scratch.clone();
        let scratch = scratch.ok_or_else(|| at_commit::no_scratch(machine))?;
        let own = format!("{SCRATCH}{}", jiff::Timestamp::now().as_nanosecond());
        let (whose, repository) = (machine.clone(), name.to_owned());
        let made = tokio::task::spawn_blocking(move || {
            let_go(&scratch, SystemTime::now());
            let folder = scratch.join(&own);
            let laid = |temporary: &PathBuf| Some(temporary.join(repository));
            let held = |temporary: &PathBuf| Laid::going(whose, folder, laid(temporary));
            temporary_of(&scratch, &own).map(|temporary| (held(&temporary), temporary))
        });
        let unmade = |why: &dyn std::fmt::Display| {
            at_commit::unlaid(machine, (name, id), &format!("had no scratch made: {why}"))
        };
        let (laid, temporary) = (made.await)
            .map_err(|error| unmade(&error))?
            .map_err(|why| unmade(&why))?;
        let mut words = declared.lays;
        let folder = laid.folder.clone().unwrap_or_default();
        words.extend([id.to_owned(), folder.to_string_lossy().into_owned()]);
        let how = match lay(words).await {
            Ok(()) if folder.is_dir() => return Ok((temporary, laid)),
            Ok(()) => "ended well and laid no folder".to_owned(),
            Err(how) => how,
        };
        // Nothing ran there, so nothing of it is kept.
        let _ = tokio::fs::remove_dir_all(&laid.scratch).await;
        Err(at_commit::unlaid(machine, (name, id), &how))
    }
}
