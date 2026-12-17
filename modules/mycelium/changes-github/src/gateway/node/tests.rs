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

fn review(reviewer: u64, state: &str) -> Value {
    json!({"user": {"id": reviewer}, "state": state})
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
        (
            vec![review(1, "APPROVED"), review(1, "DISMISSED")],
            pull(),
            "none",
        ),
        (
            vec![review(1, "COMMENTED")],
            pull_with(asked.clone()),
            "asked",
        ),
        (vec![review(1, "PENDING")], pull(), "none"),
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
    assert_eq!(
        (
            &said["checks"],
            &said["passing"],
            &said["failing"],
            &said["pending"]
        ),
        (&json!("failing"), &json!(3), &json!(3), &json!(2))
    );
    assert_eq!(said["failed"], json!(["lint", "build (linux)", "ci/old"]));
}

#[test]
fn more_checks_than_a_page_say_failing_where_one_read_failed_and_nothing_otherwise() {
    let failed = json!([
        run("lint", "completed", Some("failure")),
        run("build", "completed", Some("success")),
    ]);
    let beside = |read: &Value, runs, more| Beside {
        checks: Some(checks(HEAD, runs, 0, read, more)),
        ..untouched()
    };
    // A page that says more follow, and one whose count runs past it.
    for beside in [beside(&failed, 2, true), beside(&failed, 140, false)] {
        let said = fields(&pull(), &beside);
        assert_eq!(said["checks"], "failing");
        assert_eq!(said["failed"], json!(["lint"]));
        for count in ["passing", "failing", "pending"] {
            assert_eq!(said.get(count), None, "{count} would be short of the truth");
        }
    }
    let passed = json!([run("build", "completed", Some("success"))]);
    let said = fields(&pull(), &beside(&passed, 140, false));
    for field in ["checks", "passing", "failing", "pending", "failed"] {
        assert_eq!(
            said.get(field),
            None,
            "{field}: one unread may be failing or running"
        );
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
