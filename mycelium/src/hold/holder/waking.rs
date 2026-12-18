//! How long a holder waits for its parked program to be woken: until
//! something wakes it, or, where its pi host was gone, until the pause
//! before its holder tries it again by itself is up. What ended the
//! wait is said on the holder's log, since its hold's files are
//! written again at the next park and nothing else says it after.

use std::time::Duration;

use tokio::sync::watch;

use super::{Files, Terminal, Woke, woken};

/// Waits as [`woken`] does, or until `after` has passed, if given: a
/// program whose pi host is gone tries again by itself, as the host may
/// be back. What woke it, or nothing where it tries again by itself,
/// which is no resume; either is said on the log of the hold `id` as
/// the wait ends, in one line.
pub(super) async fn woken_within(
    id: &str,
    parked: watch::Receiver<bool>,
    terminal: &Terminal,
    files: &Files,
    after: Option<Duration>,
) -> Option<Woke> {
    let hearing = woken(parked, terminal, &files.waking, &files.steering);
    let woke = match after {
        None => Some(hearing.await),
        Some(after) => tokio::select! {
            woke = hearing => Some(woke),
            () = tokio::time::sleep(after) => {
                terminal.parked.send_replace(false);
                None
            }
        },
    };
    said!("hold {id}'s parked program {}", said_of(woke));
    woke
}

/// What the log says of a parked program that is to start again, by
/// what `woke` it. A holder is handed one name for its wake file and
/// a steer, so the line says neither which of the two it was nor who
/// wrote the file, which is taken away unread.
fn said_of(woke: Option<Woke>) -> &'static str {
    match woke {
        Some(Woke::Key) => "is woken by a key or a focus in a joined window",
        Some(Woke::Word) => {
            "is woken by its wake file or a steer: the file appeared beside its record, \
             or a steer that wakes it landed in an inbox it named"
        }
        None => {
            "starts again with nothing having woken it: its pi host was gone, \
             and its holder tries it again by itself"
        }
    }
}
