//! The carries this end asked the other machine to make back to this
//! one: what is kept of each, how long one lets an arrival, and
//! whether the name an arrival is asked under is one the other
//! machine's own node sends.

use crate::link::starts::Asked;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

/// How long after this end asked a machine to carry a quest back to this
/// machine that machine's start of the quest's arrival is handed to this
/// machine's node ([`End::carried_back`]): the hour a machine's node takes
/// an arrival within of the carry its maker told.
///
/// [`End::carried_back`]: crate::link::End::carried_back
pub(in crate::link) const CARRIES_BACK_WITHIN: Duration = Duration::from_secs(60 * 60);

// What this machine's node keeps on disk of such a carry lets an
// arrival for as long ([`End::carried_back`]).
const _: () =
    assert!(CARRIES_BACK_WITHIN.as_secs() == crate::share::asked_back::STANDS_FOR.as_secs());

/// The most bytes of the name a node sends a start under to another
/// machine, and how many hex digits end it after its own machine's
/// name, cut to what is left, and a dash: as the node's
/// `once::Name::there` has them (src/node/once.rs), read there and
/// tied to it by no test.
const NAMED_MOST: usize = 64;
const NAMED_DIGITS: usize = 16;

/// Whether `once`, the name a start is asked under, is one
/// `machine`'s own node sends: that machine's name, a dash and the
/// digits a node ends each such name with. At this machine's node a
/// start joins one asked before under the same name, so a machine let to
/// ask a start here under another machine's name could join that machine's
/// start, or lead it.
pub(in crate::link) fn names_its_own(once: Option<&str>, machine: &str) -> bool {
    let mut cut = machine.len().min(NAMED_MOST - NAMED_DIGITS - 1);
    while !machine.is_char_boundary(cut) {
        cut -= 1;
    }
    once.and_then(|once| once.strip_prefix(&machine[..cut]))
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|digits| {
            digits.len() == NAMED_DIGITS && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
        })
}

/// A carry this end asked the other machine to make back to this
/// one: its quest, when it was asked, and each session this
/// machine's node listed with it, under the name its arrival was
/// first let by, none until one is.
pub(in crate::link) struct AskedBack {
    /// Its quest.
    quest: String,
    /// When it was asked.
    at: tokio::time::Instant,
    /// Each session listed, and the name its arrival was let under.
    pub(in crate::link) lets: BTreeMap<String, Option<String>>,
}

impl AskedBack {
    /// Whether this is a carry of `quest` asked no longer before
    /// `now` than [`CARRIES_BACK_WITHIN`].
    pub(in crate::link) fn stands(&self, quest: &str, now: tokio::time::Instant) -> bool {
        self.quest == quest && now.saturating_duration_since(self.at) <= CARRIES_BACK_WITHIN
    }
}

/// The carries this end asked the other machine to make back to this
/// one for the person, each by its ask until the other end answers
/// it: the quest, when it was asked, and the sessions this machine's
/// node listed with it from its own record. Only what this machine's
/// node asked is kept, so nothing the other end says adds one, nor a
/// session to one.
#[derive(Default)]
pub(in crate::link) struct CarryingBack {
    /// Whether a make of this node's booked the other end's very
    /// name, so its dial held the hello to that name before the
    /// machine linked ([`Connection::booked`]), as a lend that names
    /// the other end whole asks too. Of a worker by its way in a
    /// carry back is asked only where it holds
    /// ([`End::asks_no_carry_back`]), and only where it holds is an
    /// arrival let ([`End::carried_back`]).
    ///
    /// [`End::carried_back`]: crate::link::End::carried_back
    /// [`Connection::booked`]: crate::link::dial::Connection::booked
    /// [`End::asks_no_carry_back`]: crate::link::End::asks_no_carry_back
    pub(in crate::link) booked: bool,
    /// Each carry kept, by its ask.
    pub(in crate::link) asked: HashMap<u64, AskedBack>,
    /// What this end last said over its link of a key to swear
    /// carries by and of sworn carries, kept here beside the carries
    /// it asked back since both are a link's own of carries.
    pub(in crate::link) sworn: super::sworn::Said,
}

impl CarryingBack {
    /// What an end keeps of carries as its link opens: whether a
    /// make `booked` the other end's very name, and the `way` its
    /// dial went over where one did, which the key it says that
    /// worker is of ([`super::sworn::Said::over`]).
    pub(in crate::link) fn over(booked: bool, way: Option<&str>) -> Self {
        Self {
            booked,
            sworn: super::sworn::Said::over(way.filter(|_| booked)),
            ..Self::default()
        }
    }

    /// Keeps `asked` under `ask` as asked at `now`, where it is a
    /// carry to `here` that this machine's node says it saw the
    /// person's own login ask.
    pub(in crate::link) fn keep(
        &mut self,
        ask: u64,
        asked: &Asked,
        here: &str,
        now: tokio::time::Instant,
    ) {
        match asked {
            Asked::Carry {
                quest,
                to,
                checked: true,
                back,
                ..
            } if to == here => {
                let lets = back
                    .sessions
                    .iter()
                    .cloned()
                    .map(|one| (one, None))
                    .collect();
                let kept = AskedBack {
                    quest: quest.clone(),
                    at: now,
                    lets,
                };
                self.asked.insert(ask, kept);
            }
            _ => {}
        }
    }

    /// Lets go of the carry asked as `ask`, now the other end
    /// answered it.
    pub(in crate::link) fn answered(&mut self, ask: u64) {
        self.asked.remove(&ask);
    }

    /// Whether the arrival of `session` in `quest`, asked under the
    /// name `once`, is let at `now`: a carry of that quest kept here
    /// stands unanswered, asked no longer before than
    /// [`CARRIES_BACK_WITHIN`], and listed that session, and none
    /// that stands let its arrival under another name. One asked
    /// again under the name it was let by joins the first at this
    /// machine's node; under another it would be a second arrival of
    /// the session.
    pub(in crate::link) fn lets(
        &self,
        (quest, session): (&str, &str),
        once: &str,
        now: tokio::time::Instant,
    ) -> bool {
        let mut listed = self
            .asked
            .values()
            .filter(|asked| asked.stands(quest, now))
            .filter_map(|asked| asked.lets.get(session))
            .peekable();
        listed.peek().is_some()
            && listed.all(|under| under.as_deref().is_none_or(|under| under == once))
    }

    /// Keeps `once` as the name the arrival of `session` in `quest`
    /// was let under, with each carry of that quest that stands at
    /// `now` and listed it.
    pub(in crate::link) fn let_under(
        &mut self,
        (quest, session): (&str, &str),
        once: &str,
        now: tokio::time::Instant,
    ) {
        let standing = self
            .asked
            .values_mut()
            .filter(|asked| asked.stands(quest, now));
        for under in standing.filter_map(|asked| asked.lets.get_mut(session)) {
            *under = Some(once.to_owned());
        }
    }
}
