//! The node followed: every kind of record it holds that Agents reads,
//! each watch on a thread of its own and handed to the one loop
//! (sources.rs). Its sessions are followed with how their watch stands,
//! so what was in reach is stamped as the node hangs up (sources.rs's
//! `sessions_stand`), its carries with theirs too, since Health says
//! of each list only what its own watch has answered (health.rs), and
//! its machines for the mycelium's places alone (measured.rs).

use std::path::Path;
use std::sync::mpsc::Sender;

use serde_json::json;

use crate::sources::{self, Heard};

/// Follows the node at `node`, handing what it says to the loop that
/// hears `to`.
pub fn follow(node: &Path, to: &Sender<Heard>) {
    crate::measured::follow(node, to);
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
    sources::follow_standing(
        node.to_owned(),
        json!({"kind": "carry"}),
        Heard::Carries,
        Heard::CarriesStand,
        to.clone(),
    );
    sources::follow(node.to_owned(), "landing", Heard::Landings, to.clone());
}
