//! A fixed word of `pi-carry` run here for another machine's node,
//! as a session's own account runs and in its fence, never as the
//! node's.
//!
//! What such a word reads and writes is a session's: a scratch a
//! session on another machine packed, laid where the session that
//! arrives must read, write and rename it. Run as the node's own
//! account it would lay folders that account owns, and handle a
//! session's bytes above every fence. So it goes through the words
//! this machine declares for a run in the session's fence
//! ([`crate::declared::launcher`]), as a run asked of this machine
//! does, then the login shell, and is told the hypha's scratch as
//! its temporary folder, which is how a fence's launcher knows the
//! one scratch it may write. It is told no session: none of that id
//! stands here.
//!
//! The word's own arguments are a fixed list its caller builds from
//! names it has bounded, so nothing an asker says is read as an
//! option. Nothing bounds how long it runs: its caller waits for its
//! end, and letting go of what this answers stops it.

use std::path::PathBuf;

use tokio::sync::mpsc;

use super::super::{Shared, Untold, counts_here, temporary_for};
use crate::carry::{PI_CARRY, shown};
use crate::declared::{self, Kind};
use crate::run;
use crate::store::Store;
use crate::wire::{By, Ran};

/// The most of what a fixed word writes to its standard output that
/// is kept: its answer is one line, and a program that writes more
/// has the rest read and let go.
const OUT_MOST: usize = 64 * 1024;

/// The most characters of one line a fixed word says beside its
/// answer that the log says.
const BESIDE_MOST: usize = 480;

/// A fixed word to run: what follows `pi-carry`, and whose it is.
pub(in crate::node) struct Word<'a> {
    /// The words after the program, each from a name its caller
    /// bounded.
    pub words: Vec<String>,
    /// The fence the session it is run for runs in, or will.
    pub fence: Kind,
    /// The hypha whose scratch it works in.
    pub quest: &'a str,
    /// The machine whose node asks it, which that hypha is shared
    /// with; or none for a word run for a session that stands on
    /// this machine, whose hypha is held as one asked here. That the
    /// session stands here is its caller's to have read: nothing
    /// here looks at a session.
    pub from: Option<&'a str>,
    /// The word's own name, as `ahead`, and the session it is run
    /// for, which the log names its lines by.
    pub named: (&'a str, &'a str),
}

/// How a fixed word ended: the code it exited with, 128 and the
/// signal's number where a signal ended it, and what it wrote to its
/// standard output, [`OUT_MOST`] bytes of it at the most.
pub(in crate::node) struct Ended {
    /// What it exited with.
    pub code: i32,
    /// What it wrote.
    pub out: Vec<u8>,
}

/// Why a fixed word ran nothing.
pub(in crate::node) enum Unrun {
    /// This machine runs nothing in the fence asked, and why.
    NoFence(String),
    /// The hypha isn't one this machine may write the scratch of for
    /// the machine that asks, and why.
    NoScratch(String),
    /// It couldn't start, or its run was lost, and why.
    Unstarted(String),
}

impl<S: Store> Shared<S> {
    /// The fence a word run for `session`, which the asking machine
    /// says runs in `said`, goes in here: `said`, raised to what this
    /// node's own book of starts says of that session where it says
    /// any, and to the agent fence where sessions here run as an
    /// account of their own, as a start is raised
    /// ([`super::super::placed`]): no launcher else drops it to that
    /// account.
    pub(in crate::node) fn fence_here(&self, session: &str, said: Kind) -> Kind {
        let sessions = self.lock().state.sessions();
        let booked = self.starts.fence_of(session, &self.machine, &sessions);
        let fence = booked.map_or(said, |booked| booked.max(said));
        if self.starts_apart {
            fence.max(Kind::Fence)
        } else {
            fence
        }
    }

    /// Runs `pi-carry` with `word`'s words to its end, as a session
    /// in its fence runs here, and answers how it ended. What it
    /// says beside its answer goes to the node's log, a line each.
    ///
    /// It goes through the launcher this machine declares for that
    /// fence, and bare only for the person's own session, one in no
    /// fence on a machine whose sessions run as the node's account.
    /// Its temporary folder is the `tmp` of the hypha's scratch here,
    /// which is had only for a hypha shared with the machine that
    /// asks, or one asked here where no machine does
    /// ([`counts_here`]).
    pub(in crate::node) async fn runs_fixed(&self, word: Word<'_>) -> Result<Ended, Unrun> {
        let by = if word.fence == Kind::None {
            By::Person
        } else {
            By::Agent(word.fence)
        };
        let launcher = match by {
            By::Person => Vec::new(),
            By::Agent(kind) => declared::launcher(&self.declared, kind, &self.runs.declarers)
                .map_err(Unrun::NoFence)?,
        };
        let temporary = self.scratch_for(by, word.quest, word.from).await?;
        let folder = match &temporary {
            Some(temporary) => temporary.clone(),
            None => std::env::home_dir()
                .ok_or_else(|| Unrun::Unstarted("this machine has no home to run in".into()))?,
        };
        let program = (self.settles.as_ref()).map_or_else(
            || PathBuf::from(PI_CARRY),
            |settles| settles.program().into(),
        );
        let mut command = vec![program.display().to_string()];
        command.extend(word.words);
        let words = run::words(
            launcher,
            &self.realm,
            self.kit(),
            command,
            run::Shell::Login,
        );
        let (ran, mut said) = mpsc::channel(run::BACKLOG);
        let told = (None, temporary);
        let running = tokio::spawn(run::here_without(words, folder, told, by, &[], true, ran));
        let (mut out, mut beside) = (Vec::new(), Vec::new());
        let mut ended = None;
        while let Some(piece) = said.recv().await {
            match piece {
                Ran::Out(piece) => {
                    let piece = run::bytes(&piece).unwrap_or_default();
                    let more = OUT_MOST.saturating_sub(out.len());
                    out.extend(piece.into_iter().take(more));
                }
                Ran::Err(piece) => {
                    beside.extend(run::bytes(&piece).unwrap_or_default());
                    said_beside(&mut beside, word.named, false);
                }
                Ran::Exited(code) => {
                    let out = std::mem::take(&mut out);
                    ended = Some(Ok(Ended { code, out }));
                }
                Ran::Failed(why) => ended = Some(Err(Unrun::Unstarted(why))),
            }
            if ended.is_some() {
                break;
            }
        }
        said_beside(&mut beside, word.named, true);
        // Its run has said its last, so this only takes its task in.
        let _ = running.await;
        ended.unwrap_or_else(|| Err(Unrun::Unstarted("its run ended saying nothing".into())))
    }

    /// The temporary folder a word run as `by` for `quest` is told:
    /// the `tmp` of that hypha's scratch for an agent's, made where
    /// it isn't yet, and none for the person's, which keeps the
    /// node's own. Either way only for a hypha shared here with
    /// `from`, or one asked here where that is none.
    async fn scratch_for(
        &self,
        by: By,
        quest: &str,
        from: Option<&str>,
    ) -> Result<Option<PathBuf>, Unrun> {
        let (scratch, shares) = (self.scratch.clone(), self.shares.clone());
        let (quest, from) = (quest.to_owned(), from.map(str::to_owned));
        let told = tokio::task::spawn_blocking(move || {
            let far = from.as_deref().map(|far| (far, false));
            if by == By::Person {
                return counts_here(shares.as_deref(), far, &quest)
                    .map(|()| None)
                    .map_err(Untold::Quest);
            }
            temporary_for(scratch.as_deref(), shares.as_deref(), far, &quest).map(Some)
        });
        match told.await {
            Ok(Ok(temporary)) => Ok(temporary),
            Ok(Err(Untold::Quest(why) | Untold::Folder(why))) => Err(Unrun::NoScratch(why)),
            Err(error) => Err(Unrun::NoScratch(format!(
                "its scratch couldn't be checked: {error}"
            ))),
        }
    }
}

/// Says in the log each whole line of `beside`, what the fixed word
/// `named`, by its name and its session, wrote to its standard
/// error, and takes it out; with `last`, what is left too, a line
/// that never ended. Each is said with no control character as
/// itself, cut to [`BESIDE_MOST`] characters.
fn said_beside(beside: &mut Vec<u8>, named: (&str, &str), last: bool) {
    while let Some(end) = beside.iter().position(|byte| *byte == b'\n') {
        let line: Vec<u8> = beside.drain(..=end).collect();
        say_beside(&line[..end], named);
    }
    if last && !beside.is_empty() {
        say_beside(&std::mem::take(beside), named);
    }
}

/// Says one `line` the fixed word `named` said beside its answer.
fn say_beside(line: &[u8], (word, session): (&str, &str)) {
    let line = shown(&String::from_utf8_lossy(line));
    let line: String = line.chars().take(BESIDE_MOST).collect();
    said!(
        "{PI_CARRY} {word} of {} says: {line}",
        session.escape_debug()
    );
}
