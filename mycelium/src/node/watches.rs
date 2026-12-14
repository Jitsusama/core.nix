//! A watch held at the node's socket: the whole state, then each
//! change, for as long as its client stays.

use tokio::io::BufReader;

use super::{Shared, WATCH_PATIENCE, write};
use crate::group::Pattern;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// Send a watch's client the whole state, then each change, until it
/// says anything more, hangs up or falls too far behind.
pub(super) async fn keep_watching<S: Store>(
    shared: &Shared<S>,
    groups: Option<&Pattern>,
    recent: usize,
    mut lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    if write(&mut writing, &Reply::Ok(Response::Watching))
        .await
        .is_err()
    {
        return;
    }
    let (id, mut events) = shared.watch(groups, recent);
    loop {
        tokio::select! {
            event = events.recv() => {
                let Some(event) = event else { break };
                let written = tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &event)).await;
                if !matches!(written, Ok(Ok(()))) {
                    break;
                }
            }
            // A watch's client says nothing more; anything it does send,
            // or its hanging up, ends the watch.
            _ = lines.next_line() => break,
        }
    }
    shared.unwatch(id);
}
