//! The node's answer to one request, and to a request a flow may
//! refuse, which `../wire.rs` keeps apart from itself for its length.

use serde::{Deserialize, Serialize};

use super::Response;
use crate::flow::Refusal;

/// The node's answer to one request.
pub type Reply = Result<Response, String>;

/// The node's answer to a request that may be refused by a flow: a
/// [`Reply`]'s `Ok` or `Err`, or `Refused`, with a code a sender tells
/// apart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    /// Done, as a reply's `Ok` says it.
    Ok(Response),
    /// Failed, as a reply's `Err` says it.
    Err(String),
    /// Refused by a flow, and why.
    Refused(Refusal),
}

impl From<Reply> for Answer {
    fn from(reply: Reply) -> Self {
        match reply {
            Ok(response) => Self::Ok(response),
            Err(why) => Self::Err(why),
        }
    }
}

impl From<Refusal> for Answer {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}
