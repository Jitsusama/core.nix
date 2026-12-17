//! The window's side of how long cells have waited on Joel: the node
//! asked since when each that needs him has, once for each change in
//! who needs him, and what the window says until it answers. The
//! cells' own records don't say it, so it comes after them, on a
//! thread of its own: the first frame is drawn from the cells alone
//! and waits on nothing, and whatever goes by the waits (the list's
//! order among the cells that need him, the cell next goes to) says
//! in words that they aren't read yet until they are, and never
//! stands on waits read for other cells as though they were these
//! (the design's ruling, 2026-12-08). The line counts the cells and
//! says no order, so nothing on it waits for them.
//!
//! The same answer says which of those cells want him only to have
//! seen a look that asks nothing of him. Where such a look is read
//! in its own cell and nowhere here, the cell needs nothing he can
//! do: the key that goes to the next cell that needs him passes it
//! and the line counts it out, and it is come to by its name as
//! before, which tells its session he saw it (looks/shows.rs).

use std::io::Write;

use super::Window;
use crate::cells::{self, Standing, Waits, Wants};
use crate::looks::Look;
use crate::reach::Asked;

/// What a window holds of the waits it has asked the node for.
#[derive(Debug, Default)]
pub(super) struct Waiting {
    /// The cells whose waits the node was last asked for, until it
    /// answers that it can't say, when it's asked again as the cells
    /// next change.
    asked: Option<Wants>,
    /// The cells the waits now held were read for, less each that
    /// has since stopped needing him or asked something else: its
    /// wait ended there, so it is no wait of the one it begins next.
    read: Wants,
    /// The looks among the wants of the cells read that ask nothing
    /// of him, each let go with its cell's wait.
    shows: Vec<Look>,
}

impl Waiting {
    /// What a window opens holding: waits read for `wants` before it
    /// opened, where they were.
    pub(super) fn opened(wants: Option<Wants>) -> Self {
        Self {
            asked: wants.clone(),
            read: wants.unwrap_or_default(),
            shows: Vec::new(),
        }
    }
}

impl<Out: Write> Window<Out> {
    /// Asks the node since when each cell that needs Joel has, where
    /// who needs him or what one asks has changed since it was last
    /// asked. Nothing is asked while no cell needs him. A wait held
    /// for a cell that needs him no more, or asks something else, is
    /// let go first: were it kept, a cell that came to need him again
    /// would stand on the wait it had before, said as though read.
    pub(super) fn read_waits(&mut self) {
        let wants = cells::wants(&self.held);
        let waiting = &mut self.waiting;
        waiting.read.retain(|want| wants.contains(want));
        let held = |address: &String| waiting.read.iter().any(|want| want.address == *address);
        self.order.waits.retain(|address, _| held(address));
        let shown = |look: &Look| look.address.as_ref().is_some_and(held);
        waiting.shows.retain(shown);
        if wants.is_empty() {
            waiting.asked = None;
            return;
        }
        if waiting.asked.as_ref() == Some(&wants) {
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
    /// With it come the looks among their wants that ask nothing of
    /// him, kept until their cells ask something else.
    pub(super) fn waited(&mut self, wants: Wants, since: Option<Waits>, shows: Vec<Look>) {
        if self.waiting.asked.as_ref() != Some(&wants) {
            return;
        }
        let Some(since) = since else {
            self.waiting.asked = None;
            return;
        };
        self.order.waits = since;
        self.waiting.read = wants;
        self.waiting.shows = shows;
        self.laid_by_waits();
    }

    /// Whether the cell at `address` wants him only to have seen a
    /// look that asks nothing of him, lies on its session's own
    /// machine and is read in that cell, nothing of it opening
    /// here: a cell next passes and the line counts out. One whose
    /// look opens here, or offers him a pick or takes his words,
    /// is none, nor one that needs him no more.
    pub(super) fn only_shows(&self, address: &str) -> bool {
        let its = |look: &&Look| look.address.as_deref() == Some(address);
        let shown = self.waiting.shows.iter().find(its);
        let led = shown.and_then(|look| self.led_by(look));
        led.is_some_and(|cell| cell.standing == Standing::NeedsYou)
    }

    /// How many cells other than the one shown want him only so:
    /// what the line's count of the cells that need him leaves out.
    /// The cell shown is counted as the line counts any he is in.
    pub(super) fn shown_only(&self) -> usize {
        let elsewhere = |look: &&Look| {
            let address = look.address.as_deref().unwrap_or_default();
            address != self.cell.address && self.only_shows(address)
        };
        self.waiting.shows.iter().filter(elsewhere).count()
    }

    /// Whether since when the cells that need Joel have isn't read:
    /// one of them needs him, or asks what it asks, since the waits
    /// held were read.
    pub(super) fn unread_waits(&self) -> bool {
        let read = &self.waiting.read;
        !cells::wants(&self.held)
            .iter()
            .all(|want| read.contains(want))
    }
}
