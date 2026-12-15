//! A bidding a link heard from the machine at its other end, as the
//! link's end hands it to this node to keep.
//!
//! The end judges whether that machine's word is the person's. This
//! node takes one only from its own process, where it keeps its links,
//! never from another client of its socket, which could bid a post in
//! the person's name on any change.

use std::sync::atomic::{AtomicBool, Ordering};

use super::super::Shared;
use super::{NONE_KEPT, PERSON};
use crate::record::bidding::Bidding;
use crate::store::Store;
use crate::wire::{Bidden, Response};

impl<S: Store> Shared<S> {
    /// Takes the bidding `heard` says a link heard, and answers the
    /// one then held for its change and person: that one where it was
    /// bid later than the one held, and else the one held, which
    /// stays. Refused, nothing kept, from any asker but this node's
    /// own process, which the log says once a run; where what was told
    /// reads as no bidding or names another person than this node's;
    /// and where the node's biddings don't keep it, saying why.
    pub(in crate::node) fn bidden_asked(&self, heard: Bidden) -> Result<Response, String> {
        static SAID: AtomicBool = AtomicBool::new(false);
        let Bidden { from, bidding } = heard;
        let own = self
            .client
            .is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()));
        if !own {
            if !SAID.swap(true, Ordering::Relaxed) {
                said!(
                    "mycelium: a client of this node's socket, not a link's end, handed it a \
                     bidding in {from:?}'s name, which is refused"
                );
            }
            return Err(format!(
                "{NONE_KEPT}: a bidding a link heard is handed this node only by its own \
                 link's end, never by a client of its socket"
            ));
        }
        let bid: Bidding = serde_json::from_value(bidding).map_err(|error| {
            format!("{NONE_KEPT}: what {from:?} told reads as no bidding ({error})")
        })?;
        if bid.person != PERSON {
            return Err(format!(
                "{NONE_KEPT}: what {from:?} told is {:?}'s, and this node keeps its one \
                 person's alone",
                bid.person
            ));
        }
        let held = self.biddings.bid(bid, &from, jiff::Timestamp::now());
        held.map(Response::Bidding)
            .map_err(|why| format!("{NONE_KEPT}: {why}"))
    }
}
