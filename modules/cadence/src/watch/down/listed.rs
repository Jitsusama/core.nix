//! Which machines the realms cadence asks list, by the answers a tick
//! read once, for what it keeps of another machine between ticks. A
//! machine no realm asked lists is one cadence watches no more: its
//! realm isn't asked now, as when a machine stopped being handed a realm
//! it only also joins (`home.nix`), or it left its realm. What is kept
//! of its failing update is then let go, asking nobody
//! (`asking/unlisted.rs`); its spell goes with the realm (`down.rs`).

use std::collections::{BTreeMap, BTreeSet};

/// Every machine the `realms` asked list, this one among them, each by
/// the name its row says, from each realm's answer in `machines`; none
/// where a realm asked has no answer there that names its machines, as
/// when its node didn't answer, since a machine only it lists would
/// read as listed nowhere. An answer of a realm not asked isn't read.
/// With no realm asked, no machine is listed.
#[must_use]
pub fn listed(realms: &[String], machines: &BTreeMap<String, String>) -> Option<BTreeSet<String>> {
    let mut listed = BTreeSet::new();
    for realm in realms {
        let rows = crate::elsewhere::machines(machines.get(realm)?)?;
        listed.extend(
            rows.iter()
                .filter_map(|row| row["name"].as_str())
                .map(str::to_owned),
        );
    }
    Some(listed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A realm's answer listing each of `names`, as its node gives it.
    fn answer(names: &[&str]) -> String {
        let rows: Vec<String> = names
            .iter()
            .map(|name| format!(r#"{{"name":"{name}","state":"ready"}}"#))
            .collect();
        format!(r#"{{"Ok":{{"Machines":[{}]}}}}"#, rows.join(","))
    }

    fn asked(realms: &[&str]) -> Vec<String> {
        realms.iter().map(|&realm| realm.to_owned()).collect()
    }

    fn named(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn the_machines_listed_are_those_of_each_realm_asked_and_no_other() {
        let machines = BTreeMap::from([
            ("harbour".to_owned(), answer(&["skiff", "dory"])),
            ("strand".to_owned(), answer(&["dory", "punt"])),
        ]);
        assert_eq!(
            listed(&asked(&["harbour"]), &machines),
            Some(named(&["dory", "skiff"])),
            "a realm asked didn't list its two machines, or one not asked was read"
        );
        assert_eq!(
            listed(&asked(&["harbour", "strand"]), &machines),
            Some(named(&["dory", "punt", "skiff"])),
            "two realms asked didn't list their three machines, one of them once"
        );
        assert_eq!(
            listed(&[], &machines),
            Some(named(&[])),
            "with no realm asked a machine was listed, or none could be said"
        );
    }

    #[test]
    fn a_realm_asked_that_names_no_machines_leaves_none_said_listed() {
        let harbour = ("harbour".to_owned(), answer(&["skiff"]));
        let unanswered = BTreeMap::from([harbour.clone()]);
        assert_eq!(
            listed(&asked(&["harbour", "strand"]), &unanswered),
            None,
            "a realm with no answer was read as listing no machine"
        );
        let refused = BTreeMap::from([
            harbour,
            ("strand".to_owned(), r#"{"Err":"no such realm"}"#.to_owned()),
        ]);
        assert_eq!(
            listed(&asked(&["harbour", "strand"]), &refused),
            None,
            "a realm whose node answered an error was read as listing no machine"
        );
        let empty = BTreeMap::from([("harbour".to_owned(), answer(&[]))]);
        assert_eq!(
            listed(&asked(&["harbour"]), &empty),
            Some(named(&[])),
            "a realm read as listing no machine was taken for one unread"
        );
    }
}
