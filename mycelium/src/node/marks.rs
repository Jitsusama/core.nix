//! The person's marks: what this node keeps, in its memory and in a
//! file of its own account's (`marks/kept.rs`), of each line a pi
//! said the person typed at its own terminal, of each
//! steer it delivered and of each start it began here for an asker
//! it saw was the person's own login, so whoever would treat words
//! as the person's can ask the node whether it holds their mark. The
//! protocol's The Person's Marks says what each proves and what it
//! doesn't.
//!
//! A session's own files say a line was typed in it, and a steer's
//! file says who asked it, and any process of the person's account
//! writes either. A mark is laid only on what the node itself saw:
//! which process is at a connection's other end, and which login
//! asked a steer or a sprout. No words reach it. A mark is named by
//! the sum of the words, and the file holds what the store holds and
//! no words either, so a node that starts again answers of each mark
//! it laid as it would have had it not stopped; one it could not
//! write first is held by no node after, and reads as `null`.
//!
//! The store is bounded twice, so that nothing a process says often
//! grows the node: [`MOST`] marks in all, and [`SHARE_MOST`] of one
//! share ([`Share`]). Past a share's bound that share's oldest goes
//! first, so no session, hold or address spends another's; past the
//! whole bound the oldest of all goes. Nothing else ends a typed
//! line's mark, and no clock does; a steer's is dropped as it is
//! answered, so a file copied back under its name is vouched no
//! second time, or as the machine its session was carried to says
//! it was told the steer this node sent on by that mark, and a
//! start's is bound to the session it is first answered to and
//! answered to that session alone, as often as it asks, so a second
//! session handed the same first words is vouched by no mark of the
//! first. Each is written so before its answer is given, and a
//! write that fails answers none; a steer sent on has crossed by
//! then, so its mark is spent whatever can be written.
//!
//! Beside the marks it keeps which sessions it saw the person write
//! to and when, a time for each address (`marks/written.rs`), one
//! of them laid on the portal's word that their keys went to a
//! cell (`marks/keyed.rs`).

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::steer::Steer;
use crate::wire::Request;
use crate::wire::marked::{SteerMark, TypedMark};

mod kept;
mod keyed;
mod own;
mod passed;
pub(super) mod started;
mod written;
pub(super) use own::{named, within_the_clock};

/// The most marks a node keeps, of every kind together.
pub(super) const MOST: usize = 4096;

/// The most marks of one share ([`Share`]).
pub(super) const SHARE_MOST: usize = 256;

/// What answers an ask of a mark that reached the node's plain
/// answers, which answer none of them.
pub(super) const ANSWERED_BY: &str = "a mark is answered by `of_a_mark`";

/// Whether `asked` is an ask to lay a mark or of one, or to pass on
/// a pick on the node's own vouch ([`passed`]), each answered at the
/// node's own socket by [`super::Shared::of_a_mark`].
pub(super) const fn is_one(asked: &Request) -> bool {
    matches!(
        asked,
        Request::Typed(_)
            | Request::WasTyped(_)
            | Request::WasSteered(_)
            | Request::WasStarted(_)
            | Request::SteerCrossed(_)
            | Request::SteerPassed(_)
            | Request::Keyed(_)
    )
}

/// Whose bound a mark counts against: the typed lines of one session
/// said at the node's own socket, those said from one hold at a
/// worker socket, where a hold is what the node proves of an asker,
/// the steers of one address, and the starts this node began.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Share {
    /// The lines of the session of this id.
    Session(String),
    /// The lines said from the hold of this id.
    Hold(String),
    /// The steers delivered to this address, in capitals.
    Address(String),
    /// The starts this node began here, all together.
    Starts,
}

/// What names a mark: a mark laid under a name one already has takes
/// its place.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Name {
    /// A line of the sum `sha` typed in `session`.
    Line { sha: String, session: String },
    /// A steer written to `address`'s inbox as the file `name`, its
    /// bytes of the sum `sha`.
    Steer {
        address: String,
        name: String,
        sha: String,
    },
    /// The `nth` start this node marked, which handed its session
    /// first words of the sum `sha`: two starts of the same words
    /// keep a mark each.
    Start { sha: String, nth: u64 },
}

/// What a mark says, as it is answered.
#[derive(Debug, Serialize, Deserialize)]
enum Says {
    /// Of a line said typed.
    Line(TypedMark),
    /// Of a steer delivered, or of a start begun.
    Steer(SteerMark),
}

impl Says {
    /// What it says of a steer or a start; none of a line's.
    fn of_a_steer(&self) -> Option<SteerMark> {
        match self {
            Self::Steer(mark) => Some(mark.clone()),
            Self::Line(_) => None,
        }
    }
}

/// One mark kept.
#[derive(Debug, Serialize, Deserialize)]
struct Mark {
    /// What it is asked of by.
    name: Name,
    /// Whose bound it counts against.
    share: Share,
    /// What it is answered as.
    says: Says,
    /// The session a start's mark was first answered to, which alone
    /// is answered it again: none of a start nobody asked of, and of
    /// any other mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bound: Option<String>,
    /// Whether it is laid ahead of a start that is yet to begin
    /// here, and so written to no file.
    #[serde(skip)]
    ahead: bool,
}

/// Whether `one` is the mark of the steer written to `address`'s
/// inbox as the file `name`, its bytes of the sum `sha`.
fn names_steer(one: &Mark, address: &str, name: &str, sha: &str) -> bool {
    matches!(&one.name, Name::Steer { address: to, name: file, sha: sum }
        if to.eq_ignore_ascii_case(address) && file == name && sum == sha)
}

impl Mark {
    /// The mark named `name` that says `says`, counted against
    /// `share`, bound to no session and laid ahead of nothing.
    const fn of(name: Name, share: Share, says: Says) -> Self {
        Self {
            name,
            share,
            says,
            bound: None,
            ahead: false,
        }
    }

    /// The mark of the steer written to `address`'s inbox as the
    /// file `name`, its bytes of the sum `sha`, as `mark` says it.
    fn of_a_steer(address: &str, name: &str, sha: &str, mark: SteerMark) -> Self {
        let address = address.to_ascii_uppercase();
        let name = Name::Steer {
            address: address.clone(),
            name: name.to_owned(),
            sha: sha.to_owned(),
        };
        Self::of(name, Share::Address(address), Says::Steer(mark))
    }

    /// Whether it is the mark of the `nth` start marked.
    const fn is_start(&self, nth: u64) -> bool {
        matches!(self.name, Name::Start { nth: its, .. } if its == nth)
    }

    /// Whether it is the mark of a start that handed its session
    /// first words of the sum `sha`.
    fn started_with(&self, sha: &str) -> bool {
        matches!(&self.name, Name::Start { sha: sum, .. } if sum == sha)
    }
}

/// Keeps `mark` in `kept` as the newest, in place of any of its
/// name, and lets go what the bounds say: its share's oldest where
/// the share is past [`SHARE_MOST`], then the oldest of all where
/// all are past [`MOST`], whether or not a session was answered it.
fn lay_in(kept: &mut VecDeque<Mark>, mark: Mark) {
    kept.retain(|one| one.name != mark.name);
    let shared = kept.iter().filter(|one| one.share == mark.share).count();
    if shared >= SHARE_MOST
        && let Some(oldest) = kept.iter().position(|one| one.share == mark.share)
    {
        kept.remove(oldest);
    }
    kept.push_back(mark);
    while kept.len() > MOST {
        kept.pop_front();
    }
}

/// The marks a node keeps, oldest first, the sessions it saw the
/// person write to, the file it keeps the marks in (`marks/kept.rs`)
/// and the number its next start's mark bears.
#[derive(Debug, Default)]
pub(super) struct Marks(
    Arc<Mutex<VecDeque<Mark>>>,
    written::Written,
    kept::File,
    AtomicU64,
);

impl Marks {
    fn kept(&self) -> MutexGuard<'_, VecDeque<Mark>> {
        // Each change is whole under the lock, whatever a thread that
        // held it did after.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `mark` as the newest, as [`lay_in`] does, in memory.
    fn lay(&self, mark: Mark) {
        lay_in(&mut self.kept(), mark);
    }

    /// Numbers the starts this node marks from here on past `mark`,
    /// where it is a start's: a number names one start, also to
    /// what takes a mark back ([`Self::unstarted`]).
    fn numbers_past(&self, mark: &Mark) {
        if let Name::Start { nth, .. } = mark.name {
            self.3.fetch_max(nth.saturating_add(1), Ordering::Relaxed);
        }
    }

    /// Puts `mark` back as the `at`th kept, or as the newest where
    /// fewer are kept by now, unless one of its name was laid since:
    /// a mark whose spending could not be written is spent by no
    /// answer, and stands as it stood.
    fn put_back(&self, at: usize, mark: Mark) {
        let mut kept = self.kept();
        if kept.iter().all(|one| one.name != mark.name) {
            let at = at.min(kept.len());
            kept.insert(at, mark);
            while kept.len() > MOST {
                kept.pop_front();
            }
        }
    }

    /// Marks the line of the sum `sha` as typed, as `mark` says it,
    /// counted against `share`, and has it written to the node's
    /// file before its pi is answered.
    pub(super) async fn typed(&self, share: Share, sha: String, mark: TypedMark) {
        let session = mark.session.clone();
        let name = Name::Line { sha, session };
        self.lay(Mark::of(name, share, Says::Line(mark)));
        self.filed().await;
    }

    /// The mark of the line of the sum `sha`: `session`'s alone where
    /// one is named, since two sessions may be typed the same words,
    /// and else the newest. None where none is kept.
    pub(super) fn was_typed(&self, sha: &str, session: Option<&str>) -> Option<TypedMark> {
        let kept = self.kept();
        let named = |one: &&Mark| {
            matches!(&one.name, Name::Line { sha: its, session: of }
                if its == sha && session.is_none_or(|session| session == of))
        };
        match &kept.iter().rev().find(named)?.says {
            Says::Line(mark) => Some(mark.clone()),
            Says::Steer(_) => None,
        }
    }

    /// Marks the steer written to `address`'s inbox as the file
    /// `name`, its bytes of the sum `sha`, as `mark` says it, and
    /// has it written to the node's file before its asker is
    /// answered. The door a link's end has its node lay a mark
    /// through, before that end writes the file.
    pub(super) async fn steered(&self, address: &str, name: &str, sha: &str, mark: SteerMark) {
        self.lay(Mark::of_a_steer(address, name, sha, mark));
        self.filed().await;
    }

    /// The mark of the steer so named, which is kept on: what
    /// [`Self::was_steered`] would answer, for the node's own sending
    /// on of a steer it delivered, which spends the mark only once
    /// the machine it sends to says the steer was told
    /// ([`Self::sent_on`]). None where none is kept.
    // Built for its cases alone, as the end of a claim that asks it is.
    #[cfg(test)]
    pub(super) fn holds_steer(&self, address: &str, name: &str, sha: &str) -> Option<SteerMark> {
        let kept = self.kept();
        let held = kept
            .iter()
            .find(|one| names_steer(one, address, name, sha))?;
        match &held.says {
            Says::Steer(mark) => Some(mark.clone()),
            Says::Line(_) => None,
        }
    }

    /// Spends the mark of the steer so named as the machine its
    /// session was carried to says it was told, and has that written
    /// to the node's file. The steer has crossed by then, so the
    /// mark is kept in memory no longer whether or not the file can
    /// be written: where it can't, the log says so, the file holds
    /// the mark until a write ends well, and a node that starts
    /// before one holds it once more.
    // Built for its cases alone, as the end of a claim that asks it is.
    #[cfg(test)]
    pub(super) async fn sent_on(&self, address: &str, name: &str, sha: &str) {
        let spent = {
            let mut kept = self.kept();
            let at = (kept.iter()).position(|one| names_steer(one, address, name, sha));
            at.and_then(|at| kept.remove(at)).is_some()
        };
        if spent {
            self.filed().await;
        }
    }

    /// The mark of the steer so named, which is kept no longer: it is
    /// answered once, and written as spent before it is answered, so
    /// no node that starts after answers it again. None where none
    /// is kept, and where its spending can't be written: the mark
    /// then stands as it stood.
    pub(super) async fn was_steered(
        &self,
        address: &str,
        name: &str,
        sha: &str,
    ) -> Option<SteerMark> {
        let (at, mark) = {
            let mut kept = self.kept();
            let at = (kept.iter()).position(|one| names_steer(one, address, name, sha))?;
            (at, kept.remove(at)?)
        };
        if self.filed().await {
            return mark.says.of_a_steer();
        }
        self.put_back(at, mark);
        None
    }

    /// Marks a start that hands its session first words of the sum
    /// `sha`, as `mark` says it, ahead of the start, and answers
    /// what takes the mark back ([`Self::unstarted`]) or keeps it
    /// ([`Self::began`]).
    fn started(&self, sha: &str, mark: SteerMark) -> u64 {
        let nth = self.3.fetch_add(1, Ordering::Relaxed);
        let sha = sha.to_owned();
        let ahead = Mark::of(Name::Start { sha, nth }, Share::Starts, Says::Steer(mark));
        self.lay(Mark {
            ahead: true,
            ..ahead
        });
        nth
    }

    /// Lets go the mark of the `nth` start marked, where it is kept:
    /// one laid ahead, which no file holds.
    fn unstarted(&self, nth: u64) {
        self.kept().retain(|one| !one.is_start(nth));
    }

    /// Keeps the mark of the `nth` start marked as one whose start
    /// began here, where it is kept, and has it written to the
    /// node's file, with the session it was answered to meanwhile.
    async fn began(&self, nth: u64) {
        for mark in self.kept().iter_mut().filter(|one| one.is_start(nth)) {
            mark.ahead = false;
        }
        self.filed().await;
    }

    /// The mark of a start that handed its session first words of
    /// the sum `sha`, as `session` is answered it: the one bound to
    /// that session, as often as it asks, and else the oldest bound
    /// to none, which is bound to it first, for good. The binding is
    /// written before the answer, so no node that starts after
    /// answers a second session by that mark; one laid ahead of a
    /// start that is yet to begin is in no file, and is written
    /// with its binding once the start has begun. None where none
    /// is kept for it, and where the binding can't be written: the
    /// mark then stands bound to none.
    pub(super) async fn was_started(&self, sha: &str, session: &str) -> Option<SteerMark> {
        let _one_at_a_time = self.2.binding.lock().await;
        let (nth, says, ahead) = {
            let mut kept = self.kept();
            let its = |one: &&Mark| one.started_with(sha) && one.bound.as_deref() == Some(session);
            if let Some(bound) = kept.iter().find(its) {
                return bound.says.of_a_steer();
            }
            let free = |one: &&mut Mark| one.started_with(sha) && one.bound.is_none();
            let free = kept.iter_mut().find(free)?;
            free.bound = Some(session.to_owned());
            let Name::Start { nth, .. } = free.name else {
                return None;
            };
            (nth, free.says.of_a_steer(), free.ahead)
        };
        if ahead || self.filed().await {
            return says;
        }
        for mark in self.kept().iter_mut().filter(|one| one.is_start(nth)) {
            mark.bound = None;
        }
        None
    }

    /// Writes `steer` into `inboxes` as [`Steer::deliver`] does and
    /// answers the name it was given, marking it first where the node
    /// saw the person's own login ask it (`steer.checked`): by the
    /// surface it proved asked and whether the line says the person
    /// typed it, as the steer's own line bears them, on the node's
    /// clock. The mark is laid once the file's bytes are written and
    /// before the file is named in, so a session that reads the file
    /// finds its mark; one whose file is then never named is let go,
    /// with the marks held meanwhile, so no write of the node's file
    /// holds it. A mark that stands is written once the file is
    /// named, off the node's thread, and waited for by nobody.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the file, as [`Steer::deliver`] says.
    pub(super) fn delivered(&self, steer: &Steer, inboxes: &Path) -> io::Result<String> {
        let written = steer.written(inboxes)?;
        if !steer.checked {
            return written.named_in();
        }
        let (surface, typed) = steer.asked_as();
        let at = jiff::Timestamp::now().as_millisecond();
        let mark = SteerMark { surface, at, typed };
        let mark = Mark::of_a_steer(&steer.address, written.name(), written.sum(), mark);
        let named = {
            let mut kept = self.kept();
            lay_in(&mut kept, mark);
            let named = written.named_in();
            if named.is_err() {
                kept.pop_back();
            }
            named
        };
        if named.is_ok() {
            self.filed_later();
        }
        named
    }
}
