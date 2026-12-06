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
//! But for a train that yielded to a run said in another checkout,
//! whose riders may have waited hours aboard: it asks of each again
//! before its next cut (`held_as`), by the pull request its turn
//! holds, and one held falls.
//!
//! What can't be read is said, and holds where reading it could have
//! held. A rounds file that can't be read, or names no change, tells
//! of no change to hold a head for, so it holds nothing and doesn't let
//! go what the others hold. Once a change counts for the head, its
//! findings or its decisions failing to read hold the head, in the
//! refusal's own words, and so does failing to learn which pull request
//! the head is, since each may hide a finding nobody decided: rounds
//! -000082, -000086 and -000089 found each let a head merge on a line
//! nobody need read.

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
    /// Each record of a change that counts for the head that couldn't
    /// be read, which holds the head, with the way out.
    pub blind: Vec<String>,
    /// Each record that couldn't be read and holds nothing, with why.
    pub unread: Vec<String>,
}

impl Found {
    /// Whether this holds the head it was read for.
    fn holds(&self) -> bool {
        !self.standing.is_empty() || !self.blind.is_empty()
    }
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

/// Where this machine keeps its review rounds, for the train, which
/// reads them as it asks of a rider again.
pub fn rounds() -> PathBuf {
    super::seen::rounds_folder()
}

/// What the rounds say of a rider its train asks of again: nothing
/// holds it, or why a critical finding nobody decided does, or, as
/// the error, why what a round kept for it can't be read, so nothing
/// can say which.
pub type Aboard = Result<Option<String>, String>;

/// As `held`, of `commit` as the head of `pull`, by the rounds kept
/// under `rounds`, with each line to tell: what the train asks of a
/// rider, whose pull request its turn already holds. Neither git nor
/// GitHub is asked, as the train's unit runs in no checkout.
///
/// A finding that stands holds the rider, and a record of its change
/// that can't be read is the error: at `ready` that costs asking once
/// more, and a rider that fell for it had been barred at its head
/// for a file a round was still writing. A folder that isn't there
/// holds nothing, as on a machine that never asked a round, and is
/// told: the unit reads the folder its own environment names, which
/// a `ready` asked from another shell may not share.
pub fn held_as(commit: &str, pull: Pull, rounds: &Path) -> (Aboard, Vec<String>) {
    let short = crate::short(commit);
    let found = undecided(rounds, commit, Some(pull));
    let aboard = if !found.standing.is_empty() {
        Ok(Some(refusal(short, &found)))
    } else if found.blind.is_empty() {
        Ok(None)
    } else {
        Err(found.blind.join("; "))
    };
    let mut told = found.unread;
    if !rounds.exists() {
        told.push(format!(
            "the review rounds at {} aren't there, so no round holds {short}: the train \
             asks by the folder its unit's environment names, which a ready asked from \
             another shell may not share",
            rounds.display()
        ));
    }
    (aboard, told)
}

/// What `ready` says of `commit`, which GitHub answered is `pull`, by
/// the rounds kept under `rounds`: why it is held, when it is, and each
/// line to tell whoever asked. Failing to learn its pull request holds
/// it, since that one's findings can't then be found: `pull`'s `Err`
/// may be GitHub's or this machine's, as a `gh` that isn't logged in.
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
                "which pull request {short} is couldn't be learnt ({why}), so the review \
                 rounds kept for it can't be found and a critical finding nobody decided \
                 may stand: ask ready again once that is mended, or GitHub answers"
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
    let held = found.holds().then(|| refusal(short, &found));
    told.extend(found.unread);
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
    found.blind.sort();
    found.unread.sort();
    found
}

/// The change the rounds file `text` is of, when it counts for `commit`:
/// it is `pull`'s, or one of its rounds was asked of the commit,
/// collected or not. `Err` says how the file isn't one the harness
/// writes, which names its change and lists its rounds. A pull
/// request's file counts by its change alone: round -000089 found that
/// asking a list of rounds of it too let its findings go.
fn counted(text: &str, commit: &str, pull: Option<Pull>) -> Result<Option<Value>, String> {
    let kept = serde_json::from_str::<Value>(text)
        .ok()
        .filter(|kept| kept["change"].is_object())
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
    if of_pull {
        return Ok(Some(change.clone()));
    }
    let rounds = kept["runs"]
        .as_array()
        .ok_or("lists no rounds as the harness keeps them")?;
    let asked = rounds.iter().any(|round| {
        round["witness"].as_str() == Some(commit)
            || round["witnesses"]
                .as_array()
                .is_some_and(|all| all.iter().any(|one| one.as_str() == Some(commit)))
    });
    Ok(asked.then(|| change.clone()))
}

/// Adds to `found` the undecided critical findings of `change`, whose
/// findings the harness keeps in `findings` and whose decisions under
/// `decisions`, and what of the two can't be read. Either failing to
/// read holds the head: findings may hide a critical one, and decisions
/// leave each critical one in doubt, named as that rather than as
/// undecided, since any may have been decided.
fn standing_of(change: &Value, findings: &Path, decisions: &Path, found: &mut Found) {
    let label = change["label"].as_str().unwrap_or("a change");
    let list = match listed(findings) {
        Ok(list) => list,
        Err(why) => {
            return found.blind.push(format!(
                "{why}, so a critical finding of {label} nobody decided may stand: ask \
                 ready again once it reads, and if it never does mend that file keeping \
                 each finding in it, since one emptied or removed hides them"
            ));
        }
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
    let Some(file) = decisions_of(change, decisions) else {
        // Nothing could decide these, as nothing can one with no number.
        return found.unread.push(format!(
            "the rounds of {label} name no provider, repository and id to find its \
             decisions by, so its critical findings can't be decided and hold nothing"
        ));
    };
    let decided = match decided(&file) {
        Ok(decided) => decided,
        Err(why) => {
            let each: Vec<String> = critical.iter().map(|(id, _)| format!("F{id}")).collect();
            return found.blind.push(format!(
                "{why}, so {} of {label}, marked critical, can't be told decided: ask \
                 ready again once it reads, and if it never does move that file aside \
                 and decide each again",
                each.join(", ")
            ));
        }
    };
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

/// Where the harness keeps what was decided of `change`'s findings
/// under `decisions`: its provider, its repository's key and its id,
/// each one folder or file name. None when the change lacks one.
fn decisions_of(change: &Value, decisions: &Path) -> Option<PathBuf> {
    let part = |value: &Value| Some(value.as_str()?.replace(['/', '\\'], "~"));
    Some(
        decisions
            .join(part(&change["provider"])?)
            .join(part(&change["repo"]["key"])?)
            .join(format!("{}.json", part(&change["id"])?)),
    )
}

/// The findings a decision kept in `file` settles. A change with
/// nothing decided has no file.
fn decided(file: &Path) -> Result<HashSet<u64>, String> {
    let Some(text) = kept(file)? else {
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

/// What `ready` says of `commit` while `found` holds it: each
/// undecided finding by its number, round and change, with what
/// decides one, and each record that couldn't be read, with its way
/// out. Both are said here, since a refusal is the one line a lane
/// acts on.
pub fn refusal(short: &str, found: &Found) -> String {
    let standing = &found.standing;
    let each: Vec<String> = standing
        .iter()
        .map(|one| {
            format!(
                "F{} of {} on {}: {}",
                one.finding, one.round, one.change, one.subject
            )
        })
        .collect();
    let mut said = Vec::new();
    if !standing.is_empty() {
        said.push(format!(
            "{} finding{} a review round marked critical stand{} undecided for the change \
             at {short}: {}. A critical finding is decided by the change's owner before \
             the merge rather than landing as the next change: mend it or answer it, \
             record that with review_draft decide on this machine, and ask ready again",
            standing.len(),
            if standing.len() == 1 { "" } else { "s" },
            if standing.len() == 1 { "s" } else { "" },
            each.join("; ")
        ));
    }
    if !found.blind.is_empty() {
        said.push(format!(
            "What a review round kept for the change at {short} can't be read, which \
             holds it: {}",
            found.blind.join("; ")
        ));
    }
    said.join(". ")
}

#[cfg(test)]
pub(crate) mod tests;
