//! How many reads a node answered from a copy while the machine it
//! hangs from gave no answer, by the machine whose copy each was,
//! and how many it refused for want of one, by why.
//!
//! A node with a folder of its own keeps the count in a file there,
//! with when it began, so the count outlasts the node: the first
//! time that machine is out of reach is its own proof, and a node
//! begins again each time a newer build is laid, so a count in
//! memory is gone before anyone reads it. A node with no folder
//! counts in memory, from when it began, and says no time.
//!
//! The file is written whole at each count, off the node's thread,
//! made beside itself and renamed, for the node's account alone,
//! and is not synced: a machine that stops may lose the last of
//! what was counted. Writes take turns, and each writes what is
//! counted as its turn comes, so the file never says less than one
//! written before it. A file that says no count has the count
//! begin anew, and one that can't be written is said on the node's
//! log once, the count going on in memory.
//!
//! A machine is named as a link names it, and the file outlasts
//! each machine the node ever read from: so no more than
//! [`MOST_NAMED`] names are counted under, and the rest as one.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::NoCopy;

/// The most names reads are counted under, and refusals: a machine
/// the node hangs from and the machines beside it are fewer, and
/// the whys fewer still.
const MOST_NAMED: usize = 64;

/// The name a read is counted under where [`MOST_NAMED`] others are.
const OTHERS: &str = "other machines";

/// The longest file a count is read from, in bytes: more than
/// [`MOST_NAMED`] names and their counts come to, twice over.
const LONGEST: u64 = 64 * 1024;

/// What is counted, as the list says it and as its file holds it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Counts {
    /// When the first of it was counted, where a file keeps it.
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<String>,
    /// Reads answered from a copy, by the machine whose it was.
    read: BTreeMap<String, u64>,
    /// Reads refused for want of one, by why.
    refused: BTreeMap<String, u64>,
}

/// The count the file `file` holds; none where there is no such
/// file, and where it says no count, with why.
fn held(file: &Path) -> Result<Option<Counts>, String> {
    let long = match fs::metadata(file) {
        Ok(file) => file.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if long > LONGEST {
        return Err(format!("it is {long} bytes, and no count is so long"));
    }
    let said = fs::read(file).map_err(|error| error.to_string())?;
    let mut counts: Counts = serde_json::from_slice(&said).map_err(|error| error.to_string())?;
    for counted in [&mut counts.read, &mut counts.refused] {
        while counted.len() > MOST_NAMED + 1 {
            counted.pop_last();
        }
    }
    Ok(Some(counts))
}

/// Writes `said` as the file `file`, in place of what it held: made
/// beside it and renamed, for the account that writes alone, its
/// folder made so where there is none.
fn written(file: &Path, said: &[u8]) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        let mut private = fs::DirBuilder::new();
        private.recursive(true).mode(0o700).create(folder)?;
    }
    let laying = file.with_extension("laying");
    let mut alone = fs::OpenOptions::new();
    let alone = alone.write(true).create(true).truncate(true).mode(0o600);
    alone.open(&laying)?.write_all(said)?;
    fs::rename(&laying, file)
}

/// Counts one more under `name`, or under [`OTHERS`] where
/// [`MOST_NAMED`] names are counted under and `name` is none of
/// them.
fn one_more(counted: &mut BTreeMap<String, u64>, name: &str) {
    let known = counted.contains_key(name) || counted.len() < MOST_NAMED;
    let under = if known { name } else { OTHERS };
    let count = counted.entry(under.to_owned()).or_default();
    *count = count.saturating_add(1);
}

/// The count of what a node read from a copy and refused for want
/// of one.
#[derive(Default)]
pub(in crate::node) struct Counted {
    /// What is counted.
    counts: Arc<Mutex<Counts>>,
    /// The file that keeps it, where one does.
    file: Option<Arc<Path>>,
    /// The turn a write of the file takes.
    turn: Arc<Mutex<()>>,
    /// Whether the log was told the file can't be written.
    unwritten: AtomicBool,
}

impl Counted {
    /// The count a node keeps in `file`, counted on from what the
    /// file holds, or in memory where it has none. The file is read
    /// here, once as the node first counts, and is short.
    pub(in crate::node) fn at(file: Option<PathBuf>) -> Self {
        let counts = file.as_deref().and_then(|file| {
            let held = held(file);
            if let Err(why) = &held {
                let at = file.display();
                said!("the count of copies read begins anew, {at} saying none: {why}");
            }
            held.ok().flatten()
        });
        Self {
            counts: Arc::new(Mutex::new(counts.unwrap_or_default())),
            file: file.map(Arc::from),
            ..Self::default()
        }
    }

    /// Counts a read answered from the copy `from` holds.
    pub(in crate::node) async fn read(&self, from: &str) {
        one_more(&mut self.counts().read, from);
        self.kept().await;
    }

    /// Counts a read refused for want of a copy, and `why`.
    pub(in crate::node) async fn refused(&self, why: NoCopy) {
        one_more(&mut self.counts().refused, why.said());
        self.kept().await;
    }

    /// Has what is counted written to its file, where it has one,
    /// with when the first of it was counted, before whoever was
    /// counted is answered.
    async fn kept(&self) {
        let Some(file) = self.file.clone() else {
            return;
        };
        let (counts, turn) = (Arc::clone(&self.counts), Arc::clone(&self.turn));
        let at = Arc::clone(&file);
        let laid = tokio::task::spawn_blocking(move || {
            let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
            let said = {
                let mut counts = counts.lock().unwrap_or_else(PoisonError::into_inner);
                let now = || jiff::Timestamp::now().to_string();
                counts.since.get_or_insert_with(now);
                serde_json::to_vec(&*counts).map_err(io::Error::other)
            };
            said.and_then(|said| written(&at, &said))
        });
        // A write that stopped wrote nothing, and the next writes all.
        if let Ok(Err(error)) = laid.await
            && !self.unwritten.swap(true, Ordering::Relaxed)
        {
            let at = file.display();
            said!("the count of copies read isn't kept in {at}: {error}");
        }
    }

    /// The counts as the list says them, `{"read", "refused"}`, each
    /// count by its machine or its why, and `since` where a file
    /// keeps them; none where nothing is counted.
    pub(in crate::node) fn said(&self) -> Option<Value> {
        let counts = self.counts();
        if counts.read.is_empty() && counts.refused.is_empty() {
            return None;
        }
        serde_json::to_value(&*counts).ok()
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
