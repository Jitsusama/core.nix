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
/// once it's read. One whose machine the node can't reach says that,
/// turn or none: how long ago it took one is not what he needs of a
/// cell nothing reaches. Every other cell says how long ago it last
/// took a turn, which is what places it, and nothing where it has
/// said none.
pub fn waited<'a>(
    found: impl IntoIterator<Item = &'a Cell>,
    order: &Order,
    unread: bool,
    now: i64,
) -> Vec<(String, String)> {
    found
        .into_iter()
        .filter_map(|cell| {
            let said = match cell.standing {
                Standing::NeedsYou => {
                    let since = order.waits.get(&cell.address);
                    since
                        .and_then(|since| cells::waited(since, now))
                        .or_else(|| unread.then(|| UNREAD.to_owned()))
                }
                Standing::Unreachable => Some(cell.standing.word().to_owned()),
                _ => {
                    let turned = order.turns.get(&cell.address);
                    turned.and_then(|turned| cells::waited(turned, now))
                }
            };
            Some((cell.address.clone(), said?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::{Turns, Waits};

    /// Noon on 8 December 2026, in seconds since 1970.
    const NOON: i64 = 20_795 * 86_400 + 12 * 3600;

    fn cell(address: &str, standing: Standing) -> Cell {
        Cell {
            address: address.to_owned(),
            name: format!("The {address}"),
            session: format!("id-{address}"),
            standing,
            quest: String::new(),
        }
    }

    #[test]
    fn a_cell_out_of_reach_says_so_where_the_age_of_its_turn_would_stand() {
        let unreachable = Standing::of(Some("unreachable"));
        let found = [
            cell("KELP01", unreachable),
            cell("REEF02", unreachable),
            cell("GATE01", Standing::Quiet),
        ];
        let turned = |address: &str| {
            let at = "2026-12-08T11:45:00.000000000".to_owned();
            (address.to_owned(), at)
        };
        let order = Order {
            turns: Turns::from([turned("KELP01"), turned("GATE01")]),
            waits: Waits::new(),
        };
        let pair = |address: &str, said: &str| (address.to_owned(), said.to_owned());
        // Whether or not it has said a turn, and whether or not the
        // waits are read: how long ago it took one is not what he
        // needs of a cell nothing reaches.
        for unread in [false, true] {
            assert_eq!(
                waited(&found, &order, unread, NOON),
                [
                    pair("KELP01", "out of reach"),
                    pair("REEF02", "out of reach"),
                    pair("GATE01", "15 min"),
                ],
                "with the waits unread: {unread}"
            );
        }
    }
}
