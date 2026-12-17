//! What the cases of a reading through a gateway share: the answers a
//! gateway's reads give of a change nobody has touched, and the line a
//! refusal is said on.
//!
//! recorded.json, beside this, is what a gateway answered the four
//! reads of one open change on 17 December 2026, and the review
//! threads read of another, with each key and shape as it was
//! answered: what the reading is held to read as the gateway sends
//! it, where every other answer here was written beside the code.
//! Nothing in it is its repository's own: each name, address and word
//! is blanked, each commit is another's hash, each id and each count
//! of the repository's is 1 or 0, and each date but the change's last
//! is one day. Each key named `url` is left out, its value blanked
//! like the other addresses': the merge gate reads a line that sets
//! one as a pin of outside code, which this holds none of. A
//! reviewer's `user.id` is among the ids, so a record of two
//! reviewers would need theirs kept apart.

use serde_json::{Value, json};

pub const TERN: &str = "changes/github.com/jsama/tern";
pub const HEAD: &str = "9b98d2170bd1fcecad010cf1f98c00bfc5474fd6";

/// The change `number` of tern, open, as the gateway's read answers.
pub fn open(number: u64) -> Value {
    json!({
        "number": number, "state": "open", "merged": false, "draft": false,
        "head": {"sha": HEAD}, "updated_at": "2026-12-05T04:50:41Z",
        "mergeable": true, "comments": 1, "review_comments": 0,
        "requested_reviewers": [{"login": "ada"}], "requested_teams": [],
    })
}

/// One passing check of the head, as the gateway's tool answers.
pub fn passing() -> Value {
    json!({
        "head_sha": HEAD, "check_runs_total": 1, "status_contexts_total": 0,
        "checks": [{
            "source": "check_run", "name": "build", "status": "completed",
            "conclusion": "success",
        }],
        "pagination": {"has_more": false, "complete": true},
    })
}

/// A page of review threads, `more` naming the mark of the next.
pub fn threads(all: u64, resolved: &[bool], more: Option<&str>) -> Value {
    let threads: Vec<Value> = resolved
        .iter()
        .map(|resolved| json!({"is_resolved": resolved}))
        .collect();
    json!({
        "api_total_count": all, "threads": threads,
        "page_info": {"has_next_page": more.is_some(), "next_after": more},
    })
}

pub fn refused(unit: &str, why: &str) -> Value {
    json!({"unit": unit, "refused": why})
}
