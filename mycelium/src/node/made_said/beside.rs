//! A maker's word that it started a machine at a place this node's
//! book holds no make at, where a way the node keeps reaches that
//! machine: one made beside the node, which a links file names.
//!
//! The node dials such a machine by a way it was given. Once that
//! way's way in says the machine stopped, the way stands aside and
//! is dialled again only as what names it names it afresh, which
//! whoever writes the links file does minutes after a start. The
//! program that started the machine knows the second it runs, so
//! its word has the way dialled then: one aside or at rest is
//! dialled once more, one waiting out a drawn wait is dialled
//! early, and each waits the least before the dials after that
//! ([`crate::link::budget::Budget::started`]), since a machine
//! just started answers no dial until its sshd listens.
//!
//! The word wakes a dial the node keeps already and gives its asker
//! nothing more: no way is kept for it and no record is moved, so
//! the machine reads as its next dial says. A place no kept way
//! reaches is refused as any place the book holds no make at is.
//!
//! The machine is the one the node keeps as reached over its
//! provider's way to the place ([`Store::named_over`]), which a
//! link over that way said.

use super::{kept, unkept};
use crate::link;
use crate::link::dial::{Dial as _, Program};
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// Why each way is dialled, as the lines the log holds of it end.
const WHY: &str = "its maker says it started";

impl<S: Store> Shared<S> {
    /// Answers a start said of `place`, `who` saying it, where the
    /// book holds no make standing there. Where a way kept now
    /// reaches the machine a link over this node's provider's way
    /// to the place named, each such way is dialled at once and
    /// waits the least before its dials after, and the word is
    /// kept; where a link holds the machine already, nothing is
    /// dialled, which is no refusal. Where no machine is known at
    /// the place, no way kept reaches it, or its name is the one
    /// the machine that keeps copies goes by, the word is `refused`
    /// as it was.
    pub(super) fn started_beside(&self, place: &str, who: &str, refused: String) -> Reply {
        let Some((machine, _)) = self.reached_at(place) else {
            return Err(refused);
        };
        let copies = link::copies::says_its_name(&self.store, &machine);
        if copies || self.at_rest.ways_to(&machine) == 0 {
            return Err(refused);
        }
        if self.store.claimed_here().contains(&machine) {
            let words = format!("{machine} is linked already, so nothing more is dialled");
            return Ok(Response::MadeSaid(unkept(words)));
        }
        // The least wait is begun before either dial is caused, so
        // the first of them that fails already waits it.
        self.bringing.budget().started(&machine);
        self.at_rest.aside().names(&machine, WHY);
        self.at_rest.waits_on(&machine, WHY);
        said!(
            "{machine}, no make of the book's, is said started at \"{}\", {} saying it, so \
             the way this node keeps to it is dialled now",
            place.escape_debug(),
            who.escape_debug()
        );
        Ok(Response::MadeSaid(kept(format!(
            "{machine} is no make of this node's book, but a way this node keeps reaches \
             it, and that way is dialled now"
        ))))
    }

    /// The machine this node keeps as reached over the way one of
    /// its providers has to `place`, as a link over that way last
    /// said its name, with that way: none where no link over such
    /// a way ever did.
    pub(super) fn reached_at(&self, place: &str) -> Option<(String, Program)> {
        self.providers.iter().find_map(|provider| {
            let way = Program::parse(&format!("{provider}:{place}")).ok()?;
            Some((self.store.named_over(&way.lasting()?)?, way))
        })
    }
}
