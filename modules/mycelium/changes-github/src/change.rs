//! What GitHub says of one change, as the fields mycelium keeps of one.
//!
//! Each field is said only where GitHub's answer holds it in a shape read
//! here, so a field left out stands as mycelium had it rather than being
//! guessed. A change with more checks than one query reads says how they
//! stand as GitHub sums them, without their counts; one with more review
//! threads than that says nothing of its threads.

use serde_json::{Map, Value, json};

/// The longest a failed check's name is said, in bytes: mycelium keeps
/// its first 100 letters.
const LONGEST_NAME: usize = 400;

/// The most failed checks named: mycelium keeps the first 20, and that
/// many names, each as long as is said and written as JSON at its
/// longest, still fit the line sense-reader takes.
const MOST_NAMED: usize = 20;

/// One change as GitHub has it now.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub number: u64,
    /// What it holds, by the names mycelium keeps.
    pub fields: Map<String, Value>,
    /// Whether it is merged or closed.
    pub ended: bool,
}

impl Change {
    /// The change a pull request's `node` in GitHub's answer says, or
    /// none where it says no number or no state read here.
    pub fn read(node: &Value) -> Option<Self> {
        let number = node["number"].as_u64()?;
        let state = worded(
            &node["state"],
            &[("OPEN", "open"), ("MERGED", "merged"), ("CLOSED", "closed")],
        )?;
        let mut fields = Map::new();
        let mut say = |field: &str, value: Option<Value>| {
            if let Some(value) = value {
                fields.insert(field.to_owned(), value);
            }
        };
        say("state", Some(state.into()));
        say(
            "head",
            node["headRefOid"]
                .as_str()
                .filter(|head| is_head(head))
                .map(Value::from),
        );
        say(
            "draft",
            node["isDraft"]
                .as_bool()
                .map(|draft| yes_or_no(draft).into()),
        );
        say(
            "updated",
            node["updatedAt"]
                .as_str()
                .filter(|at| is_time(at))
                .map(Value::from),
        );
        say("review", review(node).map(Value::from));
        say(
            "conflicts",
            worded(
                &node["mergeable"],
                &[
                    ("MERGEABLE", "no"),
                    ("CONFLICTING", "yes"),
                    ("UNKNOWN", "unknown"),
                ],
            )
            .map(Value::from),
        );
        say("queue", queue(node).map(Value::from));
        say(
            "comments",
            node["totalCommentsCount"].as_u64().map(Value::from),
        );
        say("threads", threads(&node["reviewThreads"]).map(Value::from));
        for (field, value) in checks(node) {
            say(field, Some(value));
        }
        Some(Self {
            number,
            fields,
            ended: state != "open",
        })
    }
}

/// Our word for GitHub's `said`, where `words` pairs one with it.
fn worded(said: &Value, words: &[(&str, &'static str)]) -> Option<&'static str> {
    let said = said.as_str()?;
    words
        .iter()
        .find(|(theirs, _)| *theirs == said)
        .map(|(_, ours)| *ours)
}

fn yes_or_no(yes: bool) -> &'static str {
    if yes { "yes" } else { "no" }
}

/// Whether `head` is a commit as mycelium takes one: 7 to 64 letters of
/// lowercase hex.
fn is_head(head: &str) -> bool {
    (7..=64).contains(&head.len())
        && head
            .bytes()
            .all(|each| each.is_ascii_digit() || (b'a'..=b'f').contains(&each))
}

/// Whether `at` is a time as mycelium takes one, `2026-12-04T19:00:00Z`.
fn is_time(at: &str) -> bool {
    at.len() == 20
        && at
            .bytes()
            .zip("dddd-dd-ddTdd:dd:ddZ".bytes())
            .all(|(each, shape)| match shape {
                b'd' => each.is_ascii_digit(),
                mark => each == mark,
            })
}

/// Where the change's review stands. With no decision GitHub requires,
/// it is asked while anyone's review is, and none otherwise; where the
/// answer holds no decision at all, as one GitHub erred on, nothing.
fn review(node: &Value) -> Option<&'static str> {
    match node.get("reviewDecision")? {
        Value::Null => {
            let asked = node["reviewRequests"]["totalCount"].as_u64()?;
            Some(if asked > 0 { "asked" } else { "none" })
        }
        decision => worded(
            decision,
            &[
                ("APPROVED", "approved"),
                ("CHANGES_REQUESTED", "changes-asked"),
                ("REVIEW_REQUIRED", "asked"),
            ],
        ),
    }
}

/// Where the change stands in its repository's merge queue: in none
/// where GitHub answers no entry.
fn queue(node: &Value) -> Option<&'static str> {
    match node.get("mergeQueueEntry")? {
        Value::Null => Some("none"),
        entry => worded(
            &entry["state"],
            &[
                ("QUEUED", "queued"),
                ("AWAITING_CHECKS", "running"),
                ("MERGEABLE", "running"),
                ("LOCKED", "running"),
                ("UNMERGEABLE", "ejected"),
            ],
        ),
    }
}

/// How many review threads stand unresolved, where every one was read.
fn threads(threads: &Value) -> Option<usize> {
    let read = threads["nodes"].as_array()?;
    let all = usize::try_from(threads["totalCount"].as_u64()?).ok()?;
    (read.len() == all).then(|| {
        read.iter()
            .filter(|thread| thread["isResolved"] == false)
            .count()
    })
}

/// How one check stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    Passing,
    Failing,
    Pending,
}

/// How a check run or a commit status stands, and its name.
fn check(context: &Value) -> Option<(Stands, &str)> {
    if context["__typename"] == "StatusContext" {
        let stands = match context["state"].as_str()? {
            "SUCCESS" => Stands::Passing,
            "PENDING" | "EXPECTED" => Stands::Pending,
            _ => Stands::Failing,
        };
        return Some((stands, context["context"].as_str()?));
    }
    let stands = match (context["status"].as_str()?, context["conclusion"].as_str()) {
        ("COMPLETED", Some("SUCCESS" | "NEUTRAL" | "SKIPPED")) => Stands::Passing,
        ("COMPLETED", _) => Stands::Failing,
        _ => Stands::Pending,
    };
    Some((stands, context["name"].as_str()?))
}

/// Whether a check run or a commit status has failed, by the rule the
/// checks are counted by.
pub(crate) fn fails(context: &Value) -> bool {
    matches!(check(context), Some((Stands::Failing, _)))
}

/// What the checks of the change's head say: nothing where GitHub
/// answered no head, none where the head has no checks, each count where
/// every check was read, and GitHub's own sum of them otherwise.
fn checks(node: &Value) -> Vec<(&'static str, Value)> {
    let Some(commit) = node["commits"]["nodes"].get(0) else {
        return Vec::new();
    };
    let rollup = &commit["commit"]["statusCheckRollup"];
    let read: Vec<(Stands, &str)> = rollup["contexts"]["nodes"]
        .as_array()
        .map(|contexts| contexts.iter().filter_map(check).collect())
        .unwrap_or_default();
    let count = |stands| read.iter().filter(|(each, _)| *each == stands).count();
    let failed: Vec<&str> = read
        .iter()
        .filter(|(stands, _)| *stands == Stands::Failing)
        .map(|(_, name)| cut(name))
        .take(MOST_NAMED)
        .collect();
    let all = rollup["contexts"]["totalCount"]
        .as_u64()
        .unwrap_or_default();
    let mut said = if usize::try_from(all).is_ok_and(|all| all == read.len()) {
        let (passing, failing, pending) = (
            count(Stands::Passing),
            count(Stands::Failing),
            count(Stands::Pending),
        );
        let checks = match (read.len(), failing, pending) {
            (0, ..) => "none",
            (_, 1.., _) => "failing",
            (_, 0, 1..) => "pending",
            _ => "passing",
        };
        vec![
            ("checks", json!(checks)),
            ("passing", json!(passing)),
            ("failing", json!(failing)),
            ("pending", json!(pending)),
        ]
    } else {
        let summed = worded(
            &rollup["state"],
            &[
                ("SUCCESS", "passing"),
                ("FAILURE", "failing"),
                ("ERROR", "failing"),
                ("PENDING", "pending"),
                ("EXPECTED", "pending"),
            ],
        );
        summed
            .map(|checks| ("checks", json!(checks)))
            .into_iter()
            .collect()
    };
    if !said.is_empty() && !failed.is_empty() {
        said.push(("failed", json!(failed)));
    }
    said
}

/// `name` no longer than is said, cut between letters.
fn cut(name: &str) -> &str {
    let end = name
        .char_indices()
        .map(|(at, each)| at + each.len_utf8())
        .take_while(|&end| end <= LONGEST_NAME)
        .last()
        .unwrap_or_default();
    &name[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A change open and untouched, as GitHub answers one.
    fn node() -> Value {
        json!({
            "number": 12, "state": "OPEN", "isDraft": true,
            "headRefOid": "9b98d2170bd1fcecad010cf1f98c00bfc5474fd6",
            "updatedAt": "2026-12-05T04:50:41Z", "reviewDecision": null,
            "mergeable": "UNKNOWN", "totalCommentsCount": 0,
            "reviewRequests": {"totalCount": 0}, "mergeQueueEntry": null,
            "reviewThreads": {"totalCount": 0, "nodes": []},
            "commits": {"nodes": [{"commit": {"statusCheckRollup": null}}]},
        })
    }

    /// `node()` with `with`'s fields over its own.
    fn node_with(with: Value) -> Value {
        let mut node = node();
        let (Value::Object(all), Value::Object(with)) = (&mut node, with) else {
            panic!("both are objects");
        };
        all.extend(with);
        node
    }

    fn fields(node: &Value) -> Value {
        Value::Object(Change::read(node).expect("a change").fields)
    }

    /// The checks of a head, as GitHub answers them.
    fn rollup(state: &str, all: usize, contexts: &Value) -> Value {
        json!({"commits": {"nodes": [{"commit": {"statusCheckRollup": {
            "state": state, "contexts": {"totalCount": all, "nodes": contexts},
        }}}]}})
    }

    fn run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
        json!({"__typename": "CheckRun", "name": name, "status": status, "conclusion": conclusion})
    }

    #[test]
    fn an_untouched_draft_says_every_field_it_can_stand_at() {
        let change = Change::read(&node()).expect("a change");
        assert_eq!((change.number, change.ended), (12, false));
        assert_eq!(
            Value::Object(change.fields),
            json!({
                "state": "open", "draft": "yes",
                "head": "9b98d2170bd1fcecad010cf1f98c00bfc5474fd6",
                "updated": "2026-12-05T04:50:41Z", "review": "none",
                "conflicts": "unknown", "queue": "none", "comments": 0, "threads": 0,
                "checks": "none", "passing": 0, "failing": 0, "pending": 0,
            })
        );
    }

    #[test]
    fn a_merged_or_closed_change_has_ended() {
        for (state, ours) in [("MERGED", "merged"), ("CLOSED", "closed")] {
            let change = Change::read(&node_with(json!({"state": state}))).expect("a change");
            assert!(change.ended, "{state}");
            assert_eq!(change.fields["state"], ours);
        }
    }

    #[test]
    fn a_node_with_no_number_or_a_state_not_known_is_no_change() {
        assert_eq!(Change::read(&Value::Null), None);
        assert_eq!(Change::read(&node_with(json!({"number": null}))), None);
        assert_eq!(Change::read(&node_with(json!({"state": "LOCKED"}))), None);
    }

    #[test]
    fn each_check_is_counted_as_it_stands_and_the_failed_ones_named() {
        let contexts = json!([
            run("build", "COMPLETED", Some("SUCCESS")),
            run("docs", "COMPLETED", Some("SKIPPED")),
            run("lint", "COMPLETED", Some("FAILURE")),
            run("build (linux)", "COMPLETED", Some("TIMED_OUT")),
            run("deploy", "IN_PROGRESS", None),
            {"__typename": "StatusContext", "context": "ci/old", "state": "ERROR"},
            {"__typename": "StatusContext", "context": "ci/wait", "state": "PENDING"},
            {"__typename": "StatusContext", "context": "ci/fine", "state": "SUCCESS"},
        ]);
        let said = fields(&node_with(rollup("FAILURE", 8, &contexts)));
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
    fn checks_stand_pending_while_any_runs_and_passing_once_all_have() {
        let passed = run("build", "COMPLETED", Some("SUCCESS"));
        let running = run("lint", "QUEUED", None);
        let both = fields(&node_with(rollup("PENDING", 2, &json!([passed, running]))));
        assert_eq!(
            (&both["checks"], &both["pending"]),
            (&json!("pending"), &json!(1))
        );
        let one = fields(&node_with(rollup("SUCCESS", 1, &json!([passed]))));
        assert_eq!(
            (&one["checks"], &one["passing"]),
            (&json!("passing"), &json!(1))
        );
        assert_eq!(one.get("failed"), None, "none failed, so none is named");
    }

    #[test]
    fn more_checks_than_were_read_say_github_s_sum_and_no_count() {
        let contexts = json!([run("lint", "COMPLETED", Some("FAILURE"))]);
        let said = fields(&node_with(rollup("FAILURE", 101, &contexts)));
        assert_eq!(said["checks"], "failing");
        assert_eq!(said["failed"], json!(["lint"]));
        for count in ["passing", "failing", "pending"] {
            assert_eq!(said.get(count), None, "{count} would be short of the truth");
        }
    }

    #[test]
    fn a_failed_check_s_name_is_cut_between_letters() {
        let long = "é".repeat(300);
        let contexts = json!([run(&long, "COMPLETED", Some("FAILURE"))]);
        let said = fields(&node_with(rollup("FAILURE", 1, &contexts)));
        assert_eq!(said["failed"], json!(["é".repeat(200)]));
    }

    #[test]
    fn more_failed_checks_than_mycelium_keeps_are_counted_and_not_named() {
        // A name of bytes JSON writes six letters each for, as long as
        // one is said: what a change's author could name a check.
        let long = "\u{1}".repeat(LONGEST_NAME);
        let contexts: Vec<Value> = (0..100)
            .map(|_| run(&long, "COMPLETED", Some("FAILURE")))
            .collect();
        let said = fields(&node_with(rollup("FAILURE", 100, &json!(contexts))));
        assert_eq!(said["failing"], 100);
        assert_eq!(said["failed"].as_array().map(Vec::len), Some(MOST_NAMED));
        let line = json!({"unit": "changes/github.com/jsama/tern/12", "fields": said});
        assert!(
            line.to_string().len() < sense_reader::line::LONGEST,
            "the line is {} bytes, past what sense-reader takes",
            line.to_string().len()
        );
    }

    #[test]
    fn review_follows_github_s_decision_and_else_whether_one_is_asked() {
        for (decision, asked, ours) in [
            (json!("APPROVED"), 0, "approved"),
            (json!("CHANGES_REQUESTED"), 1, "changes-asked"),
            (json!("REVIEW_REQUIRED"), 0, "asked"),
            (Value::Null, 2, "asked"),
            (Value::Null, 0, "none"),
        ] {
            let node = node_with(json!({
                "reviewDecision": decision, "reviewRequests": {"totalCount": asked},
            }));
            assert_eq!(
                fields(&node)["review"],
                ours,
                "{decision} with {asked} asked"
            );
        }
    }

    #[test]
    fn conflicts_the_queue_and_threads_are_said_in_mycelium_s_words() {
        let node = node_with(json!({
            "mergeable": "CONFLICTING",
            "mergeQueueEntry": {"state": "AWAITING_CHECKS"},
            "totalCommentsCount": 7,
            "reviewThreads": {"totalCount": 3, "nodes": [
                {"isResolved": false}, {"isResolved": true}, {"isResolved": false},
            ]},
        }));
        let said = fields(&node);
        assert_eq!(
            (
                &said["conflicts"],
                &said["queue"],
                &said["comments"],
                &said["threads"]
            ),
            (&json!("yes"), &json!("running"), &json!(7), &json!(2))
        );
        for (state, ours) in [("QUEUED", "queued"), ("UNMERGEABLE", "ejected")] {
            let node = node_with(json!({"mergeQueueEntry": {"state": state}}));
            assert_eq!(fields(&node)["queue"], ours, "{state}");
        }
    }

    #[test]
    fn what_github_s_answer_holds_in_no_shape_read_here_is_left_unsaid() {
        let node = node_with(json!({
            "headRefOid": "NOT-HEX", "updatedAt": "yesterday", "isDraft": null,
            "reviewDecision": "DISMISSED", "mergeable": "MAYBE",
            "mergeQueueEntry": {"state": "NEW"}, "totalCommentsCount": null,
            "reviewThreads": {"totalCount": 101, "nodes": [{"isResolved": false}]},
            "commits": {"nodes": []},
        }));
        assert_eq!(fields(&node), json!({"state": "open"}));
    }
}
