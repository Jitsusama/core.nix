//! What sort Slack says each conversation is, as it is learnt and kept.
//!
//! A conversation is read for a cell only as a channel, and it is one
//! only on Slack's own word for it: `conversations.info` saying it is a
//! channel and no direct message. The lists `client.counts` gives each
//! round are believed one way only. A conversation among the direct
//! messages is one, and is asked nothing of; one among the channels is
//! as unknown as one listed nowhere, since a list is where Slack files
//! a conversation and not what it says it is.
//!
//! Each conversation is asked of once, and the answer kept while a unit
//! names it or a message waits in it. One Slack won't say the sort of,
//! or can't find, rests [`RESTS_UNSAID`] asking rounds before it is
//! asked again, and that rest is kept whether or not a unit still names
//! it, so a cell saying ids of its own choosing costs the person's
//! sign-in one ask for each and no more.
//!
//! Every stop of the asking is held here against the conversation
//! asked of, with what was asked: its sort, or what one unit of it
//! holds ([`Sorts::stopped`]). A second stop at the same ask, with no
//! answer of that ask between and fewer than [`STOP_HELD`] asking
//! rounds after, rests what was asked: the unit alone, as one Slack
//! wouldn't read, or the conversation where its sort was; the stop
//! that rested a unit is held on, as old as the unit's rest. A stop
//! at another ask of the conversation while one is held rests every
//! unit of it, so a new thread named each round, or once the last
//! has rested, is no new first stop: unless Slack has read that unit
//! since the stop held, when the conversation answers and the stop
//! is the unit's own first, held in the other's place. A stop is
//! held by its age alone, whatever names its conversation, wherever
//! else the asking stops meanwhile and whatever Slack answers of
//! anything but the ask it was at, so no cell's choice of units
//! unsays one. A unit that rested before rests again at its first
//! stop, whoever asked saying so, and that stop is held against no
//! other; one at the asking of a sort is no unit's, whichever it was
//! asked for. A conversation whose sort Slack wouldn't say, or twice
//! stopped at, rests again at the first stop asking it, for as long
//! as anything names it and until Slack answers of it; a rest running
//! is neither cut short nor made longer by a stop. A conversation a
//! stop rests whole is said in the journal by its id, since the count
//! of units at rest then rises by units Slack never failed on: a line
//! for each such stop, and a stop rests the asking. Slack's answer is
//! its word for a conversation only where it names the one asked of;
//! the first that names another, or none, is said in the journal by
//! the id asked, since were Slack's answer to change its shape every
//! conversation would go so, and a count wouldn't show why. No other
//! is said until [`RESTS_UNSAID`] asking rounds have gone by and
//! Slack has answered of one asked, so one odd answer doesn't spend
//! the line for good and a changed shape says it once.
//!
//! Every rest and held stop is kept only while the daemon runs. One
//! started again asks of each conversation anew, so a conversation
//! Slack faults on stops two rounds again after each start, and what
//! is said here of how little one costs holds between two starts.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use serde_json::Value;

use super::unit::{Listed, Sort, sort_of};
use super::{RESTS_UNREAD, Short, Unit, say, short};
use crate::{Account, Slack};

/// The asking rounds a conversation Slack wouldn't say the sort of is
/// left unasked: two hours of them, since what a conversation is
/// doesn't change, and an id Slack can't find it seldom finds later.
pub const RESTS_UNSAID: u32 = 240;

/// The asking rounds a stop at a conversation is held, so a second
/// within them rests it: as long as that rest, which leaves room for
/// the rounds other conversations stop meanwhile, and past which two
/// faults are two.
pub const STOP_HELD: u32 = RESTS_UNREAD;

/// What a stop of the asking rests ([`Sorts::stopped`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Nothing: it is held, the first at its conversation.
    Held,
    /// The unit asked of and no other of its conversation.
    RestsUnit,
    /// Every unit of the conversation.
    RestsAll,
}

/// A stop of the asking held against a conversation.
#[derive(Debug)]
struct Hold {
    /// The unit asked of, none where the conversation's sort was.
    at: Option<Unit>,
    /// The asking rounds it is held yet.
    rounds: u32,
    /// The other units of the conversation Slack has read since: each
    /// was asked of in one of those rounds, so no more than they ask.
    read: BTreeSet<Unit>,
}

impl Hold {
    /// A stop just made at `at`, with nothing read since.
    fn at(at: Option<&Unit>) -> Self {
        Self {
            at: at.cloned(),
            rounds: STOP_HELD,
            read: BTreeSet::new(),
        }
    }
}

/// What Slack has said each conversation is, and those it wouldn't say
/// it of.
#[derive(Debug, Default)]
pub struct Sorts {
    /// What sort Slack answered each conversation is.
    learned: BTreeMap<String, Sort>,
    /// Each conversation Slack wouldn't say the sort of, or a stop of
    /// the asking rested, and the asking rounds it rests yet: none once
    /// its rest is over, when it is kept only while something names it.
    /// So it holds no more than were asked of in as many rounds as the
    /// longest rest, each costing an ask to add, and those named.
    unsaid: BTreeMap<String, u32>,
    /// Each conversation an asking stopped at that doesn't rest for
    /// it, with the stop held: until Slack answers the ask it was at,
    /// a stop rests the conversation or the stop is [`STOP_HELD`]
    /// rounds old. A stop ends its asking round, so no more are held
    /// than that many.
    stopped: BTreeMap<String, Hold>,
    /// The first conversation Slack, asked of it, answered of another
    /// or named none, until it is said ([`Sorts::tells`]).
    astray: Option<String>,
    /// The conversation a stop of the asking just rested whole, until
    /// it is said ([`Sorts::tells`]): one a round at most, a stop
    /// ending its round.
    rested: Option<String>,
    /// Once one was said, the asking rounds yet in which no other is,
    /// and whether Slack has answered of a conversation asked since:
    /// another is said only with those rounds gone by and such an
    /// answer heard, so a Slack whose every answer changed shape says
    /// one line, and one that answers some so, one in that many rounds.
    told_astray: Option<(u32, bool)>,
}

impl Sorts {
    /// What sort of conversation `id` is, as far as Slack has said: a
    /// direct message where this round's `listed` holds it as one, and
    /// otherwise what it answered when asked, none where it wasn't.
    pub fn of(&self, id: &str, listed: &Listed) -> Option<Sort> {
        if listed.direct(id) {
            Some(Sort::Direct)
        } else {
            self.learned.get(id).copied()
        }
    }

    /// Whether `id` is left unasked for now, Slack having said no sort
    /// of it or the asking having stopped at it.
    pub fn rests(&self, id: &str) -> bool {
        self.unsaid.get(id).is_some_and(|rests| *rests > 0)
    }

    /// Whether `id` is counted as at rest: it rests, or its rest is
    /// over and Slack has answered nothing of it since, so one whose
    /// rest ends with a round isn't counted as read in it. Only the
    /// count reads this: what is asked goes by [`Sorts::rests`], or
    /// one whose rest is over would never be asked again.
    pub fn counted_at_rest(&self, id: &str) -> bool {
        self.unsaid.contains_key(id)
    }

    /// Takes that Slack said `id` is of `sort`: its word alone, which
    /// only [`Sorts::took`] and this module's cases hand it.
    pub(super) fn learn(&mut self, id: &str, sort: Sort) {
        self.learned.insert(id.to_owned(), sort);
    }

    /// Asks Slack what sort of conversation `id` is and keeps what it
    /// answers ([`Sorts::took`]).
    pub fn asked(&mut self, slack: &Slack, account: &Account, id: &str) -> Result<Sort, Short> {
        let said = slack
            .ask(account, "conversations.info", &[("channel", id)])
            .ok();
        self.took(id, said.as_ref())
    }

    /// Keeps what Slack `said` when asked what sort of conversation
    /// `id` is, none where it gave no answer. One it won't say the sort
    /// of, or answers of another than `id`, rests, and is unread. A
    /// stop keeps nothing: whoever asked says it ([`Sorts::stopped`]),
    /// as of a stop at what a unit holds, so each is held once. Any
    /// answer of `id` itself unsays a stop at the asking of its sort,
    /// and none at a unit of it, of which it says nothing.
    pub(super) fn took(&mut self, id: &str, said: Option<&Value>) -> Result<Sort, Short> {
        let sort = match said.map(short) {
            None | Some(Some(Short::Stop)) => return Err(Short::Stop),
            Some(Some(_)) => None,
            Some(None) => {
                let of = said.filter(|said| is_of(said, id));
                match (&of, &mut self.told_astray) {
                    (Some(_), Some((_, answered))) => *answered = true,
                    (None, None | Some((0, true))) => {
                        self.astray.get_or_insert_with(|| id.to_owned());
                    }
                    _ => {}
                }
                of.and_then(sort_of)
            }
        };
        self.unsay(id, None);
        let Some(sort) = sort else {
            self.unsaid.insert(id.to_owned(), RESTS_UNSAID);
            return Err(Short::Unread);
        };
        self.unsaid.remove(id);
        self.learn(id, sort);
        Ok(sort)
    }

    /// Takes that the asking stopped at the conversation `id`, asked
    /// what `unit` of it holds, or its sort where there is none, and
    /// answers what rests for it. A unit is read only once its
    /// conversation's sort is said, so a stop with none said was at
    /// the asking of that, whichever unit it was asked for. A first
    /// stop is held ([`STOP_HELD`]). The second at the same unit while
    /// the first is held rests that unit, which whoever asked keeps,
    /// and is held as the first was, as is the one stop at a unit
    /// Slack has read since a stop held at another ask. One at a unit
    /// that `rested` before rests it again and is held against
    /// nothing. The second at the sort, the first at the sort of one
    /// that rested before, and one at any other ask of `id` than a
    /// stop held each rest the conversation, which is then said by
    /// its id ([`Sorts::tells`]). One at an `id` whose rest runs yet
    /// changes nothing.
    pub fn stopped(&mut self, id: &str, unit: Option<&Unit>, rested: bool) -> Stop {
        // Nothing asks of one at rest; were it asked, its rest stands
        // as it is.
        if self.rests(id) {
            return Stop::RestsAll;
        }
        let at = unit.filter(|_| self.learned.contains_key(id));
        if rested && at.is_some() {
            return Stop::RestsUnit;
        }
        let stop = match (self.stopped.get(id), at) {
            (None, at) if at.is_some() || !self.unsaid.contains_key(id) => Stop::Held,
            (Some(held), Some(at)) if held.at.as_ref() == Some(at) => Stop::RestsUnit,
            (Some(held), Some(at)) if held.read.contains(at) => Stop::Held,
            _ => Stop::RestsAll,
        };
        if stop == Stop::RestsAll {
            self.stopped.remove(id);
            self.unsaid.insert(id.to_owned(), RESTS_UNREAD);
            self.rested = Some(id.to_owned());
        } else {
            self.stopped.insert(id.to_owned(), Hold::at(at));
        }
        stop
    }

    /// Takes that Slack answered of what `unit` of the conversation
    /// `id` holds, whatever it answered: a stop held at that unit is
    /// unsaid, and no stop at another ask of `id`, which keeps that
    /// the unit was `read` where Slack gave what it holds. That `id`
    /// rested before is unsaid too, as its sort being said unsays it.
    /// A rest that runs yet stands.
    pub fn answered(&mut self, id: &str, unit: &Unit, read: bool) {
        self.unsay(id, Some(unit));
        if let Some(held) = self.stopped.get_mut(id).filter(|_| read) {
            held.read.insert(unit.clone());
        }
        if self.unsaid.get(id) == Some(&0) {
            self.unsaid.remove(id);
        }
    }

    /// Unsays the stop held at `id` where it was at `ask`: a unit of
    /// it, or its sort where none.
    fn unsay(&mut self, id: &str, ask: Option<&Unit>) {
        if self
            .stopped
            .get(id)
            .is_some_and(|held| held.at.as_ref() == ask)
        {
            self.stopped.remove(id);
        }
    }

    /// Says in `notes` the conversation a stop just rested whole, by
    /// its id, and the first conversation Slack answered of another
    /// than asked, by the id asked, and no other until [`RESTS_UNSAID`]
    /// asking rounds have gone by and Slack has answered of one asked:
    /// it rests as any with no sort said, which the round's count
    /// holds with every other reason.
    pub fn tells(&mut self, notes: &mut dyn Write) {
        if let Some(id) = self.rested.take() {
            say(
                notes,
                &format!(
                    "<4>Slack stopped the asking again at the conversation {id}, so every \
                     unit of it rests {RESTS_UNREAD} asking rounds, those Slack wasn't asked \
                     of too"
                ),
            );
        }
        if let Some(id) = self.astray.take() {
            self.told_astray = Some((RESTS_UNSAID, false));
            say(
                notes,
                &format!(
                    "<4>Slack, asked what the conversation {id} is, answered of another or \
                     named none, so it is read for no cell and asked again {RESTS_UNSAID} \
                     asking rounds on. Where every conversation goes so, Slack's answer has \
                     changed and this reader no longer follows it. No other is said until \
                     those rounds have gone by and Slack has answered of one asked"
                ),
            );
        }
    }

    /// Takes that a round asking Slack went by: each rest is one round
    /// shorter, as is the quiet after an answer gone astray was said,
    /// and each stop one round older, forgotten at its last.
    pub fn turned(&mut self) {
        for rests in self.unsaid.values_mut() {
            *rests = rests.saturating_sub(1);
        }
        if let Some((quiet, _)) = &mut self.told_astray {
            *quiet = quiet.saturating_sub(1);
        }
        self.stopped.retain(|_, held| {
            held.rounds = held.rounds.saturating_sub(1);
            held.rounds > 0
        });
    }

    /// Keeps what was learnt only of the conversations `named` holds,
    /// those a unit names or a message waits in. What rests is kept
    /// whatever names it, and a stop for its age whatever does; one
    /// whose rest is over, only while something names it.
    pub fn keep(&mut self, named: impl Fn(&str) -> bool) {
        self.learned.retain(|id, _| named(id));
        self.unsaid.retain(|id, rests| *rests > 0 || named(id));
    }
}

/// Whether Slack's answer `said` is of the conversation `id`, the one
/// it was asked of.
fn is_of(said: &Value, id: &str) -> bool {
    said.pointer("/channel/id").and_then(Value::as_str) == Some(id)
}

#[cfg(test)]
mod tests;
