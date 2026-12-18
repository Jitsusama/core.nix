//! How sessions stand on another machine, asked of this node at its
//! own socket ([`crate::wire::Request::StandsOn`]) by whoever reads
//! the ends of sessions that ran elsewhere: a node says how its own
//! sessions stand and who asked an end of one ([`super::asked`]), so
//! what runs on one machine learns that of another's only by asking
//! there.
//!
//! The node asks the machine over the link that reaches it now, as
//! it asks before it tells of a lost lane ([`super::confirmed`]):
//! once, waiting as long as that ask waits. It dials nothing for
//! it, a machine whose link it let rest no more than one it never
//! reached, since a read of every ended session names machines put
//! to rest to spare them; and it keeps one ask out to a machine at
//! a time, so a reader started twice fills no link's line of asks.
//!
//! What comes back is the word of the machine a link here reaches
//! under that name, which chose each word of it, and no proof of who
//! that is stands behind it here. So it is passed on of the sessions
//! asked alone, whole or not at all, each word held to the shape a
//! node says it in. A carry it says failed beside such a word rides
//! an answer others purge by: one in words no node says is passed on
//! as none said, and refuses nothing. This node goes by that
//! machine's word in one thing alone, which takes it unproved: a
//! carry it says failed lets go the turn this node held for that
//! carry ([`super::super::asks_carry`]), so the carry can be asked
//! of that machine again, which judges the ask by its own rules.
//! Every refusal opens with the machine's name, as whoever asked
//! said it and made fit to read ([`plain`]), and ends on what to do.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

use super::super::Shared;
use super::super::stood::plain;
use crate::link::starts::Unsent;
use crate::store::Store;
use crate::wire::{Reply, Request, Response, Stands, StandsOn, StandsSaid};

// What sessions use there, asked the same way.
pub(in crate::node) mod uses;

// A machine's own sessions, asked the same way.
mod own_sessions;

/// What says an ask of another machine's sessions is answered
/// apart from every ask answered without waiting.
pub(in crate::node) const BY: &str =
    "what is asked of another machine's sessions is answered by `sessions_there`";

/// Whether `asked` is an ask of a machine's sessions that this
/// node may ask of another machine ([`Shared::sessions_there`]).
pub(in crate::node) const fn is_one(asked: &Request) -> bool {
    matches!(asked, Request::StandsOn(_) | Request::SessionsOn(_))
}

/// The longest word of an answer that is passed on, in bytes: a
/// time, a machine's name, a rule, how a hold ended or who asked.
const WORD_MOST: usize = 128;

/// The most rules an end passed on says it was judged by.
const RULES_MOST: usize = 8;

/// What a refusal ends on where a link's coming mends it.
const ONCE_LINKED: &str = "ask again once `mycelium machines` says a link reaches it";

/// What a refusal ends on where the machine said what can't be
/// passed on.
const AGAIN: &str = "ask again, or ask that machine's own node where it answers so again";

/// The machines an ask of this kind is out to now, by name.
#[derive(Debug, Default)]
pub(in crate::node) struct Out(Mutex<BTreeSet<String>>);

/// One ask out to a machine, until it is dropped.
struct Asking<'a> {
    out: &'a Out,
    machine: &'a str,
}

impl Out {
    /// Keeps that an ask is out to `machine`, or answers none where
    /// one is already.
    fn to<'a>(&'a self, machine: &'a str) -> Option<Asking<'a>> {
        let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        out.insert(machine.to_owned())
            .then(|| Asking { out: self, machine })
    }
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        let mut out = self.out.0.lock().unwrap_or_else(PoisonError::into_inner);
        out.remove(self.machine);
    }
}

/// Whether `word` is one a node says: within [`WORD_MOST`], and
/// with nothing in it that a log line would escape.
fn worded(word: &str) -> bool {
    word.len() <= WORD_MOST && !word.chars().any(crate::declared::escaped)
}

/// Whether each word of `stands` is shaped as a node says it.
fn shaped(stands: &Stands) -> bool {
    match stands {
        Stands::Runs | Stands::Parked | Stands::Unknown => true,
        Stands::Carried { to } => worded(to),
        Stands::Ended {
            since,
            by,
            how,
            code: _,
            asked_by,
        } => {
            let rules = by.len() <= RULES_MOST && by.iter().all(|rule| worded(rule));
            worded(since) && rules && how.iter().chain(asked_by).all(|word| worded(word))
        }
    }
}

/// `said` as it is passed on: with the carry said beside it only
/// where each word of that carry is one a node says.
fn passed_on(mut said: StandsSaid) -> StandsSaid {
    let carry = said.carry.take();
    said.carry = carry.filter(|carry| carry.words().into_iter().all(worded));
    said
}

impl<S: Store> Shared<S> {
    /// Answers `asked`, an ask of a machine's sessions
    /// ([`is_one`]): how those it names stand there
    /// ([`Self::stands_on`]), or its own sessions as its node says
    /// them ([`Self::sessions_on`]).
    pub(in crate::node) async fn sessions_there(&self, asked: Request) -> Reply {
        match asked {
            Request::StandsOn(on) => self.stands_on(&on).await,
            Request::SessionsOn(on) => self.sessions_on(&on).await,
            _ => Err(BY.into()),
        }
    }

    /// How each session `on` names stands on the machine it names:
    /// this machine's as this node says it ([`Self::stands`]), and
    /// another's as the machine a link here reaches under that name
    /// answers, each id asked once and one it left out not known.
    ///
    /// # Errors
    ///
    /// In words that open with the machine's name, where the ask
    /// names more than a link carries, one is out to the machine
    /// already, no link reaches it now, it or its link here is from
    /// before the ask, or it answered nothing that can be passed on.
    pub(in crate::node) async fn stands_on(&self, on: &StandsOn) -> Reply {
        let StandsOn { machine, sessions } = on;
        if *machine == self.machine {
            return self.stands(sessions).map(Response::Stands);
        }
        let named = plain(machine);
        if !Stands::named_within(sessions) {
            return Err(format!(
                "{named} is asked how {} sessions stand at most in one ask, each by an id of {} \
                 bytes at most, and this ask goes past that; ask of fewer in each ask, by their \
                 ids",
                Stands::MOST,
                Stands::ID_MOST
            ));
        }
        let Some(_out) = self.lost.there.out.to(machine) else {
            return Err(format!(
                "{named} is being asked how sessions stand there for another ask at this node, \
                 and one is out to a machine at a time; ask again once that one is answered"
            ));
        };
        // Said before the link is looked for, so no rest is taken of
        // the machine between that look and the ask, which would
        // then dial it.
        let at_rest = self.asks.at_rest();
        let _asked = at_rest.asked_of(machine);
        if at_rest.rests(machine) || !self.asks.reached().contains(machine) {
            return Err(format!(
                "{named} is reached by no link here now, and this ask dials none; {ONCE_LINKED}"
            ));
        }
        match self.asks.stands(machine, sessions.clone()).await {
            Ok(Ok(Response::Stands(said))) => {
                let unknown = || StandsSaid::from(Stands::Unknown);
                let of = |id: &String| passed_on(said.get(id).cloned().unwrap_or_else(unknown));
                let passed: BTreeMap<String, StandsSaid> =
                    sessions.iter().map(|id| (id.clone(), of(id))).collect();
                if passed.values().all(|one| shaped(&one.stands)) {
                    Ok(Response::Stands(passed))
                } else {
                    Err(format!(
                        "{named} answered how sessions stand in words shaped as no node says \
                         them, so nothing of what it said is passed on; {AGAIN}"
                    ))
                }
            }
            Ok(Ok(_)) => Err(format!(
                "{named} answered how sessions stand with an answer to something else, so \
                 nothing of it is passed on; {AGAIN}"
            )),
            // This machine's own word that a build from before the
            // ask carries none: that node was asked nothing.
            Ok(Err(why)) if crate::link::stands::from_before(machine, &why) => Err(format!(
                "{}; ask again once both run a build that carries it, and `mycelium stood \
                 {named}` says the build it runs",
                plain(&why)
            )),
            Ok(Err(why)) => Err(format!(
                "{named} answered nothing of how sessions stand there: {}; {AGAIN}",
                plain(&why)
            )),
            Err(Unsent { why, .. }) => Err(format!(
                "{named} answered nothing of how sessions stand there: {}; {ONCE_LINKED}",
                plain(&why)
            )),
        }
    }
}
