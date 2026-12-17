//! The end of a session the other end says: the letting go of what
//! the link holds of it, the ends a home node holds a while for a
//! worker's sessions, those a Have leaves unnamed, those of the
//! sessions a node that answers its end again has yet to say, a
//! held session's return, and the carrying out of an end whose
//! time has come.

use crate::link::messages::sent::read_back::ReadBack;
use crate::link::presence::heard::unkept::looks_after;
use crate::link::{End, LOOK_EVERY, names};
use crate::store::Store;
use std::collections::HashSet;
use std::io;
use std::time::Duration;

/// How long a home node holds a worker's word that a session ended
/// before carrying it out, for the session's return
/// ([`End::ending`]). A worker's node that reads its own fenced
/// session as ended says it again within a second: of 170 returns
/// measured in eleven minutes, the longest took 670 ms. It is
/// counted from that word, and a session that truly ended reads as
/// living that much longer. One whose link drops inside it is left
/// to the machine's watch, which carries it out at its time unless
/// a link with the machine stands then: that link holds it from
/// its Have, as one the Have left unnamed.
pub(in crate::link) const ENDS_AFTER: Duration = Duration::from_secs(20);

/// How long a home node holds a session a worker's Have left
/// unnamed before carrying its end out ([`End::hold_unnamed`]). A
/// worker's node replaced as it runs opens its next link naming
/// none, and has no session until each says its presence again. A
/// session tries its node's socket again 1, 3, 7, 15 and 31 s
/// after it went and every 30 s from then, so its next try comes
/// no more than 30 s after a node listens, and a minute is two
/// whole turns of that wait. It is counted from the Have, not from
/// when the link before dropped, so a node gone a while still has
/// its sessions' next try inside it. One that says its presence
/// later goes and comes back, which the log says with the time
/// where the link that carried the end out also hears the return
/// ([`End::returned`]); an end carried out with no link standing is
/// said as it goes ([`settle_left`]), and its return is a new
/// session's presence to the next link. A session that ended with
/// its node stands that minute past the Have, out of reach all the
/// while where its link dropped: only its presence clears that mark.
///
/// [`settle_left`]: crate::link::presence::heard::left::settle_left
pub(in crate::link) const PRESENTS_WITHIN: Duration = Duration::from_secs(60);

/// How long this end remembers an end it held and carried out, to say
/// how long after it the session returned ([`End::ended`]): a return
/// past the hold is the measure that says the hold is too short. It
/// is this link's memory alone, so a return over a later link isn't
/// said so. It is also how long after its link ended an end that
/// link left is given up ([`settle_left`]).
///
/// [`settle_left`]: crate::link::presence::heard::left::settle_left
pub(in crate::link) const RETURN_WATCHED: Duration = Duration::from_secs(10 * 60);

/// How many ends carried out are remembered so at once.
const MOST_ENDED: usize = 64;

/// What holds a session's end ([`HeldEnd`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::link) enum Why {
    /// The other end said the session ended.
    Said,
    /// The other end's Have left the session unnamed.
    Unnamed,
    /// The other end's node answers it again, and the session,
    /// which that node kept present as it went, has said no
    /// presence since ([`End::hear_back`]).
    Back,
}

/// An end held for a session of the other end's ([`End::ending`]).
#[derive(Clone, Copy)]
pub(in crate::link) struct HeldEnd {
    /// When it first came, which its hold is counted from.
    pub(in crate::link) came: tokio::time::Instant,
    /// How many times carrying it out has failed.
    tries: u32,
    /// When it is next tried, once its hold is over.
    next: tokio::time::Instant,
    /// What holds it, which its hold is sized by.
    pub(in crate::link) why: Why,
    /// Whether the other end has said its session ended, as it
    /// came or since. One it has is the other end's own word, and
    /// word that its node is away takes it back no more
    /// ([`End::hear_away`]).
    pub(in crate::link) said: bool,
}

impl HeldEnd {
    /// One that came now, held for `why`.
    pub(in crate::link) fn now(why: Why) -> Self {
        let came = tokio::time::Instant::now();
        Self {
            came,
            tries: 0,
            next: came,
            why,
            said: why == Why::Said,
        }
    }

    /// How long it is held from when it came: a session a Have
    /// left unnamed, or one a node that answers again has yet to
    /// say, has [`PRESENTS_WITHIN`] to say its presence, and a
    /// worker's word that one ended is held [`ENDS_AFTER`]. Which
    /// it is stays as it first came, so a word that one held for
    /// its presence ended moves nothing.
    /// It is the least an end is held: one is carried out at the
    /// first look after, up to [`LOOK_EVERY`] and that look's
    /// length on.
    pub(in crate::link) fn held_for(&self) -> Duration {
        match self.why {
            Why::Said => ENDS_AFTER,
            Why::Unnamed | Why::Back => PRESENTS_WITHIN,
        }
    }
}

/// How the sessions held for their presence fared: those a
/// worker's Have left unnamed ([`End::unnamed`]), and those a node
/// that answers its end again had yet to say
/// ([`Apart`](crate::link::presence::heard::away::Apart)).
#[derive(Default)]
pub(in crate::link) struct Fared {
    /// How many said their presence again inside the hold.
    back: usize,
    /// The longest one of those took.
    longest: Duration,
    /// How many had their end carried out.
    went: usize,
    /// How many had their hold taken back as the other end's node
    /// went, to be held for that instead ([`End::hear_away`]).
    taken: usize,
}

impl Fared {
    /// Counts no hold as taken back any more: the node's answer
    /// holds each such session anew, to be counted as it then
    /// fares, and one said of since is counted in no line.
    pub(in crate::link) fn held_anew(&mut self) {
        self.taken = 0;
    }
}

impl<S: Store> End<S> {
    /// Lets go of `session`, which the other end said has ended there: its
    /// presence, any word of it held back to put again, and, where this
    /// link kept it or an earlier one did that its Have named living,
    /// its refusal, so one said of it later is said again.
    /// The refusal of one it never kept stands ([`Refusals`]).
    ///
    /// The store is asked first, so an end it can't carry out leaves
    /// what the link holds of the session as it was for the next try
    /// ([`Self::end_one`]): its replies still followed, its presence
    /// still kept fresh.
    ///
    /// A wait of its word for another worker's end ([`Self::moving`])
    /// is remembered on: the end of a session this link never kept is
    /// the worker's to say as often as it likes, and forgetting the
    /// wait here would let it say an end and its presence again, turn
    /// about, and wait on another worker's id for good.
    ///
    /// What was read of the worker's sessions gone
    /// ([`last_words::LastWords`]) is dropped only where presence
    /// moved as the store was asked, a failed removal that let the
    /// presence go among them: the store answers an end of a session
    /// it never kept as one it carried out, and a worker that said
    /// such an end before each line signed by a name nobody holds
    /// would have the record read for every one (council 000151,
    /// F24, F25).
    ///
    /// [`Refusals`]: crate::link::presence::heard::refusals::Refusals
    /// [`last_words::LastWords`]: crate::link::last_words::LastWords
    pub(in crate::link) fn hear_ended(&mut self, session: &str) -> io::Result<()> {
        // One it told for the list alone leaves it, no end noted, and
        // a word of it let go since is said anew.
        if let Some(teller) = &self.tells_shown {
            teller.forget(session);
        }
        self.shown_refused.remove(session);
        let moved = self.store.presence_moved();
        let removed = self.store.remove_presence(session, &self.other);
        if self.store.presence_moved() != moved {
            self.last_words.let_go();
        }
        removed?;
        self.apart.said_of(session);
        // An end held for its presence is settled by this one, at an
        // end that carries each end said out as it comes.
        if let Some(held) = self.ending.remove(session)
            && let Some(fared) = self.tally_of(held.why)
        {
            fared.went += 1;
            self.held_fared(held.why, None);
        }
        if self.carried.remove(session) | self.lived.remove(session) {
            self.refusals.forget(session);
        }
        self.refusals.ended();
        self.routes.remove(session);
        self.spoken.remove(session);
        self.unkept.remove(session);
        self.unproven.remove(session);
        self.stripped.remove(session);
        self.renamed.remove(session);
        Ok(())
    }

    /// Whether this end holds an end the other says before carrying it
    /// out ([`Self::ending`]): a home node's end of a worker's link. A
    /// worker's own node, and a link between peers, carry each out as it
    /// comes.
    pub(in crate::link) fn holds_ends(&self) -> bool {
        self.worker && self.unstubbed.is_some()
    }

    /// Holds the end the other end said of `session`, from now
    /// where none is held. One held already stays counted from
    /// when it came and sized as it came, so saying it again
    /// holds it no longer, and is noted as said: the other end
    /// has said of the session since any word that its node went.
    pub(in crate::link) fn hold_said(&mut self, session: String) {
        self.apart.said_of(&session);
        (self.ending.entry(session))
            .and_modify(|held| held.said = true)
            .or_insert_with(|| HeldEnd::now(Why::Said));
    }

    /// Whether the store keeps `session` through this machine's link,
    /// so its end is one to hold: one this link put ([`Self::carried`]),
    /// one whose end is held already, one an earlier link to the
    /// machine left that this link's Have named as living
    /// ([`Self::lived`]), or one whose held end word that the other
    /// end's node went took back ([`Self::hear_away`]). A session
    /// living here, carried to the worker, is none of them.
    ///
    /// The store is read for none of it, since a worker says an end
    /// as often as it likes and a read is of every presence, on the
    /// thread all links share: what the store kept through the machine
    /// as the link began is settled by its Have, which names it or has
    /// its end held. A worker that sends no Have, as none does, has
    /// the end of a session an earlier link left carried out as it
    /// comes.
    pub(in crate::link) fn kept_through(&self, session: &str) -> bool {
        self.carried.contains(session)
            || self.ending.contains_key(session)
            || self.lived.contains(session)
            || self.apart.has_named(session)
    }

    /// Takes a worker's Have at a home node: each session the store
    /// keeps through its machine that the Have doesn't name as living
    /// has its end held, where any other end lets it go at once, and a
    /// held end of one it does name is taken back, where this link
    /// holds it: an end an earlier link left to its watch
    /// ([`Self::watch_left`]) is taken back only by the session's
    /// presence, kept. A worker's node
    /// replaced as it runs opens its link naming none, and its
    /// sessions say their presence again seconds later. Each is held
    /// from this Have, not from when its link dropped, so a node gone
    /// a while still has its sessions' next try inside the hold.
    /// One the other end named as its node went and has said
    /// nothing of since is held by that word instead
    /// ([`End::hear_away`]), and no end of it is held here; nor
    /// of any the Have leaves out while that node is gone still,
    /// which is held as one named is ([`End::held_while_gone`]).
    pub(in crate::link) fn hold_unnamed(&mut self, living: &HashSet<String>) {
        self.said_living(living);
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
                continue;
            }
            if living.contains(&presence.session) {
                self.lived.insert(presence.session);
            } else if !self.held_while_gone(&presence.session) {
                (self.ending.entry(presence.session)).or_insert_with(|| HeldEnd::now(Why::Unnamed));
            }
        }
        self.say_left_out_while_gone();
    }

    /// Takes a Have at any end but a home node's of a worker's link:
    /// each session the store keeps through the other end's machine
    /// that the Have doesn't name as living is let go at once, and the
    /// rest are remembered as an earlier link's ([`Self::lived`]).
    /// One the other end named as its node went and has said
    /// nothing of since stands as it stood: that node is gone, so
    /// a Have can say it neither living nor ended
    /// ([`End::hear_away`]). So does one whose end that node's
    /// answer holds ([`End::hear_back`]), which has until that
    /// hold is over to say its presence, as at a home node. And
    /// so does any the Have leaves out while that node is gone
    /// still, held from here as one named is
    /// ([`End::held_while_gone`]).
    pub(in crate::link) fn let_go_unnamed(&mut self, living: &HashSet<String>) {
        self.said_living(living);
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
                continue;
            }
            let left_out = !living.contains(&presence.session);
            if left_out
                && (self.ending.contains_key(&presence.session)
                    || self.held_while_gone(&presence.session))
            {
                continue;
            }
            if living.contains(&presence.session) {
                self.lived.insert(presence.session);
            } else {
                // A day is read behind this, and what the session
                // said is no more this machine's own for its presence
                // being let go (council 000117, F1).
                if matches!(self.whole.read_back, ReadBack::Owed) {
                    let names = names(&presence.session, &presence.body);
                    let names = names.iter().map(|name| name.to_ascii_lowercase());
                    self.day.let_go.extend(names);
                }
                // Letting go is tidying: a presence left behind is let
                // go when the next link to that machine starts.
                let _ = self.store.remove_presence(&presence.session, &self.other);
                self.last_words.let_go();
                self.carried.remove(&presence.session);
                self.lived.remove(&presence.session);
            }
        }
        self.say_left_out_while_gone();
    }

    /// Takes a Have's word that each of `living` lives as the other
    /// end's own word of it since: an end this link holds for one
    /// is taken back ([`Self::returned`]), and one named as the
    /// other end's node went is named no more, so that node's
    /// answer holds no end for it. Its mark stands: only a
    /// presence kept brings a session back in reach.
    pub(in crate::link) fn said_living(&mut self, living: &HashSet<String>) {
        let back: Vec<String> = (self.ending.keys())
            .filter(|session| living.contains(*session))
            .cloned()
            .collect();
        for session in back {
            self.returned(&session);
        }
        for session in living {
            self.apart.said_of(session);
        }
    }

    /// Drops the end held for `session`, which stands again: the store
    /// kept a presence of it the other end said since
    /// ([`Self::keep_presence`]), or a Have names it as living while
    /// this link holds its end. It
    /// stands as if no end had been said, and how long it took is said
    /// where no return on this link took longer; one held for its
    /// presence is counted for the one line said of them all
    /// ([`Self::held_fared`]). A presence refused, or held back
    /// to judge again, is no return until it is kept. Where the end
    /// was carried out already as its time came, by this link, the
    /// session went and came back for every machine told, and the log
    /// says how long its return took and how far past the hold that
    /// was: the measure the hold is sized by. One carried out with no
    /// link standing is said as it goes ([`settle_left`]), and its
    /// return reads to the next link as a new session's presence.
    ///
    /// [`settle_left`]: crate::link::presence::heard::left::settle_left
    pub(in crate::link) fn returned(&mut self, session: &str) {
        self.apart.said_of(session);
        if let Some(held) = self.ending.remove(session) {
            let took = held.came.elapsed();
            if let Some(fared) = self.tally_of(held.why) {
                fared.back += 1;
                fared.longest = fared.longest.max(took);
                self.held_fared(held.why, None);
            } else if self.longest_return.is_none_or(|longest| took > longest) {
                self.longest_return = Some(took);
                said!(
                    "{} said {} ended and said it again {} ms on, the longest it has \
                     taken a session to return over this link, so it stands",
                    self.other,
                    crate::declared::controls_escaped(session),
                    took.as_millis()
                );
            }
            return;
        }
        let Some(at) = (self.ended.iter()).position(|(ended, _)| ended == session) else {
            return;
        };
        if let Some((_, held)) = self.ended.remove(at)
            && held.came.elapsed() < RETURN_WATCHED
        {
            let took = held.came.elapsed();
            let session = crate::declared::controls_escaped(session);
            let how = match held.why {
                Why::Back => format!(
                    "{}'s node answered it again saying nothing of {session}, which said \
                     its presence",
                    self.other
                ),
                Why::Said | Why::Unnamed => format!(
                    "{} said {session} ended, or left it out of a Have, and said it again",
                    self.other
                ),
            };
            said!(
                "{how} {} ms on, after its end was carried out, so it went and came back: \
                 {} ms past the {} s its end was held",
                took.as_millis(),
                took.saturating_sub(held.held_for()).as_millis(),
                held.held_for().as_secs()
            );
        }
    }

    /// Counts the hold for `why` that word of the other end's node
    /// going took back, for the line of how those held so fared.
    pub(in crate::link) fn taken_back(&mut self, why: Why) {
        if let Some(fared) = self.tally_of(why) {
            fared.taken += 1;
        }
    }

    /// The count kept of how the sessions held for `why` fare,
    /// where one is kept: none of an end the other end said.
    fn tally_of(&mut self, why: Why) -> Option<&mut Fared> {
        match why {
            Why::Said => None,
            Why::Unnamed => Some(&mut self.unnamed),
            Why::Back => Some(&mut self.apart.fared),
        }
    }

    /// Says how the sessions held for their presence for `why`
    /// fared, in one line, once the end of none is held still: a
    /// node replaced as it runs leaves out every session it has,
    /// and a line for each return would be one for each of them.
    /// As the link ends it is said of those settled by then, with
    /// how many were still held, `handed` ([`Self::leave_held`]).
    /// Those whose hold word of the node's going took back are
    /// said with the rest, one a node's answer held only while no
    /// later answer has come ([`Fared::held_anew`]), and of them
    /// alone nothing is said: the line of the node's going counts
    /// them, said wherever the answer that held them was.
    /// While the link stands the line of a node that answers
    /// again is said once a minute at the most, counting on until
    /// the first look it is due at ([`Self::end_held`]): the other
    /// end says that word as often as it likes.
    pub(in crate::link) fn held_fared(&mut self, why: Why, handed: Option<usize>) {
        if self.ending.values().any(|held| held.why == why) {
            return;
        }
        let settled = (self.tally_of(why)).map_or(0, |fared| fared.back + fared.went);
        if settled == 0 {
            // None settled on this link: the line of the ends held as
            // it ends says all there is, or that of the node's going.
            if let Some(fared) = self.tally_of(why) {
                fared.taken = 0;
            }
            return;
        }
        if why == Why::Back && handed.is_none() && !self.apart.fared_due() {
            return;
        }
        let Some(fared) = self.tally_of(why) else {
            return;
        };
        let Fared {
            back,
            longest,
            went,
            taken,
        } = std::mem::take(fared);
        let handed = handed.unwrap_or(0);
        let on = if taken > 0 {
            format!(", and {taken} were held on as its node went")
        } else {
            String::new()
        };
        let still = if handed > 0 {
            format!(", and {handed} were still held as the link ended")
        } else {
            String::new()
        };
        let all = back + went + handed + taken;
        let which = match why {
            Why::Back => format!(
                "{}'s node answered it again saying nothing of {all} sessions it kept \
                 present as it went",
                self.other
            ),
            Why::Said | Why::Unnamed => {
                format!("{}'s Have left out {all} sessions it had", self.other)
            }
        };
        said!(
            "{which}: {back} said their presence again, the last {} ms on, so they \
             stand, and {went} were let go{on}{still}",
            longest.as_millis()
        );
    }

    /// Carries out each end held as long as it is held for
    /// ([`HeldEnd::held_for`]) whose next try is due, as it would
    /// have been as it came. One whose session has a
    /// word waiting to be judged is left: that word, kept, is its
    /// return, and refused for good carries the end out
    /// ([`Self::put_unkept`]).
    pub(in crate::link) fn end_held(&mut self) {
        let now = tokio::time::Instant::now();
        let due: Vec<String> = (self.ending.iter())
            .filter(|(session, held)| {
                held.came.elapsed() >= held.held_for()
                    && now >= held.next
                    && !self.unkept.contains_key(*session)
            })
            .map(|(session, _)| session.clone())
            .collect();
        for session in due {
            self.end_one(&session);
        }
        // A line held back as said too lately is said at the look
        // it is next due, where nothing else settles meanwhile.
        self.held_fared(Why::Back, None);
    }

    /// Carries out the end held for `session`, whose time has come,
    /// and remembers it a while, for its session's return
    /// ([`Self::ended`]). One that can't be carried out stays held and
    /// is tried again ever less often, as the unkept are
    /// ([`looks_after`]), since each try writes to the store; that is
    /// said at the first, and once more when a later try carries it
    /// out.
    fn end_one(&mut self, session: &str) {
        let Some(held) = self.ending.remove(session) else {
            return;
        };
        match self.hear_ended(session) {
            Ok(()) => {
                if held.tries > 0 {
                    said!(
                        "let go of {}, which {} said ended, at try {}",
                        crate::declared::controls_escaped(session),
                        self.other,
                        held.tries + 1
                    );
                }
                (self.ended).retain(|(ended, held)| {
                    ended != session && held.came.elapsed() < RETURN_WATCHED
                });
                if self.ended.len() >= MOST_ENDED {
                    self.ended.pop_front();
                }
                self.ended.push_back((session.to_owned(), held));
                if let Some(fared) = self.tally_of(held.why) {
                    fared.went += 1;
                    self.held_fared(held.why, None);
                }
            }
            Err(error) => {
                if held.tries == 0 {
                    said!(
                        "couldn't let go of {}, which {} said ended, so looks try again, \
                         ever less often: {error}",
                        crate::declared::controls_escaped(session),
                        self.other
                    );
                }
                let tries = held.tries.saturating_add(1);
                let next = tokio::time::Instant::now() + LOOK_EVERY * looks_after(tries);
                let again = HeldEnd {
                    tries,
                    next,
                    ..held
                };
                self.ending.insert(session.to_owned(), again);
            }
        }
    }
}
