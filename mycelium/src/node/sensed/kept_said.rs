//! What the node reads of itself said to its tray
//! ([`crate::sense::kept`]): a line for each cell and each machine it
//! lists, as the sessions or the machines move and each minute
//! besides. A cell that senses one is told as its record moves, from
//! the node's own lists, so no place asks the node again and again to
//! learn a cell went idle; and the minute's saying keeps each unit the
//! tray holds, which it lets go of once nothing said it for a day.

use serde_json::{Value, json};

use crate::facts::{self, Readiness};
use crate::record::{Session, State};
use crate::sense::kept::{CELLS, MACHINES};

/// Each line of `sessions` and of `machines` the node `here` lists,
/// by source: this machine is ready, being the one that says so, and
/// each counts the sessions on it that run.
fn lines(
    here: &str,
    sessions: &[Session],
    machines: &[facts::Machine],
) -> [(&'static str, Vec<Value>); 2] {
    todo!("{here} {sessions:?} {machines:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session of `machine` at `address` that stands as `state`.
    fn session(machine: &str, address: &str, state: State) -> Session {
        let mut session: Session = serde_json::from_value(json!({
            "id": address.to_lowercase(), "address": address, "machine": machine,
            "groups": [], "state": "busy", "at": "2026-12-04T19:00:00Z",
        }))
        .expect("a session");
        session.state = state;
        session
    }

    /// A machine named `name` that stands as `reach`.
    fn machine_of(name: &str, reach: Readiness) -> facts::Machine {
        let mut machine = facts::measure(name, &facts::Sources::nowhere());
        machine.state = reach;
        machine
    }

    // A place told of the network reads each cell and machine from the
    // node that lists it: this machine always ready, each counting the
    // sessions on it that run, and a name no unit holds left unsaid.
    #[test]
    fn each_cell_and_machine_the_node_lists_is_a_line_of_its_own() {
        let sessions = [
            session("tern", "AAAAAA", State::Busy),
            session("skiff", "BBBBBB", State::Idle),
            session("skiff", "CCCCCC", State::Ended),
            session("a skiff", "DDDDDD", State::Idle),
        ];
        let machines = [
            machine_of("tern", Readiness::Unreachable),
            machine_of("skiff", Readiness::Stopped),
        ];
        let [(cells, cells_said), (machines, machines_said)] = lines("tern", &sessions, &machines);
        assert_eq!((cells, machines), (CELLS, MACHINES));
        assert_eq!(
            cells_said[1],
            json!({"unit": "cells/tern/skiff/BBBBBB", "fields": {
                "state": "idle", "machine": "skiff",
            }})
        );
        assert_eq!(
            cells_said.len(),
            3,
            "a machine named as no unit is says no cell"
        );
        assert_eq!(
            machines_said,
            [
                json!({"unit": "machines/tern/tern", "fields": {"reach": "ready", "sessions": 1}}),
                json!({"unit": "machines/tern/skiff", "fields": {
                    "reach": "stopped", "sessions": 1,
                }}),
            ],
            "this machine is ready, as the one saying so, and an ended session runs nowhere"
        );
        for (source, said) in [(CELLS, &cells_said), (MACHINES, &machines_said)] {
            for line in said {
                assert!(crate::sense::kept::said(line).is_ok(), "{source}: {line}");
            }
        }
    }
}
