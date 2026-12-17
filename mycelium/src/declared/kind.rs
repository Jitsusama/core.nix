//! The fence an agent session runs in, by the name the harness gives
//! it and the words a person reads it in.

use serde::{Deserialize, Serialize};

/// The fence an agent session runs in, as the harness names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// None: the session runs as its account does.
    None,
    /// The agent fence, open through the doors it names.
    Fence,
    /// The strict fence, shut but for the doors it names.
    Strict,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Kind::None => "unfenced",
            Kind::Fence => "fenced",
            Kind::Strict => "strictly fenced",
        })
    }
}
