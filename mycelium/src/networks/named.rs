//! What a name asked finds: the network or the cell of a name, the one
//! a word a person types goes by, and what is said where none or
//! several do. Beside them, each network and cell as a line of JSON.

use super::{Cell, Mycelium, Network, Value, json, placed, swarm};

impl Mycelium {
    /// Each network, then each cell, a JSON value each, as `-o json`
    /// prints them a line each.
    #[must_use]
    pub fn lines(&self) -> Vec<Value> {
        let networks = self.networks.iter().map(|each| json!(each));
        networks
            .chain(self.cells.iter().map(|each| json!(each)))
            .chain(self.events.iter().map(|each| json!(each)))
            .collect()
    }

    /// The network of this name.
    #[must_use]
    pub fn network(&self, name: &str) -> Option<&Network> {
        placed(&self.networks, &self.places.networks, name, |each| {
            &each.name
        })
    }

    /// The cell of this name.
    #[must_use]
    pub fn cell(&self, name: &str) -> Option<&Cell> {
        placed(&self.cells, &self.places.cells, name, |each| &each.name)
    }

    /// The network `asked` names, by its name, its short name or a part of
    /// its title, as the swarm finds a team; or why none or several are,
    /// naming each of several by its name, so one can be picked.
    ///
    /// # Errors
    ///
    /// When no network, or more than one, goes by what was asked.
    pub fn named_network(&self, asked: &str) -> Result<&Network, String> {
        match self.networks_going_by(asked).as_slice() {
            [] => Err(self.no_network_named(asked)),
            [one] => Ok(one),
            many => Err(self.several_networks(asked, many)),
        }
    }

    /// Each network `asked` goes by, as [`Mycelium::named_network`]
    /// judges it: by how the mesh spells a group where that names any,
    /// else as it was typed.
    pub(super) fn networks_going_by(&self, asked: &str) -> Vec<&Network> {
        let picked =
            |asked: &str| match swarm::picked(&self.networks, asked, false, Network::naming) {
                swarm::Picked::One(one) => vec![one],
                swarm::Picked::None => Vec::new(),
                swarm::Picked::Several(many) => many,
            };
        let mesh_spelt = asked.trim_start_matches('#').replace('/', ".");
        let by_mesh = if mesh_spelt == asked {
            Vec::new()
        } else {
            picked(&mesh_spelt)
        };
        if by_mesh.is_empty() {
            picked(asked)
        } else {
            by_mesh
        }
    }

    /// The cell `asked` names; or why none or several are. Each cell
    /// that goes by it is counted: by its name in either case; where
    /// that is no cell's name, by another address its session says or
    /// by a part of its title; and, whatever else is named so, by the
    /// last eight letters of its session's id. One so is picked, and
    /// of two or more none is.
    ///
    /// A session says its own addresses and its own title, and what
    /// starts it says its id, so no one of them takes a word another
    /// cell goes by. Only a name is found before a cell that says it
    /// as another address: each session of a quest may say its
    /// quest's address, which is the name of one cell.
    ///
    /// # Errors
    ///
    /// When no cell, or more than one, goes by what was asked.
    pub fn named_cell(&self, asked: &str) -> Result<&Cell, String> {
        match self.cells_going_by(asked).as_slice() {
            [] => Err(self.no_cell_named(asked)),
            [one] => Ok(one),
            many => Err(self.several_cells(asked, many)),
        }
    }

    /// Each cell `asked` goes by, once, as [`Mycelium::named_cell`]
    /// judges it.
    pub(super) fn cells_going_by(&self, asked: &str) -> Vec<&Cell> {
        let named = (self.cells.iter()).any(|cell| cell.name.eq_ignore_ascii_case(asked));
        let mut found = match swarm::picked(&self.cells, asked, false, Cell::naming) {
            swarm::Picked::One(one) => vec![one],
            swarm::Picked::None => Vec::new(),
            swarm::Picked::Several(many) => many,
        };
        for cell in &self.cells {
            let goes_by = cell.ends_in(asked) || (!named && cell.says(asked));
            if goes_by && !found.iter().any(|one| std::ptr::eq(*one, cell)) {
                found.push(cell);
            }
        }
        found
    }
}
