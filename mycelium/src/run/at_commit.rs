//! A run at a commit: its machine lays a commit of a repository it
//! declares in a folder made for the run, and the command runs
//! there. The person: "we need to support running
//! commands across machines connected to the mycelium". A run found
//! on the far machine only what that machine already held, so a
//! check of a change ran there only once somebody had carried the
//! change over by another road.
//!
//! Its ask names the repository by the name the machine declares it
//! under ([`crate::repositories`]) and the commit by its whole id,
//! and carries its command beside them ([`Commit`]): it names none
//! of its own. A node from before the word reads past it and is left
//! a run that names no command, which every node refuses before
//! anything runs ([`super::fed::NAMES_NO_COMMAND`]), where one that
//! read the command would run it with no commit laid.
//!
//! Where the commit is fetched from is the machine's own word, never
//! the asker's, and a node runs no git of its own: it runs the words
//! its machine declares for the repository. Whoever asks, the
//! command runs as a strictly fenced agent's, since what a commit
//! holds is whatever was pushed there. The run is never placed: it
//! runs on the one machine it names or nowhere.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::acts::TELLS;
use crate::placement::Work;
use crate::wire::Run;

/// How long the words a machine declares to lay a commit have to
/// end: they dial wherever the repository is fetched from, and a
/// run's asker waits on them with no word of how they go.
pub const LAID_WITHIN: Duration = Duration::from_secs(300);

/// How long past its run's end what a run at a commit laid is kept
/// on its machine, for whoever reads what the run left there.
pub const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

/// How many ended runs at a commit a machine keeps what was laid
/// for, the oldest let go first.
pub const KEPT_MOST: usize = 8;

/// The most letters a repository's name holds, as an act's does.
pub const NAME_MOST: usize = crate::acts::NAME_MOST;

/// The ask that runs at a commit, as a refusal an ask mends ends.
const ASKED_AS: &str = "`mycelium run --need machine=MACHINE --commit REPOSITORY@ID -- COMMAND`";

/// The commit a run runs at ([`Run::commit`]), and the command it
/// runs there. Any other word is refused, the whole run with it: one
/// read past might change what is laid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    /// The repository, by the name the machine that runs it declares
    /// it under ([`named`]).
    pub repository: String,
    /// The commit's whole id ([`whole`]).
    pub id: String,
    /// The command and its arguments, run in the folder laid.
    pub command: Vec<String>,
}

/// The commit a run asked through a worker socket runs at: its
/// repository and its id, as a [`Commit`] says them. The command
/// stays beside it in that ask, which a node from before the word
/// refuses whole for the key it doesn't know, so none there runs the
/// command with no commit laid. Any other word is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct At {
    /// The repository, as [`Commit::repository`].
    pub repository: String,
    /// The commit's whole id, as [`Commit::id`].
    pub id: String,
}

impl At {
    /// Whether a machine lays a commit by these: a name a repository
    /// goes by ([`named`]) and a commit's whole id ([`whole`]).
    #[must_use]
    pub fn shaped(&self) -> bool {
        named(&self.repository) && whole(&self.id)
    }

    /// The run of `command` for `work` at this commit, as the node's
    /// own socket takes one: its command beside its commit.
    #[must_use]
    pub fn run(self, work: Work, command: Vec<String>) -> Run {
        let Self { repository, id } = self;
        Run {
            commit: Some(Box::new(Commit {
                repository,
                id,
                command,
            })),
            ..super::asked(work, None, Vec::new())
        }
    }
}

/// What refuses an ask through a worker socket that names an act and
/// a commit too: neither is asked, since which was meant is not the
/// node's to choose. It ends with the ask that works.
pub const BESIDE_AN_ACT: &str = "an act runs the words its machine declares, at no commit: \
                                 this ask names a commit too, so nothing is asked; ask the \
                                 act by its name alone, as `mycelium act NAME --on MACHINE`";

/// The command `run` runs: the one beside its commit where it runs
/// at one, and else its own.
#[must_use]
pub fn command(run: &Run) -> &[String] {
    let at_commit = run.commit.as_deref().map(|commit| &commit.command);
    at_commit.unwrap_or(&run.command)
}

/// Whether `name` is one a repository goes by: one to [`NAME_MOST`]
/// letters, digits, dashes and underscores. The folder its commit is
/// laid in is named by it, and it is said in refusals and kept in
/// records, so it is never a path and breaks no line.
#[must_use]
pub fn named(name: &str) -> bool {
    let letter = |one: u8| one.is_ascii_alphanumeric() || matches!(one, b'-' | b'_');
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(letter)
}

/// Whether `id` is a commit's whole id: 40 or 64 small hex digits. A
/// shorter one, a branch or a tag names whatever its repository
/// holds when it is fetched, and a run at one would say nothing of
/// what it ran.
#[must_use]
pub fn whole(id: &str) -> bool {
    let digit = |one: u8| one.is_ascii_digit() || (b'a'..=b'f').contains(&one);
    matches!(id.len(), 40 | 64) && id.bytes().all(digit)
}

/// A run of `command` for `work` at the commit `at` names, as
/// `--commit` takes it: a repository's name, `@`, and the commit's
/// id. Whether its machine declares the repository, and whether the
/// two are in shape, is for that machine's node to say, which names
/// itself as it does.
///
/// # Errors
///
/// When `at` holds no `@`, in the words that refuse it.
pub fn asked(work: Work, at: &str, command: Vec<String>) -> Result<Run, String> {
    Ok(typed(at)?.run(work, command))
}

/// The commit `at` names, as `--commit` takes it.
///
/// # Errors
///
/// When `at` holds no `@`, in the words that refuse it.
fn typed(at: &str) -> Result<At, String> {
    let Some((repository, id)) = at.rsplit_once('@') else {
        return Err(format!(
            "--commit names a repository and a commit of it, and this names no commit, so \
             nothing was asked: ask it as {ASKED_AS}"
        ));
    };
    let (repository, id) = (repository.to_owned(), id.to_owned());
    Ok(At { repository, id })
}

/// A run of `command` on `machine` at the commit `at` names, as a
/// worker machine's session asks one of its worker socket: the
/// machine, the commit and the command, and nothing else of a run.
///
/// # Errors
///
/// When `at` holds no `@`, in the words that refuse it.
pub fn asked_below(
    machine: &str,
    at: &str,
    command: &[String],
) -> Result<serde_json::Value, String> {
    let commit = typed(at)?;
    Ok(serde_json::json!({"on": machine, "commit": commit, "command": command}))
}

/// What `asked`, a run at a commit, says beside its commit that no
/// such run does, or lacks: none where it says its commit alone.
#[must_use]
pub fn says_more(asked: &Run) -> Option<&'static str> {
    let command = asked.commit.as_deref().map(|commit| &commit.command);
    if !asked.command.is_empty() {
        Some("names a command of its own too")
    } else if asked.folder.is_some() {
        Some("names a folder too")
    } else if asked.act.is_some() {
        Some("says it is an act too")
    } else if asked.fed.is_some() {
        Some("says it is fed its asker's input too")
    } else if command.is_some_and(Vec::is_empty) {
        Some("names no command to run there")
    } else {
        None
    }
}

/// What refuses a run at a commit that says `more` than one does
/// ([`says_more`]): which was meant is not the node's to choose.
#[must_use]
pub fn said_more(more: &str) -> String {
    format!(
        "a run at a commit names its commit and the command it runs there, and this one \
         {more}, so nothing was laid and nothing ran: ask it as {ASKED_AS}"
    )
}

/// What `machine` refuses a run at a commit with whose repository is
/// no name one goes by ([`named`]) or whose id isn't whole
/// ([`whole`]). Neither is said back, since either may hold anything.
#[must_use]
pub fn unshaped(machine: &str) -> String {
    format!(
        "{machine} lays a commit only by the name it declares its repository under, one to \
         {NAME_MOST} letters, digits, dashes and underscores, and the commit's whole id, 40 \
         or 64 small hex digits, and this ask names another, so nothing was laid and \
         nothing ran: ask it as {ASKED_AS}, its id as `git rev-parse HEAD` says one"
    )
}

/// What refuses a run at a commit that names no machine, or several:
/// it is never placed.
#[must_use]
pub fn names_no_one_machine() -> String {
    format!(
        "a run at a commit names the one machine it runs on, and this ask names none or \
         several, so nothing was laid and nothing ran: ask it as {ASKED_AS}"
    )
}

/// What an asker reads where `whose` node, as `this machine's` or
/// `osprey's`, refused a run at a commit as one naming no command:
/// it is from before the word. No ask mends that, so it says what
/// would, whose that is to bring about and who is told.
#[must_use]
pub fn older(whose: &str) -> String {
    format!(
        "{whose} node is from before a run at a commit, so nothing ran there. What mends it \
         is a build of mycelium there that lays one, which is for whoever keeps that \
         machine to bring about. No ask runs at a commit there until then: {TELLS}"
    )
}

/// Why the node sent a run at a commit nowhere, as `mycelium run
/// --commit` says it: `why`, its own words, but where they are those
/// of a node from before the word ([`older`]).
#[must_use]
pub fn refused(why: String) -> String {
    if why == super::fed::NAMES_NO_COMMAND {
        older("this machine's")
    } else {
        why
    }
}

/// What `machine` refuses a run at a commit with where it keeps no
/// scratch to lay one in.
#[must_use]
pub fn no_scratch(machine: &str) -> String {
    format!(
        "{machine} keeps no scratch to lay a commit in, so nothing was laid and nothing \
         ran. What mends it is {machine}'s node being told where its hyphae's scratch is, \
         which is for whoever keeps {machine} to bring about. No ask runs at a commit \
         there until then: {TELLS}"
    )
}

/// What `machine` refuses a run at the commit `id` of `repository`
/// with where the words it declares to lay one didn't: `how` they
/// ended. An id its repository doesn't hold ends them so, which its
/// asker mends; anything else is the machine's.
#[must_use]
pub fn unlaid(machine: &str, (repository, id): (&str, &str), how: &str) -> String {
    format!(
        "{machine} couldn't lay commit {id} of {repository}, so nothing ran: what it \
         declares to lay one {how}. Where {repository} holds no such commit, ask again \
         with the id of one it holds; where it holds this one, what mends it is \
         {machine}'s configuration, or its reach to where it fetches from, which is for \
         whoever keeps {machine} to bring about: {TELLS}"
    )
}

/// The line a run at a commit ends on, on its standard error: where
/// `machine` keeps what it laid, `folder`, and when that goes, which
/// is as a later such run begins there and never by a clock: once
/// that run begins after `until`, or with [`KEPT_MOST`] later ones
/// kept.
#[must_use]
pub fn kept_line(machine: &str, folder: &std::path::Path, until: jiff::Timestamp) -> String {
    format!(
        "{machine} keeps what this run left at {}: it goes as the next run at a commit \
         begins there after {until}, or sooner once {KEPT_MOST} later ones are kept\n",
        folder.display()
    )
}

/// `why`, a refusal of a run at a commit for the fence it asks as,
/// said behind what makes it ask so: every such run is taken as a
/// strictly fenced agent's, the person's own too, who would else
/// read that they ask as an agent.
#[must_use]
pub fn strictly(why: String) -> String {
    if why.starts_with("this asks as ") {
        format!("a run at a commit is taken as a strictly fenced agent's, whoever asks it: {why}")
    } else {
        why
    }
}
