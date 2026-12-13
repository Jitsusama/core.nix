//! What the command that lists, names and takes out the machines made
//! for agents to share is asked to do, and the act it asks of a node.

use mycelium::wire::AgentMachinesAct;

/// What `mycelium rooms` is asked to do.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(super) enum AgentMachinesAsked {
    /// Name a machine a room.
    Add,
    /// Take a machine out of the rooms.
    Remove,
    /// Only say which machines are rooms.
    List,
}

impl From<AgentMachinesAsked> for AgentMachinesAct {
    fn from(asked: AgentMachinesAsked) -> Self {
        match asked {
            AgentMachinesAsked::Add => Self::Add,
            AgentMachinesAsked::Remove => Self::Remove,
            AgentMachinesAsked::List => Self::List,
        }
    }
}
