//! The end of a session the other end says: the letting go of what
//! the link holds of it, the ends a home node holds a while for a
//! worker's sessions, those a Have leaves unnamed, a held session's
//! return, and the carrying out of an end whose time has come.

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

/// An end a home node holds for a worker's session ([`End::ending`]).
#[derive(Clone, Copy)]
pub(in crate::link) struct HeldEnd {
    /// When it first came, which its hold is counted from.
    pub(in crate::link) came: tokio::time::Instant,
    /// How many times carrying it out has failed.
    tries: u32,
    /// When it is next tried, once its hold is over.
    next: tokio::time::Instant,
    /// Whether the worker said no end of it: its Have left it unnamed.
    pub(in crate::link) unnamed: bool,
}

impl HeldEnd {
    /// One that came now, the worker's own word, or its Have leaving
    /// the session `unnamed`.
    pub(in crate::link) fn now(unnamed: bool) -> Self {
        let came = tokio::time::Instant::now();
        Self {
            came,
            tries: 0,
            next: came,
            unnamed,
        }
    }

    /// How long it is held from when it came: a session a Have
    /// left unnamed has [`PRESENTS_WITHIN`] to say its presence,
    /// and a worker's word that one ended is held [`ENDS_AFTER`].
    /// Which of the two it is stays as it first came, so a word
    /// that one a Have left unnamed ended moves nothing.
    /// It is the least an end is held: one is carried out at the
    /// first look after, up to [`LOOK_EVERY`] and that look's
    /// length on.
    pub(in crate::link) fn held_for(&self) -> Duration {
        if self.unnamed {
            PRESENTS_WITHIN
        } else {
            ENDS_AFTER
        }
    }
}

/// How the sessions a worker's Have left unnamed fared ([`End::unnamed`]).
#[derive(Default)]
pub(in crate::link) struct Unnamed {
    /// How many said their presence again inside the hold.
    back: usize,
    /// The longest one of those took.
    longest: Duration,
    /// How many had their end carried out.
    went: usize,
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

    /// Whether the store keeps `session` through this machine's link,
    /// so its end is one to hold: one this link put ([`Self::carried`]),
    /// one whose end is held already, or one an earlier link to the
    /// machine left that this link's Have named as living
    /// ([`Self::lived`]). A session living here, carried to the
    /// worker, is none of them.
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
    pub(in crate::link) fn hold_unnamed(&mut self, living: &HashSet<String>) {
        let back: Vec<String> = (self.ending.keys())
            .filter(|session| living.contains(*session))
            .cloned()
            .collect();
        for session in back {
            self.returned(&session);
        }
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
                continue;
            }
            if living.contains(&presence.session) {
                self.lived.insert(presence.session);
            } else {
                (self.ending.entry(presence.session)).or_insert_with(|| HeldEnd::now(true));
            }
        }
    }

    /// Takes a Have at any end but a home node's of a worker's link:
    /// each session the store keeps through the other end's machine
    /// that the Have doesn't name as living is let go at once, and the
    /// rest are remembered as an earlier link's ([`Self::lived`]).
    pub(in crate::link) fn let_go_unnamed(&mut self, living: &HashSet<String>) {
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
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
    }

    /// Drops the end held for `session`, which stands again: the store
    /// kept a presence of it the other end said since
    /// ([`Self::keep_presence`]), or a Have names it as living while
    /// this link holds its end. It
    /// stands as if no end had been said, and how long it took is said
    /// where no return on this link took longer; one a Have left
    /// unnamed is counted for the one line said of them all
    /// ([`Self::unnamed_settled`]). A presence refused, or held back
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
        if let Some(held) = self.ending.remove(session) {
            let took = held.came.elapsed();
            if held.unnamed {
                self.unnamed.back += 1;
                self.unnamed.longest = self.unnamed.longest.max(took);
                self.unnamed_settled(0);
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
            said!(
                "{} said {} ended, or left it out of a Have, and said it again {} ms on, \
                 after its end was carried out, so it went and came back: {} ms past the \
                 {} s its end was held",
                self.other,
                crate::declared::controls_escaped(session),
                took.as_millis(),
                took.saturating_sub(held.held_for()).as_millis(),
                held.held_for().as_secs()
            );
        }
    }

    /// Says how the sessions a Have left unnamed fared, in one line,
    /// once the end of none is held still: a node replaced as it runs
    /// leaves out every session it has, and a line for each return
    /// would be one for each of them. As the link ends it is said of
    /// those settled by then, with how many were `handed` on still
    /// held ([`Self::leave_held`]).
    pub(in crate::link) fn unnamed_settled(&mut self, handed: usize) {
        if self.ending.values().any(|held| held.unnamed) {
            return;
        }
        let Unnamed {
            back,
            longest,
            went,
        } = std::mem::take(&mut self.unnamed);
        if back + went == 0 {
            // None settled on this link: the line of the ends held as
            // it ends says all there is.
            return;
        }
        let still = if handed > 0 {
            format!(", and {handed} were still held as the link ended")
        } else {
            String::new()
        };
        said!(
            "{}'s Have left out {} sessions it had: {back} said their presence again, \
             the last {} ms on, so they stand, and {went} were let go{still}",
            self.other,
            back + went + handed,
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
    }

    /// Carries out the end held for `session`, whose time has come,
    /// and remembers it a while, for its session's return
    /// ([`Self::ended`]). One that can't be carried out stays held and
    /// is tried again ever less often, as the unkept are
    /// ([`looks_after`]), since each try writes to the store; that is
    /// said at the first, and once more when a later try carries it
    /// out.
    fn end_one(&mut self, session: &str) {
        let Some(held) = self.ending.get(session).copied() else {
            return;
        };
        match self.hear_ended(session) {
            Ok(()) => {
                self.ending.remove(session);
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
                if held.unnamed {
                    self.unnamed.went += 1;
                    self.unnamed_settled(0);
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
