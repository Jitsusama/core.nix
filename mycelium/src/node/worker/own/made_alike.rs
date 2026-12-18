//! Whether the machine a hold's session left was made by the machine
//! that made this one, said as the record of that hold is answered.
//!
//! A session carried at rest lands parked, and the harness that
//! wakes it holds the machine it left only as a name in its
//! handover, which a fenced command may have written. What two
//! machines of one maker have in common is that reader's to know;
//! which machines they are is the node's. So the node says it of
//! what it keeps itself, and of nothing a start says. The command
//! its holder keeps for the hold tells only that the start landed a
//! session parked. The machine is the one the book of starts keeps
//! as relaying that start with its carry kept
//! ([`crate::node::starts::Kept::arrival`]), a word this node keeps
//! only of a relay a link's key proved, of that machine's own
//! arrival. And its maker is what this node's record of that
//! machine says, held against the maker this node reads for itself
//! ([`Shared::reads_its_maker`]), as a sprout beside holds it. It
//! says nothing of what either machine holds or spends.

use super::super::super::Shared;
use crate::hold::Held;
use crate::store::Store;

/// Whether the session the hold `record` tells of left a machine
/// that the machine that made this one made too, read as it is
/// asked. Only of a hold whose command lands a carried session
/// parked ([`crate::carry::parked_arrival`]), whose newest start
/// here the book keeps as relayed with its carry kept, by a machine
/// other than this one. A hold marked as naming another's program
/// ([`Shared::is_marked`]) is said nothing of, since what the book
/// keeps of its first start is no word of what runs there by then.
/// Any of these unmet, a line the book let go among them, is no.
pub(super) fn left_one<S: Store>(shared: &Shared<S>, record: &Held) -> bool {
    if crate::carry::parked_arrival(&record.command).is_none() || shared.is_marked(&record.id) {
        return false;
    }
    let line = shared.starts.started(&record.id, &shared.machine);
    let kept = line.filter(|line| line.arrival.said());
    let from = kept.and_then(|line| line.relayed_from);
    from.is_some_and(|from| from != shared.machine && made_as_this_one(shared, &from))
}

/// Whether this node's record of the machine `named` says the
/// machine that made it is the one this node reads for itself as
/// having made this one. No record of it, a record that says no
/// maker, as that of a node from before the word, and a node that
/// reads no maker for itself are each no: a machine that only
/// stands beside this one by another word is not said to be made
/// alike.
fn made_as_this_one<S: Store>(shared: &Shared<S>, named: &str) -> bool {
    let record = (shared.store.machines().into_iter()).find(|one| one.name == named);
    let Some(said) = record.and_then(|one| one.made_by) else {
        return false;
    };
    shared.reads_its_maker().is_ok_and(|own| own == said)
}
