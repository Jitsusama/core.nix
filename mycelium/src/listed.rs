//! Which of the groups a worker machine's session lists count, and
//! which it may say to: the rule its own node's socket holds it to
//! ([`crate::node`]), and the rule the home end of its link holds
//! that node to again, since a worker's node may be older than the
//! rule or not what it says it is.

use std::collections::VecDeque;
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use crate::mesh;

/// How many of the groups a presence lists a session hears, so a watch
/// judges each message against a list of bounded length.
pub const MOST_GROUPS: usize = 64;

/// How long a group a session lists or says to may be, in bytes, so
/// each of that list is bounded too: a quest's chain of eight ids
/// takes 64.
pub const LONGEST_GROUP: usize = 128;

/// Why a group a presence lists doesn't count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The groups are no list.
    NoList,
    /// It is no string.
    NoWord,
    /// It is longer than [`LONGEST_GROUP`].
    Long,
    /// The mesh reads no group in it.
    Shapeless,
    /// It is a peer's own group, or one under it.
    Peers,
    /// [`MOST_GROUPS`] before it count.
    Past,
}

impl Why {
    /// The reason, as a session is told it.
    #[must_use]
    pub fn said(self) -> String {
        match self {
            Self::NoList => "not a list".to_owned(),
            Self::NoWord => "not a word".to_owned(),
            Self::Long => format!("longer than {LONGEST_GROUP} bytes"),
            Self::Shapeless => "of no shape the mesh reads".to_owned(),
            Self::Peers => "a peer's own, which only its address reaches".to_owned(),
            Self::Past => format!("past the first {MOST_GROUPS}"),
        }
    }
}

/// How many sessions the log's word of groups that don't count is
/// remembered for.
const SAID_KEPT: usize = 64;

/// How long the log leaves that word unsaid of a session once it has
/// said it.
const SAID_AGAIN: Duration = Duration::from_secs(60);

/// How much of a session's id that word is remembered by, in bytes:
/// the id is the session's own word, of any length.
const SAID_BY: usize = 128;

/// The sessions whose presence the log last said lists groups that
/// don't count, the [`SAID_KEPT`] said of latest, each with the most
/// it said of each count and when ([`Said::rose`]), and how many
/// lines it has said since when, which bounds what more sessions
/// than it remembers can have said.
#[derive(Debug, Default)]
pub struct Said {
    of: VecDeque<(String, [usize; 2], Instant)>,
    lately: Option<(Instant, usize)>,
}

impl Said {
    /// Whether `uncounted`, how many groups a presence of `session`
    /// lists that don't count and how many of those the caller
    /// counts apart, as a peer's own are, is to be said: either is
    /// more than was ever said of the session, and nothing was said
    /// of it in the last minute, or none of that count was said of
    /// it before, so a peer's own first listed after a longer list
    /// is said at once. It then counts as said, both counts in one
    /// line, so one line is remembered whichever rose. So a
    /// session whose count comes and goes at each presence fills no
    /// log, and nor does one that lists one more each time, since
    /// what was said is remembered by session, by the first
    /// [`SAID_BY`] bytes of its id. They are counts that are
    /// remembered, not which were listed, so as many of other words
    /// are said no more.
    ///
    /// No more than [`SAID_KEPT`] lines are said in a minute,
    /// counted from the first said in it, whatever the sessions: a
    /// rise that isn't said is kept for none, and is said at the
    /// session's next presence that may. The session said of longest
    /// ago is forgotten for one past the [`SAID_KEPT`] remembered,
    /// and is said anew at its next presence that lists any. So
    /// where more sessions than that list such groups, each is said
    /// again as its turn comes round, within the lines a minute:
    /// that many sessions are a node's that is older than the rule
    /// or false, which the line is there to say.
    pub fn rose(&mut self, session: &str, uncounted: [usize; 2]) -> bool {
        let now = Instant::now();
        let mut by = session.len().min(SAID_BY);
        while !session.is_char_boundary(by) {
            by -= 1;
        }
        let session = &session[..by];
        let at = self.of.iter().position(|(of, _, _)| of == session);
        let (rose, most) = match at.and_then(|at| self.of.get(at)) {
            Some((_, said, when)) => {
                let aged = now.duration_since(*when) >= SAID_AGAIN;
                let rose =
                    |count: usize| uncounted[count] > said[count] && (aged || said[count] == 0);
                let most = [said[0].max(uncounted[0]), said[1].max(uncounted[1])];
                (rose(0) || rose(1), most)
            }
            None => (uncounted != [0, 0], uncounted),
        };
        if !rose || !self.may_say(now) {
            return false;
        }
        if let Some(at) = at {
            self.of.remove(at);
        } else if self.of.len() >= SAID_KEPT {
            self.of.pop_front();
        }
        self.of.push_back((session.to_owned(), most, now));
        true
    }

    /// Whether one more may be said now, which then counts as said:
    /// fewer than [`SAID_KEPT`] were in the minute that holds `now`,
    /// a minute beginning with the first said once the last is over.
    fn may_say(&mut self, now: Instant) -> bool {
        let (began, said) = self.lately.get_or_insert((now, 0));
        if now.duration_since(*began) >= SAID_AGAIN {
            (*began, *said) = (now, 0);
        }
        let may = *said < SAID_KEPT;
        if may {
            *said += 1;
        }
        may
    }
}

/// The groups among `listed`, a presence's, that count, each as the
/// mesh writes one and once, in the order listed: the first
/// [`MOST_GROUPS`] a worker's session may list ([`group_said`]). Each
/// that doesn't count is handed to `uncounted` with where it stands
/// in the list, counted from nought, and why; the machine's own
/// names apart, which every session of the machine hears unlisted.
pub fn counted<'a>(
    listed: impl IntoIterator<Item = &'a Value>,
    mut uncounted: impl FnMut(usize, &'a Value, Why),
) -> Vec<String> {
    let mut groups = Vec::new();
    for (at, said) in listed.into_iter().enumerate() {
        let word = said.as_str();
        let why = match word.map_or(Err(Some(Why::NoWord)), group_judged) {
            Ok(group) if groups.contains(&group) => continue,
            Ok(group) if groups.len() < MOST_GROUPS => {
                groups.push(group);
                continue;
            }
            Ok(_) => Why::Past,
            // Heard by every session of the machine, listed or not.
            Err(None) => continue,
            Err(Some(why)) => why,
        };
        uncounted(at, said, why);
    }
    groups
}

/// The group `target` names, as the mesh writes one, lower case, if it
/// is a group a worker's session may say to or list as its own: of the
/// mesh's shape, and neither a peer's own group nor one under it,
/// however it is spelled, nor the machine's, and no longer than
/// [`LONGEST_GROUP`]. The mesh reads `.` and `/` alike between a
/// group's parts and writes `/`, so a part can hold no `.`: one
/// spelled with it is written as two parts, here and in the presence
/// kept, so the list a link carries a group's words by is the list
/// the session's watch hears by.
#[must_use]
pub fn group_said(target: &str) -> Option<String> {
    group_judged(target).ok()
}

/// The group `target` names ([`group_said`]), or why it is none a
/// worker's session may say to or list; the machine's is given no
/// why, since every session of the machine hears it unlisted.
fn group_judged(target: &str) -> Result<String, Option<Why>> {
    if mesh::machine_wide(target) {
        return Err(None);
    }
    if target.len() > LONGEST_GROUP {
        return Err(Some(Why::Long));
    }
    // An address is read as its peer's own group, and a word with
    // neither mark as none.
    let group = mesh::group_for(target).ok_or(Some(Why::Shapeless))?;
    if group.as_str().starts_with("peer.") {
        return Err(Some(Why::Peers));
    }
    let written = mesh::target_for(&group);
    // Neither of these arises as the mesh writes a group today: one
    // is written as the machine's only where it was said so, and as
    // an address only where it is a peer's. They keep the answer
    // closed should that change.
    if mesh::machine_wide(&written) {
        Err(None)
    } else if written.starts_with('#') {
        Ok(written)
    } else {
        Err(Some(Why::Shapeless))
    }
}
