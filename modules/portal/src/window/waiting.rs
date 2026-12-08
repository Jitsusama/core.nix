//! The window's side of how long cells have waited on Joel: the node
//! asked since when each that needs him has, once for each change in
//! who needs him, and what the window says until it answers. The
//! cells' own records don't say it, so it comes after them, on a
//! thread of its own: the first frame is drawn from the cells alone
//! and waits on nothing, and whatever goes by the waits (the list's
//! order among the cells that need him, the place the line counts, the
//! cell next goes to) says in words that they aren't read yet until
//! they are, and never stands on waits read for other cells as though
//! they were these (the design's ruling, 2026-12-08).

use std::io::Write;

use super::Window;
use crate::cells::{self, Waits, Wants};
use crate::reach::Asked;

/// What a window holds of the waits it has asked the node for.
#[derive(Debug, Default)]
pub(super) struct Waiting {
    /// The cells whose waits the node was last asked for, until it
    /// answers that it can't say, when it's asked again as the cells
    /// next change.
    asked: Option<Wants>,
    /// The cells the waits now held were read for.
    read: Option<Wants>,
}

impl Waiting {
    /// What a window opens holding: waits read for `wants` before it
    /// opened, where they were.
    pub(super) fn opened(wants: Option<Wants>) -> Self {
        Self {
            asked: wants.clone(),
            read: wants,
        }
    }
}

impl<Out: Write> Window<Out> {
    /// Asks the node since when each cell that needs Joel has, where
    /// who needs him or what one asks has changed since it was last
    /// asked. Nothing is asked while no cell needs him.
    pub(super) fn read_waits(&mut self) {
        let wants = cells::wants(&self.held);
        if wants.is_empty() || self.waiting.asked.as_ref() == Some(&wants) {
            return;
        }
        self.waiting.asked = Some(wants.clone());
        // A thread that has gone leaves the waits unread, which is said
        // wherever they would be.
        let _ = self.reads.send(Asked::Waits(wants));
    }

    /// Takes the node's answer for `wants`: since when each has
    /// waited, where it said, which the list is laid by at once, the
    /// choice staying on its cell. An answer for cells other than
    /// those last asked for is old, and waits for the one asked since.
    pub(super) fn waited(&mut self, wants: Wants, since: Option<Waits>) {
        if self.waiting.asked.as_ref() != Some(&wants) {
            return;
        }
        let Some(since) = since else {
            self.waiting.asked = None;
            return;
        };
        self.order.waits = since;
        self.waiting.read = Some(wants);
        self.laid_by_waits();
    }

    /// Whether since when the cells that need Joel have isn't read:
    /// some need him, and the waits held were read for others or for
    /// none.
    pub(super) fn unread_waits(&self) -> bool {
        let wants = cells::wants(&self.held);
        !wants.is_empty() && self.waiting.read.as_ref() != Some(&wants)
    }
}
