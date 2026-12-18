//! What a worker machine's node tells of a hypha a sprout of a node
//! from before this gave the worker machine beside it on this
//! machine's own word.
//!
//! A node from before this gave a worker machine beside it the
//! hypha its asker worked, for a second session of that hypha it
//! sprouted there, and kept a line of each gift that stood, beside
//! its carries. No sprout gives so now, since a second session of
//! a hypha a session extends is started nowhere (`extended.rs` of
//! `crate::node`'s sprouted), so this node keeps no such line. What
//! a session begun under such a gift writes reaches the machine
//! that made both only once that machine gives the hypha there, and
//! it gives by the carries a worker machine it made tells it left
//! it (`told_beside.rs`). So a line that stands in that file is
//! told among this node's carries for its day, as one that left
//! this machine for the machine given: timed, named by the sprout's
//! id under `sprout` where a carry's line names its session, and
//! saying the hypha and the two machines. A reader of carries that
//! goes by a session reads nothing of it. The newest alone of each
//! machine and hypha is told.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::Value;

use super::super::Shared;
use crate::carry::kept;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Where a node from before this kept the gifts its sprouts
    /// made: beside the carries it ordered and apart from them, as
    /// those it asked of other machines are.
    fn gave_beside(&self) -> PathBuf {
        self.carries.with_file_name("carries-given.jsonl")
    }

    /// What this node tells with its carries that it keeps as no
    /// carry: those told as handed to another machine's own node,
    /// which an arrival may be let by yet at `now`
    /// ([`Self::handed_yet`]), and the gifts a node from before
    /// this kept of its sprouts ([`Self::gave_beside_read`]), the
    /// newest alone of each machine and hypha.
    pub(in crate::node) fn told_beside_its_carries(&self, now: jiff::Timestamp) -> Vec<Value> {
        let mut told = self.handed_yet(now);
        told.extend(self.gave_beside_read());
        told
    }

    /// The gifts a node from before this kept of its sprouts, the
    /// newest alone of each machine and hypha; none where their
    /// file can't be read, the log saying so once until it reads
    /// again.
    fn gave_beside_read(&self) -> Vec<Value> {
        let file = self.gave_beside();
        let unread = format!(
            "what this machine's sprouts gave machines beside it, kept in {}, can't be read",
            file.display()
        );
        let held = match fs::read(&file) {
            Ok(held) => held,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                let why = format!("{unread}, so none of it is told: {error}");
                if self.unreadable.first(&why) {
                    said!("{why}");
                }
                return Vec::new();
            }
        };
        self.unreadable.read_again(&unread);
        let lines = kept::lines_of(&held).filter_map(|line| serde_json::from_str(line).ok());
        newest_of_each(lines.collect(), &self.machine)
    }
}

/// Of `lines`, the gifts a node kept in the order its sprouts made
/// them, the newest of each machine and hypha, newest first: only a
/// line that names a sprout and says its hypha left `here`.
fn newest_of_each(lines: Vec<Value>, here: &str) -> Vec<Value> {
    let mut told = BTreeSet::new();
    let newest = |line: &Value| {
        let said = |name: &str| line.get(name).and_then(Value::as_str);
        let (Some(to), Some(quest)) = (said("to"), said("quest")) else {
            return false;
        };
        let gave = said("sprout").is_some() && said("from") == Some(here);
        gave && told.insert((to.to_owned(), quest.to_owned()))
    };
    lines.into_iter().rev().filter(newest).collect()
}
