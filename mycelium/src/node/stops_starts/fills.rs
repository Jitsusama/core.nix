//! How an armed node fills a machine it started, so that a session
//! may be started there with no road from home: once the machine
//! comes up, it runs the program a third file of root's names, at
//! [`FILLS_AT`], with the machine's name and no word more
//! ([`Filling`]). No such file, and the node fills nothing.
//!
//! A machine stopped keeps its disks and loses what it held in
//! memory, the sign-ins a session there needs among them. What
//! lays those on it again is a program of whoever keeps the
//! machines, and it is this node that knows the second a machine
//! it started is up: so each start that ends well waits for the
//! machine's link and then runs that program once.
//!
//! The machine's name is the one the node asked started, from its
//! own record of what it stopped or root's file, and never a word
//! a link said. It has come up once the node's own store says a
//! link with that name was let in at the start or after, by a key
//! or a dial that proved the name ([`linked_since`]): a link let
//! in on its hello's word alone could be any end's, and runs
//! nothing. The program is run as the node's user, given
//! [`FILLED_WITHIN`], and its end is told the node's log and kept
//! as a line of the day's file. A machine whose link is never let
//! in inside [`LINKED_WITHIN`] is left unfilled, which is kept too.
//!
//! Nothing is tried again: a machine left unfilled says what it
//! lacks in its own record, and whoever keeps the machines fills
//! it.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::acts::Acting;
use super::armed::{self, ARMED, May};
use super::empties::{last_words, program_of};
use super::keep_as;
use crate::store::Store;

/// Where the file that says how a node fills a machine lies.
pub(super) const FILLS_AT: &str = "/etc/mycelium/fills";

/// The word on that file's first line.
pub(super) const FILLS: &str = "fills";

/// How long the program is given: five minutes, six times what it
/// took at its slowest on the night it was first run.
pub(super) const FILLED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// How long a machine started is waited for to link: ten minutes,
/// as long as a start counts against the next.
pub(super) const LINKED_WITHIN: Duration = Duration::from_secs(10 * 60);

/// How often the store is asked whether the machine linked.
const LINK_READ_EVERY: Duration = Duration::from_secs(1);

/// How long after a filling of a machine ended, however it ended,
/// before that machine is filled again.
pub(super) const FILLED_AGAIN_AFTER: Duration = Duration::from_secs(2 * 60);

/// Stands in for what an armed node keeps of its fillings between
/// its looks: nothing yet, since only a start it asked fills.
#[derive(Debug, Default, Clone)]
pub(super) struct Fills;

impl Fills {
    /// Stands in for laying the machines a look names to fill.
    pub(super) fn named(&self, _names: Option<Vec<String>>) {}

    /// Stands in for what the log is told of a file not taken.
    pub(super) fn untaken(&self, _why: Option<String>) -> Option<String> {
        None
    }
}

/// Stands in for the one turn a node's fillings take.
#[derive(Debug)]
pub(super) struct Turn;

/// What the file at [`FILLS_AT`] says.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Filling {
    /// No file: the node fills nothing.
    Off,
    /// A file that isn't taken, and why: the node fills nothing.
    Untaken(String),
    /// The program that fills.
    On(PathBuf),
}

/// What the file at `file` says, taken only as root's.
pub(super) fn filling(file: &Path) -> Filling {
    filling_as(file, armed::ROOT)
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder, as the file that arms a node is
/// ([`armed::text_of`]), and read as the file that says how a node
/// empties is.
pub(super) fn filling_as(file: &Path, owner: u32) -> Filling {
    match armed::text_of(file, owner) {
        Ok(None) => Filling::Off,
        Ok(Some(text)) => program_of(&text, FILLS).map_or_else(Filling::Untaken, Filling::On),
        Err(why) => Filling::Untaken(why),
    }
}

/// How the filling of a machine ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Given {
    /// The program ended well.
    Filled,
    /// No link with the machine that proved its name was let in
    /// inside [`LINKED_WITHIN`] of its start: no program was run.
    Unlinked,
    /// The program ended otherwise, or not at all: the code it ended
    /// with, none where it was ended, and its last words.
    Unfilled {
        /// The code it ended with.
        code: Option<i32>,
        /// Its last words.
        said: String,
    },
}

impl Given {
    /// What the node's log is told of `machine`'s filling.
    fn said(&self, machine: &str) -> String {
        match self {
            Self::Filled => format!(
                "filled {machine}, which it started: its link with it stood again and the \
                 program root's file names ended well"
            ),
            Self::Unlinked => format!(
                "left {machine}, which it started, unfilled: no link with it that proved \
                 its name was let in within {}s of its start",
                LINKED_WITHIN.as_secs()
            ),
            Self::Unfilled { code, said } => format!(
                "left {machine}, which it started, unfilled: the program root's file names \
                 ended {}: {}",
                code.map_or_else(|| "by no code".to_owned(), |code| format!("at {code}")),
                said.escape_debug()
            ),
        }
    }
}

/// Whether `store` says a link with `machine` was let in at `since`
/// or after, in milliseconds since the epoch, and not on its hello's
/// word alone: a key its link came in by proved the name, or this
/// node's dial held it to one.
pub(super) fn linked_since(store: &impl Store, machine: &str, since: i64) -> bool {
    let Some(let_in) = store.admitted_at(machine) else {
        return false;
    };
    let by_word = (store.let_in_by_word_at(machine)).is_some_and(|at| at >= let_in);
    let_in >= since && !by_word
}

/// Runs `program` with `machine`'s name alone.
async fn run(program: &Path, machine: &str) -> Result<(), (Option<i32>, String)> {
    let mut command = tokio::process::Command::new(program);
    command
        .arg(machine)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(FILLED_WITHIN, command.output())
        .await
        .map_err(|_| {
            let within = FILLED_WITHIN.as_secs();
            (None, format!("it said nothing within {within}s"))
        })?
        .map_err(|error| (None, format!("it couldn't run: {error}")))?;
    if ran.status.success() {
        return Ok(());
    }
    let mut said = String::from_utf8_lossy(&ran.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&ran.stderr));
    Err((ran.status.code(), last_words(&said)))
}

impl<S: Store> Shared<S> {
    /// Stands in for the machines a look names to fill: none yet.
    pub(super) async fn to_fill(&self, _may: &May) -> Vec<String> {
        Vec::new()
    }

    /// Stands in for the machines whose link's let-in is due a
    /// filling: none yet, as before.
    pub(super) fn due_to_fill(&self, _fills: &Fills, _now: Instant) -> Option<(Turn, Vec<String>)> {
        None
    }

    /// Stands in for the filling of each machine due: nothing yet.
    pub(super) async fn fills_each(
        &self,
        _with: Filling,
        _due: Vec<String>,
        _held: (Acting, Turn),
        _folder: &Path,
    ) {
    }

    /// Fills `machine`, which this node asked started at `since`, in
    /// milliseconds since the epoch, by what root's file says now
    /// ([`Self::fills_by`]), its line kept in `folder`.
    pub(super) async fn fills_started(self, machine: String, since: i64, folder: PathBuf) {
        let read = tokio::task::spawn_blocking(|| filling(Path::new(FILLS_AT)));
        let with = read
            .await
            .unwrap_or_else(|error| Filling::Untaken(error.to_string()));
        self.fills_by(with, (&machine, since), folder).await;
    }

    /// Fills `machine`, asked started at `since`, as root's file
    /// says `with`: waits until its link is let in
    /// ([`Self::links_within`]), runs the program with its name
    /// alone, tells the node's log how that ended and keeps it as a
    /// line of the day's file in `folder`. No file runs and keeps
    /// nothing, and one not taken tells the log why.
    pub(super) async fn fills_by(
        &self,
        with: Filling,
        (machine, since): (&str, i64),
        folder: PathBuf,
    ) {
        let program = match with {
            Filling::Off => return,
            Filling::Untaken(why) => {
                said!("fills no machine it starts: the file at {FILLS_AT} isn't taken: {why}");
                return;
            }
            Filling::On(program) => program,
        };
        let ended = if self.links_within(machine, since).await {
            match run(&program, machine).await {
                Ok(()) => Given::Filled,
                Err((code, said)) => Given::Unfilled { code, said },
            }
        } else {
            Given::Unlinked
        };
        said!("{}", ended.said(machine));
        let at = Timestamp::now().to_string();
        let line = serde_json::json!({
            "at": at,
            "machine": self.machine,
            "word": ARMED,
            "fill": machine,
            "ended": ended,
        });
        let kept = tokio::task::spawn_blocking(move || keep_as(&folder, &at, &line))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()));
        match kept {
            Ok(true) => {}
            Ok(false) => said!("a line of a filling isn't kept: its day's file is full"),
            Err(error) => said!("a line of a filling isn't kept: {error}"),
        }
    }

    /// Whether a link with `machine` that proved its name is let in
    /// at `since` or after ([`linked_since`]), asked of the store
    /// each [`LINK_READ_EVERY`] for [`LINKED_WITHIN`] at the most.
    async fn links_within(&self, machine: &str, since: i64) -> bool {
        let until = Instant::now() + LINKED_WITHIN;
        loop {
            if linked_since(&self.store, machine, since) {
                return true;
            }
            if Instant::now() >= until {
                return false;
            }
            tokio::time::sleep(LINK_READ_EVERY).await;
        }
    }
}
