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

/// The sessions whose presence the log last said lists groups that
/// don't count, the latest [`SAID_KEPT`], each with how many it said
/// and when ([`Said::rose`]).
#[derive(Debug, Default)]
pub struct Said(VecDeque<(String, usize, Instant)>);

impl Said {
    /// Whether `uncounted`, the groups a presence of `session` lists
    /// that don't count, is to be said: it is more than was last said
    /// of the session, and nothing was said of it in the last minute.
    /// It then counts as said. So a session whose count comes and
    /// goes at each presence fills no log, and nor does one that
    /// lists one more each time or is said again and again, since
    /// what was said is remembered by session.
    pub fn rose(&mut self, session: &str, uncounted: usize) -> bool {
        let now = Instant::now();
        let said = self.0.iter_mut().find(|(of, _, _)| of == session);
        if let Some((_, said, when)) = said {
            let rose = uncounted > *said && now.duration_since(*when) >= SAID_AGAIN;
            if rose {
                (*said, *when) = (uncounted, now);
            }
            return rose;
        }
        if uncounted == 0 {
            return false;
        }
        if self.0.len() >= SAID_KEPT {
            self.0.pop_front();
        }
        self.0.push_back((session.to_owned(), uncounted, now));
        true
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
