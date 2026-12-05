//! Whether a review round of ours left a finding marked critical that
//! nobody has decided, which holds a head. Joel ruled on 2 December that
//! a change merges on its green gate with its round's findings landing
//! as the next change; a finding marked critical is the one kind its
//! owner decides before the merge. Until 5 December that was kept by
//! whoever merged reading the round: that day a lane was let land its
//! own changes by what `ready` says, and nothing `ready` read knew of a
//! finding.
//!
//! The harness keeps a change's rounds in `review/runs/CHANGE.json` and
//! the findings they filed in `review/findings/CHANGE.json`. What was
//! decided of each is in `review/decisions/PROVIDER/REPOSITORY/ID.json`,
//! named from the change the rounds file gives, a slash in a part
//! written as a tilde: an entry for each finding settled, promoted,
//! dismissed or queued as a fix.
//!
//! A change's file counts for a head two ways. It is the file of the
//! pull request the head's branch is, so a finding stands through each
//! push and rebase of that pull request: round 1 of #8141 found that a
//! push with no new round let one go. Or one of its rounds was asked of
//! the commit itself, which is all that tells a range nobody proposed.
//! Then every critical finding of that file counts until it is decided.
//! A stack round names each head of its stack, so a stack is held as
//! one: a finding of any change in it holds each of those heads.
//!
//! Only this machine's rounds are read, since a mirror of another
//! machine's carries no findings, and only when `ready` is asked: a
//! finding filed after a head boarded the train doesn't take it off.
//!
//! What can't be read is said, and holds where reading it could have
//! held. A rounds or findings file that can't be read, or isn't the
//! shape the harness writes, tells of no finding, so it holds nothing
//! and doesn't let go what the others hold. Decisions that can't be
//! read leave each critical finding of their change standing, and so
//! does GitHub failing to say which pull request the head is, since
//! either may hide a finding nobody decided: rounds -000082 and -000086
//! found both let a head merge on a line nobody need read.

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// A finding marked critical that nobody has decided.
#[derive(Debug, PartialEq, Eq)]
pub struct Standing {
    /// The change it was filed for, as the harness labels it.
    pub change: String,
    /// The round that filed it.
    pub round: String,
    /// Its number among the change's findings.
    pub finding: u64,
    /// What it says, in a line.
    pub subject: String,
}

/// What the rounds kept here say of a head.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The critical findings nobody has decided.
    pub standing: Vec<Standing>,
    /// Each record that couldn't be read, with what follows from it.
    pub unread: Vec<String>,
}

/// A pull request, by its repository as GitHub names it and its number.
pub type Pull<'a> = (&'a str, u64);

/// Why `ready` holds `commit` for a critical finding nobody decided,
/// when one stands among this machine's rounds: those of the pull
/// request the commit heads, or the tree's branch is, and those asked
/// of the commit. What can't be read is said here.
pub fn held(commit: &str) -> Option<String> {
    // A tree on no branch, as a gate's often is, answers nothing here.
    let branch = crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
    let pull = crate::train::numbered(&branch, commit);
    let (held, told) = judged(commit, pull, &super::seen::rounds_folder());
    for line in told {
        eprintln!("merge-net: {line}");
    }
    held
}

/// What `ready` says of `commit`, which GitHub answered is `pull`, by
/// the rounds kept under `rounds`: why it is held, when it is, and each
/// line to tell whoever asked. GitHub failing to answer holds it, since
/// the findings of its pull request can't then be found.
fn judged(
    commit: &str,
    pull: Result<Option<(String, u64)>, String>,
    rounds: &Path,
) -> (Option<String>, Vec<String>) {
    let short = crate::short(commit);
    let pull = match pull {
        Ok(pull) => pull,
        Err(why) => {
            let said = format!(
                "GitHub couldn't say which pull request {short} is ({why}), so the review \
                 rounds kept for it can't be found and a critical finding nobody decided \
                 may stand: ask ready again once GitHub answers"
            );
            return (Some(said), Vec::new());
        }
    };
    let mut told = Vec::new();
    if pull.is_none() {
        told.push(format!(
            "no open pull request of ours is {short}'s, so only a round asked of that \
             commit is read for a critical finding"
        ));
    }
    let pull = pull.as_ref().map(|(slug, number)| (slug.as_str(), *number));
    let found = undecided(rounds, commit, pull);
    told.extend(found.unread);
    let held = (!found.standing.is_empty()).then(|| refusal(short, &found.standing));
    (held, told)
}

/// The critical findings nobody has decided, of each change kept under
/// `rounds` that is `pull`'s or has a round asked of `commit`.
pub fn undecided(rounds: &Path, commit: &str, pull: Option<Pull>) -> Found {
    let mut found = Found::default();
    let files = match fs::read_dir(rounds) {
        Ok(files) => files,
        // No round was ever asked here, so none filed a finding.
        Err(error) if error.kind() == ErrorKind::NotFound => return found,
        Err(error) => {
            found.unread.push(format!(
                "the review rounds at {} can't be listed ({error}), so they hold nothing",
                rounds.display()
            ));
            return found;
        }
    };
    for file in files.flatten() {
        let path = file.path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                found.unread.push(format!(
                    "{} can't be read ({error}), so it holds nothing",
                    path.display()
                ));
                continue;
            }
        };
        let change = match counted(&text, commit, pull) {
            Ok(Some(change)) => change,
            Ok(None) => continue,
            Err(why) => {
                found
                    .unread
                    .push(format!("{} {why}, so it holds nothing", path.display()));
                continue;
            }
        };
        let findings = rounds.with_file_name("findings").join(file.file_name());
        standing_of(
            &change,
            &findings,
            &rounds.with_file_name("decisions"),
            &mut found,
        );
    }
    found
        .standing
        .sort_by(|a, b| (&a.change, a.finding).cmp(&(&b.change, b.finding)));
    found.unread.sort();
    found
}

/// The change the rounds file `text` is of, when it counts for `commit`:
/// it is `pull`'s, or one of its rounds was asked of the commit,
/// collected or not. `Err` says how the file isn't one the harness
/// writes, which names its change and lists its rounds.
fn counted(text: &str, commit: &str, pull: Option<Pull>) -> Result<Option<Value>, String> {
    let kept = serde_json::from_str::<Value>(text)
        .ok()
        .filter(|kept| kept["change"].is_object() && kept["runs"].is_array())
        .ok_or("isn't a change's rounds as the harness keeps them")?;
    let change = &kept["change"];
    let of_pull = pull.is_some_and(|(repository, number)| {
        change["provider"].as_str() == Some("github")
            && change["id"].as_str() == Some(number.to_string().as_str())
            && change["repo"]["key"]
                .as_str()
                .and_then(|key| key.strip_prefix("github:"))
                .is_some_and(|named| named.eq_ignore_ascii_case(repository))
    });
    let asked = || {
        kept["runs"].as_array().is_some_and(|rounds| {
            rounds.iter().any(|round| {
                round["witness"].as_str() == Some(commit)
                    || round["witnesses"]
                        .as_array()
                        .is_some_and(|all| all.iter().any(|one| one.as_str() == Some(commit)))
            })
        })
    };
    Ok((of_pull || asked()).then(|| change.clone()))
}

/// Adds to `found` the undecided critical findings of `change`, whose
/// findings the harness keeps in `findings` and whose decisions under
/// `decisions`, and what of the two can't be read. Findings that can't
/// be read tell of none; decisions that can't leave each critical one
/// standing, since any of them may be undecided.
fn standing_of(change: &Value, findings: &Path, decisions: &Path, found: &mut Found) {
    let label = change["label"].as_str().unwrap_or("a change");
    let list = match listed(findings) {
        Ok(list) => list,
        Err(why) => return found.unread.push(format!("{why}, so it holds nothing")),
    };
    let critical: Vec<(u64, &Value)> = list
        .iter()
        .filter(|finding| finding["severity"].as_str() == Some("critical"))
        .filter_map(|finding| {
            let id = finding["id"].as_u64();
            if id.is_none() {
                found.unread.push(format!(
                    "{} marks a finding critical under no number, which nothing can \
                     decide, so it holds nothing",
                    findings.display()
                ));
            }
            Some((id?, finding))
        })
        .collect();
    if critical.is_empty() {
        return;
    }
    let decided = decided(change, decisions).unwrap_or_else(|why| {
        found.unread.push(format!(
            "{why}, so each critical finding of {label} stands: mend or remove that \
             file and decide them again"
        ));
        HashSet::new()
    });
    for (id, finding) in critical {
        if decided.contains(&id) {
            continue;
        }
        found.standing.push(Standing {
            change: label.to_owned(),
            round: finding["origin"]["runId"]
                .as_str()
                .unwrap_or("a round")
                .to_owned(),
            finding: id,
            subject: line_of(finding["subject"].as_str().unwrap_or_default()),
        });
    }
}

/// The findings the harness keeps in `file`, none for a change it has
/// no file for, since none was filed, or why they can't be read.
fn listed(file: &Path) -> Result<Vec<Value>, String> {
    let Some(text) = kept(file)? else {
        return Ok(Vec::new());
    };
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|kept| {
            // The file holds them under `findings`, or, as older ones
            // do, is the list itself.
            kept["findings"].as_array().or(kept.as_array()).cloned()
        })
        .ok_or_else(|| format!("{} isn't a list of findings", file.display()))
}

/// The findings of `change` a decision settles, read from where the
/// harness keeps them under `decisions`: its provider, its repository's
/// key and its id, each one folder or file name. A change with nothing
/// decided has no file.
fn decided(change: &Value, decisions: &Path) -> Result<HashSet<u64>, String> {
    let part = |value: &Value| Some(value.as_str()?.replace(['/', '\\'], "~"));
    let file: Option<PathBuf> = (|| {
        Some(
            decisions
                .join(part(&change["provider"])?)
                .join(part(&change["repo"]["key"])?)
                .join(format!("{}.json", part(&change["id"])?)),
        )
    })();
    let Some(file) = file else {
        return Err("a rounds file names no change to find decisions by".to_owned());
    };
    let Some(text) = kept(&file)? else {
        return Ok(HashSet::new());
    };
    let list = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|kept| kept.as_array().cloned())
        .ok_or_else(|| format!("{} isn't a list of decisions", file.display()))?;
    Ok(list
        .iter()
        .filter_map(|decision| decision["findingId"].as_u64())
        .collect())
}

/// What the harness kept in `file`, none where it kept no file, or why
/// it can't be read.
fn kept(file: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{} can't be read ({error})", file.display())),
    }
}

/// How much of a finding's subject a refusal says.
const SUBJECT: usize = 160;

/// A reviewer's `subject` as one line of at most [`SUBJECT`] characters
/// with none that steers a terminal: it is a model's words, said beside
/// merge-net's own.
fn line_of(subject: &str) -> String {
    let line = subject.lines().next().unwrap_or_default();
    line.chars()
        .filter(|character| !character.is_control())
        .take(SUBJECT)
        .collect()
}

/// What `ready` says of `commit` while `standing` findings are
/// undecided: each by its number, round and change, and what decides
/// one.
pub fn refusal(short: &str, standing: &[Standing]) -> String {
    let each: Vec<String> = standing
        .iter()
        .map(|one| {
            format!(
                "F{} of {} on {}: {}",
                one.finding, one.round, one.change, one.subject
            )
        })
        .collect();
    format!(
        "{} finding{} a review round marked critical stand{} undecided for the change at \
         {short}: {}. A critical finding is decided by the change's owner before the merge \
         rather than landing as the next change: mend it or answer it, record that with \
         review_draft decide on this machine, and ask ready again",
        standing.len(),
        if standing.len() == 1 { "" } else { "s" },
        if standing.len() == 1 { "s" } else { "" },
        each.join("; ")
    )
}

#[cfg(test)]
mod tests {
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
                unread: Vec::new(),
            },
            "a critical finding raised at an earlier head of the change, undecided, didn't \
             stand, a medium one did, or its subject ran past its first line"
        );
        let said = refusal("aaaaaaaaaaaa", &found.standing);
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
        // A critical finding with no number to decide it by.
        keep(&root, "runs", "pr-11", &rounds_of("11", &asked));
        keep(
            &root,
            "findings",
            "pr-11",
            &json!([{"severity": "critical", "subject": "unnumbered"}]),
        );
        let found = undecided(&rounds, HEAD, None);
        assert_eq!(
            found
                .standing
                .iter()
                .map(|one| one.change.as_str())
                .collect::<Vec<_>>(),
            ["owner/name#5", "owner/name#8"],
            "a record that couldn't be read let go a finding another change holds, \
             decisions that couldn't be read let their change's go, or a file telling of \
             no finding held one"
        );
        for part in [
            "pr-0.json can't be read",
            "pr-6.json isn't a list of findings, so it holds nothing",
            "8.json isn't a list of decisions, so each critical finding of owner/name#8 stands",
            "pr-9.json isn't a change's rounds as the harness keeps them",
            "pr-10.json isn't a change's rounds as the harness keeps them",
            "pr-11.json marks a finding critical under no number",
        ] {
            assert!(
                found.unread.iter().any(|why| why.contains(part)),
                "nothing said {part:?}: {:?}",
                found.unread
            );
        }
        assert_eq!(
            found.unread.len(),
            6,
            "more or fewer records were said unread than the six that are"
        );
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
            format!("GitHub couldn't say which pull request {short} is (gh: timed out)"),
            "ask ready again once GitHub answers".to_owned(),
        ] {
            assert!(said.contains(&part), "the refusal lacks {part:?}: {said}");
        }
        assert_eq!(told, Vec::<String>::new(), "a held head was told more");
        let (held, told) = judged(PUSHED, Ok(None), &rounds);
        assert_eq!(held, None, "a head that is no pull request's was held");
        assert!(
            told.len() == 1
                && told[0].contains(&format!("no open pull request of ours is {short}'s")),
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
}
