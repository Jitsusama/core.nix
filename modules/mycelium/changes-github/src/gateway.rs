//! GitHub read through a tool gateway, for a machine whose address
//! GitHub's owner lets in by no sign-in and that is lent only a token
//! for a gateway that speaks MCP, as a cloud machine is. A change is
//! read by a few `tools/call`s the gateway answers with GitHub's own
//! answer as its text (reading.rs), put into the shape GitHub's GraphQL
//! answers a change in (node.rs), so what is said of a change is said
//! by the one reading of it there is (change.rs).
//!
//! Only the four reads a change's fields are made of are asked this
//! way, each a value of [`Read`] and so one of three of the gateway's
//! tools with the arguments written here and no others: a gateway's
//! tools may write where these only read, and nothing a unit names
//! chooses the tool or adds an argument.
//!
//! The token is read from its file at each ask, never kept, so a token
//! lent anew is taken at the next ask and one taken back is asked with
//! no more. No word of what the gateway or GitHub says is said on: a
//! failed read is said by its kind, in this program's words, and at
//! most the three digits GitHub answered with.

use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

pub mod node;
pub mod reading;

/// The id each call is asked with, and its answer is read by: one call
/// a connection, so one id is enough.
const CALL: u64 = 1;

/// How many reviews, and how many checks of each kind, one read asks
/// for: the most the gateway's tools give.
pub const PAGE: u64 = 100;

/// How many review threads one read asks for: the most the gateway's
/// tool gives.
pub const THREADS: u64 = 20;

/// The most of an answer that is read, far past what a page of any of
/// the four holds.
const MOST_ANSWER: u64 = 8 * 1024 * 1024;

/// One change, as the gateway's tools name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pull {
    pub owner: String,
    pub name: String,
    pub number: u64,
}

/// One read of a change: all that is ever asked of a gateway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// The change itself: where it stands, its head, and who is asked
    /// to review it.
    Change,
    /// A page of its reviews, the first being 1.
    Reviews(u64),
    /// The checks of its head, the first hundred of each kind.
    Checks,
    /// A page of its review threads: the first, or the one after a
    /// mark an earlier page gave.
    Threads(Option<String>),
}

/// The `tools/call` params that ask the gateway for `read` of `pull`.
#[must_use]
pub fn call(pull: &Pull, read: &Read) -> Value {
    let Pull {
        owner,
        name,
        number,
    } = pull;
    let (tool, more) = match read {
        Read::Change => ("github_pull_request_read", json!({"method": "get"})),
        Read::Reviews(page) => (
            "github_pull_request_read",
            json!({"method": "get_reviews", "page": page, "perPage": PAGE}),
        ),
        Read::Checks => ("github_checks_read", json!({"perPage": PAGE})),
        Read::Threads(after) => {
            let mut more = json!({"method": "list", "perPage": THREADS});
            if let Some(after) = after {
                more["after"] = json!(after);
            }
            ("github_review_threads_read", more)
        }
    };
    let mut arguments = json!({"owner": owner, "repo": name, "pullNumber": number});
    if let (Some(arguments), Value::Object(more)) = (arguments.as_object_mut(), more) {
        arguments.extend(more);
    }
    json!({"name": tool, "arguments": arguments})
}

/// Why a read has no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// GitHub says nothing is there, or nothing the token's person may
    /// read.
    Gone,
    /// This read failed, and why, though another may be answered.
    Unread(String),
    /// The gateway can't be asked at all, and why: nothing more is
    /// asked of it in the reading.
    Unasked(String),
}

/// GitHub's answer as the gateway's `body` carries it, a JSON-RPC answer
/// to [`CALL`] sent whole or as server-sent events: the text of its
/// result, which is GitHub's own JSON.
///
/// # Errors
///
/// [`Refused::Unasked`] where the body is no answer to the call or the
/// gateway answered with an error of its own; [`Refused::Gone`] where
/// the tool says GitHub answered 404; and [`Refused::Unread`] where the
/// tool says GitHub refused otherwise, or its text is no JSON.
pub fn said(body: &str) -> Result<Value, Refused> {
    let answers = std::iter::once(body.trim()).chain(
        body.lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(str::trim),
    );
    let answer = answers
        .filter_map(|answer| serde_json::from_str::<Value>(answer).ok())
        .find(|answer| answer.get("id").and_then(Value::as_u64) == Some(CALL))
        .ok_or_else(|| {
            Refused::Unasked("the tool gateway's answer is no answer to the call".to_owned())
        })?;
    if answer.get("error").is_some() {
        return Err(Refused::Unasked(
            "the tool gateway answered an error of its own".to_owned(),
        ));
    }
    let text: String = answer
        .pointer("/result/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect();
    if answer.pointer("/result/isError") == Some(&Value::Bool(true)) {
        return Err(match status(&text) {
            Some(404) => Refused::Gone,
            Some(status) => Refused::Unread(format!("GitHub answered {status}")),
            None => Refused::Unread("the tool gateway's tool failed".to_owned()),
        });
    }
    serde_json::from_str::<Value>(&text)
        .ok()
        .filter(|github| github.is_object() || github.is_array())
        .ok_or_else(|| {
            Refused::Unread("the tool gateway's answer holds none of GitHub's".to_owned())
        })
}

/// The status GitHub answered with, where a failed tool's `text` says
/// one as the gateway's tools do, `GitHub API error: GitHub API 404:`:
/// the first three digits so marked, and no other word of the text,
/// which is GitHub's.
fn status(text: &str) -> Option<u16> {
    text.split("GitHub API ").skip(1).find_map(|after| {
        let digits = after.get(..3)?;
        let ends = after
            .get(3..)?
            .chars()
            .next()
            .is_none_or(|next| !next.is_ascii_digit());
        digits
            .parse()
            .ok()
            .filter(|status| ends && (400..600).contains(status))
    })
}

/// A gateway to ask, and the file holding the token it is asked with.
pub struct Gateway {
    agent: ureq::Agent,
    origin: String,
    token: PathBuf,
}

impl Gateway {
    /// The gateway at `origin`, asked with the token the file `token`
    /// holds.
    pub fn new(origin: impl Into<String>, token: impl Into<PathBuf>) -> Self {
        // A redirect is answered, never followed, so the token goes
        // nowhere but the gateway named.
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .user_agent("changes-github")
            .build()
            .into();
        Self {
            agent,
            origin: origin.into(),
            token: token.into(),
        }
    }

    /// What GitHub answers to `read` of `pull`, asked through the
    /// gateway and waited for no longer than `within`.
    ///
    /// # Errors
    ///
    /// As [`said`], and [`Refused::Unasked`] where no token is lent,
    /// the gateway isn't reached, refuses the token, asks to be left
    /// alone or answers anything but 200.
    pub fn ask(&self, pull: &Pull, read: &Read, within: Duration) -> Result<Value, Refused> {
        let unasked = |why: String| Refused::Unasked(why);
        // A token not lent, or not one token, is a sign-in there is
        // none of: nothing is asked until its lender writes one.
        let lent = std::fs::read_to_string(&self.token).unwrap_or_default();
        let lent = lent.trim();
        if lent.is_empty() || lent.contains(char::is_whitespace) {
            return Err(unasked(format!(
                "no token for the tool gateway is lent in {}",
                self.token.display()
            )));
        }
        let asked = json!({
            "jsonrpc": "2.0",
            "id": CALL,
            "method": "tools/call",
            "params": call(pull, read),
        });
        let mut answer = self
            .agent
            .post(&self.origin)
            .config()
            .timeout_global(Some(within))
            .build()
            .header("Authorization", &format!("Bearer {lent}"))
            .header("Accept", "application/json, text/event-stream")
            .content_type("application/json")
            .send(asked.to_string())
            // ureq's error names the address and never a header.
            .map_err(|error| unasked(format!("the tool gateway wasn't reached: {error}")))?;
        match answer.status().as_u16() {
            200 => {}
            401 | 403 => return Err(unasked("the tool gateway refused the token".to_owned())),
            429 => {
                return Err(unasked(
                    "the tool gateway asked to be left alone".to_owned(),
                ));
            }
            status => return Err(unasked(format!("the tool gateway answered {status}"))),
        }
        let body = answer
            .body_mut()
            .with_config()
            .limit(MOST_ANSWER)
            .read_to_string()
            .map_err(|error| {
                unasked(format!("the tool gateway's answer didn't arrive: {error}"))
            })?;
        said(&body)
    }
}

#[cfg(test)]
mod tests;
