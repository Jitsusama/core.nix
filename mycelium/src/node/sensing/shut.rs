//! What each cell of a machine where no unit is open is taken to
//! sense: nothing, each sense refused saying so.

use std::collections::BTreeMap;

use super::{Cell, keyed, opened_by, sensing};
use crate::declared::Kind;
use crate::record::Session;
use crate::sense::{Refused, kept};

/// What each of `sessions` is refused where no unit is open, with no
/// look made: every sense, saying that and nothing of its fence, which
/// was never in question.
pub(super) fn shut(sessions: &[Session], here: &str) -> BTreeMap<String, Cell> {
    let refused = sensing(sessions, here).into_iter().map(|(session, asked)| {
        let mut cell = Cell {
            address: session.address.clone(),
            taken: Vec::new(),
            refused: asked.refused,
            unshown: Vec::new(),
            fence: Kind::Strict,
            untold: None,
            rolled_from: None,
        };
        for wanted in kept::open_where_shut(asked.taken, &mut cell.taken, &mut cell.refused) {
            let unit = wanted.sense.unit();
            let why = format!(
                "{unit} isn't open on this machine, where no unit is open: {}",
                opened_by(unit)
            );
            cell.refused.push(Refused {
                id: wanted.id,
                why,
                named: None,
                shut: true,
            });
        }
        (session.id.clone(), cell)
    });
    keyed(refused)
}
