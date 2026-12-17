//! What a link that carries its node's asks tells the log of its
//! node going away and answering again, which `../carried.rs` keeps
//! apart from itself for its length.

use tokio::sync::watch;

use super::Node;

/// Tells the log, where it wasn't told since a node last answered,
/// that the node this link asks for `machine` is away
/// ([`super::from_node`]): that it went away, or, of a link no node
/// has answered yet, that none answers it, since a link begun while
/// its node was down saw none go. Whatever waits on the node is
/// told nothing by it.
pub(super) fn node_away_still(taken: &watch::Sender<Node>, machine: &str) {
    let was = *taken.borrow();
    if was.told_away {
        return;
    }
    if was.answered == 0 {
        said!(
            "mycelium: this link carries its node's asks of {machine}, and no node answers \
             it yet"
        );
    } else {
        said!("mycelium: this link carries its node's asks of {machine}, and its node went away");
    }
    taken.send_if_modified(|node| {
        node.told_away = true;
        false
    });
}

/// Counts in `taken` that a node answered this link's asking of what
/// it asks of `machine`, and tells the log first that one answers
/// again, or of the first to answer that one does, with how long
/// none did, where it was told none was there ([`node_away_still`]):
/// whatever reads the count reads a log that already holds the line.
pub(super) fn node_answered(taken: &watch::Sender<Node>, machine: &str) {
    let was = *taken.borrow();
    if was.told_away
        && let Some(since) = was.away
    {
        let ms = since.elapsed().as_millis();
        if was.answered == 0 {
            said!(
                "mycelium: this link carries its node's asks of {machine}, and a node answers \
                 it, after {ms} ms"
            );
        } else {
            said!(
                "mycelium: this link carries its node's asks of {machine}, and its node \
                 answers again, after {ms} ms"
            );
        }
    }
    taken.send_modify(|node| {
        node.answered += 1;
        node.away = None;
        node.told_away = false;
    });
}
