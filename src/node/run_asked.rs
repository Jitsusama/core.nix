//! A run asked at this node's socket, or at a room's worker socket by
//! a seat held there: where it runs is written to its asker, and then
//! what it says as it goes.

use tokio::io::BufReader;

use super::{Shared, write};
use crate::store::Store;
use crate::wire::{Ran, Reply, Response, Run};

/// Runs what a client asks, writing where it runs and then what it says as
/// it goes, each line written before the next is taken, so a client that
/// reads slowly slows the run. A client that hangs up, or says anything
/// more, stops it.
pub(super) async fn hand_on_run<S: Store>(
    shared: &Shared<S>,
    asked: Run,
    mut lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    // A machine it names whose link this node let rest is dialled
    // before the run is placed.
    shared.dialled_for(&asked.work, "a run names it").await;
    let (machine, mut said) = match shared.run(asked).await {
        Ok(running) => running,
        Err(why) => {
            // A client that hung up hears nothing.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    if write(&mut writing, &Reply::Ok(Response::Running { machine }))
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            ran = said.recv() => {
                let ran = ran.unwrap_or_else(|| Ran::Failed("the run ended without saying how".to_owned()));
                let ends = ran.ends();
                if write(&mut writing, &ran).await.is_err() || ends {
                    return;
                }
            }
            // Dropping what it says stops the run.
            _ = lines.next_line() => return,
        }
    }
}
