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

use std::path::Path;
use std::time::Instant;

use serde_json::{Map, Value, json};

use crate::{Refused, Slack, retry_after, search};

/// The id each call is asked with, and its answer is read by: one call
/// a connection, so one id is enough.
const CALL: u64 = 1;

/// A field of one of Slack's methods, the tool's field it goes as, and
/// whether it goes as a number.
type Field = (&'static str, &'static str, bool);

/// The gateway's tool for each of Slack's methods read this way, and
/// which field of the method's goes as which of the tool's.
const TOOLS: [(&str, &str, &[Field]); 3] = [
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
    let (_, tool, fields) = TOOLS.iter().find(|(named, _, _)| *named == method)?;
    let mut arguments = Map::new();
    for (name, value) in query {
        let (_, theirs, number) = fields.iter().find(|(field, _, _)| field == name)?;
        let value = if *number {
            Value::from(value.parse::<u64>().ok()?)
        } else {
            Value::from(*value)
        };
        arguments.insert((*theirs).to_owned(), value);
    }
    // The two that read messages answer with Slack's own JSON only when
    // asked to; what sort a conversation is always comes so.
    if *tool != "slack_read_conversation_info" {
        arguments.insert("format".to_owned(), "json".into());
    }
    Some(json!({"name": tool, "arguments": arguments}))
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
    let unreachable = |why: &str| Refused::Unreachable(format!("the tool gateway's answer {why}"));
    let answers = std::iter::once(body.trim()).chain(
        body.lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(str::trim),
    );
    let answer = answers
        .filter_map(|answer| serde_json::from_str::<Value>(answer).ok())
        .find(|answer| answer.get("id").and_then(Value::as_u64) == Some(CALL))
        .ok_or_else(|| unreachable("is no answer to the call"))?;
    if answer.get("error").is_some() {
        return Err(unreachable("is an error of the gateway's own"));
    }
    let text: String = answer
        .pointer("/result/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect();
    serde_json::from_str::<Value>(&text)
        .ok()
        .filter(|slack| slack.get("ok").is_some_and(Value::is_boolean))
        .ok_or_else(|| unreachable("holds no answer of Slack's"))
}

impl Slack {
    /// What Slack answers to `method` with `query`, asked through the
    /// gateway at this `Slack`'s origin with the token `token` holds.
    pub(crate) fn ask_gateway(
        &self,
        token: &Path,
        method: &str,
        query: &[(&str, &str)],
    ) -> Result<Value, Refused> {
        let Some(params) = call(method, query) else {
            return Err(Refused::Unreachable(format!(
                "{method}, so asked, isn't one of the reads made through the tool gateway"
            )));
        };
        // A token not lent, or not one token, is a sign-in there is
        // none of: nothing is asked until its lender writes one.
        let lent = std::fs::read_to_string(token).unwrap_or_default();
        let lent = lent.trim();
        if lent.is_empty() || lent.contains(char::is_whitespace) {
            return Err(Refused::SignedOut);
        }
        let asked = json!({
            "jsonrpc": "2.0",
            "id": CALL,
            "method": "tools/call",
            "params": params,
        });
        let mut answer = self
            .agent
            .post(&self.origin)
            .header("Authorization", &format!("Bearer {lent}"))
            .header("Accept", "application/json, text/event-stream")
            .send_json(&asked)
            .map_err(|error| {
                Refused::Unreachable(format!("couldn't reach the tool gateway: {error}"))
            })?;
        let status = answer.status().as_u16();
        if status == 429 {
            let asked = answer
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok());
            self.quiet_until
                .set(Some(Instant::now() + retry_after(asked)));
            return Err(Refused::Unreachable(search::BUSY.to_owned()));
        }
        if status == 401 || status == 403 {
            return Err(Refused::SignedOut);
        }
        if status != 200 {
            return Err(Refused::Unreachable(format!(
                "the tool gateway answered {status}"
            )));
        }
        let body = answer
            .body_mut()
            .read_to_string()
            .map_err(|error| Refused::Unreachable(format!("the tool gateway's answer: {error}")))?;
        said(&body)
    }
}

#[cfg(test)]
mod tests;
