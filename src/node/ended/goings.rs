//! What a node knows of the goings elsewhere, for telling of lost
//! lanes ([`super::lost`]): the order it knew them in, and when it
//! first knew each session gone.

use std::collections::HashMap;

use crate::node::ended::lost::stub;
use crate::record::Session;

/// The goings elsewhere this node knows, for its own life: of each
/// machine's latest going of a session, the time its last word said
/// and the look at which this node first knew it gone.
///
/// It is what tells a word from before a going from one after it
/// where two machines' clocks differ. A store keeps one word of a
/// session, so a lane's word on the machine it was carried to stands
/// here only once the word of the machine it left was let go, and
/// this node knows that earlier going at an earlier look. Until 8
/// December 2026 the two words' own times were all that was read, so
/// a lane carried from a machine whose clock ran ahead and lost
/// where it landed read as carried on from there, or as moved on
/// where the older word stood again, and its starter was never told.
/// A node that first knows both goings at one look, as one just
/// started does, still has the two times alone.
///
/// The looks are counted, never timed, and a going is kept though a
/// look's list lacks it: as it landed on 8 December the order was
/// this machine's clock at each look and a going missing from one
/// look was known anew at the next, so a clock set back here, or one
/// machine's goings unread for a look, read a true carry on as from
/// before, and its starter was told of a loss where it left.
#[derive(Debug, Default)]
pub(super) struct Goings {
    /// How many looks have taken goings in.
    looks: u64,
    /// By the going's machine and session: what its last word said
    /// of when, the look this node first knew it at, and when that
    /// was, by which it is forgotten.
    known: HashMap<(String, String), (jiff::Timestamp, u64, jiff::Timestamp)>,
}

/// How long a going is kept known: eight days, past the week a
/// store keeps what a session last said as it went.
const GOING_KNOWN_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(192);

impl Goings {
    /// Takes in `gone` as one more look: a going new to this node,
    /// or one whose machine now says another time than it did, is
    /// known from this look. One the list lacks is kept, since a
    /// list that read short lacks what still went, until it is
    /// [`GOING_KNOWN_FOR`] old by `now`; one whose time reads as none
    /// is forgotten. A stub that went says nothing of where its
    /// session did.
    pub(super) fn take(&mut self, gone: &[Session], now: jiff::Timestamp) {
        self.looks += 1;
        for one in gone.iter().filter(|one| !stub(one)) {
            let key = (one.machine.clone(), one.id.clone());
            let Ok(said) = one.at.parse::<jiff::Timestamp>() else {
                self.known.remove(&key);
                continue;
            };
            if self.known.get(&key).is_none_or(|(was, ..)| *was != said) {
                self.known.insert(key, (said, self.looks, now));
            }
        }
        self.known
            .retain(|_, (_, _, first)| now.duration_since(*first) <= GOING_KNOWN_FOR);
    }

    /// Whether `other`, a word of the session `gone` under another
    /// machine, is from before `gone` went: no later, by its own
    /// machine's clock, than a going from that machine this node
    /// knew at an earlier look than it knew `gone`. Such a word was
    /// written before the lane stood where it went from, so it shows
    /// where the lane was, never where it went.
    pub(super) fn before(&self, gone: &Session, other: &Session) -> bool {
        let known = |one: &Session| {
            let key = (one.machine.clone(), one.id.clone());
            self.known.get(&key).map(|(said, look, _)| (*said, *look))
        };
        let (Some((_, since)), Some((last, earlier))) = (known(gone), known(other)) else {
            return false;
        };
        let written = other.at.parse::<jiff::Timestamp>();
        written.is_ok_and(|written| written <= last) && earlier < since
    }
}

/// When this node first knew each session elsewhere gone, kept for its
/// own life: a link says a session ended and keeps what it last said,
/// never when it took it away.
#[derive(Debug, Default)]
pub(super) struct Noticed {
    /// By the session's machine and id; none until the first look.
    since: Option<HashMap<(String, String), jiff::Timestamp>>,
}

impl Noticed {
    /// Each of `gone` with when this node first knew it gone: `now`
    /// for one new since its last look, and for one gone before its
    /// first, when its presence was last written, else `now`. One gone
    /// no more is forgotten, and so is one whose session `stands`
    /// again, by its id, which is left out: a store keeps what a
    /// session last said as it went for a week, though it came back,
    /// so one that came back and went again would else be judged by
    /// when it first went.
    pub(super) fn since(
        &mut self,
        gone: Vec<Session>,
        stands: &dyn Fn(&str) -> bool,
        now: jiff::Timestamp,
    ) -> Vec<(Session, jiff::Timestamp)> {
        let first = self.since.is_none();
        let mut was = self.since.take().unwrap_or_default();
        let mut is = HashMap::new();
        let mut known = Vec::new();
        for one in gone {
            if stands(&one.id) {
                continue;
            }
            let key = (one.machine.clone(), one.id.clone());
            let since = was.remove(&key).unwrap_or_else(|| {
                let written = one.at.parse::<jiff::Timestamp>().ok();
                written.filter(|_| first).unwrap_or(now)
            });
            is.insert(key, since);
            known.push((one, since));
        }
        self.since = Some(is);
        known
    }
}
