//! How an armed node fills a machine as its link is let in, so that
//! a session may be started there with no road from home: at each
//! let-in of the machine's link it runs the program a third file of
//! root's names, at [`FILLS_AT`], with the machine's name and no
//! word more ([`Filling`]). No such file, and the node fills
//! nothing.
//!
//! A machine that boots keeps its disks and loses what it held in
//! memory, the sign-ins a session there needs among them, whoever
//! booted it: a start this node asked, a start by a hand, a make,
//! a restart from inside. What lays those on it again is a program
//! of whoever keeps the machines, and the one thing every boot
//! ends in is the machine's link let in again, which this node's
//! own store knows. So the node whose look is the one to act reads
//! its store, at each look and each reading between two, for the
//! let-in of each machine it fills ([`Shared::to_fill`]): those
//! root's arming file names, the makes of its own book, those
//! a file of root's names to be filled and nothing else
//! ([`super::fills_too`]) and those it started itself by the mark
//! root's file names and dials still ([`super::marked`]), and no
//! other, whatever name a link says.
//!
//! A let-in counts where the store says a link with that name was
//! let in since this node began, by a key or a dial that proved
//! the name ([`let_in`]): a link let in on its hello's word alone
//! could be any end's, and runs nothing, and one from before this
//! run says nothing of a boot since. Each let-in is filled once,
//! one machine at a time for the whole node, the first let in
//! first ([`Fills`]): a node that starts again lets every link in
//! inside seconds, and runs one program after another for them. A
//! machine let in anew while it waits is filled once, for its
//! newest let-in. None is filled again inside
//! [`FILLED_AGAIN_AFTER`] of its last filling's end, however that
//! ended, so a link that comes and goes runs the program no
//! oftener: its let-in waits those out. And none is while this
//! node asks its stop.
//!
//! The program is run as the node's user, given [`FILLED_WITHIN`],
//! and its end is told the node's log and kept as a line of the
//! day's file. One that ends badly is run again only at the
//! machine's next let-in: a machine left unfilled says what it
//! lacks in its own record, and whoever keeps the machines fills
//! it.
//!
//! A start this node asked ends in a let-in as any boot does, and
//! is filled by that. What the start alone can say is that no link
//! came: a machine whose link is never let in inside
//! [`LINKED_WITHIN`] of its start is kept as left unfilled
//! ([`Shared::fills_started`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::acts::Acting;
use super::armed::{self, ARMED, May};
use super::empties::{Hands, last_words, program_of};
use super::fills_too::FILLS_TOO_AT;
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
/// before that machine is filled again: two minutes, longer than a
/// link that comes and goes takes to be let in anew, and no longer
/// than a machine that truly booted again can wait for its
/// sign-ins.
pub(super) const FILLED_AGAIN_AFTER: Duration = Duration::from_secs(2 * 60);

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
                "filled {machine}: a link with it that proved its name was let in and the \
                 program root's file names ended well"
            ),
            Self::Unlinked => format!(
                "left {machine}, which it started, unfilled: no link with it that proved \
                 its name was let in within {}s of its start",
                LINKED_WITHIN.as_secs()
            ),
            Self::Unfilled { code, said } => format!(
                "left {machine} unfilled, though a link with it that proved its name was \
                 let in: the program root's file names ended {}: {}",
                code.map_or_else(|| "by no code".to_owned(), |code| format!("at {code}")),
                said.escape_debug()
            ),
        }
    }
}

/// When `store` says a link with `machine` was last let in, in
/// milliseconds since the epoch, where that was at `since` or after
/// and not on its hello's word alone: a key its link came in by
/// proved the name, or this node's dial held it to one.
pub(super) fn let_in(store: &impl Store, machine: &str, since: i64) -> Option<i64> {
    let let_in = store.admitted_at(machine)?;
    let by_word = (store.let_in_by_word_at(machine)).is_some_and(|at| at >= let_in);
    (let_in >= since && !by_word).then_some(let_in)
}

/// Whether `store` says a link with `machine` that proved its name
/// was let in at `since` or after ([`let_in`]).
pub(super) fn linked_since(store: &impl Store, machine: &str, since: i64) -> bool {
    let_in(store, machine, since).is_some()
}

/// What an armed node keeps of its fillings between its looks, in
/// memory alone: a node that starts again fills each machine at
/// its link's next let-in, which its own start brings.
#[derive(Debug, Default, Clone)]
pub(super) struct Fills(Arc<Mutex<Turns>>);

/// The machines a node fills, whether a turn is out, and what each
/// machine was last filled for.
#[derive(Debug, Default)]
struct Turns {
    /// The machines its last look named to fill, none while it
    /// isn't the one to act.
    named: Option<Vec<String>>,
    /// The machines it started by a mark and dials still, filled
    /// beside those named.
    marked: Vec<String>,
    /// Whether a turn is out, so no other begins.
    out: bool,
    /// What each machine was last filled for.
    last: BTreeMap<String, Last>,
    /// Why root's file wasn't taken, as the log was last told.
    untaken: Option<String>,
    /// Why the file that names more machines to fill wasn't taken,
    /// as the log was last told.
    untaken_too: Option<String>,
}

/// Keeps in `told` why a file isn't taken, `why`, none where it is
/// taken or there is none, answering the reason where it differs
/// from the one told last.
fn told_anew(told: &mut Option<String>, why: Option<String>) -> Option<String> {
    let anew = why.clone().filter(|why| told.as_ref() != Some(why));
    *told = why;
    anew
}

/// The let-in a machine was last filled for, or passed over at,
/// and when the program last run for it ended, if one was.
#[derive(Debug, Clone, Copy)]
struct Last {
    let_in: i64,
    ended: Option<Instant>,
}

/// The one turn a node's fillings take, out until it is dropped.
#[derive(Debug)]
pub(super) struct Turn(Fills);

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.held().out = false;
    }
}

impl Fills {
    /// What it keeps, held.
    fn held(&self) -> MutexGuard<'_, Turns> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lays the machines a look names to fill, `names`, none where
    /// the node isn't the one to act: what it kept of a machine
    /// named no more is let go.
    pub(super) fn named(&self, names: Option<Vec<String>>) {
        let mut kept = self.held();
        if let Some(names) = &names {
            let marked = std::mem::take(&mut kept.marked);
            (kept.last).retain(|machine, _| names.contains(machine) || marked.contains(machine));
            kept.marked = marked;
        }
        kept.named = names;
    }

    /// Lays the machines the node started by a mark and dials
    /// still, `names`, which it fills beside those a look names
    /// for as long as it is the one to act.
    pub(super) fn marked(&self, names: Vec<String>) {
        self.held().marked = names;
    }

    /// Lays the machines a look names to fill, `names`, where a file
    /// that names some of them wasn't taken at this look: what it
    /// kept of a machine named no more stays, since the file taken
    /// again may name that machine at the next look, which is then
    /// filled no second time for a let-in it was filled for.
    pub(super) fn named_short(&self, names: Vec<String>) {
        self.held().named = Some(names);
    }

    /// What the node's log is told of the file that names more
    /// machines to fill ([`FILLS_TOO_AT`]) where it isn't taken for
    /// `why`, none where it is taken or there is none: said where
    /// the reason differs from the one last told.
    pub(super) fn untaken_too(&self, why: Option<String>) -> Option<String> {
        let why = told_anew(&mut self.held().untaken_too, why)?;
        Some(format!(
            "fills no machine beside those it may stop: the file at {FILLS_TOO_AT} isn't \
             taken: {why}"
        ))
    }

    /// The machines to read the let-ins of: those named and those
    /// started by a mark, each once, none while a turn is out or
    /// the node isn't the one to act.
    fn read(&self) -> Option<Vec<String>> {
        let kept = self.held();
        let mut names = kept.named.clone().filter(|_| !kept.out)?;
        let more = kept.marked.iter().filter(|one| !names.contains(one));
        names.extend(more.cloned().collect::<Vec<_>>());
        Some(names)
    }

    /// Begins a turn over the machines of `let_ins` due a filling
    /// as of `now`, the first let in first and by name within a
    /// millisecond: each whose let-in is newer than the one it was
    /// last filled for and whose last filling ended
    /// [`FILLED_AGAIN_AFTER`] ago or more. None where none is due
    /// or a turn is out.
    fn turn(&self, mut let_ins: Vec<(i64, String)>, now: Instant) -> Option<(Turn, Vec<String>)> {
        let mut kept = self.held();
        let waited = |ended: Instant| now.saturating_duration_since(ended) >= FILLED_AGAIN_AFTER;
        let due = |last: &Last, at: i64| at > last.let_in && last.ended.is_none_or(waited);
        let_ins.retain(|(at, machine)| kept.last.get(machine).is_none_or(|last| due(last, *at)));
        if kept.out || let_ins.is_empty() {
            return None;
        }
        kept.out = true;
        let_ins.sort_unstable();
        let due = let_ins.into_iter().map(|(_, machine)| machine).collect();
        Some((Turn(self.clone()), due))
    }

    /// Keeps that `machine`'s let-in at `at` is filled or passed
    /// over, answering false where one as new was before.
    fn takes(&self, machine: &str, at: i64) -> bool {
        let mut kept = self.held();
        let ended = match kept.last.get(machine) {
            Some(last) if last.let_in >= at => return false,
            Some(last) => last.ended,
            None => None,
        };
        let last = Last { let_in: at, ended };
        kept.last.insert(machine.to_owned(), last);
        true
    }

    /// Keeps that the program run for `machine` ended at `now`.
    fn ended(&self, machine: &str, now: Instant) {
        if let Some(last) = self.held().last.get_mut(machine) {
            last.ended = Some(now);
        }
    }

    /// Whether the node's last look was the one to act.
    fn acts(&self) -> bool {
        self.held().named.is_some()
    }

    /// What the node's log is told of root's file where it isn't
    /// taken for `why`, none where it is taken or there is none:
    /// said where the reason differs from the one last told.
    pub(super) fn untaken(&self, why: Option<String>) -> Option<String> {
        let why = told_anew(&mut self.held().untaken, why)?;
        Some(format!(
            "fills no machine as its link is let in: the file at {FILLS_AT} isn't \
             taken: {why}"
        ))
    }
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

/// What root's file at [`FILLS_AT`] says now.
async fn said_now() -> Filling {
    tokio::task::spawn_blocking(|| filling(Path::new(FILLS_AT)))
        .await
        .unwrap_or_else(|error| Filling::Untaken(error.to_string()))
}

impl<S: Store> Shared<S> {
    /// The machines a look names to fill, by name: those the arming
    /// file names, `may`, the makes this node's own book holds
    /// standing and those root's other file names to be filled and
    /// nothing else, `too` ([`super::fills_too`]), its own machine
    /// never. A book that can't be read adds none.
    pub(super) async fn to_fill(&self, may: &May, too: &[String]) -> Vec<String> {
        let book = self.book.clone();
        let standing = tokio::task::spawn_blocking(move || book.standing()).await;
        let made = standing.ok().and_then(Result::ok).unwrap_or_default().made;
        let mut names: Vec<String> = (may.keys().cloned())
            .chain(made.into_iter().map(|made| made.machine))
            .chain(too.iter().cloned())
            .filter(|one| *one != self.machine)
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// What a look lays of the node's fillings: the machines it
    /// names to fill ([`Self::to_fill`]) where it was armed and the
    /// one to act, for the machines it `may` stop and those root's
    /// file at [`FILLS_TOO_AT`] names at this look, and none where
    /// it wasn't, that file unread, so a turn that is out ends
    /// before its next machine ([`Self::names_by`]). Where it names
    /// any, the fillings due are begun ([`Self::fills_let_in`]).
    pub(super) async fn fills_named(&self, acting: Option<&May>, hands: &Hands, folder: &Path) {
        let too = (Path::new(FILLS_TOO_AT), armed::ROOT);
        if self.names_by(acting, too, &hands.filling).await {
            self.fills_let_in(hands, folder);
        }
    }

    /// Begins the fillings due at a look, or at a reading between
    /// two, of a node whose last look was the one to act: one turn
    /// over each machine named whose link's let-in is due one
    /// ([`Self::due_to_fill`]), by what root's file says as the
    /// turn begins. It is begun here and ends by itself, its lines
    /// kept in `folder`. The machines the node started by a mark
    /// are laid beside those named first ([`Self::fills_marked`]).
    pub(super) fn fills_let_in(&self, hands: &Hands, folder: &Path) {
        self.fills_marked(hands);
        let Some((turn, due)) = self.due_to_fill(&hands.filling, Instant::now()) else {
            return;
        };
        let (this, held) = (self.clone(), (hands.stopping.clone(), turn));
        let folder = folder.to_owned();
        tokio::spawn(async move {
            let with = said_now().await;
            this.fills_each(with, due, held, &folder).await;
        });
    }

    /// Lays the machines the node started by a mark and dials
    /// still beside those its last look named to fill
    /// ([`Fills::marked`]), its own machine never among them, so
    /// one started since that look is filled at its link's let-in
    /// and not a look later.
    pub(super) fn fills_marked(&self, hands: &Hands) {
        let mut marked = hands.starting.marking.to_fill();
        marked.retain(|one| *one != self.machine);
        hands.filling.marked(marked);
    }

    /// The machines due a filling as of `now`, the first let in
    /// first, with the one turn their fillings take: each machine
    /// `fills` names whose link the store says was let in since
    /// this node began, by a key or a dial that proved the name
    /// ([`let_in`]), later than the let-in it was last filled for
    /// and [`FILLED_AGAIN_AFTER`] or more after its last filling
    /// ended. None where none is due, a turn is out, or the node's
    /// last look wasn't the one to act.
    pub(super) fn due_to_fill(&self, fills: &Fills, now: Instant) -> Option<(Turn, Vec<String>)> {
        let let_ins = (fills.read()?.into_iter())
            .filter_map(|one| Some((let_in(&self.store, &one, self.run.began)?, one)))
            .collect();
        fills.turn(let_ins, now)
    }

    /// Fills each machine of `due`, one after the other, as root's
    /// file says `with`, for as long as the node's look is the one
    /// to act: each for its link's newest let-in, as the store says
    /// it then, by the program run with its name alone, its end
    /// told the node's log and kept as a line of the day's file in
    /// `folder`. A machine whose stop this node asks (`stopping`)
    /// is filled by nothing, which the log is told, and with no
    /// file taken none is: each such let-in is passed over, and
    /// the machine is filled at its link's next let-in. A file not
    /// taken
    /// tells the log why, once. The turn is out until this ends.
    pub(super) async fn fills_each(
        &self,
        with: Filling,
        due: Vec<String>,
        (stopping, turn): (Acting, Turn),
        folder: &Path,
    ) {
        let fills = &turn.0;
        let (program, why) = match with {
            Filling::Off => (None, None),
            Filling::Untaken(why) => (None, Some(why)),
            Filling::On(program) => (Some(program), None),
        };
        if let Some(said) = fills.untaken(why) {
            said!("{said}");
        }
        for machine in due {
            if !fills.acts() {
                break;
            }
            let newest = let_in(&self.store, &machine, self.run.began);
            if !newest.is_some_and(|at| fills.takes(&machine, at)) {
                continue;
            }
            let Some(program) = &program else {
                continue;
            };
            if stopping.asks(&machine) {
                said!(
                    "runs no program for {machine} at this let-in of its link: this node \
                     asks its stop"
                );
                continue;
            }
            let ended = match run(program, &machine).await {
                Ok(()) => Given::Filled,
                Err((code, said)) => Given::Unfilled { code, said },
            };
            fills.ended(&machine, Instant::now());
            self.keeps_filled(&machine, ended, folder.to_owned()).await;
        }
    }

    /// Tells the node's log how `machine`'s filling `ended` and
    /// keeps it as a line of the day's file in `folder`.
    async fn keeps_filled(&self, machine: &str, ended: Given, folder: PathBuf) {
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

    /// Waits for the link of `machine`, which this node asked
    /// started at `since`, in milliseconds since the epoch, by what
    /// root's file says now ([`Self::fills_by`]), its line kept in
    /// `folder`.
    pub(super) async fn fills_started(self, machine: String, since: i64, folder: PathBuf) {
        let with = said_now().await;
        self.fills_by(with, (&machine, since), folder).await;
    }

    /// The part of a filling that is a start's alone, of `machine`,
    /// asked started at `since`, as root's file says `with`: where
    /// it names a program, waits until the machine's link is let in
    /// ([`Self::links_within`]) and runs nothing, since that let-in
    /// is filled as any is ([`Self::fills_each`]); where none comes,
    /// tells the node's log and keeps as a line of the day's file
    /// in `folder` that the machine is left unfilled. No file, or
    /// one not taken, waits for nothing and keeps nothing.
    pub(super) async fn fills_by(
        &self,
        with: Filling,
        (machine, since): (&str, i64),
        folder: PathBuf,
    ) {
        let Filling::On(_program) = with else {
            return;
        };
        if !self.links_within(machine, since).await {
            self.keeps_filled(machine, Given::Unlinked, folder).await;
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
