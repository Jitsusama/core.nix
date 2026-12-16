//! A process counted present through a connection it holds open at
//! the node's own socket.

use tokio::io::BufReader;

use super::{Shared, write};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// Counts `process` present until it hangs up, then says it has ended. A
/// process the kernel won't name is refused, since its end couldn't be told.
pub(super) async fn be_present<S: Store>(
    shared: &Shared<S>,
    process: Option<i32>,
    lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let Some(pid) = process else {
        let refused = Reply::Err(
            "the node can't tell which process is at the other end, so can't count it present"
                .to_owned(),
        );
        // A client that hung up already hears nothing either way.
        let _ = write(&mut writing, &refused).await;
        return;
    };
    if write(&mut writing, &Reply::Ok(Response::Present))
        .await
        .is_err()
    {
        return;
    }
    let connection = shared.present(pid);
    // A present process says nothing more; its hanging up, or the socket
    // failing, is its end. What it says anyway is read as bytes and
    // dropped, so no line that is no text ends it early and none grows
    // without bound.
    let _ = tokio::io::copy(&mut lines.into_inner(), &mut tokio::io::sink()).await;
    shared.gone(pid, connection);
}
