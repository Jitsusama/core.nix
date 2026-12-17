//! The looks a node takes at its sessions' processes, each held to
//! a bound.
//!
//! Who owns a session, which fence it shows and which hold it runs
//! in are read off the machine's processes and the folder of its
//! sessions' logs, on a thread of the node's own for work that
//! blocks. Such a read may never end: of a process the kernel won't
//! tell of, or of a folder on a disk that stopped answering. Waited
//! on with no bound, one such look held its ask for good, and each
//! ask after it kept one more thread.
//!
//! So each look goes by [`Looks`]. An ask waits [`ANSWERS_WITHIN`]
//! for its look, a place for it and its answer both, and is then
//! refused saying so. No more than [`AT_ONCE`] looks are out at
//! once, and a look given up on keeps its place among them until it
//! answers, since nothing ends a thread at its read. Once every
//! place is kept by a look given up on, one begun would only wait
//! behind them, so an ask is refused at once. The log says the
//! first look given up on, that every place is so kept, and, at the
//! first look begun once none is out, that all have answered. It
//! counts the asks turned away as no place came to them, said at
//! the first and as the count doubles, which is what there is to
//! judge [`AT_ONCE`] by.
//! Nothing here asks a look again: whoever was refused does.
//!
//! A refusal is of two kinds ([`Refused`]). The look's own word is
//! handed on as it is. The node's own why is told an ask with when
//! asking again works after it ([`Looks::answered`]), and is told
//! without that where nobody asked, as in a line of the log
//! ([`Looks::answered_or_why`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;

use super::{Shared, asker};
use crate::acts::TELLS;
use crate::store::Store;

/// The most looks out at once: a machine whose looks stopped
/// answering loses this many threads to them and no more. Chosen,
/// with nothing measured of how many asks a node is asked at once:
/// a look that answers gives its place back as it does, so asks
/// past this many wait behind looks that are answering.
const AT_ONCE: usize = 8;

/// The longest an ask waits for its look: a place among
/// [`AT_ONCE`], and the look's answer. Chosen, with no slow disk
/// measured: long past a look that answers at all, and short
/// enough that whoever asked is still there to read why. Longer
/// under test, where a machine kept busy by the tests beside it
/// must fail no look that would answer.
const ANSWERS_WITHIN: Duration = answers_within(cfg!(test));

/// What [`ANSWERS_WITHIN`] is in a build that is `tested`, and in
/// one that isn't, which is the one a node runs.
const fn answers_within(tested: bool) -> Duration {
    Duration::from_secs(if tested { 120 } else { 10 })
}

/// How often at most the machine's processes are looked through for the
/// fences its sessions show, as their presences change: each look reads
/// below each pi where the kernel tells a process's children, and every
/// process's status where it doesn't, and presences change many times a
/// second.
const FENCES_SEEN_EVERY: Duration = Duration::from_secs(2);

/// What the log is told of a look given up on, after how it was.
const KEEPS: &str = "it keeps its thread until it answers, as each look given up on does";

/// A look out: what it was asked for, and whether its ask gave up
/// on it.
struct Out {
    what: String,
    left: bool,
}

/// The looks out, and what the log was told of them.
#[derive(Default)]
struct Kept {
    /// The number the next look goes by.
    next: u64,
    out: BTreeMap<u64, Out>,
    /// Whether the log was told of a look given up on, and not yet
    /// that all have answered.
    said: bool,
    /// How many asks were turned away as no place came to them.
    turned_away: u64,
}

impl Kept {
    /// How many looks given up on are still out.
    fn left(&self) -> usize {
        self.out.values().filter(|out| out.left).count()
    }
}

/// The looks one node takes at its sessions' processes.
pub(super) struct Looks {
    /// The machine whose node takes them, for its words.
    machine: String,
    /// A place for each look out, kept until its thread ends.
    places: Arc<Semaphore>,
    kept: Arc<Mutex<Kept>>,
}

/// A look's place, given back as its thread ends, however it ends.
struct Place {
    kept: Arc<Mutex<Kept>>,
    id: u64,
    _among: Option<OwnedSemaphorePermit>,
}

impl Drop for Place {
    fn drop(&mut self) {
        locked(&self.kept).out.remove(&self.id);
    }
}

/// An ask waiting on its look until `by`. One that stops waiting
/// while its look is out has given up on it: past its bound, or
/// sooner where the ask itself was let go, as one whose asker hung
/// up is.
struct Waiting<'a> {
    looks: &'a Looks,
    id: u64,
    by: Instant,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.looks.given_up_on(self.id, Instant::now() >= self.by);
    }
}

/// Why a look handed no answer up, in the two kinds that are told
/// apart: one is the look's to say and the other the node's.
enum Refused {
    /// The look's own word: what it refused with, or that its
    /// thread ended before it answered.
    Look(String),
    /// The node's own why, after what couldn't be told: that it
    /// began no look, that no place came to it, or that it waits
    /// for it no longer.
    Node(String),
}

/// That `what` couldn't be told, and `why`: how every refusal of a
/// look opens, the look's own word apart.
fn untold(what: &str, why: impl std::fmt::Display) -> String {
    format!("{what} couldn't be told: {why}")
}

/// How a look waited `within` for was left, as the log says it.
fn gave_none(within: Duration) -> String {
    format!("gave no answer within {} s", within.as_secs())
}

/// Why an ask's own look, one of those `machine` takes, is waited
/// for no longer, having been waited `within` for.
fn unanswered(machine: &str, within: Duration) -> String {
    format!(
        "the look {machine} takes at its sessions' processes {} and is waited for no longer",
        gave_none(within)
    )
}

/// Why an ask's look was never begun on `machine`, though places
/// may come free: none came to it in the `within` it waited,
/// whether no look answered or each place a look gave back went to
/// an ask ahead.
fn none_free(machine: &str, within: Duration) -> String {
    format!(
        "{machine} had {AT_ONCE} looks at its sessions' processes out, its most at once, and \
         no place among them came to this ask within {} s",
        within.as_secs()
    )
}

/// What `kept` holds, whatever a thread that held it did.
fn locked(kept: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    kept.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Looks {
    /// The looks of the node on `machine`, none out.
    pub(super) fn on(machine: &str) -> Self {
        Self {
            machine: machine.to_owned(),
            places: Arc::new(Semaphore::new(AT_ONCE)),
            kept: Arc::default(),
        }
    }

    /// What `look` answers, asked for `what`, on a thread of its
    /// own, by the bounds this module says.
    ///
    /// # Errors
    ///
    /// What `look` refused with; and that `what` couldn't be told,
    /// with why and when asking again works, where the look gave no
    /// answer within [`ANSWERS_WITHIN`], found no place within it,
    /// or was not begun since every place is kept by a look given
    /// up on.
    pub(super) async fn answered<T, L>(&self, what: &str, look: L) -> Result<T, String>
    where
        T: Send + 'static,
        L: FnOnce() -> Result<T, String> + Send + 'static,
    {
        self.looked(what, look)
            .await
            .map_err(|refused| match refused {
                Refused::Look(word) => word,
                Refused::Node(why) => self.refusal(&why),
            })
    }

    /// What `look` answers, asked for `what`, as [`Self::answered`]
    /// has it and by the same bounds, places and count, for one
    /// that tells no ask: a refusal of the node's own ends at its
    /// why, with nothing of when asking again works or what a
    /// session does, since a line of the log that nobody asked for
    /// has no asker to tell that.
    ///
    /// # Errors
    ///
    /// As [`Self::answered`], letter for letter up to the end of
    /// why.
    pub(super) async fn answered_or_why<T, L>(&self, what: &str, look: L) -> Result<T, String>
    where
        T: Send + 'static,
        L: FnOnce() -> Result<T, String> + Send + 'static,
    {
        self.looked(what, look)
            .await
            .map_err(|refused| match refused {
                Refused::Look(word) | Refused::Node(word) => word,
            })
    }

    /// What `look` answers, asked for `what`, on a thread of its
    /// own, by the bounds this module says; or why none was handed
    /// up, in its kind.
    async fn looked<T, L>(&self, what: &str, look: L) -> Result<T, Refused>
    where
        T: Send + 'static,
        L: FnOnce() -> Result<T, String> + Send + 'static,
    {
        let by = Instant::now() + ANSWERS_WITHIN;
        self.may_begin(what).map_err(Refused::Node)?;
        let place = Arc::clone(&self.places).acquire_owned();
        let Ok(place) = tokio::time::timeout_at(by, place).await else {
            self.turned_away();
            let why = none_free(&self.machine, ANSWERS_WITHIN);
            return Err(Refused::Node(untold(what, why)));
        };
        let id = self.begun(what);
        let place = Place {
            kept: Arc::clone(&self.kept),
            id,
            _among: place.ok(),
        };
        let looking = tokio::task::spawn_blocking(move || {
            let _place = place;
            look()
        });
        let _waiting = Waiting {
            looks: self,
            id,
            by,
        };
        match tokio::time::timeout_at(by, looking).await {
            Ok(Ok(answered)) => answered.map_err(Refused::Look),
            Ok(Err(ended)) => Err(Refused::Look(untold(what, ended))),
            Err(_) => {
                let why = unanswered(&self.machine, ANSWERS_WITHIN);
                Err(Refused::Node(untold(what, why)))
            }
        }
    }

    /// Whether a look asked for `what` was given up on and has not
    /// answered: for an asker that takes its look again and again,
    /// which by beginning none while this stands keeps one place at
    /// the most.
    pub(super) fn still_out(&self, what: &str) -> bool {
        let kept = locked(&self.kept);
        kept.out.values().any(|out| out.left && out.what == what)
    }

    /// How many looks are out, given up on or not, each keeping
    /// its thread and its place: none is counted once its thread
    /// has ended.
    #[cfg(test)]
    pub(super) fn out(&self) -> usize {
        locked(&self.kept).out.len()
    }

    /// Refuses a look for `what` while every place is kept by a
    /// look given up on, in the node's own why. Tells the log, at
    /// the first look asked once none given up on is out, that all
    /// have answered.
    fn may_begin(&self, what: &str) -> Result<(), String> {
        let machine = &self.machine;
        let mut kept = locked(&self.kept);
        let left = kept.left();
        if left == 0 && kept.said {
            kept.said = false;
            said!("{machine}'s looks given up on have all answered");
        }
        if left < AT_ONCE {
            return Ok(());
        }
        let why = format!(
            "none of the {AT_ONCE} looks {machine} takes at once at its sessions' processes \
             has answered, each given up on, so it begins no more until one does"
        );
        Err(untold(what, why))
    }

    /// Keeps a look for `what` as out, and answers the number it
    /// goes by.
    fn begun(&self, what: &str) -> u64 {
        let mut kept = locked(&self.kept);
        let id = kept.next;
        kept.next += 1;
        let (what, left) = (what.to_owned(), false);
        kept.out.insert(id, Out { what, left });
        id
    }

    /// Keeps the look `id`, where it is still out, as given up on:
    /// `past` its bound, or sooner by an ask let go. Tells the log
    /// of the first so kept since all answered, and each time every
    /// place is so kept.
    fn given_up_on(&self, id: u64, past: bool) {
        let machine = &self.machine;
        let mut kept = locked(&self.kept);
        let Some(out) = kept.out.get_mut(&id).filter(|out| !out.left) else {
            return;
        };
        out.left = true;
        let what = out.what.clone();
        if !kept.said {
            let how = if past {
                gave_none(ANSWERS_WITHIN)
            } else {
                "had not answered when its ask was let go".to_owned()
            };
            said!(
                "{machine}'s look at its sessions' processes, asked for {what}, {how} and is \
                 waited for no longer: {KEEPS}, {AT_ONCE} at the most, and the log says once \
                 all have answered"
            );
            kept.said = true;
        }
        if kept.left() == AT_ONCE {
            said!(
                "{machine} gave up on all {AT_ONCE} looks it takes at once at its sessions' \
                 processes: an ask that needs one is refused at once until one answers"
            );
        }
    }

    /// Counts an ask turned away as no place came to it, and tells
    /// the log of the first and again each time the count doubles:
    /// what whoever keeps the machine has to judge by whether
    /// [`AT_ONCE`] is too few for what it is asked, in lines that
    /// grow rarer however many asks are turned away.
    fn turned_away(&self) {
        let machine = &self.machine;
        let mut kept = locked(&self.kept);
        kept.turned_away += 1;
        let turned = kept.turned_away;
        if turned.is_power_of_two() {
            said!(
                "{machine} turned an ask away for want of a place among the {AT_ONCE} looks \
                 it takes at once at its sessions' processes, {turned} since it began: the \
                 log says so again each time that count doubles"
            );
        }
    }

    /// The refusal an ask is told, of what couldn't be told and
    /// the node's own why, `untold`: after it, when asking again
    /// works, whose that is to bring about, since no call of a
    /// session's does, and what a session that meets it does.
    fn refusal(&self, untold: &str) -> String {
        format!(
            "{untold}; asking again works once such a look answers, which is for whoever \
             keeps {} to bring about, as no call of a session's does: {TELLS}",
            self.machine
        )
    }
}

impl<S: Store> Shared<S> {
    /// Keeps the strictest fence each session here shows, looking again
    /// as their presences change, at most every [`FENCES_SEEN_EVERY`], so
    /// a fence shown only while a command runs, or switched on after a
    /// session began, still counts when it is carried. A session at rest
    /// that says what it said at the look before is answered as it was
    /// looked at ([`asker::looked`]). Tells the sessions' watches when
    /// one rose. Each look goes by the node's bounds
    /// ([`Looks::answered`]): one that gives no answer is waited for
    /// no longer, the fences seen before it stand, and no second is
    /// begun until it answers ([`Looks::still_out`]), so this keeps
    /// one place at the most and leaves the rest to the asks.
    pub(super) async fn see_fences(self) {
        // What each look is asked for, as the log names it.
        const SEEN: &str = "the fences its sessions show";
        let mut told = self.said.sessions.subscribe();
        // The gathering's own, so a session either look raises is said
        // once between them.
        let began = Arc::clone(&self.sensing.began);
        loop {
            let looked = Instant::now();
            let (standing, processes, hosts, logs, began) = (
                self.standing(),
                self.processes.clone(),
                self.hosts.clone(),
                self.logs.clone(),
                Arc::clone(&began),
            );
            let look = move || {
                let said = standing.iter().map(|one| (&*one.session, &one.body));
                Ok(asker::looked::shown_since(
                    said, &processes, &hosts, &logs, &began,
                ))
            };
            let shown = if self.looks.still_out(SEEN) {
                None
            } else {
                self.looks.answered(SEEN, look).await.ok()
            };
            if self.fences.raise(&shown.unwrap_or_default()) {
                self.said.sessions_said();
                told.mark_unchanged();
            }
            if told.changed().await.is_err() {
                return;
            }
            tokio::time::sleep_until(looked + FENCES_SEEN_EVERY).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bound of the build a node runs, which no tested build
    /// waits by: the cases that wait on a look hold the words by the
    /// longer one, and these hold the words a node says.
    const A_NODES: Duration = answers_within(false);

    // An ask whose own look gave no answer is told how long a node
    // waited for it: ten seconds.
    #[test]
    fn a_node_tells_an_ask_its_look_gave_no_answer_within_ten_seconds() {
        assert_eq!(
            unanswered("skiff", A_NODES),
            "the look skiff takes at its sessions' processes gave no answer within 10 s and is \
             waited for no longer",
            "the refusal says the ten seconds a node waits for a look"
        );
    }

    // An ask no place came to is told how long a node had it wait
    // for one: the same ten seconds.
    #[test]
    fn a_node_tells_an_ask_no_place_came_to_it_within_ten_seconds() {
        assert_eq!(
            none_free("skiff", A_NODES),
            "skiff had 8 looks at its sessions' processes out, its most at once, and no place \
             among them came to this ask within 10 s",
            "the refusal says the ten seconds a node has an ask wait for a place"
        );
    }

    // The log's line of the first look given up on says the bound
    // that look was waited for, which on a node is ten seconds.
    #[test]
    fn a_nodes_log_says_a_look_given_up_on_gave_no_answer_within_ten_seconds() {
        assert_eq!(
            gave_none(A_NODES),
            "gave no answer within 10 s",
            "the log says the ten seconds a node waited for the look"
        );
    }
}
