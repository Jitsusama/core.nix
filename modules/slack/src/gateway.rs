//! Slack read through a tool gateway, for a machine that holds no Slack
//! sign-in of its own and is lent only a token for a gateway that
//! speaks MCP, as a cloud machine is. Each ask is one `tools/call` the
//! gateway answers with Slack's own answer as its text, so everything
//! that reads an answer of Slack's reads one from here unchanged, and
//! what cells sense keeps every rule it has on the person's own machine
//! ([`crate::sense`]).
//!
//! Only the three reads cells' senses make are asked this way, each
//! mapped to the gateway's tool for it and nothing more: a channel's
//! newest message (`conversations.history`), a thread's (`replies`) and
//! what sort a conversation is (`info`). Any other method, or any field
//! of those three the mapping doesn't name, is never sent, since a
//! gateway's tools may write where Slack's methods only read.
//!
//! The token is read from its file at each ask, never kept, so a token
//! lent anew is taken at the next ask and one taken back is asked with
//! no more. A gateway refusing the token is Slack refusing the sign-in;
//! one asking to be left alone is Slack asking it, for as long as its
//! `Retry-After` says; and an answer holding no answer of Slack's is
//! Slack out of reach. No word of what the gateway says is kept in
//! those: what it carries back may be a message's.

use serde_json::{Map, Value, json};

use crate::{Refused, Slack};

/// The id each call is asked with, and its answer is read by: one call
/// a connection, so one id is enough.
const CALL: u64 = 1;

/// The gateway's tool for each of Slack's methods read this way, and
/// which field of the method's goes as which of the tool's, with
/// whether it is a number.
const TOOLS: [(&str, &str, &[(&str, &str, bool)]); 3] = [
    (
        "conversations.history",
        "slack_read_channel",
        &[("channel", "channel_id", false), ("limit", "limit", true)],
    ),
    (
        "conversations.replies",
        "slack_read_thread",
        &[
            ("channel", "channel_id", false),
            ("ts", "message_ts", false),
            ("limit", "limit", true),
        ],
    ),
    (
        "conversations.info",
        "slack_read_conversation_info",
        &[("channel", "channel_id", false)],
    ),
];

/// The `tools/call` params that ask the gateway what `method` with
/// `query` asks of Slack, or none where it isn't one of the methods
/// read this way or names a field the mapping doesn't.
#[must_use]
pub fn call(method: &str, query: &[(&str, &str)]) -> Option<Value> {
    let _ = (method, query, TOOLS);
    None
}

/// Slack's answer as the gateway's `body` carries it, a JSON-RPC answer
/// to [`CALL`] sent whole or as server-sent events: the text of its
/// result, which is Slack's own JSON, whether or not the gateway marks
/// it an error, since Slack's refusals are answers too.
///
/// # Errors
///
/// [`Refused::Unreachable`] where the body is no answer to the call, the
/// gateway answered with an error of its own, or its text isn't an
/// answer of Slack's.
pub fn said(body: &str) -> Result<Value, Refused> {
    let _ = (body, CALL);
    Err(Refused::Unreachable("not read yet".to_owned()))
}

impl Slack {
    /// What Slack answers to `method` with `query`, asked through the
    /// gateway at this `Slack`'s origin with the token `token` holds.
    pub(crate) fn ask_gateway(
        &self,
        token: &std::path::Path,
        method: &str,
        query: &[(&str, &str)],
    ) -> Result<Value, Refused> {
        let _ = (token, method, query, json!({}), Map::new());
        Err(Refused::Unreachable("not asked yet".to_owned()))
    }
}

#[cfg(test)]
mod tests;
