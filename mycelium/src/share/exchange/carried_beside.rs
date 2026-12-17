//! A session on a quest given to a worker on the word of the worker
//! beside it that carried one there, both made by this machine.
//!
//! A worker given a quest to write may carry a session of it to a
//! worker beside it over their own link, with this machine's node
//! silent. This machine takes nothing a worker says of a quest it
//! never gave it ([`super::Exchange`]), so what that session writes
//! where it landed would reach here by no road. Once this machine's
//! node answers again it hears, from the worker the session left,
//! the line that worker kept of the carry, and gives the worker it
//! went to a session on the quest by this: the mark a carry this
//! node asks itself makes ([`Places::session_for_a_carry`]), which
//! a person takes back as any gift.
//!
//! The word is a worker's, so it gives nothing the worker that says
//! it doesn't hold by this machine's own marks: only a quest that
//! worker was given here to write or as a session, and only while a
//! person's taking back of it from the worker named stands lifted
//! or was never made. Which machines are workers this node made is
//! its node's to say, and whoever asks this has asked it.
//!
//! Where the worker that carried is gone before this machine's node
//! answers again, the worker the session went to tells of the carry
//! in its place, by a line the one that left swore to ([`sworn`]).

use std::fs;
use std::io;

use super::{ASKED, Places, SESSION, is_quest, may_be_machine};

pub mod sworn;

/// What became of a session a worker's told carry asked for another
/// ([`Places::give_as_carried_beside`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarriedBeside {
    /// The worker it went to is given a session on the quest by this
    /// telling: the carry's own where it was given nothing of the
    /// quest, and a person's where a person gave it the quest to
    /// read (`read`).
    Gave {
        /// Whether a gift to read stood, which the session takes the
        /// place of as a person's own.
        read: bool,
    },
    /// It was given the quest to write or as a session already,
    /// which is left as it stands.
    Stood,
    /// The worker that told of the carry isn't given the quest here
    /// to write or as a session, so its word gives none of it.
    NotTheTellers,
    /// A person took the quest back from the worker it went to, at
    /// the time this holds, and none gave it by hand since.
    TakenBack(jiff::Timestamp),
    /// The names are no quest's and two machines', or name one
    /// machine twice.
    Unnamed,
}

impl Places {
    /// Gives worker `to` a session on quest `id` on the word of
    /// worker `teller`, which told this machine's node it carried a
    /// session of that quest to `to`, and answers what became of
    /// it. The marks are looked at and the session marked holding
    /// this machine's gifts once, as a person's word that gives or
    /// takes back holds them, so no taking back falls between the
    /// look and the mark: a taking back from `teller` leaves it no
    /// gift to tell by, and one from `to` holds until a person gives
    /// `to` the quest by hand again
    /// ([`Self::given_by_hand_since`]), however often the carry is
    /// told. A gift to write or a session that stands is left. A
    /// gift to read becomes a session marked as the person's, as it
    /// does for a carry this node asks
    /// ([`crate::carry::through::session_for_asked`]), in the one
    /// write that marks it, so it never reads as the carry's. A
    /// worker given nothing of the quest is marked as the carry's
    /// own ([`Self::given_a_session_for_a_carry`]), first as
    /// beginning the quest too where a worker began it
    /// ([`Self::begun_beside`]), so no gate it asks of a quest that
    /// is here by a worker's word is answered.
    ///
    /// Whoever asks this holds the quest's ledger where the quest
    /// may be given ([`crate::carry::through::may_be_given`]), and
    /// knows `teller` and `to` as workers this machine's node made.
    ///
    /// # Errors
    ///
    /// When this machine's gifts can't be held
    /// ([`Self::holds_gifts`]); when the time the quest was taken
    /// back from `to` is kept and can't be read, or whether a
    /// worker began the quest can't be looked at; or when a mark
    /// can't be written. Nothing is given then.
    pub fn give_as_carried_beside(
        &self,
        teller: &str,
        to: &str,
        id: &str,
    ) -> io::Result<CarriedBeside> {
        let named = is_quest(id) && may_be_machine(teller) && may_be_machine(to);
        if !named || teller == to {
            return Ok(CarriedBeside::Unnamed);
        }
        let _gifts = self.holds_gifts()?;
        let writes =
            |worker: &str| self.given_to_write(worker, id) || self.given_a_session(worker, id);
        if !writes(teller) {
            return Ok(CarriedBeside::NotTheTellers);
        }
        if let Some(at) = self.taken_back(to, id)?
            && !self.given_by_hand_since(to, id)
        {
            return Ok(CarriedBeside::TakenBack(at));
        }
        if writes(to) {
            return Ok(CarriedBeside::Stood);
        }
        let mark = self.gift_folder(to, id)?.join(id);
        let read = self.given(to, id);
        if !read && self.begun_read(id)? {
            self.begun_beside(to, id)?;
        }
        self.keep_above(to, id)?;
        // The read was a person's gift, so the session over it is
        // marked as theirs, and one given where nothing stood as the
        // carry's own. Either is written once, aside and renamed, as
        // a carry's session is marked, so no look and no stop finds
        // the mark half made, or a person's gift as a carry's, which
        // a carry of this node's that lands nowhere would take back.
        let session = if read { SESSION } else { ASKED };
        let aside = self.state.join("given.new");
        let marked = fs::write(&aside, session).and_then(|()| fs::rename(&aside, mark));
        if marked.is_err() {
            let _ = fs::remove_file(&aside);
        }
        marked?;
        Ok(CarriedBeside::Gave { read })
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// The quest skiff gave tern to write and osprey to read, of
    /// which tern tells that it carried a session to osprey.
    const QUEST: &str = "QEST-20261115-HARBOR";

    // The mark was written as the carry's own and then, where a gift
    // to read stood, looked at and written again as a person's. A
    // node stopped between the two, or a look between them that
    // failed, left a person's gift marked as a carry's, which a
    // carry of this node's that lands nowhere takes back; and whoever
    // read the mark between the two found the session a carry's. No
    // case stops a node there, so this one fails that look: a mark
    // moved into place keeps the mode of what stood aside, and nobody
    // reads by the one laid here.
    #[test]
    fn a_gift_to_read_is_marked_a_persons_session_in_one_write() {
        // Root reads past a mode.
        if rustix::process::geteuid().is_root() {
            return;
        }
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        fs::create_dir_all(skiff.record(QUEST)).expect("its record");
        fs::write(skiff.record(QUEST).join("README.md"), "# A quest\n").expect("its README");
        skiff.offer(QUEST, &[]).expect("shared");
        skiff.give_to_write("tern", QUEST).expect("given to tern");
        skiff.give("osprey", QUEST).expect("given to read");
        let aside = skiff.state.join("given.new");
        fs::write(&aside, "").expect("a mark left aside");
        fs::set_permissions(&aside, fs::Permissions::from_mode(0o200)).expect("read by none");
        let gave = skiff.give_as_carried_beside("tern", "osprey", QUEST);
        let mark = skiff.state.join("given").join("osprey").join(QUEST);
        fs::set_permissions(mark, fs::Permissions::from_mode(0o600)).expect("read again");
        assert_eq!(
            gave.ok(),
            Some(CarriedBeside::Gave { read: true }),
            "osprey is given a session over its gift to read"
        );
        assert!(
            skiff.given_a_session("osprey", QUEST)
                && !skiff.given_a_session_for_a_carry("osprey", QUEST),
            "and its mark says a person's, though nothing read it once it was in place"
        );
    }
}
