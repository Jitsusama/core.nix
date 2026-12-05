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
}

/// What a presence lists as groups that don't count, the machine's
/// own names apart, which every session hears unlisted. It is read
/// beside the holding and never held with it, since a holding is
/// copied at each ask and each message a watch judges, and these are
/// words the session chose.
#[derive(Debug, Default)]
pub(super) struct Uncounted {
    /// How many there are: said in the log as it rises.
    pub(super) count: usize,
    /// The first [`DROPPED_SHOWN`], as the log names them: each as
    /// JSON writes it, so what kind of word it was shows, cut to as
    /// many characters as a word is shown in, with why.
    pub(super) shown: Vec<String>,
    /// The first [`MOST_TOLD`], as the session is answered.
    pub(super) told: Vec<Told>,
}

/// A group a presence lists that doesn't count, as its session is
/// told of it. It isn't kept in the list the session hears by, which
/// is not to say nothing said to it is heard: the session's own
/// quest, and a group above one that counts, are heard listed or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Told {
    /// Where it stands in the list as it was said, counted from
    /// nought, so the harness finds it there whatever it holds; left
    /// out where the groups were no list.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<usize>,
    /// The session's own word, to show: its first characters, as
    /// many as a word is shown in, or what it said as JSON writes it,
    /// cut likewise, where that was no word; with each control and
    /// format character escaped, as a line of the log has them.
    group: String,
    /// Why it doesn't count.
    why: String,
}

/// Why a group a presence lists doesn't count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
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
    fn said(self) -> String {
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

/// The holding alone of what [`judged`] gives, for a test.
#[cfg(test)]
pub(super) fn holding_of(presence: &Value) -> Result<Holding, String> {
    judged(presence).map(|(holding, _)| holding)
}

/// The session `presence` is of and what it hears, if it names one,
/// with what it lists as groups that don't count.
pub(super) fn judged(presence: &Value) -> Result<(Holding, Uncounted), String> {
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
    };
    let mut uncounted = Uncounted::default();
    let listed = match presence.get("groups") {
        None | Some(Value::Null) => None,
        Some(Value::Array(listed)) => Some(listed),
        // Read as none listed, and told, since the session thinks
        // itself in whatever it wrote there.
        Some(other) => {
            uncounted.add(None, other, Why::NoList);
            None
        }
    };
    for (at, said) in listed.into_iter().flatten().enumerate() {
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
        uncounted.add(Some(at), said, why);
    }
    Ok((holding, uncounted))
}

impl Uncounted {
    /// Counts `said`, listed at `at`, which doesn't count for `why`,
    /// and keeps it to be shown and told while few are.
    fn add(&mut self, at: Option<usize>, said: &Value, why: Why) {
        self.count += 1;
        // Past what is told, one more costs its count alone, however
        // long the session made it or the list.
        if self.told.len() >= MOST_TOLD {
            return;
        }
        let cut = |word: &str| word.chars().take(GROUP_SHOWN).collect::<String>();
        let why = why.said();
        if self.shown.len() < DROPPED_SHOWN {
            // The log itself keeps it to one line.
            self.shown
                .push(format!("{} ({why})", cut(&said.to_string())));
        }
        let word = said.as_str().map_or_else(|| cut(&said.to_string()), cut);
        // Escaped as the log escapes it, since a harness shows it to
        // a person and may read its socket by more than newlines.
        let group = crate::declared::controls_escaped(&word);
        self.told.push(Told { at, group, why });
    }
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
