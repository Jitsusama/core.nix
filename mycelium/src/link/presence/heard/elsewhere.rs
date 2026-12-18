//! A worker's word of a session living on another machine, one it
//! links itself: kept for the node's list alone where this end's
//! node keeps such words, and let go where not.

use crate::link::said_together::Kind;
use crate::link::starts::Starting;
use crate::link::{End, Refused, link_stands, refusal_said, shown, stubs};
use crate::store::{Reading, Store};
use serde_json::Value;
use std::collections::HashSet;
use std::io;
use std::sync::Arc;

/// Whether this end keeps, for its node's list alone, a worker's word
/// of who lives on a machine that worker links itself ([`shown`]): its
/// node handed it where to keep one, and the link is one to a worker
/// by its way in. Only such an end says so in its hello
/// ([`Hello::lists`]): a machine is told it by the end that made it, and
/// any other would let each word go, said in its log, and never say
/// which machines it reaches, so it would be told for as long as its
/// link stood.
///
/// [`Hello::lists`]: crate::link::membership::Hello::lists
pub(in crate::link) fn keeps_shown(starting: Option<&Starting>, worker: bool) -> bool {
    worker && starting.is_some_and(|starting| starting.shown.is_some())
}

/// What became of a worker's word of a session living on a machine it
/// links itself, where it wasn't let go with a reason to say
/// ([`End::shown_kept`]).
enum Kept {
    /// It is kept for the node's list.
    Listed,
    /// A link of this node's own says who lives on that machine, so
    /// the word is let go and nothing is said of it.
    HeardHere,
    /// This node holds the session, or held it, by its id or by an
    /// address, so the word is let go for why it says, which a link
    /// says whole of a few in a while ([`Refusals::held_whole`]).
    ///
    /// [`Refusals::held_whole`]: crate::link::presence::heard::refusals::Refusals::held_whole
    Held(String),
}

impl<S: Store> End<S> {
    /// What becomes of `body`, a worker's word of `session` as living
    /// on another machine, `bare` where its frame held nothing beside
    /// it: kept for the node's list alone ([`shown`]) where this end's
    /// node keeps such words and it is one, and let go, said here,
    /// where not. Kept in no store, so it is judged by nothing, and no
    /// word of it is passed on.
    pub(in crate::link) async fn shown_or_dropped(
        &mut self,
        session: &str,
        body: &Value,
        bare: bool,
    ) -> Refused {
        let other = self.other.clone();
        let dropped = |why: &str| Refused::Dropped(format!("{other} told of {session} {why}"));
        let kept = if self.tells_shown.is_some() {
            self.shown_kept(session, body, bare).await
        } else {
            Err("as relayed from another machine, which a worker can't".to_owned())
        };
        let (why, held) = match kept {
            Ok(Kept::Listed) => {
                self.shown_refused.remove(session);
                return Refused::Unsaid;
            }
            Ok(Kept::HeardHere) => (None, false),
            Ok(Kept::Held(why)) => (Some(why), true),
            Err(why) => (Some(why), false),
        };
        // What it told of that session before stands no longer: its
        // newest word is the one let go.
        if let Some(teller) = &self.tells_shown {
            teller.forget(session);
        }
        // One this node hears of itself is the machine's to tell until it
        // hears which machines this node reaches, as at each opening of its
        // link, and nothing to say.
        let Some(why) = why else {
            return Refused::Unsaid;
        };
        // Said once: its machine says the word again as its session's state
        // moves, and each would be a line here. Past as many as one
        // machine's rows are kept, a session new to this end is let go
        // unsaid, which is said as the last is.
        let room = self.shown_refused.len() < shown::OF_ONE_MOST;
        if !(room && self.shown_refused.insert(session.to_owned())) {
            return Refused::Unsaid;
        }
        if self.shown_refused.len() == shown::OF_ONE_MOST {
            let most = shown::OF_ONE_MOST;
            return dropped(&format!(
                "{why}; that is {most} sessions whose word was let go, so a word of another \
                 is let go unsaid until one of them ends or is kept"
            ));
        }
        // A link's opening tells of every session on the machines it
        // links, so past a few in a while one held here is counted,
        // and each said is said with the other links of this node.
        if held {
            let now = tokio::time::Instant::now();
            self.say_refusals_owed(now);
            let ends = (self.other.as_str(), self.node.as_deref());
            if self.refusals.held_whole(ends, session, now) {
                let told = format!("{} told of {session} {why}", self.other);
                let line = refusal_said(&told, "so it isn't taken");
                self.say_together(Kind::Held, 1, line);
            }
            return Refused::Unsaid;
        }
        dropped(&why)
    }

    /// Keeps `body`, a worker's word of `session` as living on
    /// another machine, for the node's list alone, or answers why
    /// not, in words that end a log line ([`shown::told`]). What the
    /// node holds is read only once the word is one in the right
    /// shape, of a machine in its book the worker said it links.
    async fn shown_kept(
        &mut self,
        session: &str,
        body: &Value,
        bare: bool,
    ) -> Result<Kept, String> {
        let store = self.store.clone();
        // Heard ahead of the facts it was said after, it is weighed
        // by the machines those name ([`facts_passed`]).
        let door = shown::Door {
            here: &self.here,
            teller: &self.other,
            links: self.linked.passed.as_ref().unwrap_or(&self.linked.there),
        };
        let told = shown::told((session, body, bare), door, |machine| {
            store.is_worker(machine) || store.admitted_at(machine).is_some()
        })?;
        let (reading, gone) = self.held_and_gone().await.map_err(|error| {
            format!(
                "as living on another machine, which can't be weighed while the sessions \
                 held here go unread: {error}"
            )
        })?;
        let reach = stubs::reach(&reading);
        // A link the node let rest marks no drop, and stands no more:
        // a machine's word of who lives on its machine is the node's one
        // road to hearing of them, and what it dials the machine by.
        let at_rest = self.at_rest.clone();
        let linked = |machine: &str| {
            store.claimed_here().contains(machine)
                || (!reach.lost(machine)
                    && link_stands(&store, machine)
                    && at_rest.of_machine(machine).is_none())
        };
        if told.heard_here(linked) {
            return Ok(Kept::HeardHere);
        }
        match (told.held_as(&reading.presences, &gone), &self.tells_shown) {
            (Some(why), _) => Ok(Kept::Held(why)),
            (None, Some(teller)) => {
                let cut = told.cut();
                teller.keep(told)?;
                // Said of the first such row alone: a machine that tells so
                // tells so of every session of nine names or more.
                if let Some(cut) = cut.filter(|_| teller.first_cut()) {
                    said!(
                        "{} told of {session} {cut}: a room of an older build tells more than \
                         a row keeps, which is said once a link",
                        self.other
                    );
                }
                Ok(Kept::Listed)
            }
            (None, None) => Ok(Kept::Listed),
        }
    }

    /// The presences held here and the ids of the sessions held as
    /// gone, each read away from this end's thread, the second only
    /// once presence moved since it was last read.
    async fn held_and_gone(&mut self) -> io::Result<(Arc<Reading>, Arc<HashSet<String>>)> {
        let moved = self.store.presence_moved();
        let read = self.shown_gone.read_at(moved);
        let (store, unread) = (self.store.clone(), read.is_none());
        let (reading, gone) = tokio::task::spawn_blocking(move || {
            let gone = unread.then(|| shown::Gone::read(&store));
            (store.reading_away(), gone)
        })
        .await
        .map_err(io::Error::other)?;
        let gone = match (read, gone) {
            (Some(read), _) => read,
            (None, gone) => self.shown_gone.keep(moved, gone.unwrap_or_default()),
        };
        Ok((reading, gone))
    }
}
