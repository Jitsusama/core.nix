//! What a run says as it goes, as it crosses the wire.

use serde::{Deserialize, Serialize};

/// What a run says as it goes: its output as it comes, then how it ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ran {
    /// Bytes it wrote to its standard output, in base64.
    Out(String),
    /// Bytes it wrote to its standard error, in base64.
    Err(String),
    /// It ended with this exit code, or 128 and the signal that ended it.
    Exited(i32),
    /// It couldn't run, or its machine stopped answering, and why.
    Failed(String),
}

impl Ran {
    /// Whether nothing follows it.
    #[must_use]
    pub fn ends(&self) -> bool {
        matches!(self, Self::Exited(_) | Self::Failed(_))
    }
}
