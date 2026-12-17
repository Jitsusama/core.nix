//! The starts a carry would ask, as a node is asked whether it
//! would take them.

use serde::{Deserialize, Serialize};

use crate::wire::Start;

/// The starts a carry would ask, for [`crate::wire::Request::Takes`]: each session's
/// arrival and its quest's own, as it would ask them were nobody to
/// order it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taking {
    /// Each arrival, in the order the carry would start them.
    pub starts: Vec<Start>,
    /// Whether an orchestrator orders the carry, so an agent's arrival is
    /// weighed as starting uncounted, as the carry line its order keeps
    /// would free it. Only words: the start itself is held to that line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
    /// Whether the end of a link asks it for the person, of a carry
    /// that end runs, as [`crate::wire::Request::Steer`]'s `proven` says of its
    /// tell. Left out when not, as there. A node where no person
    /// works takes the arrival of a carry home as the person's on
    /// it, by the clauses that tell is held to, and never of a
    /// carry said `ordered`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether the carry that asks already told each session it
    /// names to carry, and each of those tells was asked the count
    /// of failed carries where the count holds it. Said by a
    /// carry's look again of the sessions it told, whoever runs the
    /// carry, and by nothing else. Where it is said the node asks
    /// the look no count, and every other judgement of a look
    /// stands. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub told: bool,
}

impl Taking {
    /// A look at `starts` that says no more of them: nobody orders
    /// their carry, and no link's end asks for the person.
    #[must_use]
    pub fn of(starts: Vec<Start>) -> Self {
        Self {
            starts,
            ordered: false,
            proven: false,
            told: false,
        }
    }

    /// The look again of `starts`, each the arrival of a session
    /// its carry already told, of a carry `ordered` or not.
    #[must_use]
    pub fn of_those_told(starts: Vec<Start>, ordered: bool) -> Self {
        Self {
            ordered,
            told: true,
            ..Self::of(starts)
        }
    }
}
