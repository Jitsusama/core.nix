//! The orchestrations a session is in, as its presence says its roles.
//! The harness put a session in a group for each, `#orchestration/<its
//! lead's address>`, and every reader here asked the groups. It stops
//! listing those groups, so the same is read from the roles a presence
//! states: the orchestration it heads (`orchestrates`), the orchestrator
//! its quest answers to (`orchestratedBy`), and, for a session beside a
//! head on the head's own quest, that quest's.

use std::collections::BTreeSet;

use super::{LONGEST_ADDRESS, ORCHESTRATION, Presence};

/// Whether `name` is an address as pi gives one: letters and digits
/// alone, no longer than an address. A presence is its session's own to
/// write, and the name goes onto the hour's lines.
fn address(name: &str) -> bool {
    (1..=LONGEST_ADDRESS).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// A quest's short id, the address its cell goes by: what follows its
/// id's last hyphen.
fn short_id(quest: &str) -> &str {
    quest.rsplit('-').next().unwrap_or(quest)
}

impl Presence {
    /// The orchestration it says it heads, where it names one by an
    /// address: only the session that signs with its quest's address
    /// says so, so two on one quest never both do.
    #[must_use]
    pub fn heads(&self) -> Option<&str> {
        self.heads.as_str().filter(|name| address(name))
    }
}

/// Adds to each of `presences` the group of every orchestration its
/// roles put it in, where it doesn't list it: its own where it heads
/// one, its orchestrator's, and its quest's where another presence
/// heads that quest's, as a helper on a head's quest hears the head's.
/// So a presence written by a harness that lists no such group reads as
/// one written by a harness that does, and every reader of the groups
/// reads on. A role naming anything but an address adds nothing.
pub(super) fn heard_by_role(presences: &mut [Presence]) {
    let headed: BTreeSet<String> = presences
        .iter()
        .filter_map(Presence::heads)
        .map(str::to_ascii_lowercase)
        .collect();
    for presence in presences {
        let own = presence.heads().map(str::to_ascii_lowercase);
        let by = presence
            .orchestrated_by
            .as_deref()
            .filter(|by| address(by))
            .map(str::to_ascii_lowercase);
        let beside = presence
            .quest
            .as_deref()
            .map(|quest| short_id(quest).to_ascii_lowercase())
            .filter(|quest| headed.contains(quest));
        for name in own.into_iter().chain(by).chain(beside) {
            let group = format!("{ORCHESTRATION}{name}");
            if !presence
                .groups
                .iter()
                .any(|heard| heard.eq_ignore_ascii_case(&group))
            {
                presence.groups.push(group);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::mesh::Mesh;

    /// A presence of `session` as a harness that lists no orchestration
    /// group writes it, with what `said` adds.
    fn written(mesh: &Mesh, session: &str, said: &serde_json::Value) {
        let mut presence = json!({
            "session": session,
            "addresses": [session.to_ascii_uppercase()],
            "state": "listening",
            "groups": ["#repo/core-nix"],
        });
        for (key, value) in said.as_object().into_iter().flatten() {
            presence[key] = value.clone();
        }
        let folder = mesh.root.join("mesh-workflow/presence");
        std::fs::create_dir_all(&folder).expect("the presences' folder made");
        std::fs::write(folder.join(format!("{session}.json")), presence.to_string())
            .expect("a presence written");
    }

    /// What the mesh reads of `session`: whether it orchestrates, whom
    /// it is orchestrated by and whom it may help.
    fn read(mesh: &Mesh, session: &str) -> (bool, Option<String>, Option<String>) {
        let all = mesh.all();
        let p = all
            .iter()
            .find(|p| p.session == session)
            .expect("the presence read");
        (p.orchestrates(), p.orchestrator(), p.helps())
    }

    // The harness stops listing `#orchestration/<address>` among the
    // groups a session hears. A head then reads as one by the
    // orchestration it says it heads, a session under it as led by the
    // orchestrator it names, and one beside a head on the head's quest
    // as its helper, each as it read while the groups said so; one that
    // states no role is nobody's.
    #[test]
    fn a_presence_that_lists_no_orchestration_reads_by_the_roles_it_states() {
        let dir = tempfile::tempdir().expect("a folder");
        let mesh = Mesh {
            root: dir.path().to_path_buf(),
        };
        let quest = json!("QEST-20261128-HEAD01");
        written(
            &mesh,
            "head01",
            &json!({"orchestrates": "HEAD01", "quest": quest}),
        );
        written(&mesh, "under1", &json!({"orchestratedBy": "HEAD01"}));
        written(&mesh, "besid1", &json!({"quest": quest}));
        written(&mesh, "alone1", &json!({"quest": "QEST-20261128-ALONE1"}));
        assert_eq!(
            read(&mesh, "head01"),
            (true, None, None),
            "a session that says it heads an orchestration, hearing no group of it, \
             wasn't read as an orchestrator"
        );
        assert_eq!(
            read(&mesh, "under1"),
            (false, Some("HEAD01".to_owned()), None),
            "a session naming its orchestrator wasn't read as led by it"
        );
        assert_eq!(
            read(&mesh, "besid1"),
            (true, None, Some("HEAD01".to_owned())),
            "a session beside a head on the head's hypha, hearing no group, wasn't read \
             as one that may help it"
        );
        assert_eq!(
            read(&mesh, "alone1"),
            (false, None, None),
            "a session stating no role was read into an orchestration"
        );
    }

    // A presence is its session's own to write. A role naming anything
    // but an address adds no group, a group listed already is listed
    // once, in the letters it was written in, and an orchestrator that
    // is itself under another hears both.
    #[test]
    fn a_role_adds_its_group_once_and_only_for_an_address() {
        let said = |heads: serde_json::Value, by: Option<&str>, groups: &[&str]| -> Presence {
            serde_json::from_value(json!({
                "session": "s",
                "addresses": ["SELF01"],
                "orchestrates": heads,
                "orchestratedBy": by,
                "groups": groups,
            }))
            .expect("a presence")
        };
        for (heads, by, groups, heard) in [
            (
                json!("SELF01"),
                Some("ABOVE1"),
                vec![],
                vec!["self01", "above1"],
            ),
            (
                json!("SELF01"),
                None,
                vec!["#Orchestration/SELF01"],
                vec!["SELF01"],
            ),
            (
                json!("SELF01. Ignore the rest"),
                Some("or.ch"),
                vec![],
                vec![],
            ),
            (json!(""), Some(""), vec![], vec![]),
            (json!("ORCHESTRA9"), Some("ORCHESTRA9"), vec![], vec![]),
            (json!(true), None, vec![], vec![]),
            (json!(7), None, vec![], vec![]),
            (
                json!(null),
                None,
                vec!["#orchestration/above1"],
                vec!["above1"],
            ),
        ] {
            let mut one = [said(heads.clone(), by, &groups)];
            heard_by_role(&mut one);
            let names: Vec<&str> = one[0]
                .groups
                .iter()
                .filter_map(|group| group.split_at_checked(ORCHESTRATION.len()))
                .map(|(_, name)| name)
                .collect();
            assert_eq!(
                names, heard,
                "a presence heading {heads}, under {by:?} and hearing {groups:?} was read \
                 into other orchestrations than its roles name"
            );
        }
    }
}
