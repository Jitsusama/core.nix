//! What the node does of a carry between two workers it made that
//! the worker the session left never told it of: it gives by the
//! line that worker swore to, which the worker the session went to
//! tells it.
//!
//! A worker tells the machine that made it of a carry it made to a
//! worker beside it (`told_beside.rs`), and one that is gone before
//! that machine's node answers again tells nothing. The worker it
//! carried to is still there, and its bare word that a session came
//! to it would give it any quest it names. So the worker that
//! carries swears a line of the carry to the one it carries to,
//! under a key only it and this machine hold
//! ([`crate::share::exchange::carried_beside::sworn`]), and that one
//! tells this node the line over its own link.
//!
//! The line gives what the telling of the worker that left would
//! have given, by the same marks ([`Shared::give_one_told`]), and
//! only where its hash holds under the key this machine said the
//! worker it names as left, and the machine it names as gone to is
//! the worker that tells it. That key is of the worker's name and
//! of the way its make booked it over, and the make is the newest
//! this node's book keeps of the name, released or not: so a
//! machine made again under a name over another way is told for by
//! nothing the one before it swore. Where the book keeps no make of
//! the name, the key is the one this machine says a worker its own
//! dial reached at a place that is the name, of that name alone
//! ([`HeldBy::Place`]): a node dials each machine a line of its ways
//! names so and books none, and the line of such a worker gone was
//! judged under no key. A line is judged under the one key and
//! never the other, so a make that books a name ends what a machine
//! at a place of that name swore before it. A line read again gives
//! nothing more: a gift that stands is left, and one a person took
//! back stays taken back.

use std::collections::BTreeSet;

use serde_json::Value;

use super::super::{Shared, dialled};
use super::told_beside::Heard;
use crate::link::dial::Dial as _;
use crate::share::exchange::carried_beside::sworn::HeldBy;
use crate::share::ledger::is_quest;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Gives, for each sworn line a worker this node made tells it
    /// of, that worker a session on the line's quest, where the line
    /// holds ([`Places::sworn_holds`]) under the key of the newest
    /// make the book keeps of the worker the line says the session
    /// left, or, where it keeps none of that name, under the key of
    /// that name alone, the book read once a minute and only where
    /// a line is judged. The worker that tells is one
    /// by its link's way in, as for a carry told
    /// ([`Self::give_told_beside`]), and the one the line says the
    /// session left need be linked no longer: its marks here say
    /// what it held. Each pair is judged once a minute, and the log
    /// says one line a worker of those that don't hold, however many
    /// it tells of, until every one it tells of holds.
    ///
    /// [`Places::sworn_holds`]: crate::share::exchange::Places::sworn_holds
    pub(super) fn give_sworn_beside(&self) {
        let Some(shares) = self.shares.as_deref() else {
            return;
        };
        let others = self.others();
        let linked = |name: &str| others.iter().any(|one| one.worker && one.name == name);
        let (mut judged, mut made) = (BTreeSet::new(), None);
        for (teller, told) in shares.sworn_told() {
            if !linked(&teller) {
                continue;
            }
            let about = format!("{teller} told of a sworn carry that gives nothing");
            let mut unheld = None;
            for line in &told {
                let Some((from, quest)) = sworn_beside(line, &teller) else {
                    continue;
                };
                if !judged.insert((teller.clone(), from.to_owned(), quest.to_owned())) {
                    continue;
                }
                // The way the newest make of the worker that left
                // booked it over, as this node's dial of it said the
                // way, where the book keeps a make of it.
                let way = match made.get_or_insert_with(|| self.book.newest_made()) {
                    Ok(made) => Ok(made.get(from).map(|made| dialled(made).lasting())),
                    Err(error) => Err(format!(
                        "this node's book of machines made can't be read: {error}"
                    )),
                };
                // A make's key alone where the book keeps a make of
                // the name, and the key of the name alone where it
                // keeps none: a book that can't be read judges none.
                let holds = way.and_then(|way| {
                    let held = match way.as_ref() {
                        Some(Some(way)) => HeldBy::Make(way),
                        Some(None) => return Ok(false),
                        None => HeldBy::Place,
                    };
                    let unread = |error| format!("this node's secret can't be read: {error}");
                    shares.sworn_holds(line, held).map_err(unread)
                });
                match holds {
                    Ok(true) => {
                        self.give_one_told(shares, (from, Heard::Sworn), (&teller, quest), None);
                    }
                    Ok(false) => {
                        unheld.get_or_insert_with(|| {
                            format!(
                                "{about}: {quest}, which it says {from} carried there, whose \
                                 line bears no hash under the key this node said for {from}"
                            )
                        });
                    }
                    Err(why) => {
                        unheld.get_or_insert_with(|| {
                            format!("{about} yet, and it is judged again in a minute: {why}")
                        });
                    }
                }
            }
            match unheld {
                Some(line) if self.unreadable.first_of(&about, &line) => {
                    said!("mycelium: {line}");
                }
                Some(_) => {}
                None => self.unreadable.read_again(&about),
            }
        }
    }
}

/// The machine `line` says a session left and the quest it names,
/// where it is one this node judges: a line `teller` told that names
/// `teller` as where the session went and another machine as where
/// it left, and a quest by an id.
fn sworn_beside<'a>(line: &'a Value, teller: &str) -> Option<(&'a str, &'a str)> {
    let said = |name: &str| line.get(name).and_then(Value::as_str);
    let (from, quest) = (said("from")?, said("quest")?);
    let beside = said("to") == Some(teller) && from != teller;
    (beside && is_quest(quest)).then_some((from, quest))
}
