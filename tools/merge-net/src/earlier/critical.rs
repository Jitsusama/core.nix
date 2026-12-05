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
//! dismissed or queued as a fix. A change
//! counts when one of its rounds was asked of the commit being merged,
//! and then every critical finding of the change counts, since one
//! raised at an earlier head stands until it is decided, whatever was
//! pushed since. Only this machine's rounds are read: a mirror of
//! another machine's rounds carries no findings.

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// A finding marked critical that nobody has decided.
#[derive(Debug, PartialEq, Eq)]
pub struct Standing {
    /// The round that filed it.
    pub round: String,
    /// Its number among the change's findings.
    pub finding: u64,
    /// What it says, in a line.
    pub subject: String,
}

/// Why `ready` holds `commit` for a critical finding nobody decided,
/// when one stands among this machine's rounds. Rounds that can't be
/// read hold nothing, and that is said: the round is beside the gate,
/// and a head isn't refused over a record that won't read.
pub fn held(commit: &str) -> Option<String> {
    let short = crate::short(commit);
    match undecided(&super::seen::rounds_folder(), commit) {
        Ok(standing) if standing.is_empty() => None,
        Ok(standing) => Some(refusal(short, &standing)),
        Err(why) => {
            eprintln!(
                "merge-net: {why}, so no critical finding can be shown standing at {short} \
                 and none holds it"
            );
            None
        }
    }
}

/// The critical findings nobody has decided, of each change a round
/// kept under `rounds` was asked of `commit` for, or why they can't be
/// told.
pub fn undecided(rounds: &Path, commit: &str) -> Result<Vec<Standing>, String> {
    let files = match fs::read_dir(rounds) {
        Ok(files) => files,
        // No round was ever asked here, so none filed a finding.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the review rounds at {} can't be read ({error})",
                rounds.display()
            ));
        }
    };
    let mut standing = Vec::new();
    for file in files.flatten() {
        let path = file.path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("{} can't be read ({error})", path.display()))?;
        let Some(change) = asked_of(&text, commit) else {
            continue;
        };
        let findings = kept(&rounds.with_file_name("findings").join(file.file_name()))?;
        let decisions = decisions_of(&rounds.with_file_name("decisions"), &change)
            .ok_or_else(|| format!("{} names no change to find decisions by", path.display()))?;
        standing.extend(standing_in(&findings, &kept(&decisions)?));
    }
    standing.sort_by(|a, b| (&a.round, a.finding).cmp(&(&b.round, b.finding)));
    Ok(standing)
}

/// What the harness kept in `file`, or nothing where it kept none: a
/// change no finding was filed for has no findings file, and one with
/// nothing decided has no decisions file.
fn kept(file: &Path) -> Result<String, String> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("{} can't be read ({error})", file.display())),
    }
}

/// The change the rounds file `text` is of, when one of its rounds was
/// asked of `commit`, collected or not: a round still open at the head
/// has read nothing yet, but the change's earlier findings are the same
/// change's.
fn asked_of(text: &str, commit: &str) -> Option<Value> {
    let kept = serde_json::from_str::<Value>(text).ok()?;
    kept["runs"]
        .as_array()?
        .iter()
        .any(|round| {
            round["witness"].as_str() == Some(commit)
                || round["witnesses"]
                    .as_array()
                    .is_some_and(|all| all.iter().any(|one| one.as_str() == Some(commit)))
        })
        .then(|| kept["change"].clone())
}

/// Where under `decisions` the harness keeps what was decided of
/// `change`, as a rounds file names it: its provider, its repository's
/// key and its id, each one folder or file name.
fn decisions_of(decisions: &Path, change: &Value) -> Option<PathBuf> {
    let part = |value: &Value| Some(value.as_str()?.replace(['/', '\\'], "~"));
    Some(
        decisions
            .join(part(&change["provider"])?)
            .join(part(&change["repo"]["key"])?)
            .join(format!("{}.json", part(&change["id"])?)),
    )
}

/// The findings marked critical in a change's `findings` that its
/// `decisions` settle none of. The findings file holds them under
/// `findings`, or, as older ones do, is the list itself.
fn standing_in(findings: &str, decisions: &str) -> Vec<Standing> {
    let decided: HashSet<u64> = serde_json::from_str::<Value>(decisions)
        .ok()
        .and_then(|decisions| decisions.as_array().cloned())
        .into_iter()
        .flatten()
        .filter_map(|decision| decision["findingId"].as_u64())
        .collect();
    let Ok(findings) = serde_json::from_str::<Value>(findings) else {
        return Vec::new();
    };
    let list = findings["findings"].as_array().or(findings.as_array());
    list.into_iter()
        .flatten()
        .filter(|finding| finding["severity"].as_str() == Some("critical"))
        .filter_map(|finding| {
            let id = finding["id"].as_u64()?;
            (!decided.contains(&id)).then(|| Standing {
                round: finding["origin"]["runId"]
                    .as_str()
                    .unwrap_or("a round")
                    .to_owned(),
                finding: id,
                subject: finding["subject"].as_str().unwrap_or_default().to_owned(),
            })
        })
        .collect()
}

/// What `ready` says of `commit` while `standing` findings are
/// undecided: each by its number and round, and what decides one.
pub fn refusal(short: &str, standing: &[Standing]) -> String {
    let each: Vec<String> = standing
        .iter()
        .map(|one| format!("F{} of {}: {}", one.finding, one.round, one.subject))
        .collect();
    format!(
        "{} finding{} a review round marked critical stand{} undecided for the change at \
         {short}: {}. A critical finding is decided by the change's owner before the merge \
         rather than landing as the next change: mend it or answer it, record that with \
         review_draft decide on this machine, and merge again",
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

    /// A review state folder under the tests' temporary one, cleared.
    fn state(name: &str) -> std::path::PathBuf {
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
            "change": {"provider": "github", "repo": {"key": "github:owner/name"}, "id": id},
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
            "subject": format!("subject {id}"),
            "origin": {"runId": "council-1"},
        })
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
        let standing = undecided(&rounds, HEAD).expect("the rounds weren't read");
        assert_eq!(
            standing,
            vec![Standing {
                round: "council-1".to_owned(),
                finding: 2,
                subject: "subject 2".to_owned(),
            }],
            "a critical finding raised at an earlier head of the change, undecided, didn't \
             stand, or a medium one did"
        );
        let said = refusal("aaaaaaaaaaaa", &standing);
        for part in [
            "1 finding a review round marked critical stands undecided",
            "F2 of council-1: subject 2",
            "review_draft decide",
        ] {
            assert!(said.contains(part), "the refusal lacks {part:?}: {said}");
        }
        // Another change's decision of a finding numbered the same settles
        // nothing here.
        decide(&root, "7", &json!([{"findingId": 2, "verdict": "dismiss"}]));
        assert_eq!(
            undecided(&rounds, HEAD).map(|standing| standing.len()),
            Ok(1),
            "another change's decision settled this one's critical finding"
        );
        decide(
            &root,
            "1",
            &json!([{"findingId": 2, "verdict": "fix", "decidedAt": "2026-12-05T03:00:00Z"}]),
        );
        assert_eq!(
            undecided(&rounds, HEAD),
            Ok(Vec::new()),
            "a critical finding stood after it was decided"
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
            undecided(&rounds, HEAD),
            Ok(Vec::new()),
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
            undecided(&rounds, HEAD).map(|standing| standing.len()),
            Ok(1),
            "a critical finding of a change a stack round was asked of the head for didn't stand"
        );
        assert_eq!(
            undecided(&root.join("no-rounds"), HEAD),
            Ok(Vec::new()),
            "a machine no round was asked on held a head"
        );
        fs::remove_dir_all(&root).expect("the folder wasn't cleared");
    }
}
