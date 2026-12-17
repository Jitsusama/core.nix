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
//! no more. It is sent only to a gateway named by https, or one on
//! this machine, so it never crosses a network in the clear: one on
//! this machine is asked through no proxy the environment names, and
//! one named by https only through a tunnel a proxy can't read. The
//! address is said in this program's errors, so it holds no secret.
//! No word of what the gateway or GitHub says is said on: a failed
//! read is said by its kind, in this program's words, and at most the
//! three digits GitHub answered with.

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
    /// A page of the checks of its head, a hundred of each kind, the
    /// first being 1.
    Checks(u64),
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
        Read::Checks(page) => ("github_checks_read", json!({"page": page, "perPage": PAGE})),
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
    /// This read wasn't answered within the time it was given.
    Slow,
    /// The gateway can't be asked at all, and why: nothing more is
    /// asked of it in the reading.
    Unasked(String),
}

/// Whether `origin` is an address a token may be sent to: one asked by
/// https, or one on this machine, which no network carries. One on
/// this machine is its name, then a port of digits or none, then a
/// path or nothing, so a name that only opens an address whose host
/// follows an `@` is none.
#[must_use]
pub fn sealed(origin: &str) -> bool {
    let here = ["http://127.0.0.1", "http://localhost", "http://[::1]"];
    origin.starts_with("https://")
        || here.iter().any(|here| {
            origin.strip_prefix(here).is_some_and(|rest| {
                let path = rest.strip_prefix(':').map_or(rest, |port| {
                    port.trim_start_matches(|digit: char| digit.is_ascii_digit())
                });
                let port = rest.len() - path.len();
                port != 1 && (path.is_empty() || path.starts_with('/'))
            })
        })
}

/// GitHub's answer as the gateway's `body` carries it, a JSON-RPC answer
/// to [`CALL`] sent whole or as server-sent events: the text of its
/// result, which is GitHub's own JSON.
///
/// # Errors
///
/// [`Refused::Gone`] where the tool says GitHub answered 404;
/// [`Refused::Unasked`] where it says GitHub refuses for how much it
/// is asked, which every other read would be refused for too; and
/// [`Refused::Unread`] where the body is no answer to the call, the
/// gateway answered this call with an error of its own, the tool says
/// GitHub refused otherwise, or its text is no JSON. An error to one
/// call is that call's alone: a gateway may refuse one repository and
/// answer the next.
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
            Refused::Unread("the tool gateway's answer is no answer to the call".to_owned())
        })?;
    if answer.get("error").is_some() {
        return Err(Refused::Unread(
            "the tool gateway answered an error of its own".to_owned(),
        ));
    }
    let parts = answer.pointer("/result/content").and_then(Value::as_array);
    let text: String = parts
        .into_iter()
        .flatten()
        .filter(|part| part["type"] == "text")
        .filter_map(|part| part["text"].as_str())
        .collect();
    if answer.pointer("/result/isError") == Some(&Value::Bool(true)) {
        // GitHub refuses for rate with 429, or with 403 and words that
        // say so, and goes on refusing every read until it rests. The
        // words of a tool that failed were seen of a change that isn't
        // there (`GitHub API error: GitHub API 404: {..}`); those of a
        // refusal for rate are GitHub's documented ones, seen of no
        // gateway yet.
        let rate = text.to_ascii_lowercase().contains("rate limit");
        return Err(match status(&text) {
            Some(404) => Refused::Gone,
            Some(429) => Refused::Unasked(RESTING.to_owned()),
            Some(403) if rate => Refused::Unasked(RESTING.to_owned()),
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

/// Why nothing more is asked once GitHub refuses a read for how much
/// it is asked.
const RESTING: &str = "GitHub is refusing for how much it is asked";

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
    /// holds, or none where `origin` is no address a token may be sent
    /// to ([`sealed`]).
    pub fn new(origin: impl Into<String>, token: impl Into<PathBuf>) -> Option<Self> {
        let origin = origin.into();
        // A redirect is answered, never followed, so the token goes
        // nowhere but the gateway named.
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .user_agent("changes-github");
        // ureq takes a proxy from the environment, and one asked for a
        // plain http address reads all it carries, the token with it:
        // a gateway on this machine is asked through none. An https
        // one is left the proxy a machine may need, which only tunnels.
        let agent = if origin.starts_with("https://") {
            agent
        } else {
            agent.proxy(None)
        };
        let agent = agent.build().into();
        sealed(&origin).then(|| Self {
            agent,
            origin,
            token: token.into(),
        })
    }

    /// What GitHub answers to `read` of `pull`, asked through the
    /// gateway and waited for no longer than `within`.
    ///
    /// # Errors
    ///
    /// As [`said`]; [`Refused::Slow`] where the answer didn't come
    /// within `within`; [`Refused::Unread`] where it didn't arrive
    /// whole; and [`Refused::Unasked`] where no token is lent or its
    /// file can't be read, the gateway isn't reached, refuses the
    /// token, asks to be left alone or answers anything but 200.
    pub fn ask(&self, pull: &Pull, read: &Read, within: Duration) -> Result<Value, Refused> {
        let unasked = |why: String| Refused::Unasked(why);
        let file = self.token.display();
        // A token not lent, or not one token, is a sign-in there is
        // none of: nothing is asked until its lender writes one. A
        // file that is there and can't be read is said apart, by the
        // kind of the failure, since its cure is another's.
        let lent = match std::fs::read_to_string(&self.token) {
            Ok(lent) => lent,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                return Err(unasked(format!(
                    "the token for the tool gateway in {file} couldn't be read: {}",
                    error.kind()
                )));
            }
        };
        let lent = lent.trim();
        if lent.is_empty() || lent.contains(char::is_whitespace) {
            return Err(unasked(format!(
                "no token for the tool gateway is lent in {file}"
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
            .map_err(|error| match error {
                ureq::Error::Timeout(_) => Refused::Slow,
                // ureq's error names the address and never a header.
                error => unasked(format!("the tool gateway wasn't reached: {error}")),
            })?;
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
            .map_err(|error| match error {
                ureq::Error::Timeout(_) => Refused::Slow,
                _ => Refused::Unread("the tool gateway's answer didn't arrive whole".to_owned()),
            })?;
        said(&body)
    }
}

#[cfg(test)]
mod tests;
