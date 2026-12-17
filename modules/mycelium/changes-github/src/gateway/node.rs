//! What a gateway's reads say of one change, as GitHub's GraphQL would
//! answer it (query.rs's fragment), so the one reading of a change
//! there is says its fields (change.rs), by the same rules whichever
//! way GitHub was asked.
//!
//! A part is put in only where its read was answered in a shape read
//! here, so what wasn't read is left out of the change and stands as
//! mycelium had it, never said as there being none. Three things the
//! gateway's reads can't say as GraphQL does:
//!
//! - Whether the change is in a merge queue is in none of them, so
//!   nothing is said of its queue.
//! - GitHub's own decision on its review is in none of them, so it is
//!   worked out from the last word of each reviewer GitHub says is of
//!   the repository, its owner, a member or a collaborator, a
//!   dismissed review counting for nothing: changes asked where any
//!   asks them, approved where any approves, and else asked while
//!   anyone's review is. So a passer-by's review decides nothing, as
//!   it decides nothing for GitHub. What the repository requires is
//!   still unread: one that requires a review nobody was asked for
//!   reads as none here, and one approval reads as approved where the
//!   repository requires two, or a code owner's.
//! - The checks are counted only where the pages read hold them all;
//!   past that, they are said failing where a check read failed, and
//!   else as the gateway's tool sums the whole of them, with no
//!   count, since one unread may be failing or running.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::change::fails;

/// The review threads of a change, as its pages were read.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Threads {
    /// How many GitHub says there are.
    pub all: u64,
    /// Whether each one read is resolved.
    pub resolved: Vec<bool>,
}

/// What was read of one change beside the change itself, each where
/// its read was answered.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Beside {
    /// Every review, oldest first.
    pub reviews: Option<Vec<Value>>,
    /// The checks of a head, as the gateway's tool answers them: its
    /// first page, holding the checks of every page read, and the last
    /// page's word of whether there are more.
    pub checks: Option<Value>,
    pub threads: Option<Threads>,
}

/// The change `pull` and `beside` say, as a pull request's node in a
/// GraphQL answer.
#[must_use]
pub fn node(pull: &Value, beside: &Beside) -> Value {
    let mut node = Map::new();
    let mut put = |name: &str, value: Option<Value>| {
        if let Some(value) = value {
            node.insert(name.to_owned(), value);
        }
    };
    put("number", pull["number"].as_u64().map(Value::from));
    put("state", state(pull).map(Value::from));
    put("isDraft", pull["draft"].as_bool().map(Value::from));
    put("headRefOid", pull["head"]["sha"].as_str().map(Value::from));
    put("updatedAt", pull["updated_at"].as_str().map(Value::from));
    put("mergeable", mergeable(pull).map(Value::from));
    put(
        "totalCommentsCount",
        pull["comments"]
            .as_u64()
            .zip(pull["review_comments"].as_u64())
            .map(|(said, in_review)| Value::from(said.saturating_add(in_review))),
    );
    if let Some(reviews) = &beside.reviews {
        put("reviewDecision", Some(decision(reviews)));
        put(
            "reviewRequests",
            asked(pull).map(|asked| json!({"totalCount": asked})),
        );
    }
    put(
        "reviewThreads",
        beside.threads.as_ref().map(|threads| {
            let nodes: Vec<Value> = threads
                .resolved
                .iter()
                .map(|resolved| json!({"isResolved": resolved}))
                .collect();
            json!({"totalCount": threads.all, "nodes": nodes})
        }),
    );
    put(
        "commits",
        beside
            .checks
            .as_ref()
            .and_then(|checks| rollup(checks, pull["head"]["sha"].as_str()?))
            .map(|rollup| json!({"nodes": [{"commit": {"statusCheckRollup": rollup}}]})),
    );
    Value::Object(node)
}

/// Whether `pull` is a change that has ended, so nothing beside it is
/// read: what a cell hears of one is that it merged or closed.
#[must_use]
pub fn ended(pull: &Value) -> bool {
    matches!(state(pull), Some("MERGED" | "CLOSED"))
}

/// Where the change stands, in GraphQL's words.
fn state(pull: &Value) -> Option<&'static str> {
    match (pull["state"].as_str()?, pull["merged"].as_bool()) {
        ("open", _) => Some("OPEN"),
        ("closed", Some(true)) => Some("MERGED"),
        ("closed", Some(false)) => Some("CLOSED"),
        _ => None,
    }
}

/// Whether the change merges cleanly, in GraphQL's words: unknown where
/// GitHub hasn't worked it out, and nothing where it says nothing of it.
fn mergeable(pull: &Value) -> Option<&'static str> {
    match pull.get("mergeable")? {
        Value::Bool(true) => Some("MERGEABLE"),
        Value::Bool(false) => Some("CONFLICTING"),
        Value::Null => Some("UNKNOWN"),
        _ => None,
    }
}

/// How many people and teams are asked to review the change.
fn asked(pull: &Value) -> Option<usize> {
    let people = pull["requested_reviewers"].as_array()?;
    let teams = pull["requested_teams"].as_array()?;
    Some(people.len() + teams.len())
}

/// The decision `reviews`, oldest first, come to, in GraphQL's words,
/// or null where nobody's last word decides anything. Only a reviewer
/// GitHub says is of the repository is heard, since anybody who can
/// see a change can review it. A dismissed review is passed over, as
/// GitHub marks the review dismissed where it stands among the others,
/// so the same reviewer's word before it still stands. So is a comment,
/// a review not yet sent, and one whose account is gone.
fn decision(reviews: &[Value]) -> Value {
    let mut last: BTreeMap<u64, &str> = BTreeMap::new();
    for review in reviews {
        let of_it = matches!(
            review["author_association"].as_str(),
            Some("OWNER" | "MEMBER" | "COLLABORATOR")
        );
        let word = review["state"].as_str();
        if let (true, Some(reviewer), Some(word @ ("APPROVED" | "CHANGES_REQUESTED"))) =
            (of_it, review["user"]["id"].as_u64(), word)
        {
            last.insert(reviewer, word);
        }
    }
    let any = |word: &str| last.values().any(|each| *each == word);
    if any("CHANGES_REQUESTED") {
        json!("CHANGES_REQUESTED")
    } else if any("APPROVED") {
        json!("APPROVED")
    } else {
        Value::Null
    }
}

/// The checks the gateway's tool answered, as GraphQL's sum of a head's
/// checks, or none where they aren't the checks of `head`, as where the
/// change was pushed to between its reads.
fn rollup(checks: &Value, head: &str) -> Option<Value> {
    if checks["head_sha"].as_str()? != head {
        return None;
    }
    let read: Vec<Value> = checks["checks"]
        .as_array()?
        .iter()
        .filter_map(context)
        .collect();
    let whole = checks["pagination"]["complete"] == true
        && checks["pagination"]["has_more"] == false
        && read.len() == checks["checks"].as_array()?.len();
    let all = checks["check_runs_total"]
        .as_u64()?
        .checked_add(checks["status_contexts_total"].as_u64()?)?;
    if whole && usize::try_from(all).is_ok_and(|all| all == read.len()) {
        return Some(json!({"contexts": {"totalCount": all, "nodes": read}}));
    }
    // More than was read: one that failed says the whole fails, and
    // else the tool's own sum of the whole is taken, so a change said
    // failing is said otherwise once it is. The count is past what was
    // read, so the reading of the change takes the sum and counts
    // nothing.
    let more = all.max(u64::try_from(read.len()).ok()?.saturating_add(1));
    let state = if read.iter().any(fails) {
        "FAILURE"
    } else {
        match checks["overall_state"].as_str()? {
            "success" => "SUCCESS",
            "failure" => "FAILURE",
            "pending" => "PENDING",
            _ => return None,
        }
    };
    Some(json!({"state": state, "contexts": {"totalCount": more, "nodes": read}}))
}

/// One of the tool's checks as GraphQL answers a check run or a commit
/// status, or none where it is neither or has no name.
fn context(check: &Value) -> Option<Value> {
    let name = check["name"].as_str()?;
    let upper = |word: &Value| word.as_str().map(str::to_ascii_uppercase);
    match check["source"].as_str()? {
        "check_run" => Some(json!({
            "__typename": "CheckRun", "name": name,
            "status": upper(&check["status"])?, "conclusion": upper(&check["conclusion"]),
        })),
        "commit_status" => Some(json!({
            "__typename": "StatusContext", "context": name, "state": upper(&check["state"])?,
        })),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
