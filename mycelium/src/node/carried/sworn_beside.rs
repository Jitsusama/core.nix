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
//! the worker that tells it. A line read again gives nothing more:
//! a gift that stands is left, and one a person took back stays
//! taken back.

use std::collections::BTreeSet;

use serde_json::Value;

use super::super::Shared;
use super::told_beside::Heard;
use crate::share::ledger::is_quest;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Gives, for each sworn line a worker this node made tells it
    /// of, that worker a session on the line's quest, where the line
    /// holds ([`Places::sworn_holds`]). The worker that tells is one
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
        let mut judged = BTreeSet::new();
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
                match shares.sworn_holds(line) {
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
                    Err(error) => {
                        unheld.get_or_insert_with(|| {
                            format!(
                                "{about} yet, and it is judged again in a minute: this node's \
                                 secret can't be read: {error}"
                            )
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
