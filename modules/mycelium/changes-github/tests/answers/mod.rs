//! What the cases of a reading through a gateway share: the answers a
//! gateway's reads give of a change nobody has touched, and the line a
//! refusal is said on.
//!
//! recorded.json, beside this, is what a gateway answered the four
//! reads of one open change on 17 December 2026, with every key and
//! shape as it was answered and each name, address and word in it
//! blanked: what the reading is held to read as the gateway sends it,
//! where every other answer here was written beside the code.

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
