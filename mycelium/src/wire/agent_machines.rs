//! The machines made for agents to share, as a socket is asked of them
//! and answers: what may be asked, and the request and its answer by
//! the word they are to have.
//!
//! The request and its answer each say an earlier word
//! ([`super::Request::Rooms`]) and are to say `AgentMachines`. What
//! asks a node may be a build older or newer than the node, so the
//! word moves in steps, readers first: a node takes the request by
//! either word and answers in the word it was asked in, and a command
//! says the later only once no node runs that knows the earlier
//! alone. The fields of the two are the same but for the answer's
//! key, which says what it lists.

use serde::{Deserialize, Serialize};

/// What is asked of the machines made for agents to share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMachinesAct {
    /// Name a machine one of them.
    Add,
    /// Take a machine out of them.
    Remove,
    /// Only say which machines they are.
    List,
}

/// What [`super::Request::AgentMachines`] asks: the act, and the
/// machine it is asked of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentMachines {
    /// What to do.
    pub act: AgentMachinesAct,
    /// The machine named or taken out, which a list needs none of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
}

/// What [`super::Response::AgentMachines`] answers: the machines made
/// for agents to share, after the act asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentMachinesNamed {
    /// Each, by name, in order.
    pub machines: Vec<String>,
}
