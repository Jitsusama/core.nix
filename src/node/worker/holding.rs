//! The session a worker's connection is present as: its names, its own
//! quest and the groups its presence lists that count
//! ([`crate::listed`]), which bound what it hears.

use serde::Serialize;
use serde_json::Value;

use crate::forage;
use crate::group::Group;
use crate::listed::{Why, counted};
use crate::mesh;

/// The names a presence of `session` saying `body` answers to: its id and
/// each address its presence is judged by ([`forage::judged_by`]).
pub(super) fn names(session: &str, body: &Value) -> Vec<String> {
    let listed = body.get("addresses").unwrap_or(&Value::Null);
    let mut names = forage::judged_by(session, listed);
    names.push(session.to_owned());
    names
}

/// The session a connection is present as, and what it hears.
#[derive(Debug, Clone)]
pub(super) struct Holding {
    pub(super) session: String,
    /// Its id and every address its presence lists.
    pub(super) names: Vec<String>,
    /// The first address its connection took: the first its first
    /// presence there listed, kept through each it says after
    /// ([`Self::after`]), and none where that one listed none.
    pub(super) first: Option<String>,
    /// Its own quest's group, if its presence names a quest.
    pub(super) quest: Option<Group>,
    /// The groups its presence lists, each as the mesh writes one, lower
    /// case: what it hears beside its own names and quest. A session
    /// writes its presence as it likes, so none is a peer's own group or
    /// the machine's, and only the first 64 count, each no longer than
    /// 128 bytes ([`crate::listed`]). The presence the node keeps lists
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

/// How many of the groups that don't count the log names.
const DROPPED_SHOWN: usize = 3;

/// How many of the groups that don't count a session is told of, so
/// its answer is bounded as the list it hears by is.
pub(super) const MOST_TOLD: usize = 64;

/// How many characters of a group that doesn't count, or is refused,
/// are shown.
pub(super) const GROUP_SHOWN: usize = 40;

impl Holding {
    /// This holding as its connection holds it after `was`: of the
    /// same session, it keeps the first address that one took, so
    /// no presence said later moves which address is its first.
    pub(super) fn after(mut self, was: Option<&Self>) -> Self {
        if let Some(was) = was.filter(|was| was.session == self.session) {
            self.first.clone_from(&was.first);
        }
        self
    }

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
/// with what it lists as groups that don't count. A session whose
/// word reads as a source's name ([`crate::networks::woven::fed_by`])
/// is refused: one that lists no address goes by its id, and no
/// session is a receptor's cell or a node's own name. That is asked
/// before whether the word is a file's name, which one that opens
/// as a receptor's or holds a letter outside ASCII is not, so each
/// shape is refused in the same words.
pub(super) fn judged(presence: &Value) -> Result<(Holding, Uncounted), String> {
    let session = presence
        .get("session")
        .and_then(Value::as_str)
        .ok_or_else(|| "a presence names its session".to_owned())?;
    if crate::networks::woven::fed_by(session) {
        return Err(format!(
            "session: {session:?} reads as a source's name, which no session is"
        ));
    }
    crate::store::folders::safe(session).map_err(|error| format!("session: {error}"))?;
    let quest = presence
        .get("quest")
        .and_then(Value::as_str)
        .and_then(|quest| quest.rsplit('-').next())
        .and_then(|tail| mesh::group_for(&format!("#quest/{}", tail.to_lowercase())));
    let names = names(session, presence);
    let first = names.split_last().and_then(|(_, listed)| listed.first());
    let mut holding = Holding {
        session: session.to_owned(),
        first: first.cloned(),
        names,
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
    holding.groups = counted(listed.into_iter().flatten(), |at, said, why| {
        uncounted.add(Some(at), said, why);
    });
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
