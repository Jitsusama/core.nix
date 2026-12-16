//! The cell an address alone names, with no name read.

use daemon_serve::watch::Held;

use super::{Cell, sessions};

/// The one session's cell the address `asked` names, whatever its
/// case: the cell of that address, else the one cell whose session
/// was first present as that (`Cell::was_present_as`). No cell's
/// name is read: a name is cut from a title the cell's own program
/// wrote, which can hold another cell's address.
#[must_use]
pub fn addressed(held: &Held, asked: &str) -> Option<Cell> {
    let cells = sessions(held);
    let own = |cell: &&Cell| cell.address.eq_ignore_ascii_case(asked);
    if let Some(cell) = cells.iter().find(own) {
        return Some(cell.clone());
    }
    let mut own = cells.iter().filter(|cell| cell.was_present_as(asked));
    match (own.next(), own.next()) {
        (Some(cell), None) => Some(cell.clone()),
        _ => None,
    }
}
