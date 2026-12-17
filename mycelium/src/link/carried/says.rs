//! What a link says to its node as it connects to carry that node's
//! asks, which `../carried.rs` keeps apart from itself for its length.

use crate::wire::Request;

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
        entries: true,
        feeds: true,
        entries_as: true,
        chemosense: true,
        regrows: true,
        machine_moved: true,
    }
}
