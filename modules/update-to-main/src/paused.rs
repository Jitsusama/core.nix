//! Whether the daemon says updates are paused for the follower, asked
//! before it looks ahead, so a paused follower has nothing built
//! elsewhere for an ask the pause would refuse. A pause is kept in
//! root's state alone, and a switch starts the follower again knowing
//! none, so without asking it would look ahead at each switch.

use crate::ask;
use crate::config::Config;
use crate::follow::{self, Follower};
use crate::follows::Followed;
use crate::line::Line;
use std::fs;
use std::time::Instant;

/// Whether a pause stops the follower looking ahead at `heads`. A daemon
/// that can't be asked, or an older one that refuses the ask, leaves it
/// looking ahead, as before it asked.
pub fn before_ahead(config: &Config, follower: &mut Follower, heads: &Followed) -> bool {
    let Ok(said) = ask::holds(&config.socket) else {
        return false;
    };
    // The ending is kept under /run, so a file not there means no update
    // has ended since the machine started, which is an empty ending.
    let ended = fs::read_to_string(&config.ended).unwrap_or_default();
    let paused = follower.paused_ahead(heads, &said, &ended, Instant::now(), follow::wall());
    if paused && let Line::Refused { why, .. } = &said {
        println!("looking ahead at nothing: {why}");
    }
    paused
}
