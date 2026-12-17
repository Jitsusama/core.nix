//! What this end hears of the other end's node being away, and of
//! its answering again. An end that runs apart from its node can
//! say the sessions that node's own process kept present neither
//! living nor ended while the node answers it nothing, so it names
//! them ([`Frame::Away`]) and says when the node answers again
//! ([`Frame::Back`]), to an end whose hello says `away`, as this
//! end's does. Each session named that this link keeps is held out
//! of reach from when the node went, and no end of one is carried
//! out for it, nor of one whose end this link holds for its
//! presence, which it can say to no node that is gone; from the
//! node's answer each that has said nothing since has
//! [`PRESENTS_WITHIN`] to say its presence, and one that says none
//! is let go then. A node that never answers again ends nothing:
//! its sessions stay out of reach until a link with the machine
//! says which live. A Have that comes while the node is gone can
//! say no session of it living or ended either, so it ends
//! nothing: each session the store keeps through the machine that
//! it leaves out is held as one named is ([`End::held_while_gone`]),
//! which is what keeps the sessions of a link made anew while the
//! node is gone, whose end says so ahead of its Have and knows
//! none to name. Over a link with the machine that keeps
//! copies neither comes this far: it is let go ahead of this as
//! every kind that doesn't cross there is, by that link's own line
//! (`lets_go_of_copies`).
//!
//! [`Frame::Away`]: crate::link::Frame::Away
//! [`Frame::Back`]: crate::link::Frame::Back

use crate::declared::controls_escaped;
use crate::link::presence::heard::ended::{Fared, HeldEnd, PRESENTS_WITHIN, Why};
use crate::link::{End, Housed, now};
use crate::store::Store;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;
use std::time::Duration;
use tokio::time::Instant;

/// How often at the most a link's log is told that the other end's
/// node went, and as often that it answers again and how the
/// sessions that answer found unsaid fared: an end at fault says
/// either as often as it likes, and a node that restarts is said
/// once each way. A going that follows an answer the log was told
/// of is said whatever the minute ([`End::hear_back`]).
const SAID_EVERY: Duration = Duration::from_secs(60);

/// What a link holds of the other end's node being away.
#[derive(Default)]
pub(in crate::link) struct Apart {
    /// The sessions out of reach for the other end's node being
    /// gone, which it has said nothing of since: those it named as
    /// the node went, and those whose end this link then held for
    /// their presence. Each is one this link keeps, and stays so
    /// until the other end says its end, which takes it from here
    /// ([`End::hear_ended`], [`End::hold_said`]), since a Have
    /// lets go of none of them ([`End::let_go_unnamed`]); so the
    /// other end can't fill it.
    named: BTreeSet<String>,
    /// When its node went, by its own clock as it said it, while
    /// it hasn't said that the node answers again.
    went: Option<i64>,
    /// How the sessions its node's answer found unsaid have fared
    /// ([`End::held_fared`]).
    pub(in crate::link) fared: Fared,
    /// When the log was last told that its node went.
    told_away: Option<Instant>,
    /// When the log was last told that its node answers again.
    told_back: Option<Instant>,
    /// When the log was last told how the sessions its node's
    /// answer found unsaid fared.
    told_fared: Option<Instant>,
    /// How many sessions a Have left out while its node was gone
    /// that are held for that going, and not yet told the log.
    left_out: usize,
    /// When the log was last told of sessions held so.
    told_left_out: Option<Instant>,
}

impl Apart {
    /// Takes `session` from those named, as the other end has said
    /// its presence or its end since, or named it living in a Have.
    pub(in crate::link) fn said_of(&mut self, session: &str) {
        self.named.remove(session);
    }

    /// Whether `session` is one the other end's node being gone
    /// holds out of reach, of which it has said nothing since.
    pub(in crate::link) fn has_named(&self, session: &str) -> bool {
        self.named.contains(session)
    }

    /// Whether the line of how the sessions a node's answer found
    /// unsaid fared is due, which it is noted as said now where
    /// so.
    pub(in crate::link) fn fared_due(&mut self) -> bool {
        due(&mut self.told_fared)
    }
}

/// Whether a line last said at `told` is due again, which it is
/// noted as said now where so.
fn due(told: &mut Option<Instant>) -> bool {
    let now = Instant::now();
    if told.is_some_and(|told| now.duration_since(told) < SAID_EVERY) {
        return false;
    }
    *told = Some(now);
    true
}

impl<S: Store> End<S> {
    /// Takes the other end's word that its node answers it no more
    /// since `since`, by its own clock, having kept `sessions`
    /// present. Each of them this link keeps is marked out of reach
    /// since then, no later than this end's clock reads now and no
    /// earlier than 1970, and is named until the other end says
    /// its presence or its end, or names it living in a Have. So
    /// is each session whose end this link holds for its presence,
    /// one a Have left unnamed or one the node's last answer found
    /// unsaid, and that hold is taken back: its session can say
    /// its presence to no node that is gone. An end the other end
    /// said over this link in so many words stands, and is carried
    /// out at its time: its session is passed over, neither marked
    /// nor named. So is a session this link doesn't keep, so the
    /// word marks and names no more than the link carries.
    pub(in crate::link) fn hear_away(&mut self, since: i64, sessions: Vec<String>) {
        let at = now();
        let marked = since.min(at).max(0);
        // A link its node keeps sees the mark as it makes it; one
        // that runs apart leaves the seeing to its node.
        let seen = (self.housed == Housed::InItsNode).then_some(at);
        let waiting: Vec<String> = (self.ending.iter())
            .filter(|(_, held)| !held.said)
            .map(|(session, _)| session.clone())
            .collect();
        for session in sessions.into_iter().chain(waiting) {
            let said = (self.ending.get(&session)).is_some_and(|held| held.said);
            if said || self.apart.named.contains(&session) || !self.kept_through(&session) {
                continue;
            }
            self.hold_while_gone(session, (marked, seen, at));
        }
        self.apart.went.get_or_insert(since);
        // A hold taken back may have been the last of its kind, and
        // the line of how the rest fared waited on it.
        self.held_fared(Why::Unnamed, None);
        self.held_fared(Why::Back, None);
        if due(&mut self.apart.told_away) {
            said!(
                "{other} says its node answers it no more, {ago} ms since: the {held} \
                 sessions kept here through it that it names or had yet to say again are \
                 out of reach from then, and no end of one is carried out until that node \
                 answers again",
                other = self.other,
                ago = at.saturating_sub(marked),
                held = self.apart.named.len()
            );
        }
    }

    /// Holds `session`, which the store keeps through the other
    /// end's machine, for that end's node being gone: marked out
    /// of reach since `marked`, as this end saw at `seen` by its
    /// clock `at`, an end held for its presence taken back, and
    /// named until the other end says of it.
    fn hold_while_gone(&mut self, session: String, (marked, seen, at): (i64, Option<i64>, i64)) {
        let mark = (self.store).mark_unreachable(&session, &self.other, marked, seen, at);
        if let Err(error) = mark {
            said!(
                "couldn't mark {} out of reach: {error}",
                controls_escaped(&session)
            );
        }
        if let Some(held) = self.ending.remove(&session) {
            self.taken_back(held.why);
        }
        self.apart.named.insert(session);
    }

    /// Whether `session`, which the store keeps through the other
    /// end's machine and its Have left out, is held for that end's
    /// node being gone, which it is from here where that node is
    /// gone still: such a Have can say no session of that node
    /// living or ended, and its end may know none to name, as one
    /// whose link is made anew while the node is gone does. One
    /// whose end is held already is left to that hold, which while
    /// the node is gone is the other end's own word that it ended.
    pub(in crate::link) fn held_while_gone(&mut self, session: &str) -> bool {
        if self.apart.named.contains(session) {
            return true;
        }
        let Some(went) = self.apart.went else {
            return false;
        };
        if self.ending.contains_key(session) {
            return false;
        }
        let at = now();
        let seen = (self.housed == Housed::InItsNode).then_some(at);
        self.hold_while_gone(session.to_owned(), (went.min(at).max(0), seen, at));
        self.apart.left_out += 1;
        true
    }

    /// Tells the log, once a minute at the most, how many sessions
    /// the Have just taken left out that are held for the other
    /// end's node being gone ([`Self::held_while_gone`]).
    pub(in crate::link) fn say_left_out_while_gone(&mut self) {
        let held = std::mem::take(&mut self.apart.left_out);
        if held == 0 || !due(&mut self.apart.told_left_out) {
            return;
        }
        said!(
            "{other}'s Have came while its node answers it nothing: the {held} sessions \
             kept here through it that it leaves out are held out of reach as those that \
             node kept, and no end of one is carried out until that node answers again",
            other = self.other
        );
    }

    /// Takes the other end's word that its node answers it again,
    /// at `at` by its own clock: each session it named as the node
    /// went and has said nothing of since has its end held from
    /// now ([`Why::Back`]), carried out [`PRESENTS_WITHIN`] on
    /// unless it says its presence first, or a Have names it
    /// living ([`End::said_living`]). None of them has an end
    /// held already: word that the node went names no session
    /// whose end the other end said, and takes back each other
    /// hold. Each named is one this link keeps, as it was when it
    /// was named and no Have lets go of one since. The log is
    /// told once a minute at the most ([`SAID_EVERY`]), and the
    /// next word that the node went after it is told.
    pub(in crate::link) fn hear_back(&mut self, at: i64) {
        let went = self.apart.went.take();
        let named = std::mem::take(&mut self.apart.named);
        // Each hold the node's going took back is held anew here and
        // counted as it fares from now, as held on no more. One whose
        // session the other end said of since is held by nothing,
        // and no line counts it from here.
        self.apart.fared.held_anew();
        let mut held = 0_usize;
        for session in named {
            if let Entry::Vacant(free) = self.ending.entry(session) {
                free.insert(HeldEnd::now(Why::Back));
                held += 1;
            }
        }
        if !due(&mut self.apart.told_back) {
            return;
        }
        // The line of this answer says each session is let go a
        // minute on, so word that the node went again is said though
        // it comes inside a minute of the last such word said.
        self.apart.told_away = None;
        let Some(went) = went else {
            said!(
                "{} says its node answers it again, having said nothing of its going, so \
                 nothing is held for it",
                self.other
            );
            return;
        };
        said!(
            "{other} says its node answers it again, {away} ms after it went by {other}'s \
             clock: the {held} sessions it has said nothing of since have {within} s to say \
             their presence, and each that says none is let go then",
            other = self.other,
            away = at.saturating_sub(went).max(0),
            within = PRESENTS_WITHIN.as_secs()
        );
    }
}
