//! The sessions held here that another machine's link says live there.
//!
//! A lead's word of 9 December 2026: a session parked or living here
//! whose far machine keeps saying it lives there is one session held
//! twice, and nothing said so. The store refuses that machine's word
//! of it, and the end of that link holds the word among its unkept
//! ([`Refused`]); one refused for the while a link waits on a word
//! moving between machines, longer than the carries measured so far
//! took but no bound on one, whose body says the session lives there,
//! is held twice. Each end says its set as it changes, to the node's
//! [`Held`], by the link it came over: an end the node keeps sets it
//! there, and one another machine dialled says it on the line that
//! carries its node's asks. Nothing acts on it; the node's record of
//! each session names the machines that hold it twice.
//!
//! A home node's stub is counted as such a word, though it says its
//! session lives on the machine it names: the machine a record names
//! as holding the session twice may be one that only passed the stub
//! on. Where two rooms that link only their home both hold a
//! session, home keeps the word of the first to say it, and a stub
//! of it that home passes the second is the one word of the double
//! that reaches a room: the room whose word home kept hears none,
//! and home's own record names no machine for a session it does not
//! hold. So a stub is not left out until a record says the double
//! another way. One that waits behind its machine's own word, of a
//! session not held here, is counted too where it says its session
//! lives, and the node's record leaves it out.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::watch;

use crate::store::Reading;

/// The most sessions one link's word of those it holds twice keeps:
/// those past them, least first, are counted and not kept, so a far
/// end that says many costs the node no more than these.
pub const MOST: usize = 64;

/// What each link that reaches a machine here said it holds twice, by
/// the machine and the link, from when it reaches the machine until it
/// lets go: what a link said goes with it, so none stands stale.
#[derive(Default)]
pub(super) struct Held {
    by_link: HashMap<(String, u64), Said>,
    moved: watch::Sender<()>,
}

/// One link's word: the sessions it holds twice, and how many it said
/// past the most kept.
#[derive(Default, PartialEq, Eq)]
struct Said {
    sessions: BTreeSet<String>,
    past: usize,
}

impl Held {
    /// Opens the word of the link numbered `link`, reaching `machine`,
    /// with nothing in it.
    pub(super) fn open(&mut self, machine: &str, link: u64) {
        let key = (machine.to_owned(), link);
        self.by_link.entry(key).or_default();
    }

    /// Sets the word of the link numbered `link`, reaching `machine`, to
    /// `sessions`, where that link still reaches it: the [`MOST`] least
    /// of them, counting the rest. What it answers is how many were
    /// past them, where that changed.
    pub(super) fn set(
        &mut self,
        (machine, link): (&str, u64),
        sessions: impl IntoIterator<Item = String>,
    ) -> Option<usize> {
        let said = self.by_link.get_mut(&(machine.to_owned(), link))?;
        let mut all: BTreeSet<String> = sessions.into_iter().collect();
        let past = all.len().saturating_sub(MOST);
        if let Some(first_past) = all.iter().nth(MOST).cloned() {
            all.split_off(&first_past);
        }
        let now = Said {
            sessions: all,
            past,
        };
        if *said == now {
            return None;
        }
        let counted = (said.past != now.past).then_some(now.past);
        let moved = said.sessions != now.sessions;
        *said = now;
        if moved {
            self.moved.send_replace(());
        }
        counted
    }

    /// Closes the word of the link numbered `link`, reaching `machine`,
    /// as that link lets go.
    pub(super) fn close(&mut self, machine: &str, link: u64) {
        let gone = self.by_link.remove(&(machine.to_owned(), link));
        if gone.is_some_and(|said| !said.sessions.is_empty()) {
            self.moved.send_replace(());
        }
    }

    /// The machines that hold each session twice, least first, by the
    /// session, of every link's word: a machine's links read as one.
    pub(super) fn by_session(&self) -> BTreeMap<String, Vec<String>> {
        let mut by_session: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for ((machine, _), said) in &self.by_link {
            for session in &said.sessions {
                let machines = by_session.entry(session.clone()).or_default();
                machines.insert(machine.as_str());
            }
        }
        (by_session.into_iter())
            .map(|(session, machines)| {
                let machines = machines.into_iter().map(str::to_owned).collect();
                (session, machines)
            })
            .collect()
    }

    /// What changes each time a session comes to be held twice by a
    /// machine, or no longer is.
    pub(super) fn moved(&self) -> watch::Receiver<()> {
        self.moved.subscribe()
    }
}

/// When the store first refused each word an end holds among its
/// unkept, for as long as it holds it there, and the words among
/// them that stand in the way of one whose letting go ended in an
/// error the log has said.
#[derive(Default)]
pub(super) struct Refused {
    /// When each word was first refused.
    since: BTreeMap<String, tokio::time::Instant>,
    /// The sessions whose word in the way couldn't be let go, said.
    unlet: BTreeSet<String>,
}

impl Refused {
    /// Counts the word of `session` refused from now, unless it was
    /// already.
    pub(super) fn refused(&mut self, session: &str) {
        let now = tokio::time::Instant::now();
        self.since.entry(session.to_owned()).or_insert(now);
    }

    /// Whether this is the first time, for as long as the word of
    /// `session` waits, that letting go of the word in its way ended
    /// in an error: the one time it is to be said.
    pub(super) fn first_unlet(&mut self, session: &str) -> bool {
        self.unlet.insert(session.to_owned())
    }

    /// Lets go of `session`'s count, as its word is kept or let go.
    pub(super) fn kept(&mut self, session: &str) {
        self.since.remove(session);
        self.unlet.remove(session);
    }

    /// The sessions held twice, least first: those whose word was
    /// refused for `within` or longer and that `unkept` holds saying
    /// the session lives there. A word no longer unkept is let go of.
    pub(super) fn twice<T>(
        &mut self,
        unkept: &BTreeMap<String, (Value, T)>,
        within: Duration,
    ) -> Vec<String> {
        self.since.retain(|session, _| unkept.contains_key(session));
        self.unlet.retain(|session| unkept.contains_key(session));
        let now = tokio::time::Instant::now();
        let past = |since: &tokio::time::Instant| now.duration_since(*since) >= within;
        (self.since.iter())
            .filter(|(session, since)| past(since) && unkept.get(*session).is_some_and(lives))
            .map(|(session, _)| session.clone())
            .collect()
    }
}

/// The sessions this machine's own word says ended
/// ([`super::says_ended`]), as the reading a link last gathered them
/// from has them. Such a word holds its id here for as long as the
/// store keeps it standing ([`super::kept_standing`]), its writer
/// running or the word parked, and no session, so another
/// machine's living word of it, which the store refuses, is of a
/// session that lives in one place at most: no session held twice.
#[derive(Default)]
pub(super) struct Ended {
    /// The store's count of presence's moves
    /// ([`crate::store::Store::presence_moved`]) as they were last
    /// read for.
    at: Option<u64>,
    /// Each id every word of this machine's that claims it says ended.
    ids: HashSet<String>,
}

impl Ended {
    /// Whether they were read for already with presence moved as far
    /// as `moved`: nothing a reading says of them changes until it
    /// moves again.
    pub(super) fn read_at(&self, moved: u64) -> bool {
        self.at == Some(moved)
    }

    /// Gathers them from `reading`, made with presence moved as far as
    /// `moved`, or from none where presence couldn't be read. Two
    /// files may claim one id, and the store refuses a far word by
    /// the one that stands, so an id any word of this machine's
    /// claims without saying it ended is none of them. A reading that
    /// came up short, or left a file out, says nothing of the
    /// sessions it lacks: what was gathered before stands, less each
    /// id a word it does hold claims without saying it ended, so one
    /// that comes to stand here again is hidden by no reading that
    /// shows it. None is read again until presence moves.
    pub(super) fn read(&mut self, reading: Option<&Reading>, moved: u64) {
        self.at = Some(moved);
        let Some(reading) = reading else {
            return;
        };
        let own = || (reading.presences.iter()).filter(|presence| presence.elsewhere.is_none());
        let stands: HashSet<&str> = own()
            .filter(|presence| !super::says_ended(&presence.body))
            .map(|presence| presence.session.as_str())
            .collect();
        if !reading.whole || reading.left_out {
            self.ids.retain(|id| !stands.contains(id.as_str()));
            return;
        }
        self.ids = own()
            .filter(|presence| super::says_ended(&presence.body))
            .map(|presence| presence.session.as_str())
            .filter(|session| !stands.contains(session))
            .map(str::to_owned)
            .collect();
    }

    /// Whether `session` is one of them.
    pub(super) fn holds(&self, session: &str) -> bool {
        self.ids.contains(session)
    }
}

/// Whether the word `unkept` holds says its session lives there: it is
/// neither parked nor ended. A stub isn't told apart, so one counts as
/// its teller's own word.
fn lives<T>((body, _): &(Value, T)) -> bool {
    let parked = body.get("state").and_then(Value::as_str) == Some("parked");
    !parked && !super::says_ended(body)
}
