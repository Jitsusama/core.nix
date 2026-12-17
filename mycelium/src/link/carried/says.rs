//! What a link says to its node as it connects to carry that node's
//! asks, and how each line between them is written, which
//! `../carried.rs` keeps apart from itself for its length.

use std::io;

use serde::Serialize;
use tokio::io::{AsyncWrite, AsyncWriteExt};

use crate::wire::Request;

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
/// moved, and whether its end was started with the word that
/// `machine` keeps `copies` of the quests shared with it.
pub(super) fn carries(machine: &str, copies: bool) -> Request {
    Request::Carry {
        machine: machine.to_owned(),
        reopens: true,
        hyphae: true,
        senses: true,
        runs: true,
        takes: true,
        stood: true,
        stays: true,
        held: true,
        beside: true,
        braked: true,
        copies,
        unbegun: true,
        weighs: true,
        stands: true,
        uses: true,
        stops: true,
        starts_of: true,
        starts_named: true,
        entries: true,
        feeds: true,
        entries_as: true,
        chemosense: true,
        regrows: true,
        machine_moved: true,
        sessions: true,
        settles: true,
    }
}
