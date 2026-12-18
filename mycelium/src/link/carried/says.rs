//! What a link says to its node as it connects to carry that node's
//! asks, and how each line between them is written, which
//! `../carried.rs` keeps apart from itself for its length.

use std::io;

use serde::Serialize;
use tokio::io::{AsyncWrite, AsyncWriteExt};

use crate::link::starts::heard::Said;
use crate::wire::{Carry, Request};

/// Writes `said` as one JSON line, in a single write so no reader sees part
/// of it.
pub(super) async fn write(
    writing: &mut (impl AsyncWrite + Unpin),
    said: &impl Serialize,
) -> io::Result<()> {
    let mut line = serde_json::to_string(said).map_err(io::Error::other)?;
    line.push('\n');
    writing.write_all(line.as_bytes()).await
}

/// What a link of this build says to its node as it connects: that
/// it carries its asks of `machine`, each kind added since the first
/// links among them, that it reads the line that says its machine
/// moved, and the words that are no kind of ask, each only where
/// `said` holds it: that its end was started with the word that
/// `machine` keeps copies of the hyphae shared with it, and that
/// `machine` said it lands a session parked.
pub(super) fn carries(machine: &str, said: impl Into<Said>) -> Request {
    let said = said.into();
    let kinds: Vec<_> = Carry::kinds().filter(|kind| said.says(*kind)).collect();
    Request::Carry(Carry::of(machine.to_owned(), &kinds))
}
