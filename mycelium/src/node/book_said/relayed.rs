//! How the holds of relayed starts ended, as a node says them to the
//! end of a link and is told them by one.
//!
//! A start this node relayed to another machine is counted here and
//! begun there, and only the node there is told how its hold ended.
//! The end of the link between the two asks that node
//! ([`Shared::relayed_ended`]) and tells this one
//! ([`Shared::ended_from`]), so the book that counted a start says a
//! program that left as it began there, as it does of one begun
//! here.
//!
//! The end of a link the other machine dialled runs apart from this
//! node and says both at its socket. One the node keeps in its own
//! process asks at no socket: it reads and writes the book the node
//! hands its links as it is made ([`read_by`]).

use crate::link::Book;
use crate::link::starts::Asks;
use crate::node::Shared;
use crate::node::starts::Starts;
use crate::store::Store;
use crate::wire::relayed_ended::{Answered, Asked, HoldEnded, Told};
use crate::wire::{Reply, Response};
use std::sync::Arc;

/// This node's book of starts, as the ends of the links the node
/// keeps in its own process read and write it ([`Book`]).
///
/// Nothing is proved of who reads it, as an asker at the socket is
/// proved the end of a link ([`Shared::relayed_ended`]): only the
/// node's own links are handed it, and each end holds for itself
/// which machine it tells and whose telling it takes.
struct Own {
    /// The book.
    starts: Arc<Starts>,
    /// The machine this node runs on, whose holds the book says the
    /// ends of.
    here: String,
}

impl Book for Own {
    fn relayed_ended(&self, from: &str) -> Answered {
        self.starts.relayed_ended(&self.here, from)
    }

    fn ended_from(&self, from: &str, ended: &[HoldEnded]) -> (usize, usize) {
        self.starts.ended_from(from, ended)
    }
}

/// Hands the `links` the node on `here` keeps in its own process its
/// `book` of starts ([`Asks::ends_read_of`]), and gives the book
/// back: said once, as the node is made, so each such link's end
/// reads of it how the holds the other machine relayed ended and
/// gives it what the other end tells.
pub(in crate::node) fn read_by(book: Arc<Starts>, links: &Asks, here: &str) -> Arc<Starts> {
    links.ends_read_of(Arc::new(Own {
        starts: Arc::clone(&book),
        here: here.to_owned(),
    }));
    book
}

impl<S: Store> Shared<S> {
    /// Answers how the holds that `asked`'s machine's relayed starts
    /// began on this one ended ([`crate::wire::Request::RelayedEnded`]),
    /// by this node's own book ([`super::super::starts::Starts::relayed_ended`]).
    ///
    /// Only to the end of this node's link with that machine, proved
    /// as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]): a session's process can say a
    /// link's words at this socket, and how another session's hold
    /// ended is not its to read. A client that says no `from` is
    /// refused. What it gives: only the machine that relayed a start
    /// learns how the hold it began ended, and of no hold it didn't
    /// relay. Each refusal is one fixed line that names nothing the
    /// asker chose, and the log says nothing of an ask.
    pub(in crate::node) async fn relayed_ended(&self, asked: Asked) -> Reply {
        let here = &self.machine;
        let Some(from) = asked.from.as_deref() else {
            return Err(format!(
                "{here} says how the holds of relayed starts ended only to the end of its \
                 link with the machine that relayed them"
            ));
        };
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who asks couldn't be judged, so nothing is said of how a hold ended: {why}")
        })?;
        if !self.relays_as_end_of(from, &claims).await {
            return Err(format!(
                "{here} says how the holds of relayed starts ended only to the end of its \
                 link with the machine that relayed them, and this asker isn't proved that end"
            ));
        }
        Ok(Response::RelayedEnded(
            self.starts.relayed_ended(here, from),
        ))
    }

    /// Keeps how holds on `told`'s machine ended, as the end of this
    /// node's link with that machine tells it
    /// ([`crate::wire::Request::EndedFrom`]), each by the start this
    /// node's book counted ([`super::super::starts::Starts::ended_from`]),
    /// and answers [`Response::Noted`] once each is kept or needed
    /// no keeping.
    ///
    /// A telling past its bounds is refused whole ([`Told::amiss`]),
    /// and one from an asker not proved the end of this node's link
    /// with the machine it names ([`Self::relays_as_end_of`]): a
    /// session's process can say a link's words at this socket, and
    /// a hold's end is its machine's to say. What it gives: a
    /// machine says the end of holds on itself alone, a bounded
    /// count of them, and the book says an end only of a start it
    /// holds. Each refusal is one fixed line that names nothing the
    /// asker chose. The log says nothing of a telling: holds may end
    /// as fast as sessions begin them, and the book's file says each.
    ///
    /// Where the book's file took no line of an end, the start keeps
    /// it while this node runs and the telling is answered as failed,
    /// saying so; told again, it changes nothing and is answered
    /// [`Response::Noted`].
    pub(in crate::node) async fn ended_from(&self, told: Told) -> Reply {
        let here = &self.machine;
        if let Some(amiss) = told.amiss() {
            return Err(format!(
                "{here} takes no telling of how holds ended that is sent so: {amiss}"
            ));
        }
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who tells it couldn't be judged, so no end of a hold is kept: {why}")
        })?;
        if !self.relays_as_end_of(&told.from, &claims).await {
            return Err(format!(
                "{here} is told how holds ended on a machine only by the end of its link with \
                 that machine, and this asker isn't proved that end"
            ));
        }
        let starts = self.starts.clone();
        // Apart from the node's one thread: it is a line of the
        // book's file for each end kept.
        let kept = tokio::task::spawn_blocking(move || starts.ended_from(&told.from, &told.ended));
        match kept.await {
            Ok((_, 0)) => Ok(Response::Noted),
            Ok((_, unwritten)) => Err(format!(
                "{here} keeps how {unwritten} of those holds ended only while its node runs: \
                 its book's file took no line of them, and says each when it is next written \
                 whole, so none need be told again"
            )),
            Err(_) => Err(format!(
                "{here} couldn't be told how those holds ended, its book's keeping having \
                 failed: tell them again"
            )),
        }
    }
}
