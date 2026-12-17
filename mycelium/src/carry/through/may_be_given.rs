//! Whether a worker may be given a session on a quest for a carry this
//! node asks, or one a worker it made told it of, judged apart from
//! the giving for the length of `../through.rs`.

use crate::carry::secrets;
use crate::share::exchange::Places;
use crate::share::ledger::{self, Held};

/// `quest`'s ledger, held, where a worker may be given a session on
/// it for a carry this node asks, or why none is. A quest this
/// machine doesn't share, one that ended and stopped among them, is
/// served to no link, so a session on it would bring nothing home,
/// and no end of it would take the session back
/// ([`Places::take_back_from_all`] runs as a shared quest's end stops
/// it). A ledger's file alone doesn't say a worker's link is served
/// the quest: one a person stopped sharing here is served to none,
/// whatever ledger of it is left, and one shared only for the quests
/// under it is withheld from every worker. A machine given a session
/// on the quest may ask by name any file of a scratch folder the
/// quest's ledger shares, this machine's handover of it among them.
/// Only that handover is looked through for a file that names a
/// secret ([`secrets::first_in`]), once, as the session is given, as
/// a carry made from here looks through it and gives no worker such a
/// handover: none is given a session while one is found, nor while
/// that can't be told. That look is made once, of the handover alone;
/// what is written there after, and each other folder it may ask, is
/// judged by name as it is asked and as it is sent
/// ([`crate::share::exchange::Exchange::stays_home`]). The ledger is
/// held while all that is read, and handed back held, so it stands
/// until the session is marked; no lock is made for a quest that has
/// no ledger.
pub(crate) fn a_session(shares: &Places, quest: &str) -> Result<Held, String> {
    let unshared = || "this machine doesn't share it".to_owned();
    let ledgers = shares.ledgers();
    if !ledger::is_quest(quest) || !ledgers.shares(quest) {
        return Err(unshared());
    }
    let held = match ledgers.hold_shared(quest) {
        Ok(Some(held)) => held,
        Ok(None) => return Err(unshared()),
        Err(error) => return Err(format!("its ledger can't be held: {error}")),
    };
    if ledgers.unshared(quest) {
        return Err("a person stopped sharing it here".to_owned());
    }
    if held.ledger.above {
        return Err("it is shared here only for the hyphae under it".to_owned());
    }
    let handover = shares.scratch.join(quest).join("handover");
    match secrets::first_in(&handover) {
        Ok(None) => Ok(held),
        Ok(Some(secret)) => Err(format!(
            "{} in its handover here names a secret, which a machine given a session \
             on it could ask for by name",
            secret.display()
        )),
        Err(error) => Err(format!(
            "its handover here can't be told free of secrets: {error}"
        )),
    }
}
