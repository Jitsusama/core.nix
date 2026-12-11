//! The sessions whose presence the store refused as not the other
//! end's to say, remembered so each refusal is told the log once.

use crate::store;
use std::collections::HashSet;
use std::io;

/// The sessions whose presence the store refused as not the other end's
/// to say, and that the log was told of. The other end says a presence
/// again at each change of its session, so a refusal that stands would
/// otherwise be said at every change; each is said once, until its
/// presence is kept or the other end says the end of one this link
/// kept, by its own put or an earlier link's that its Have named
/// living. The end of one it never kept moves nothing it holds, and a
/// node tells a worker the end and the stub of a session that parks
/// and wakes by turns, so forgetting at each said the refusal at each.
/// It remembers [`Self::MOST`] sessions, as a link stands for days
/// and each refused once would else be held as long: at that many it
/// lets go of those whose presence it holds back to put again no
/// longer ([`Self::room_for`]), and where each still is, a refusal
/// of one more is left unsaid, since forgetting any told would say
/// it again at the next change in presence, when each held back is
/// put again. The presences it hears refused and leaves unsaid it
/// counts, and says how many as the link ends; one this link puts
/// again itself is none of them. A stub that waits
/// behind the word of the machine it names ([`store::waits_behind`]) is
/// never said: a node tells a machine of each session living through
/// its other links, whether or not that session's machine links this
/// one itself, so nothing is wrong. One that waited and is then refused
/// outright, its session come to be held under a third machine, is said
/// as any other is.
#[derive(Default)]
pub(in crate::link) struct Refusals {
    /// The sessions whose refusal the log was told of.
    told: HashSet<String>,
    /// The other end, once a refusal of its went unsaid.
    other: String,
    /// How many presences it said that were refused and left unsaid.
    unsaid: u64,
    /// Whether every session told was still held back when room was
    /// last looked for, so none is looked for again until one ends
    /// or is kept.
    full: bool,
}

impl Refusals {
    /// The most sessions remembered as told.
    const MOST: usize = 1024;

    /// Whether `put`, of `session`'s presence, is one to tell the log of:
    /// any refusal but a stub's that waits, which never is, and one as
    /// not the other end's to say, which is told only the first time.
    pub(in crate::link) fn first(&mut self, session: &str, put: &io::Result<()>) -> bool {
        match put {
            Err(error) if store::waits_behind(error) => false,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let room = self.told.len() < Self::MOST || self.told.contains(session);
                room && self.told.insert(session.to_owned())
            }
            _ => true,
        }
    }

    /// Makes room to tell of `session`'s refusal where
    /// [`Self::MOST`] are told and it is none of them: each told that
    /// `stands` says is held back no longer is let go, its session
    /// ended since or its presence dropped.
    pub(in crate::link) fn room_for(&mut self, session: &str, stands: impl Fn(&str) -> bool) {
        if self.told.len() >= Self::MOST && !self.full && !self.told.contains(session) {
            self.told.retain(|told| stands(told));
            self.full = self.told.len() >= Self::MOST;
        }
    }

    /// Counts a presence `other` said that was refused as one told
    /// before, and so left unsaid.
    pub(in crate::link) fn unsaid(&mut self, other: &str) {
        if self.unsaid == 0 {
            other.clone_into(&mut self.other);
        }
        self.unsaid += 1;
    }

    /// Forgets that `session` was refused, as its presence was kept or
    /// has ended, so a later refusal is told again.
    pub(in crate::link) fn forget(&mut self, session: &str) {
        self.told.remove(session);
        self.full = false;
    }

    /// Marks that a session ended, so one told may be held back no
    /// longer and room is looked for again.
    pub(in crate::link) fn ended(&mut self) {
        self.full = false;
    }
}

impl Drop for Refusals {
    /// A link that ends with refusals unsaid says how many, so none
    /// goes uncounted.
    fn drop(&mut self) {
        if self.unsaid > 0 {
            said!(
                "{}'s link ended having said {} more presences that were refused as not its \
                 to say, each of a session whose refusal was said before or past the {} \
                 it remembers",
                self.other,
                self.unsaid,
                Self::MOST
            );
        }
    }
}
