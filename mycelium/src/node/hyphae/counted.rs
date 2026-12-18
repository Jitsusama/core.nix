//! How many reads a node answered from a copy while the machine it
//! hangs from gave no answer, by the machine whose copy each was,
//! and how many it refused for want of one, by why.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::NoCopy;

/// What is counted: reads by the machine whose copy each was, and
/// refusals by why.
type Counts = (BTreeMap<String, u64>, BTreeMap<&'static str, u64>);

/// The count of what a node read from a copy and refused for want
/// of one.
#[derive(Default)]
pub(in crate::node) struct Counted {
    /// What is counted.
    counts: Mutex<Counts>,
}

impl Counted {
    /// The count a node keeps in `file`, or in memory where it has
    /// none.
    pub(in crate::node) fn at(_file: Option<PathBuf>) -> Self {
        Self::default()
    }

    /// Counts a read answered from the copy `from` holds.
    pub(in crate::node) async fn read(&self, from: &str) {
        *self.counts().0.entry(from.to_owned()).or_default() += 1;
    }

    /// Counts a read refused for want of a copy, and `why`.
    pub(in crate::node) async fn refused(&self, why: NoCopy) {
        *self.counts().1.entry(why.said()).or_default() += 1;
    }

    /// The counts as the list says them, `{"read", "refused"}`, each
    /// count by its machine or its why; none where nothing is counted.
    pub(in crate::node) fn said(&self) -> Option<Value> {
        let counts = self.counts();
        if counts.0.is_empty() && counts.1.is_empty() {
            return None;
        }
        Some(json!({"read": counts.0, "refused": counts.1}))
    }

    /// What is counted, whatever a thread that held it came to.
    fn counts(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use serde_json::json;

    use super::super::NoCopy;
    use super::Counted;

    // The first time the machine a worker hangs from is out of reach
    // is its own proof, and a node begins again several times a day,
    // each time a newer build is laid: a count kept in memory alone
    // was gone before anyone read it. A node with a folder of its own
    // keeps the count in a file there, with when it began.
    #[tokio::test]
    async fn a_count_of_copies_read_and_refused_outlasts_the_node_that_counted() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("state").join("copies-read.json");
        let node = Counted::at(Some(file.clone()));
        assert_eq!(node.said(), None, "nothing counted, nothing said");
        for from in ["skiff", "skiff", "tern"] {
            node.read(from).await;
        }
        node.refused(NoCopy::NoneHeld).await;
        let said = node.said().expect("a count");
        let since = said["since"].as_str().unwrap_or_default().to_owned();
        assert!(
            since.starts_with("20"),
            "it says when its count began: {said}"
        );
        drop(node);

        let again = Counted::at(Some(file.clone()));
        again.read("skiff").await;
        let counted = json!({
            "since": since, "read": {"skiff": 3, "tern": 1}, "refused": {"noneHeld": 1},
        });
        assert_eq!(
            again.said(),
            Some(counted),
            "a node begun after counts on from what the one before it counted"
        );
        let mode = fs::metadata(&file).map(|file| file.permissions().mode() & 0o777);
        assert_eq!(mode.ok(), Some(0o600), "in a file of its account's alone");
    }

    // A file that says no count, as one a machine stopped over, is
    // no reason to count nothing: the count begins anew and is kept.
    #[tokio::test]
    async fn a_count_file_that_says_no_count_has_the_count_begin_anew_and_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("copies-read.json");
        fs::write(&file, "{\"read\": {\"skiff\": ").expect("half a count is laid");
        let node = Counted::at(Some(file.clone()));
        assert_eq!(node.said(), None, "half a count is none");
        node.refused(NoCopy::NoneAsked).await;
        drop(node);
        let again = Counted::at(Some(file));
        let said = again.said().unwrap_or_default();
        assert_eq!(
            (&said["read"], &said["refused"]),
            (&json!({}), &json!({"noneAsked": 1})),
            "what was counted since is kept: {said}"
        );
    }

    // A machine beside is named as a link names it, and a count that
    // outlasts its node outlasts each machine it ever read from: so
    // no more than sixty-four are counted by name, and the rest as
    // one.
    #[tokio::test]
    async fn no_more_machines_are_counted_by_name_than_sixty_four() {
        let node = Counted::at(None);
        for machine in 0..70 {
            node.read(&format!("tern-{machine:02}")).await;
        }
        node.read("tern-00").await;
        let said = node.said().expect("a count");
        let named = said["read"].as_object().map_or(0, serde_json::Map::len);
        assert_eq!(named, 65, "sixty-four by name and the rest: {said}");
        let read = &said["read"];
        assert_eq!(
            (&read["tern-00"], &read["other machines"]),
            (&json!(2), &json!(6)),
            "one named is counted on by its name, one past the most with the rest: {said}"
        );
        assert_eq!(
            said.get("since"),
            None,
            "and a count kept in no file says no time it began: {said}"
        );
    }
}
