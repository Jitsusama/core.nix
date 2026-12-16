//! A bidding a link heard from the machine at its other end, as the
//! link's end hands it to this node to keep.
//!
//! The end judges whether that machine's word is the person's. This
//! node takes one from its own process, where it keeps its links, and
//! from the end of its link with the machine that made it, which that
//! machine dialled and so runs apart from the node: proved that end as
//! the one that hands it a secret's value is. Never from another
//! client of its socket, which could bid a post in the person's name
//! on any change.
//!
//! What it is handed is another machine's to write: the name it is
//! handed in is a machine's or it is refused unsaid, and a refusal
//! shows no more of why than a line holds.

use std::sync::atomic::{AtomicBool, Ordering};

use super::super::Shared;
use super::{NONE_KEPT, PERSON};
use crate::record::bidding::Bidding;
use crate::record::letters::shown;
use crate::store::Store;
use crate::store::folders::safe;
use crate::wire::{Bidden, Reply, Request, Response};

/// The most letters of the name a bidding is handed in: a machine's
/// name is a file's wherever the mesh keeps one by it.
const FROM_MOST: usize = 255;

/// The most letters a refusal shows of why what was told reads as no
/// bidding, which holds words of what was told.
const WHY_SHOWN: usize = 200;

impl<S: Store> Shared<S> {
    /// Answers what a link's end hands this node of the person's say
    /// at another machine: a bidding ([`Self::bidden_asked`]) or an
    /// arrangement ([`Self::arranged_asked`]).
    pub(in crate::node) async fn of_a_link(&self, heard: Request) -> Reply {
        match heard {
            Request::Bidden(heard) => self.bidden_asked(heard).await,
            Request::Arranged(heard) => self.arranged_asked(heard).await,
            _ => Err("only what a link heard of the person's say is answered so".to_owned()),
        }
    }

    /// Takes the bidding `heard` says a link heard, and answers the
    /// one then held for its change and person: that one where it was
    /// bid later than the one held, and else the one held, which
    /// stays. Refused, nothing kept, from any asker but a link's end
    /// that may hand it one ([`Self::hands_biddings`]), which the log
    /// says once a run; where what was told reads as no bidding or
    /// names another person than this node's; and where the node's
    /// biddings don't keep it, saying why. Refused first, the name
    /// never said back, where `from` is no machine's name.
    async fn bidden_asked(&self, heard: Bidden) -> Reply {
        static SAID: AtomicBool = AtomicBool::new(false);
        let Bidden { from, bidding } = heard;
        if from.len() > FROM_MOST || safe(&from).is_err() {
            return Err(format!(
                "{NONE_KEPT}: `from` names no machine: a machine's name is 1 to {FROM_MOST} \
                 letters, digits, `-`, `_` and `@`"
            ));
        }
        if !self.hands_biddings(&from).await {
            if !SAID.swap(true, Ordering::Relaxed) {
                said!(
                    "mycelium: a client of this node's socket, not a link's end that hands it \
                     one, handed it a bidding in {from:?}'s name, which is refused"
                );
            }
            return Err(format!(
                "{NONE_KEPT}: a bidding a link heard is handed this node only by a link's \
                 end in its own process or the end of its link with the machine that made \
                 it, never by another client of its socket"
            ));
        }
        let bid: Bidding = serde_json::from_value(bidding).map_err(|error| {
            let why = shown(&error.to_string(), WHY_SHOWN);
            format!("{NONE_KEPT}: what {from:?} told reads as no bidding ({why})")
        })?;
        if bid.person != PERSON {
            return Err(format!(
                "{NONE_KEPT}: what {from:?} told is {:?}'s, and this node keeps its one \
                 person's alone",
                bid.person
            ));
        }
        let held = self.biddings.bid(bid, &from, jiff::Timestamp::now());
        held.map(|held| Response::Bidding(Box::new(held)))
            .map_err(|why| format!("{NONE_KEPT}: {why}"))
    }

    /// Whether the process asking is a link's end that hands this
    /// node what `from` told: this node's own process, where the
    /// links it keeps run, or the end of its link with `from`, proved
    /// as one that relays a start is ([`Shared::relays_as_end_of`]),
    /// where `from` is the machine this node's record says made it.
    /// A session's process can say a link's words at this socket, so
    /// what the asker says of itself counts for nothing; and a
    /// machine beside this one is taken from over no link it dialled
    /// yet.
    pub(in crate::node) async fn hands_biddings(&self, from: &str) -> bool {
        let own = |pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id());
        if self.client.is_some_and(own) {
            return true;
        }
        let maker = (self.shares.as_ref()).and_then(|shares| shares.maker().ok().flatten());
        if maker.as_deref() != Some(from) {
            return false;
        }
        let Ok((_, claims)) = self.judged().await else {
            return false;
        };
        self.relays_as_end_of(from, &claims).await
    }
}
