//! The scratch a carry left taken, as the node of the machine its
//! session landed on asks.
//!
//! A settling lets a carry's trees go and its hypha's temporary
//! folder, and the rest of the scratch it left stays until its hypha
//! ends, since the machine left is never told that what it sent was
//! laid where the session landed. The node there says so: it hands
//! the session's arrival file, and `pi-carry settle --landed` holds
//! that against the done file this machine's own carry wrote, then
//! takes what the landing holds too. The node judges nothing of the
//! arrival and names no path: `pi-carry` is told the hypha and the
//! session this machine's own record of the carry says.
//!
//! So asked, `pi-carry` says a `scratch` line of each entry right in
//! that scratch and of nothing else, in the words a settling's line
//! of a temporary folder is said in, and those lines are what is
//! answered as the scratch left. One it says `listed` would go and
//! was only named, as on a machine's first such run; one it says
//! `kept` had its removal begun and not finished, with an exit of 1.
//! Either is handed on as said, for whoever asked to ask again.
//!
//! The run is another's to make, since on a machine whose sessions
//! run as an account of their own the node's can't empty what a
//! session made. What is kept here is what a settling asked keeps:
//! no carry kept for good is touched, and no two runs of one carry
//! go at once, a settling of its trees among them. No line of the
//! day's settling is kept, since no tree is touched. Where the run
//! ends on a line of the record this machine keeps of the session,
//! that is kept as a settling's is, and where it says none no line
//! of the carry, whole or not, is written.
//!
//! Handed what the landing's node counted laid, `pi-carry` says a
//! `part` line too of each part the scratch left packed here, in
//! the words a `scratch` line is said in. Those are answered among
//! the rows of the scratch left, after its entries, so an asking
//! that only named a part reads as no scratch taken.

use std::sync::Arc;

use super::{Asked, Said, quoted};
use crate::carry::PI_CARRY;
use crate::carry::kept::Kept;
use crate::carry::settle::Settler;
use crate::wire::Settled;

/// The word that asks `pi-carry settle` to take the scratch a carry
/// left, on the arrival it is handed on its input.
const LANDED: &str = "--landed";

/// A carry held while the scratch it left is taken, so no other
/// settling of it begins; let go as this is dropped, however the
/// run ended.
pub struct Taking {
    /// Whose hold it is.
    settler: Arc<Settler>,
    /// The carry held.
    carry: Kept,
}

impl Drop for Taking {
    fn drop(&mut self) {
        self.settler.settling().remove(&self.carry.id);
    }
}

impl Settler {
    /// Holds `carry`, which this machine ordered from itself, for
    /// the taking of the scratch it left, with the words `pi-carry`
    /// is asked in: `settle`, the carry's hypha, its session and
    /// that its landing says it arrived.
    ///
    /// # Errors
    ///
    /// In words for the asker that open with this machine: where the
    /// carry is kept for good or a settling of it is under way, as a
    /// settling asked is refused, and where what the carry names
    /// can't be said to `pi-carry`.
    pub fn takes(self: &Arc<Self>, carry: &Kept) -> Result<(Taking, Vec<String>), String> {
        let here = carry.said("from");
        for field in ["quest", "session"] {
            let value = carry.said(field);
            if value.is_empty() || value.starts_with('-') {
                return Err(format!(
                    "{here} keeps that carry with no {field} it can say to {PI_CARRY}, so the \
                     scratch it left stays until its hypha ends"
                ));
            }
        }
        self.begins(carry)?;
        let taking = Taking {
            settler: Arc::clone(self),
            carry: carry.clone(),
        };
        let words = ["settle", carry.said("quest"), "--session"]
            .into_iter()
            .chain([carry.said("session"), LANDED]);
        Ok((taking, words.map(str::to_owned).collect()))
    }
}

impl Taking {
    /// What the asker of that carry's scratch is answered, the run of
    /// `pi-carry` having `ended` with a code and what it wrote, or
    /// not begun, saying why: the rows it said of the scratch, or
    /// why nothing is known taken, with how many lines went unread.
    ///
    /// A run that took the ask as put and ended on a line of the
    /// session's record has that kept, which waits on a file's lock:
    /// so this is for a thread apart from the node's loop.
    #[must_use]
    pub fn answered(self, ended: Result<(i32, Vec<u8>), String>) -> Asked {
        let here = self.carry.said("from");
        let (code, output) = match ended {
            Ok(ended) => ended,
            Err(why) => {
                let answer = Err(format!(
                    "{here} couldn't run its {PI_CARRY} as its sessions' account, so nothing of \
                     that scratch was taken; it is asked again. It said: {}",
                    quoted(&why)
                ));
                return Asked { answer, unread: 0 };
            }
        };
        if !matches!(code, 2 | 64) {
            self.settler.keep_where_recorded(&self.carry, &output);
        }
        let said = Said::read(&output);
        let unread = said.unread;
        let answer = match code {
            2 | 64 => Err(format!(
                "{here}'s {PI_CARRY} refused the ask as put, exiting {code}, so nothing of that \
                 scratch was taken; it is asked again once {here} runs a harness that holds \
                 this ask. It said{}",
                match said.failed {
                    Some(why) => format!(": {}", quoted(&why)),
                    None => " not why.".to_owned(),
                }
            )),
            // It ran, or failed part way: its rows say what was taken
            // and what stays.
            0 | 1 if code == 0 || !said.rows.scratch.is_empty() => Ok(Settled {
                scratch_left: said.rows.scratch,
                ..Settled::default()
            }),
            1 => Err(format!(
                "{here}'s {PI_CARRY} took nothing of that scratch: {}",
                quoted(said.failed.as_deref().unwrap_or("it said not why"))
            )),
            code => Err(format!(
                "{here}'s {PI_CARRY} ended with {code} and said nothing of that scratch, so \
                 nothing is known taken; it is asked again"
            )),
        };
        Asked { answer, unread }
    }
}
