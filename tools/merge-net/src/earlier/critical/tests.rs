use serde_json::json;

use super::*;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const EARLIER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const PUSHED: &str = "cccccccccccccccccccccccccccccccccccccccc";
const OURS: &str = "owner/name";

/// A review state folder under the tests' temporary one, cleared.
fn state(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("merge-net-critical-{name}-{}", std::process::id()));
    // A folder left by an earlier run is cleared; none is the usual case.
    let _ = fs::remove_dir_all(&root);
    for folder in ["runs", "findings", "decisions"] {
        fs::create_dir_all(root.join(folder)).expect("the state folder wasn't made");
    }
    root
}

fn keep(root: &Path, folder: &str, change: &str, value: &Value) {
    fs::write(
        root.join(folder).join(format!("{change}.json")),
        value.to_string(),
    )
    .expect("the file wasn't written");
}

/// A rounds file's words for pull request `id`, with its `rounds`.
fn rounds_of(id: &str, rounds: &Value) -> Value {
    json!({
        "change": {
            "provider": "github",
            "repo": {"key": "github:owner/name"},
            "id": id,
            "label": format!("owner/name#{id}"),
        },
        "runs": rounds,
    })
}

/// Keep `decided` where the harness keeps pull request `id`'s decisions.
fn decide(root: &Path, id: &str, decided: &Value) {
    let folder = root.join("decisions/github/github:owner~name");
    fs::create_dir_all(&folder).expect("the decisions folder wasn't made");
    fs::write(folder.join(format!("{id}.json")), decided.to_string())
        .expect("the decisions weren't written");
}

fn finding(id: u64, severity: &str) -> Value {
    json!({
        "id": id,
        "severity": severity,
        "subject": format!("subject {id}\nand more"),
        "origin": {"runId": "council-1"},
    })
}

/// The numbers of the findings standing in `found`.
fn numbers(found: &Found) -> Vec<u64> {
    found.standing.iter().map(|one| one.finding).collect()
}

#[test]
fn a_critical_finding_nobody_decided_stands_until_it_is() {
    let root = state("stands");
    let rounds = root.join("runs");
    keep(
        &root,
        "runs",
        "pr-1",
        &rounds_of(
            "1",
            &json!([
                {"id": "council-1", "witness": EARLIER},
                {"id": "council-2", "witness": HEAD},
            ]),
        ),
    );
    keep(
        &root,
        "findings",
        "pr-1",
        &json!({"findings": [finding(1, "medium"), finding(2, "critical")], "issued": 2}),
    );
    let found = undecided(&rounds, HEAD, None);
    assert_eq!(
        found,
        Found {
            standing: vec![Standing {
                change: "owner/name#1".to_owned(),
                round: "council-1".to_owned(),
                finding: 2,
                subject: "subject 2".to_owned(),
            }],
            ..Found::default()
        },
        "a critical finding raised at an earlier head of the change, undecided, didn't \
         stand, a medium one did, or its subject ran past its first line"
    );
    assert!(
        found.in_doubt(),
        "a critical finding nobody decided left no doubt of what its round found"
    );
    let said = refusal("aaaaaaaaaaaa", &found);
    for part in [
        "1 finding a review round marked critical stands undecided",
        "F2 of council-1 on owner/name#1: subject 2",
        "review_draft decide",
    ] {
        assert!(said.contains(part), "the refusal lacks {part:?}: {said}");
    }
    // Another change's decision of a finding numbered the same settles
    // nothing here.
    decide(&root, "7", &json!([{"findingId": 2, "verdict": "dismiss"}]));
    assert_eq!(
        numbers(&undecided(&rounds, HEAD, None)),
        [2],
        "another change's decision settled this one's critical finding"
    );
    decide(
        &root,
        "1",
        &json!([{"findingId": 2, "verdict": "fix", "decidedAt": "2026-12-05T03:00:00Z"}]),
    );
    assert_eq!(
        undecided(&rounds, HEAD, None),
        Found::default(),
        "a critical finding stood after it was decided"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn a_pull_requests_finding_stands_through_a_push_no_round_read() {
    // Round 1 of #8141: only a round asked of the exact head counted,
    // so a push or a rebase with no new round let the finding go.
    let root = state("pushed");
    let rounds = root.join("runs");
    keep(
        &root,
        "runs",
        "pr-3",
        &rounds_of("3", &json!([{"id": "council-1", "witness": EARLIER}])),
    );
    keep(&root, "findings", "pr-3", &json!([finding(1, "critical")]));
    assert_eq!(
        numbers(&undecided(&rounds, PUSHED, Some((OURS, 3)))),
        [1],
        "a critical finding of the pull request didn't stand at a head pushed since"
    );
    assert_eq!(
        numbers(&undecided(&rounds, PUSHED, Some(("Owner/Name", 3)))),
        [1],
        "a repository named in another case wasn't taken as the same one"
    );
    for other in [Some((OURS, 4)), Some(("other/name", 3)), None] {
        assert_eq!(
            undecided(&rounds, PUSHED, other),
            Found::default(),
            "a critical finding held the head of {other:?}, which isn't its pull request"
        );
    }
    // Round -000089: a pull request's file counts by its change, with
    // its rounds listed some other way or not at all.
    let mut reshaped = rounds_of("3", &json!(null));
    reshaped["rounds"] = json!([{"id": "council-1", "witness": EARLIER}]);
    keep(&root, "runs", "pr-3", &reshaped);
    assert_eq!(
        numbers(&undecided(&rounds, PUSHED, Some((OURS, 3)))),
        [1],
        "a pull request's rounds file listing no rounds let its critical finding go"
    );
    let found = undecided(&rounds, PUSHED, None);
    assert!(
        !found.holds()
            && found.unread.len() == 1
            && found.unread[0].contains("pr-3.json lists no rounds as the harness keeps them"),
        "a rounds file listing no rounds held a head it can't be told to count for, \
         or went unsaid: {found:?}"
    );
    assert!(
        found.in_doubt() && !Found::default().in_doubt(),
        "a record that couldn't be read left no doubt of what its round found, or \
         no record at all left some"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn only_a_change_asked_of_the_head_counts() {
    let root = state("others");
    let rounds = root.join("runs");
    keep(
        &root,
        "runs",
        "pr-2",
        &rounds_of("2", &json!([{"id": "council-1", "witness": EARLIER}])),
    );
    keep(&root, "findings", "pr-2", &json!([finding(1, "critical")]));
    assert_eq!(
        undecided(&rounds, HEAD, None),
        Found::default(),
        "another change's critical finding held this head"
    );
    // Round -000091: nor do its findings when they can't be read.
    fs::remove_file(root.join("findings/pr-2.json")).expect("the findings weren't removed");
    fs::create_dir_all(root.join("findings/pr-2.json")).expect("the folder wasn't made");
    assert_eq!(
        undecided(&rounds, HEAD, None),
        Found::default(),
        "another change's findings that can't be read held this head, or were said"
    );
    fs::remove_dir(root.join("findings/pr-2.json")).expect("the folder wasn't removed");
    keep(&root, "findings", "pr-2", &json!([finding(1, "critical")]));
    // The older shape, a bare list, is read where the head was asked of,
    // a stack round's witnesses among them.
    keep(
        &root,
        "runs",
        "pr-2",
        &rounds_of(
            "2",
            &json!([{"id": "stack-1", "witnesses": [EARLIER, HEAD]}]),
        ),
    );
    assert_eq!(
        numbers(&undecided(&rounds, HEAD, None)),
        [1],
        "a critical finding of a change a stack round was asked of the head for didn't stand"
    );
    assert_eq!(
        undecided(&root.join("no-rounds"), HEAD, None),
        Found::default(),
        "a machine no round was asked on held a head"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn a_record_that_cant_be_read_is_said_and_lets_go_nothing_else() {
    // Round 1 of #8141: one unreadable file of any change switched the
    // hold off for every head. Rounds -000082 and -000086: a rounds
    // file of another shape went unsaid, and decisions that couldn't
    // be read let their change's critical findings go.
    let root = state("unread");
    let rounds = root.join("runs");
    let asked = json!([{"id": "council-1", "witness": HEAD}]);
    keep(&root, "runs", "pr-5", &rounds_of("5", &asked));
    keep(&root, "findings", "pr-5", &json!([finding(1, "critical")]));
    // A rounds file that is a folder can't be read as one.
    fs::create_dir_all(rounds.join("pr-0.json")).expect("the folder wasn't made");
    // A findings file of another shape, and decisions of another shape.
    keep(&root, "runs", "pr-6", &rounds_of("6", &asked));
    keep(&root, "findings", "pr-6", &json!({"findings": "none"}));
    keep(&root, "runs", "pr-8", &rounds_of("8", &asked));
    keep(&root, "findings", "pr-8", &json!([finding(1, "critical")]));
    decide(&root, "8", &json!({"decided": []}));
    // Rounds files that aren't JSON, or aren't a change's rounds.
    fs::write(rounds.join("pr-9.json"), "not json").expect("the file wasn't written");
    keep(&root, "runs", "pr-10", &json!([1, 2]));
    // A critical finding with no number to decide it by, beside one
    // with a number.
    keep(&root, "runs", "pr-11", &rounds_of("11", &asked));
    keep(
        &root,
        "findings",
        "pr-11",
        &json!([{"severity": "critical", "subject": "unnumbered"}, finding(2, "critical")]),
    );
    // A change with no id, so with nowhere its decisions are kept.
    let mut nameless = rounds_of("12", &asked);
    nameless["change"]["id"] = json!(null);
    keep(&root, "runs", "pr-12", &nameless);
    keep(&root, "findings", "pr-12", &json!([finding(1, "critical")]));
    // Round -000091: findings and decisions the filesystem won't give,
    // as a folder where each file would be.
    keep(&root, "runs", "pr-13", &rounds_of("13", &asked));
    fs::create_dir_all(root.join("findings/pr-13.json")).expect("the folder wasn't made");
    keep(&root, "runs", "pr-14", &rounds_of("14", &asked));
    keep(
        &root,
        "findings",
        "pr-14",
        &json!([finding(3, "critical"), finding(4, "critical")]),
    );
    fs::create_dir_all(root.join("decisions/github/github:owner~name/14.json"))
        .expect("the folder wasn't made");
    let found = undecided(&rounds, HEAD, None);
    assert_eq!(
        found
            .standing
            .iter()
            .map(|one| one.change.as_str())
            .collect::<Vec<_>>(),
        ["owner/name#11", "owner/name#5"],
        "a record that couldn't be read let go a finding another change holds, an \
         unnumbered finding took its numbered neighbour with it, a file telling of \
         no finding that can be decided held one, or a finding whose decisions \
         can't be read was said to stand undecided, which nobody can tell"
    );
    let said = |lines: &[String], parts: &[&str]| {
        for part in parts {
            assert!(
                lines.iter().any(|why| why.contains(part)),
                "nothing said {part:?}: {lines:?}"
            );
        }
        assert_eq!(
            lines.len(),
            parts.len(),
            "more or fewer records were said than those that are: {lines:?}"
        );
    };
    // Rounds -000086 and -000089: findings and decisions of a change
    // that counts for the head hold it when they can't be read.
    said(
        &found.blind,
        &[
            "pr-6.json isn't a list of findings, so a critical finding of owner/name#6",
            "8.json isn't a list of decisions, so F1 of owner/name#8, marked critical, can't",
            "pr-13.json can't be read (",
            "14.json can't be read (",
        ],
    );
    said(
        &found.unread,
        &[
            "pr-0.json can't be read",
            "pr-9.json isn't a change's rounds as the harness keeps them",
            "pr-10.json isn't a change's rounds as the harness keeps them",
            "pr-11.json marks a finding critical under no number",
            "the rounds of owner/name#12 name no provider, repository and id",
        ],
    );
    // The refusal is the one line a lane acts on, so it carries each
    // way out itself.
    let refused = refusal("aaaaaaaaaaaa", &found);
    for part in [
        "2 findings a review round marked critical stand undecided",
        "What a review round kept for the change at aaaaaaaaaaaa can't be read",
        "8.json isn't a list of decisions",
        "so F3, F4 of owner/name#14, marked critical, can't be told decided: ask ready \
         again once it reads, and if it never does move that file aside and decide \
         each again",
        "pr-6.json isn't a list of findings",
        "so a critical finding of owner/name#13 nobody decided may stand: ask ready \
         again once it reads, and if it never does mend that file keeping each \
         finding in it, since one emptied or removed hides them",
    ] {
        assert!(
            refused.contains(part),
            "the refusal lacks {part:?}: {refused}"
        );
    }
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn github_failing_to_answer_holds_and_no_pull_request_is_said() {
    // Rounds -000082 and -000086: a failed gh call dropped the pull
    // request's findings and ready went on to say merge.
    let root = state("unasked");
    let rounds = root.join("runs");
    keep(
        &root,
        "runs",
        "pr-3",
        &rounds_of("3", &json!([{"id": "council-1", "witness": EARLIER}])),
    );
    keep(&root, "findings", "pr-3", &json!([finding(1, "critical")]));
    let short = crate::short(PUSHED);
    let (held, told) = judged(PUSHED, Err("gh: timed out".to_owned()), &rounds);
    let said = held.expect("a head GitHub couldn't name the pull request of wasn't held");
    for part in [
        format!("which pull request {short} is couldn't be learnt (gh: timed out)"),
        "ask ready again once that is mended, or GitHub answers".to_owned(),
    ] {
        assert!(said.contains(&part), "the refusal lacks {part:?}: {said}");
    }
    assert_eq!(told, Vec::<String>::new(), "a held head was told more");
    let (held, told) = judged(PUSHED, Ok(None), &rounds);
    assert_eq!(held, None, "a head that is no pull request's was held");
    assert!(
        told.len() == 1 && told[0].contains(&format!("no open pull request of ours is {short}'s")),
        "nothing said the head is no pull request's: {told:?}"
    );
    let (held, told) = judged(PUSHED, Ok(Some((OURS.to_owned(), 3))), &rounds);
    let said = held.expect("the pull request's critical finding didn't hold its head");
    assert!(
        said.contains("F1 of council-1 on owner/name#3"),
        "the refusal names no finding: {said}"
    );
    assert_eq!(
        told,
        Vec::<String>::new(),
        "a read with nothing unread told more"
    );
    // What holds nothing is told beside the answer; what can't be
    // read of the head's own change holds it with no finding standing.
    fs::write(rounds.join("pr-9.json"), "not json").expect("the file wasn't written");
    keep(&root, "findings", "pr-3", &json!({"findings": "none"}));
    let (held, told) = judged(PUSHED, Ok(Some((OURS.to_owned(), 3))), &rounds);
    let said = held.expect("findings that can't be read didn't hold their change's head");
    assert!(
        said.contains("pr-3.json isn't a list of findings") && !said.contains("undecided"),
        "the refusal names no file, or a finding nobody read: {said}"
    );
    assert!(
        told.len() == 1 && told[0].contains("pr-9.json isn't a change's rounds"),
        "a record that holds nothing wasn't told beside the refusal: {told:?}"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn a_subject_is_said_as_one_line_that_steers_no_terminal() {
    assert_eq!(
        line_of("red \u{1b}[31mhere\rover\u{7}\nand more"),
        "red [31mhereover",
        "a reviewer's subject kept a control character or ran past its first line"
    );
}
