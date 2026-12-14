//! The realm as the mycelium's places read it in one making: what every
//! source last said, what the rows are made knowing, and each cell
//! judged once by the one rule of standing (standing.rs). Every place
//! made in a making reads the same judgement, so a count on one row can
//! never disagree with the rows it steps in to.

use crate::inputs::Inputs;
use crate::row::Known;
use crate::session::Session;
use crate::standing::{Standing, stood};

/// A cell: a session as the node tells of it, and how it stands.
#[derive(Clone, Copy)]
pub struct Cell<'a> {
    pub session: Session<'a>,
    pub stands: Standing,
}

/// What a place is made from.
pub struct Realm<'a> {
    /// What every source last said.
    pub inputs: &'a Inputs,
    /// What the rows are made knowing beyond a session's own record.
    pub known: &'a Known<'a>,
    /// The moment it's judged at, in milliseconds.
    pub now_ms: i64,
    cells: Vec<Cell<'a>>,
}

impl<'a> Realm<'a> {
    /// The realm as `inputs` holds it, judged knowing `known` at `now_ms`
    /// (`Inputs::knowing` hands both).
    pub fn of(inputs: &'a Inputs, known: &'a Known<'a>, now_ms: i64) -> Self {
        let mut cells: Vec<Cell<'a>> = inputs
            .sessions
            .records()
            .map(|(_, record)| Session(record))
            .map(|session| Cell {
                session,
                stands: stood(
                    session,
                    known.joel_can,
                    known.jobs,
                    (known.put_off)(session),
                ),
            })
            .collect();
        // Stable, so cells standing alike keep the node's order until a
        // list orders them further by what it shows.
        cells.sort_by_key(|cell| cell.stands);
        Self {
            inputs,
            known,
            now_ms,
            cells,
        }
    }

    /// Every cell the node holds, ended ones too, in the order of the
    /// standings.
    pub fn cells(&self) -> &[Cell<'a>] {
        &self.cells
    }

    /// The cells standing as `stands`.
    pub fn standing(&self, stands: Standing) -> impl Iterator<Item = &Cell<'a>> {
        self.cells.iter().filter(move |cell| cell.stands == stands)
    }

    /// The cells that haven't ended, which every count of the live is of.
    pub fn live(&self) -> impl Iterator<Item = &Cell<'a>> {
        self.cells.iter().filter(|cell| cell.stands.lives())
    }

    /// The cell that goes by `address`, a live one before an ended one.
    pub fn cell(&self, address: &str) -> Option<&Cell<'a>> {
        self.cells.iter().find(|cell| cell.session.goes_by(address))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;

    /// Inputs holding these session records, each `(id, record)`.
    pub fn holding(sessions: &[(&str, serde_json::Value)]) -> Inputs {
        let mut inputs = Inputs::default();
        let records: Vec<_> = sessions
            .iter()
            .map(|(id, record)| {
                let mut record = record.clone();
                record["key"] = json!(format!("session:{id}"));
                record
            })
            .collect();
        inputs.sessions.took(&json!({ "records": records }));
        inputs
    }

    #[test]
    fn every_cell_is_judged_once_and_kept_in_the_order_of_the_standings() {
        let live = |presence: serde_json::Value| {
            let mut record = json!({"standing": "running", "state": "idle", "here": true});
            record["presence"] = presence;
            record
        };
        let inputs = holding(&[
            ("s-a", json!({"standing": "closed"})),
            ("s-b", live(json!({"addresses": ["QUIET1"], "busy": false}))),
            ("s-c", live(json!({"addresses": ["MOVES1"], "busy": true}))),
            (
                "s-d",
                live(json!({"addresses": ["NEEDS1"], "wants": {"kind": "approval"}})),
            ),
        ]);
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, 0);
            let said: Vec<&str> = realm.cells().iter().map(|cell| cell.stands.id()).collect();
            assert_eq!(
                said,
                ["needs", "moving", "quiet", "ended"],
                "the cells, ended ones too, in the order of the standings"
            );
            assert_eq!(realm.live().count(), 3, "an ended cell isn't live");
            assert_eq!(
                realm.cell("MOVES1").map(|cell| cell.stands),
                Some(Standing::Moving),
                "a cell is found by its address"
            );
            assert_eq!(realm.standing(Standing::Quiet).count(), 1);
        });
    }
}
