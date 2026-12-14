//! The node followed: every kind of record it holds that Agents reads,
//! each watch on a thread of its own and handed to the one loop
//! (sources.rs). Its sessions are followed with how their watch stands,
//! so what was in reach is stamped as the node hangs up (sources.rs's
//! `sessions_stand`), and its machines for the mycelium's places alone
//! (measured.rs), which `watching` is told of.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use serde_json::json;

use crate::sources::{self, Heard};
use crate::watching::Watching;

/// Follows the node at `node`, handing what it says to the loop that
/// hears `to`.
pub fn follow(node: &Path, to: &Sender<Heard>, watching: &Arc<Watching>) {
    crate::measured::follow(node, to, watching);
    sources::follow_standing(
        node.to_owned(),
        json!({"kind": "session"}),
        Heard::Sessions,
        Heard::SessionsStand,
        to.clone(),
    );
    sources::follow(node.to_owned(), "job", Heard::Jobs, to.clone());
    sources::follow(node.to_owned(), "quest", Heard::Quests, to.clone());
    sources::follow(node.to_owned(), "talk", Heard::Talks, to.clone());
    sources::follow(node.to_owned(), "team", Heard::Teams, to.clone());
    sources::follow(node.to_owned(), "network", Heard::Networks, to.clone());
    sources::follow(node.to_owned(), "carry", Heard::Carries, to.clone());
    sources::follow(node.to_owned(), "landing", Heard::Landings, to.clone());
}
