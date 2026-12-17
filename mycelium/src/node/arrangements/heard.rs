//! An arrangement a link heard from the machine at its other end, as
//! the link's end hands it to this node to keep.
//!
//! It is taken from whom a bidding a link heard is
//! ([`Shared::hands_biddings`]): this node's own process, where it
//! keeps its links, and the end of its link with the machine that
//! made it. Never from another client of its socket, which could
//! arrange posts in the person's name with any author.
//!
//! What it is handed is another machine's to write: the name it is
//! handed in is a machine's or it is refused unsaid, and a refusal
//! shows no more of why than a line holds.
//!
//! One that says root's list declared it is the say of the machine
//! the person's configuration lays that list on, which makes its
//! worker machines: so it is kept only from the machine this node's
//! record says made it, where that record was laid as the machine
//! was made and not kept on an end's own first word, and a node no
//! machine made keeps none. One
//! for every repository is kept only where it says so declared.
//!
//! The realm's bearing comes the same way, said under the one key
//! `bearing`, which no arrangement holds: it is told apart here and
//! kept as a bearing is ([`Shared::bearing_heard`]).

use std::sync::atomic::{AtomicBool, Ordering};

use super::super::Shared;
use super::declared::{BY, EVERY};
use super::{NONE_KEPT, PERSON, bearing};
use crate::record::arrangement::{Arrangement, FROM_MOST, names_a_machine};
use crate::record::letters::shown;
use crate::store::Store;
use crate::wire::{Arranged, Reply, Response};

/// The most letters a refusal shows of why what was told reads as no
/// arrangement, which holds words of what was told: so few that the
/// refusal whole is under 240 letters where the machine's name is 34
/// or fewer.
const WHY_SHOWN: usize = 140;

impl<S: Store> Shared<S> {
    /// Takes the arrangement `heard` says a link heard, and answers
    /// the one then held by its key: that one, with the machine that
    /// told it, where it takes the place of the one held, and else
    /// the one held, which stays. Refused, nothing kept, from any
    /// asker but a link's end that may hand it one
    /// ([`Self::hands_biddings`]), which the log says once a run;
    /// where what was told reads as no arrangement or names another
    /// person than this node's; and where the node's arrangements
    /// don't keep it, saying why; where it says root's list
    /// declared it and `from` isn't the machine that made this one;
    /// and where it covers every repository and says no list did.
    /// Refused first, the name never said back, where `from` is no
    /// machine's name. What such an end
    /// hands it under the one key `bearing` is the realm's bearing,
    /// answered as [`Self::bearing_heard`] keeps it.
    pub(in crate::node) async fn arranged_asked(&self, heard: Arranged) -> Reply {
        static SAID: AtomicBool = AtomicBool::new(false);
        let Arranged { from, arrangement } = heard;
        if !names_a_machine(&from) {
            return Err(format!(
                "{NONE_KEPT}: `from` names no machine: a machine's name is 1 to {FROM_MOST} \
                 letters, digits, `-`, `_` and `@`"
            ));
        }
        if !self.hands_biddings(&from).await {
            if !SAID.swap(true, Ordering::Relaxed) {
                said!(
                    "mycelium: a client of this node's socket, not a link's end that hands it \
                     one, handed it an arrangement in {from:?}'s name, which is refused"
                );
            }
            return Err(format!(
                "{NONE_KEPT}: an arrangement a link heard is handed this node only by a link's \
                 end in its own process or the end of its link with the machine that made it, \
                 never by another client of its socket"
            ));
        }
        if let Some(told) = bearing::told_in(&arrangement) {
            return self.bearing_heard(&from, told);
        }
        let one: Arrangement = serde_json::from_value(arrangement).map_err(|error| {
            let why = shown(&error.to_string(), WHY_SHOWN);
            format!("{NONE_KEPT}: what {from:?} told reads as no arrangement ({why})")
        })?;
        if one.person != PERSON {
            return Err(format!(
                "{NONE_KEPT}: what {from:?} told is {:?}'s, and this node keeps its one \
                 person's alone",
                one.person
            ));
        }
        if one.repository == EVERY && one.by != BY {
            return Err(format!(
                "{} keeps no arrangement: {from} tells one for every repository that no \
                 list of root's declared; arrange it there for one repository",
                self.machine
            ));
        }
        // A record kept on an end's own first word names whoever said
        // it first, a machine beside this one as easily as its maker.
        let maker = (self.shares.as_ref())
            .filter(|shares| matches!(shares.maker_said_first(), Ok(false)))
            .and_then(|shares| shares.maker().ok().flatten());
        if one.by == BY && maker.as_deref() != Some(from.as_str()) {
            let here = &self.machine;
            return Err(format!(
                "{here} keeps no arrangement: {from} says root's list declared it, and one \
                 so declared is kept only from the machine that made {here}; declare it in \
                 root's list there"
            ));
        }
        let held = (self.arrangements).arranged(one, &from, jiff::Timestamp::now());
        held.map(|held| Response::Arrangement(Box::new(held)))
            .map_err(|why| format!("{NONE_KEPT}: {why}"))
    }
}
