//! How long a holder waits for its parked program to be woken: until
//! something wakes it, or, where its pi host was gone, until the pause
//! before its holder tries it again by itself is up.

use std::time::Duration;

use tokio::sync::watch;

use super::{Files, Terminal, Woke, woken};

/// Waits as [`woken`] does, or until `after` has passed, if given: a
/// program whose pi host is gone tries again by itself, as the host may
/// be back. What woke it, or nothing where it tries again by itself,
/// which is no resume.
pub(super) async fn woken_within(
    parked: watch::Receiver<bool>,
    terminal: &Terminal,
    files: &Files,
    after: Option<Duration>,
) -> Option<Woke> {
    let Some(after) = after else {
        return Some(woken(parked, terminal, &files.waking, &files.steering).await);
    };
    tokio::select! {
        woke = woken(parked, terminal, &files.waking, &files.steering) => Some(woke),
        () = tokio::time::sleep(after) => {
            terminal.parked.send_replace(false);
            None
        }
    }
}
