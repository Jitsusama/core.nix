//! The session a worker's connection is present as: its names, its own
//! quest and the groups its presence lists, which bound what it hears,
//! and which groups it may say to or list.

use serde::Serialize;
use serde_json::Value;

use super::names;
use crate::group::Group;
use crate::mesh;

/// The session a connection is present as, and what it hears.
#[derive(Debug, Clone)]
pub(super) struct Holding {
    pub(super) session: String,
    /// Its id and every address its presence lists.
    pub(super) names: Vec<String>,
    /// Its own quest's group, if its presence names a quest.
    pub(super) quest: Option<Group>,
    /// The groups its presence lists, each as the mesh writes one, lower
    /// case: what it hears beside its own names and quest. A session
    /// writes its presence as it likes, so none is a peer's own group or
    /// the machine's, and only the first [`MOST_GROUPS`] count, each no
    /// longer than [`LONGEST_GROUP`]. The presence the node keeps lists
    /// these and no others, so a link judges what to carry the session
    /// by the list its watch hears by.
    pub(super) groups: Vec<String>,
    /// How many of what its presence lists as groups don't count, the
    /// machine's own names apart, which every session hears unlisted:
    /// said in the log as it rises, with the first of them.
    pub(super) uncounted: usize,
    /// The first [`DROPPED_SHOWN`] that don't count, each cut to as many
    /// characters as a word is shown in.
    pub(super) dropped: Vec<String>,
    /// The first [`MOST_TOLD`] that don't count, each with why, as the
    /// session is answered, so its harness can say which of what it
    /// listed it hears nothing by.
    pub(super) told: Vec<Uncounted>,
}

/// A group a presence lists that doesn't count, as its session is
/// told of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Uncounted {
    /// The word as it was listed, where it is one no longer than a
    /// group may be, so the harness finds it in its own list; a longer
    /// one is cut to as many characters as a word is shown in, and one
    /// that is no word is given as JSON writes it, cut likewise.
    group: String,
    /// Why it doesn't count.
    why: String,
}

/// Why a group a presence lists doesn't count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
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
    fn said(self) -> String {
        match self {
            Self::NoWord => "not a word".to_owned(),
            Self::Long => format!("longer than {LONGEST_GROUP} bytes"),
            Self::Shapeless => "of no shape the mesh reads".to_owned(),
            Self::Peers => "a peer's own, which only its address reaches".to_owned(),
            Self::Past => format!("past the first {MOST_GROUPS}"),
        }
    }
}

/// How many of the groups a presence lists a session hears, so a watch
/// judges each message against a list of bounded length.
pub(super) const MOST_GROUPS: usize = 64;

/// How many of the groups that don't count the log names.
const DROPPED_SHOWN: usize = 3;

/// How many of the groups that don't count a session is told of, so
/// its answer is bounded as the list it hears by is.
pub(super) const MOST_TOLD: usize = 64;

/// How many characters of a group that doesn't count, or is refused,
/// are shown.
pub(super) const GROUP_SHOWN: usize = 40;

/// How long a group a session lists or says to may be, in bytes, so
/// each of that list is bounded too: a quest's chain of eight ids
/// takes 64.
pub(super) const LONGEST_GROUP: usize = 128;

impl Holding {
    /// Whether the session hears what is sent to `group`: its own quest,
    /// one of its names, this machine's own group, which every session of
    /// the machine hears, or a group its presence lists, as the mesh
    /// judges who is within one ([`mesh::within`]). What answers a word
    /// of the machine's group is heard too, which a watch judges by the
    /// message it answers.
    pub(super) fn hears(&self, group: &Group) -> bool {
        if self.quest.as_ref() == Some(group) {
            return true;
        }
        if let Some(peer) = group.as_str().strip_prefix("peer.") {
            return self.names.iter().any(|name| name.to_lowercase() == peer);
        }
        let target = mesh::target_for(group);
        mesh::machine_wide(&target)
            || self
                .groups
                .iter()
                .any(|member| mesh::within(member, &target))
    }
}

/// The session `presence` is of, and what it hears, if it names one.
pub(super) fn holding_of(presence: &Value) -> Result<Holding, String> {
    let session = presence
        .get("session")
        .and_then(Value::as_str)
        .ok_or_else(|| "a presence names its session".to_owned())?;
    crate::store::folders::safe(session).map_err(|error| format!("session: {error}"))?;
    let quest = presence
        .get("quest")
        .and_then(Value::as_str)
        .and_then(|quest| quest.rsplit('-').next())
        .and_then(|tail| mesh::group_for(&format!("#quest/{}", tail.to_lowercase())));
    let mut holding = Holding {
        session: session.to_owned(),
        names: names(session, presence),
        quest,
        groups: Vec::new(),
        uncounted: 0,
        dropped: Vec::new(),
        told: Vec::new(),
    };
    let listed = presence.get("groups").and_then(Value::as_array);
    for said in listed.into_iter().flatten() {
        let word = said.as_str();
        let why = match word.map_or(Err(Some(Why::NoWord)), group_judged) {
            Ok(group) if holding.groups.contains(&group) => continue,
            Ok(group) if holding.groups.len() < MOST_GROUPS => {
                holding.groups.push(group);
                continue;
            }
            Ok(_) => Why::Past,
            // Heard by every session of the machine, listed or not.
            Err(None) => continue,
            Err(Some(why)) => why,
        };
        holding.uncounted += 1;
        // As JSON writes it, so what kind of word it was shows; the
        // log itself keeps it to one line.
        let shown = || said.to_string().chars().take(GROUP_SHOWN).collect();
        if holding.dropped.len() < DROPPED_SHOWN {
            holding.dropped.push(shown());
        }
        if holding.told.len() < MOST_TOLD {
            let group = match word {
                Some(word) if word.len() <= LONGEST_GROUP => word.to_owned(),
                Some(word) => word.chars().take(GROUP_SHOWN).collect(),
                None => shown(),
            };
            let why = why.said();
            holding.told.push(Uncounted { group, why });
        }
    }
    Ok(holding)
}

/// The group `target` names, as the mesh writes one, lower case, if it
/// is a group a worker's session may say to or list as its own: of the
/// mesh's shape, and neither a peer's own group nor one under it,
/// however it is spelled, nor the machine's, and no longer than
/// [`LONGEST_GROUP`]. The mesh reads `.` and `/` alike between a
/// group's parts and writes `/`, so a part can hold no `.`: one
/// spelled with it is written as two parts, here and in the presence
/// kept, where a link matches a group by its letters as they are
/// said.
pub(super) fn group_said(target: &str) -> Option<String> {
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
    let group = (target.strip_prefix('#'))
        .and_then(|_| mesh::group_for(target))
        .ok_or(Some(Why::Shapeless))?;
    let written = mesh::target_for(&group);
    if group.as_str().starts_with("peer.") {
        Err(Some(Why::Peers))
    } else if mesh::machine_wide(&written) {
        Err(None)
    } else if written.starts_with('#') {
        Ok(written)
    } else {
        Err(Some(Why::Shapeless))
    }
}
