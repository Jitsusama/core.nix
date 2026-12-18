//! The ways that cross a link: whether they cross it at all, what an
//! end says of those its machine holds and what it keeps of those the
//! other end says, each by the rules of [`ways::Passing`].

use std::io;

use tokio::io::AsyncWrite;

use crate::link::membership::{self, Hello, Membership};
use crate::link::starts::{Asking, Starting};
use crate::link::tally::Counted;
use crate::link::ways;
use crate::link::{End, Frame, send};
use crate::store::Store;

/// The passing of ways over a link between this end, which
/// `membership` speaks for and whose way in `releases` the other's
/// machine or doesn't, and the `other`, where both say they pass them.
/// None over a link the other machine dialled by a key pinned to no
/// machine: a way is kept by who said it, and such an end is whichever
/// machine its hello says. So is the far end of a dialled line while
/// the ways kept speak against it ([`reached::Unheld`]), over which
/// the end neither says nor keeps any. It is told which machine
/// passed on the way that pinned the key the other end came in by,
/// where its line names one ([`ways::Passing::let_in_by_a_way`]),
/// and that a way's key let it in where the line names none
/// ([`ways::Passing::let_in_by_a_way_naming_none`]). So is it told
/// where this node's own dial reached the other end
/// `by_a_ways_line`, a line of the file written from the ways it
/// holds ([`ways::Passing::dialled_by_a_ways_line`]).
///
/// [`reached::Unheld`]: crate::link::reached::Unheld
pub(in crate::link) fn ways_of(
    starting: Option<&Starting>,
    membership: &impl Membership,
    other: &Hello,
    releases: bool,
    by_a_ways_line: bool,
) -> Option<Box<ways::Passing>> {
    let here = membership.hello();
    let dialled = matches!(
        starting.and_then(|starting| starting.asking.as_ref()),
        Some(Asking::Dialled)
    );
    if !(here.ways && other.ways) || (dialled && !membership.proves()) {
        return None;
    }
    let mut passing = ways::Passing::over(&here.machine, &other.machine, releases)?;
    // A key pinned from a way passed on is the word of the machine
    // that passed it on: where the line that let it in names that
    // machine, the passing finds the way by it, and holds what
    // vouches for the end to that very way.
    // One whose line names none is a way's key all the same, and
    // no hand's.
    match membership.passed_on_by() {
        Some(passer) => passing.let_in_by_a_way(passer),
        None if membership.pinned() == membership::Pinned::FromAWay => {
            passing.let_in_by_a_way_naming_none();
        }
        // And the place a line of the file written from the ways
        // dials is a way's word too, whatever names it.
        None if by_a_ways_line => passing.dialled_by_a_ways_line(),
        None => {}
    }
    Some(Box::new(passing))
}

impl<S: Store> End<S> {
    /// Whether ways cross this link: this machine made the other, or
    /// both declare themselves workers, as two agents' machines do, or the
    /// other is kept as having made this one and this one declares itself a
    /// worker. Any end can say in its hello that it made this machine,
    /// and one nobody made keeps the first that does, so that word
    /// counts only on a worker, as every machine made is. Unknown
    /// while only that would let them cross and this machine's node
    /// has yet to say what it declares.
    fn passes_ways(&self) -> Option<bool> {
        let Some(ways) = self.ways.as_deref() else {
            return Some(false);
        };
        if ways.made_it() || self.homed.both_work() {
            return Some(true);
        }
        if !self.made_by_other() {
            return Some(false);
        }
        self.homed.works_here()
    }

    /// Lets go the ways the other end said, which the log is told once
    /// a link.
    fn let_ways_go(&mut self) {
        if self.ways.as_deref_mut().is_some_and(ways::Passing::lets_go) {
            said!(
                "{} said ways it holds, which are let go: ways cross a link only between \
                 a worker and the machine that made it, or two that both declare \
                 themselves workers",
                self.other
            );
        }
    }

    /// Says to the other end the ways this machine holds that it hasn't
    /// said to it and didn't hear from it, its own first, where ways
    /// cross this link, once those it said that waited on what this
    /// machine declares are kept, or let go where they don't. They are
    /// read and written away from the link's own work.
    pub(in crate::link) async fn say_ways(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.unheld.is_some() {
            return Ok(());
        }
        match self.passes_ways() {
            Some(true) => {}
            Some(false) if self.ways.as_deref().is_some_and(ways::Passing::waits) => {
                self.let_ways_go();
                return Ok(());
            }
            _ => return Ok(()),
        }
        // Its maker's ways wait, for which who else made this machine
        // is not read, and those one said while the ways kept spoke
        // against it, for which it is.
        let made = self.made_by_other();
        let places = (self.exchange.as_ref())
            .filter(|_| !made && self.ways.as_deref().is_some_and(ways::Passing::waits))
            .map(|exchange| exchange.places().clone());
        let Some(mut passing) = self.ways.take() else {
            return Ok(());
        };
        // Those that waited are heard here, by what holds the far
        // end to its name now, read only where some wait.
        if passing.waits() {
            passing.named_ahead(self.held_to_its_name_ahead());
        }
        let (passing, says) = tokio::task::spawn_blocking(move || {
            let maker = ways::Maker::kept(made, places.as_ref());
            passing.hear(Vec::new(), ways::now(), &maker);
            let says = passing.say(ways::now());
            (passing, says)
        })
        .await
        .map_err(io::Error::other)?;
        self.ways = Some(passing);
        if says.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::Ways { ways: says }).await
    }

    /// Keeps the ways the other end said, each by the rules a way is
    /// kept by ([`ways::Passing::hear`]), none under the name of the
    /// machine that made this one but from that machine
    /// ([`ways::Maker`]), where ways cross this link;
    /// else they are let go, which the log is told once. Where that
    /// waits on what this machine declares, so do they, for the next
    /// look ([`Self::say_ways`]), which the log is told as the first
    /// of them waits. Those of a far end the ways kept speak against
    /// wait too, unkept, for the look that holds it: it says each
    /// once, and an hour would go by before it said them again.
    pub(in crate::link) async fn hear_ways(&mut self, said: Vec<ways::Said>) -> io::Result<()> {
        if self.unheld.is_some() {
            if let Some(ways) = self.ways.as_deref_mut() {
                ways.wait(said);
            }
            return Ok(());
        }
        match self.passes_ways() {
            Some(true) => {}
            Some(false) => {
                self.let_ways_go();
                return Ok(());
            }
            None => {
                let ways = self.ways.as_deref_mut();
                if ways.is_some_and(|ways| ways.wait(said)) {
                    said!(
                        "{} said ways it holds, which wait until {here}'s node has \
                         said whether {here} is a worker",
                        self.other,
                        here = self.here
                    );
                }
                return Ok(());
            }
        }
        let made = self.made_by_other();
        let places = (self.exchange.as_ref())
            .filter(|_| !made)
            .map(|exchange| exchange.places().clone());
        let Some(mut passing) = self.ways.take() else {
            return Ok(());
        };
        // What held the far end to its name is read as each frame
        // is heard too: its own word of its way is kept only where
        // something did.
        passing.named_ahead(self.held_to_its_name_ahead());
        let passing = tokio::task::spawn_blocking(move || {
            // Which machine made this one is read as each frame is
            // heard: an end may have said so since the last.
            let maker = ways::Maker::kept(made, places.as_ref());
            passing.hear(said, ways::now(), &maker);
            passing
        })
        .await
        .map_err(io::Error::other)?;
        self.ways = Some(passing);
        Ok(())
    }
}
