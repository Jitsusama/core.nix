use serde_json::{Value, json};

use super::{Beside, Threads, ended, node};
use crate::change::Change;

const HEAD: &str = "9b98d2170bd1fcecad010cf1f98c00bfc5474fd6";

/// A change open and untouched, as the gateway's read of one answers.
fn pull() -> Value {
    json!({
        "number": 12, "state": "open", "merged": false, "draft": false,
        "head": {"sha": HEAD}, "updated_at": "2026-12-05T04:50:41Z",
        "mergeable": true, "comments": 2, "review_comments": 3,
        "requested_reviewers": [], "requested_teams": [],
    })
}

/// `pull()` with `with`'s fields over its own.
fn pull_with(with: Value) -> Value {
    let mut pull = pull();
    let (Value::Object(all), Value::Object(with)) = (&mut pull, with) else {
        panic!("both are objects");
    };
    all.extend(with);
    pull
}

/// A review by a member of the repository's organization.
fn review(reviewer: u64, state: &str) -> Value {
    review_by("MEMBER", reviewer, state)
}

/// A review by `reviewer`, who is to the repository what `association`
/// says, in GitHub's words.
fn review_by(association: &str, reviewer: u64, state: &str) -> Value {
    json!({"user": {"id": reviewer}, "state": state, "author_association": association})
}

fn run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
    json!({"source": "check_run", "name": name, "status": status, "conclusion": conclusion})
}

fn status(name: &str, state: &str) -> Value {
    json!({"source": "commit_status", "name": name, "state": state, "status": state})
}

/// The checks of `head` as the gateway's tool answers them, `runs` and
/// `statuses` being how many of each kind GitHub says there are.
fn checks(head: &str, runs: u64, statuses: u64, read: &Value, more: bool) -> Value {
    json!({
        "head_sha": head, "check_runs_total": runs, "status_contexts_total": statuses,
        "checks": read, "pagination": {"has_more": more, "complete": !more},
    })
}

/// Everything read beside a change nobody has touched.
fn untouched() -> Beside {
    Beside {
        reviews: Some(Vec::new()),
        checks: Some(checks(HEAD, 0, 0, &json!([]), false)),
        threads: Some(Threads::default()),
    }
}

fn fields(pull: &Value, beside: &Beside) -> Value {
    Value::Object(Change::read(&node(pull, beside)).expect("a change").fields)
}

#[test]
fn an_untouched_change_says_every_field_but_its_queue() {
    let change = Change::read(&node(&pull(), &untouched())).expect("a change");
    assert_eq!((change.number, change.ended), (12, false));
    assert_eq!(
        Value::Object(change.fields),
        json!({
            "state": "open", "draft": "no", "head": HEAD,
            "updated": "2026-12-05T04:50:41Z", "review": "none", "conflicts": "no",
            "comments": 5, "threads": 0,
            "checks": "none", "passing": 0, "failing": 0, "pending": 0,
        }),
        "no read says whether it is in a merge queue"
    );
}

#[test]
fn a_closed_change_has_merged_or_closed_and_is_read_no_further() {
    for (merged, ours) in [(true, "merged"), (false, "closed")] {
        let pull = pull_with(json!({"state": "closed", "merged": merged, "mergeable": null}));
        assert!(ended(&pull), "{ours}");
        let change = Change::read(&node(&pull, &Beside::default())).expect("a change");
        assert!(change.ended, "{ours}");
        assert_eq!(
            Value::Object(change.fields),
            json!({
                "state": ours, "draft": "no", "head": HEAD, "updated": "2026-12-05T04:50:41Z",
                "conflicts": "unknown", "comments": 5,
            })
        );
    }
    assert!(!ended(&pull()), "an open change read as one that ended");
}

#[test]
fn a_change_in_no_state_read_here_is_no_change() {
    for with in [
        json!({"state": "locked"}),
        json!({"state": "closed", "merged": null}),
        json!({"number": null}),
    ] {
        assert_eq!(Change::read(&node(&pull_with(with), &untouched())), None);
    }
}

#[test]
fn review_is_each_reviewer_s_last_word_and_else_whether_one_is_asked() {
    let asked = json!({"requested_reviewers": [{"login": "ada"}], "requested_teams": [{}]});
    for (reviews, pull, ours) in [
        (vec![review(1, "APPROVED")], pull(), "approved"),
        (
            vec![review(1, "APPROVED"), review(2, "CHANGES_REQUESTED")],
            pull(),
            "changes-asked",
        ),
        (
            vec![review(1, "CHANGES_REQUESTED"), review(1, "APPROVED")],
            pull(),
            "approved",
        ),
        (
            vec![review(1, "APPROVED"), review(1, "COMMENTED")],
            pull(),
            "approved",
        ),
        // GitHub marks a dismissed review where it stands, so one is
        // passed over and the reviewer's word before it still stands.
        (vec![review(1, "DISMISSED")], pull(), "none"),
        (
            vec![review(1, "CHANGES_REQUESTED"), review(1, "DISMISSED")],
            pull(),
            "changes-asked",
        ),
        (
            vec![review(1, "DISMISSED"), review(1, "APPROVED")],
            pull(),
            "approved",
        ),
        // Anybody who sees a change can review it: only a reviewer of
        // the repository is heard.
        (vec![review_by("NONE", 1, "APPROVED")], pull(), "none"),
        (
            vec![
                review_by("OWNER", 1, "APPROVED"),
                review_by("CONTRIBUTOR", 2, "CHANGES_REQUESTED"),
                review_by("FIRST_TIME_CONTRIBUTOR", 3, "CHANGES_REQUESTED"),
            ],
            pull(),
            "approved",
        ),
        (
            vec![review_by("COLLABORATOR", 1, "CHANGES_REQUESTED")],
            pull(),
            "changes-asked",
        ),
        // A review with no word of who its reviewer is to the
        // repository, or whose account is gone, is no one's.
        (
            vec![json!({"user": {"id": 1}, "state": "APPROVED"})],
            pull(),
            "none",
        ),
        (
            vec![json!({
                "user": null, "state": "CHANGES_REQUESTED", "author_association": "MEMBER",
            })],
            pull(),
            "none",
        ),
        (
            vec![review(1, "COMMENTED")],
            pull_with(asked.clone()),
            "asked",
        ),
        (vec![review(1, "PENDING")], pull(), "none"),
        // Knowingly not GitHub's answer where the repository requires
        // two approvals, or a code owner's: no read says what it
        // requires.
        (vec![review(1, "APPROVED")], pull_with(asked), "approved"),
    ] {
        let beside = Beside {
            reviews: Some(reviews.clone()),
            ..untouched()
        };
        assert_eq!(fields(&pull, &beside)["review"], ours, "{reviews:?}");
    }
}

#[test]
fn each_check_is_counted_as_it_stands_and_the_failed_ones_named() {
    let read = json!([
        run("build", "completed", Some("success")),
        run("docs", "completed", Some("skipped")),
        run("lint", "completed", Some("failure")),
        run("build (linux)", "completed", Some("timed_out")),
        run("deploy", "in_progress", None),
        status("ci/old", "error"),
        status("ci/wait", "pending"),
        status("ci/fine", "success"),
    ]);
    let beside = Beside {
        checks: Some(checks(HEAD, 5, 3, &read, false)),
        ..untouched()
    };
    let said = fields(&pull(), &beside);
    let counted = ["checks", "passing", "failing", "pending"].map(|field| said[field].clone());
    assert_eq!(json!(counted), json!(["failing", 3, 3, 2]));
    assert_eq!(said["failed"], json!(["lint", "build (linux)", "ci/old"]));
}

#[test]
fn more_checks_than_were_read_say_failing_where_one_read_failed_and_else_the_tool_s_sum() {
    let failed = json!([
        run("lint", "completed", Some("failure")),
        run("build", "completed", Some("success")),
    ]);
    let beside = |read: &Value, runs, more| Beside {
        checks: Some(checks(HEAD, runs, 0, read, more)),
        ..untouched()
    };
    // A page that says more follow, one whose count runs past it, and
    // each of the two words of a page that isn't the whole by itself:
    // any one of them leaves the checks uncounted.
    let mut unfinished = beside(&failed, 2, false);
    let mut following = beside(&failed, 2, false);
    if let (Some(unfinished), Some(following)) = (&mut unfinished.checks, &mut following.checks) {
        unfinished["pagination"] = json!({"has_more": false, "complete": false});
        following["pagination"] = json!({"has_more": true, "complete": true});
    }
    for beside in [
        beside(&failed, 2, true),
        beside(&failed, 140, false),
        unfinished,
        following,
    ] {
        let said = fields(&pull(), &beside);
        assert_eq!(said["checks"], "failing");
        assert_eq!(said["failed"], json!(["lint"]));
        for count in ["passing", "failing", "pending"] {
            assert_eq!(said.get(count), None, "{count} would be short of the truth");
        }
    }
    // None read failed: the tool's own sum of the whole is said, with
    // no count, so a change once said failing is said otherwise once it
    // is; and nothing where the tool sums nothing read here.
    let passed = json!([
        run("build", "completed", Some("success")),
        run("deploy", "in_progress", None),
    ]);
    for (sum, ours) in [
        (json!("success"), Some("passing")),
        (json!("pending"), Some("pending")),
        (json!("failure"), Some("failing")),
        (json!("neutral"), None),
        (Value::Null, None),
    ] {
        let mut beside = beside(&passed, 140, false);
        if let Some(checks) = &mut beside.checks {
            checks["overall_state"] = sum.clone();
        }
        let said = fields(&pull(), &beside);
        assert_eq!(said.get("checks").and_then(Value::as_str), ours, "{sum}");
        for field in ["passing", "failing", "pending", "failed"] {
            assert_eq!(
                said.get(field),
                None,
                "{field}: one unread may be failing or running"
            );
        }
    }
    // One read failed: the whole fails, whatever the tool sums.
    let mut beside = beside(&failed, 140, false);
    if let Some(checks) = &mut beside.checks {
        checks["overall_state"] = json!("success");
    }
    assert_eq!(fields(&pull(), &beside)["checks"], "failing");
    // Each way a check fails, as the count of a whole page takes it,
    // says the whole fails here too.
    for failing in [
        run("lint", "completed", Some("timed_out")),
        run("lint", "completed", Some("cancelled")),
        run("lint", "completed", None),
        status("ci/old", "error"),
        status("ci/old", "failure"),
    ] {
        let said = fields(&pull(), &beside_of(&json!([failing.clone()])));
        assert_eq!(said["checks"], "failing", "{failing}");
    }
    // And each way one doesn't says nothing of the whole.
    for standing in [
        run("docs", "completed", Some("skipped")),
        run("docs", "completed", Some("neutral")),
        run("deploy", "queued", None),
        status("ci/wait", "pending"),
        status("ci/fine", "success"),
    ] {
        let said = fields(&pull(), &beside_of(&json!([standing.clone()])));
        assert_eq!(said.get("checks"), None, "{standing}");
    }
}

/// What was read beside a change of whose 140 checks `read` were read.
fn beside_of(read: &Value) -> Beside {
    Beside {
        checks: Some(checks(HEAD, 140, 0, read, false)),
        ..untouched()
    }
}

#[test]
fn checks_of_another_head_than_the_change_s_are_left_unsaid() {
    // The change was pushed to between its reads.
    let newer = "0000000000000000000000000000000000000000";
    let read = json!([run("build", "completed", Some("success"))]);
    let beside = Beside {
        checks: Some(checks(newer, 1, 0, &read, false)),
        ..untouched()
    };
    let said = fields(&pull(), &beside);
    assert_eq!(said["head"], HEAD);
    assert_eq!(said.get("checks"), None);
}

#[test]
fn threads_count_those_unresolved_where_every_one_was_read() {
    let beside = |all, resolved: &[bool]| Beside {
        threads: Some(Threads {
            all,
            resolved: resolved.to_vec(),
        }),
        ..untouched()
    };
    assert_eq!(
        fields(&pull(), &beside(3, &[false, true, false]))["threads"],
        2
    );
    assert_eq!(
        fields(&pull(), &beside(140, &[false, true])).get("threads"),
        None,
        "more threads than were read say nothing of them"
    );
}

#[test]
fn what_no_read_answered_is_left_unsaid_and_never_said_as_none() {
    let said = fields(&pull(), &Beside::default());
    assert_eq!(
        said,
        json!({
            "state": "open", "draft": "no", "head": HEAD,
            "updated": "2026-12-05T04:50:41Z", "conflicts": "no", "comments": 5,
        })
    );
    // What the change's own read holds in no shape read here, too.
    let odd = pull_with(json!({
        "draft": null, "head": {}, "updated_at": 7, "mergeable": "maybe",
        "review_comments": null, "requested_teams": null,
    }));
    let reviewed = Beside {
        reviews: Some(Vec::new()),
        ..Beside::default()
    };
    assert_eq!(fields(&odd, &reviewed), json!({"state": "open"}));
}
