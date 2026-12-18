//! What a worker machine's node keeps and tells of a hypha a sprout
//! of its gave the worker machine beside it on this machine's own
//! word, as the sprout asked (`gives.rs` of `crate::node::worker`'s
//! sprout).
//!
//! What a lane writes of such a hypha where it began reaches the
//! machine that made both only once that machine gives the hypha
//! there, and it gives by the carries a worker machine it made tells
//! it left it (`told_beside.rs`). A sprout carries no session, so it
//! kept no such line and that machine heard nothing. Here the node
//! keeps a line of each gift a sprout made that stands, beside its
//! carries and for the day a carry is told, and tells it among them
//! as one that left this machine for the machine given: timed,
//! named by the sprout's id under `sprout` where a carry's line
//! names its session, and saying the hypha and the two machines. A
//! reader of carries that goes by a session reads nothing of it.
//! The newest alone of each machine and hypha is told, so a cell
//! that sprouts many lanes of one hypha crowds no carry out of what
//! a node may tell at once. A line a node from before this kept of
//! its asker's own hypha is told the same.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::{Shared, shown_since};
use crate::carry::kept;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Where this node keeps the gifts its sprouts made: beside the
    /// carries it ordered and apart from them, as those it asked of
    /// other machines are.
    fn gave_beside(&self) -> PathBuf {
        self.carries.with_file_name("carries-given.jsonl")
    }

    /// Keeps that the sprout `sprout` gave the machine `to` the
    /// hypha `quest` on this machine's own word, a gift that stands,
    /// letting go of those kept over a day ago
    /// ([`kept::keep_asked`]), off the node's thread, since that
    /// waits on a lock and the disk; and tells of it with this
    /// node's carries. Where it can't be kept the log says so and
    /// nothing is told of it.
    pub(in crate::node) async fn keep_gave_beside(&self, sprout: &str, to: &str, quest: &str) {
        let line = json!({
            "at": jiff::Timestamp::now().to_string(), "sprout": sprout,
            "quest": quest, "from": self.machine, "to": to, "left": true,
        });
        let file = self.gave_beside();
        let kept = tokio::task::spawn_blocking(move || {
            kept::keep_asked(&file, &[line], shown_since()).map_err(|error| error.to_string())
        });
        let kept = kept.await.map_err(|error| error.to_string());
        if let Err(error) = kept.and_then(|kept| kept) {
            said!(
                "sprout: {} gave {to} {quest} to write on its own word and can't keep that to \
                 tell the machine that made it, so what a lane writes of it on {to} stays \
                 there: {error}",
                self.machine
            );
            return;
        }
        self.tell_carries();
    }

    /// What this node tells with its carries that it keeps as no
    /// carry: those told as handed to another machine's own node,
    /// which an arrival may be let by yet at `now`
    /// ([`Self::handed_yet`]), and the gifts its sprouts made
    /// ([`Self::keep_gave_beside`]), the newest alone of each
    /// machine and hypha.
    pub(in crate::node) fn told_beside_its_carries(&self, now: jiff::Timestamp) -> Vec<Value> {
        let mut told = self.handed_yet(now);
        told.extend(self.gave_beside_read());
        told
    }

    /// The gifts this node's sprouts made, as kept
    /// ([`Self::keep_gave_beside`]), the newest alone of each
    /// machine and hypha; none where their file can't be read, the
    /// log saying so once until it reads again.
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
