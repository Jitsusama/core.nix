//! A run a room's session asks of a room beside its own, on the worker
//! socket. Unbuilt: every one is refused.

use std::sync::Mutex;

use serde::Deserialize;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::{Shared, write};
use super::Reply;
use crate::declared::Kind;
use crate::placement::{Need, Work};
use crate::store::Store;
use crate::wire::{By, Run};

/// A run as the worker socket takes it.
#[derive(Debug, Deserialize)]
pub(super) struct Running {
    /// The room beside this one it runs on.
    on: String,
    /// The command and its arguments.
    command: Vec<String>,
}

/// Refuses the run `asked`, which nothing here asks yet.
pub(super) async fn run<S: Store>(
    _shared: &Shared<S>,
    _client: (i32, Option<u64>),
    asked: Running,
    _lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let why = format!(
        "no run of {} words is asked of {} here yet",
        asked.command.len(),
        asked.on
    );
    let _ = write(&mut writing, &Reply::Err(why)).await;
}

#[cfg(test)]
mod tests;
