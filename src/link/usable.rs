//! Whether the far end of a link can use a message, judged by where the
//! peers it names live: a link sends a message only where an addressee
//! or a member of a group it is sent to lives, where it answers a message
//! from there, or where its addressing can't be judged. A message is held
//! back only when every peer it names is known to live elsewhere, so one
//! for a peer no presence names goes everywhere, as it did before.

use std::collections::HashSet;

use serde_json::Value;

use crate::store::Presence;

/// The quest groups, which reach every peer of a quest and of the quests
/// under it, each named down its parent chain.
const QUEST: &str = "#quest/";

/// The addresses and groups of some machine's sessions, as presences name
/// them: addresses upper case and groups lower case, as targets are
/// matched.
#[derive(Debug, Default)]
struct Members {
    addresses: HashSet<String>,
    groups: HashSet<String>,
}

impl Members {
    /// Adds the addresses and groups `body`, a presence's, names.
    fn add(&mut self, body: &Value) {
        let names = |field: &str| {
            body.get(field)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
        };
        self.addresses
            .extend(names("addresses").into_iter().map(str::to_uppercase));
        self.groups
            .extend(names("groups").into_iter().map(str::to_lowercase));
    }

    /// Whether `target`, a message's, names one of these.
    fn named(&self, target: &Target) -> bool {
        match target {
            Target::Address(address) => self.addresses.contains(address),
            Target::Group(group) => self.groups.iter().any(|member| within(member, group)),
        }
    }
}

/// What a message is sent to, where it can be judged.
enum Target {
    /// A peer, by its address, upper case.
    Address(String),
    /// A group, lower case.
    Group(String),
}

impl Target {
    /// The target `to` names, or none where it can't be judged.
    fn of(to: &Value) -> Option<Self> {
        let to = to.as_str()?;
        if let Some(address) = to.strip_prefix('@') {
            Some(Self::Address(address.to_uppercase()))
        } else if to.len() > 1 && to.starts_with('#') {
            Some(Self::Group(to.to_lowercase()))
        } else {
            None
        }
    }
}

/// Whether a session in `member` hears what is sent to `group`: the group
/// itself, one under it, or, for a quest, one that names that quest
/// anywhere down its chain, since a quest may be named by its own id.
fn within(member: &str, group: &str) -> bool {
    if member == group
        || member
            .strip_prefix(group)
            .is_some_and(|under| under.starts_with('/'))
    {
        return true;
    }
    match (member.strip_prefix(QUEST), group.strip_prefix(QUEST)) {
        (Some(chain), Some(quest)) => {
            let quest = quest.rsplit('/').next().unwrap_or(quest);
            chain.split('/').any(|one| one == quest)
        }
        _ => false,
    }
}

/// Where the sessions a link's far end and every machine known live.
#[derive(Debug, Default)]
pub struct Lives {
    /// Those whose presences the link's far end sent.
    there: Members,
    /// Those of every presence this machine holds, its own included.
    anywhere: Members,
}

impl Lives {
    /// Where the sessions of `presences` live, those `there` sent standing
    /// for the link's far end.
    #[must_use]
    pub fn of(presences: &[Presence], there: &str) -> Self {
        let mut lives = Self::default();
        for presence in presences {
            if presence.elsewhere.as_deref() == Some(there) {
                lives.there.add(&presence.body);
            }
            lives.anywhere.add(&presence.body);
        }
        lives
    }

    /// Whether the far end can use `body`, a message: some peer it is
    /// sent to lives there, or is known nowhere, or it is sent to what
    /// can't be judged, or it answers a message, as `earlier` finds it,
    /// from a peer there.
    #[must_use]
    pub fn use_for(&self, body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> bool {
        let Some(to) = body.get("to").and_then(Value::as_array) else {
            return true;
        };
        if to.is_empty() {
            return true;
        }
        for target in to {
            let Some(target) = Target::of(target) else {
                return true;
            };
            if self.there.named(&target) || !self.anywhere.named(&target) {
                return true;
            }
        }
        body.get("re")
            .and_then(Value::as_str)
            .and_then(earlier)
            .and_then(|answered| answered.get("from")?.as_str().map(str::to_uppercase))
            .is_some_and(|from| self.there.addresses.contains(&from))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;

    fn presence(session: &str, elsewhere: Option<&str>, body: Value) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(body),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    fn lives() -> Lives {
        Lives::of(
            &[
                presence(
                    "kestrel-1",
                    Some("kestrel"),
                    json!({"addresses": ["20KSI7"], "groups": ["#quest/root/4uhc5q"]}),
                ),
                presence(
                    "osprey-1",
                    Some("osprey"),
                    json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
                ),
                presence("here-1", None, json!({"addresses": ["7ARV2T"]})),
            ],
            "kestrel",
        )
    }

    #[test]
    fn a_message_goes_where_a_peer_it_names_lives_or_none_is_known() {
        // Proves a message is used where its addressee or a member of its
        // group lives, or where it names a peer known nowhere, and not
        // where every peer it names lives elsewhere.
        let lives = lives();
        let none = |_: &str| None;

        assert!(lives.use_for(&json!({"to": ["@20ksi7"]}), none));
        assert!(lives.use_for(&json!({"to": ["#quest/4uhc5q"]}), none));
        assert!(lives.use_for(&json!({"to": ["#quest/root"]}), none));
        assert!(lives.use_for(&json!({"to": ["@CIJMZQ"]}), none));
        assert!(lives.use_for(&json!({"to": ["@16V6F4", "@CIJMZQ"]}), none));
        assert!(!lives.use_for(&json!({"to": ["@16V6F4"]}), none));
        assert!(!lives.use_for(&json!({"to": ["@7ARV2T", "#harness"]}), none));
    }

    #[test]
    fn a_message_whose_addressing_cant_be_judged_goes() {
        // Proves a message with no targets, or one that isn't an address
        // or a group, is taken as usable anywhere.
        let lives = lives();
        let none = |_: &str| None;

        assert!(lives.use_for(&json!({"text": "no one named"}), none));
        assert!(lives.use_for(&json!({"to": []}), none));
        assert!(lives.use_for(&json!({"to": ["@16V6F4", "person"]}), none));
        assert!(lives.use_for(&json!({"to": [7]}), none));
    }

    #[test]
    fn an_answer_goes_where_what_it_answers_came_from() {
        // Proves a message answering one from a peer there is used there,
        // though it is sent to a peer elsewhere.
        let lives = lives();
        let earlier = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));

        assert!(lives.use_for(&json!({"to": ["@16V6F4"], "re": "asked"}), earlier));
        assert!(!lives.use_for(&json!({"to": ["@16V6F4"], "re": "other"}), earlier));
    }
}
