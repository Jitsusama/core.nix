//! What each row of the list of cells says of how long: how long a
//! cell has waited on Joel, or how long ago it took a turn.

use crate::cells::{self, Cell, Order, Standing};

/// What a row says of a wait that hasn't been read from the node yet,
/// so a cell that needs him never stands with nothing said of how
/// long.
const UNREAD: &str = "not read yet";

/// What each row of the list says of how long, by the cell's address,
/// so the order they are in explains itself (Joel's steward,
/// 2026-12-09: "each row says how long ago its cell's turn was"). A
/// cell that needs him says how long it has waited on him, as of
/// `now`, where its wait is read, and while the waits are `unread`
/// that it isn't yet; one whose session says no time says nothing
/// once it's read. Every other cell says how long ago it last took a
/// turn, which is what places it, and nothing where it has said none.
pub fn waited<'a>(
    found: impl IntoIterator<Item = &'a Cell>,
    order: &Order,
    unread: bool,
    now: i64,
) -> Vec<(String, String)> {
    found
        .into_iter()
        .filter_map(|cell| {
            let said = if cell.standing == Standing::NeedsYou {
                let since = order.waits.get(&cell.address);
                since
                    .and_then(|since| cells::waited(since, now))
                    .or_else(|| unread.then(|| UNREAD.to_owned()))
            } else {
                let turned = order.turns.get(&cell.address);
                turned.and_then(|turned| cells::waited(turned, now))
            };
            Some((cell.address.clone(), said?))
        })
        .collect()
}
