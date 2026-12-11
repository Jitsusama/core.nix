//! A folder that lands by a gate of its own, and what the net owes it.
//!
//! Mycelium's crate lives under `mycelium/` once it is brought into this
//! repository, and a head that moves it lands by that crate's own gate.
//! The net can't read that gate's pass: it is kept on the room that
//! built it, and nothing on origin says it by commit. So where a merge
//! since the round's base moved a path under the folder, the net calls
//! the new main good only once it holds itself, at that main, a pass of
//! each check the folder's list names (`mycelium-gate.txt`). The list is
//! read at the base the folder was first seen moved from, so a change
//! can't thin the list that judges it.
//!
//! A listed check the head doesn't have, or that no longer evaluates
//! there, is a refusal said with its name. None goes on behind the
//! round, and no quarantine entry excuses one. What is owed is kept
//! until a head passes it all (`state/owing.rs`), since a refused head
//! is the next round's base all the same.
//!
//! The net reads nothing of what else that gate asks before a merge,
//! its red-first cases and its keepers' yeses: those are said by no
//! commit, and stay the gate's.

use serde_json::json;

use super::{Changed, Outcome, World, pr_of};
use crate::state::{State, now, short};

/// The folder that lands by its own gate.
pub const FOLDER: &str = "mycelium/";

/// The list of the checks the net owes that gate, in the repository.
pub const LIST: &str = "tools/merge-net/mycelium-gate.txt";

/// What a round owes the folder's gate.
#[derive(Debug, Default)]
pub(super) struct Due {
    /// The base whose list names it, none where nothing is owed.
    since: Option<String>,
    /// The listed checks the head has, which the round runs itself.
    checks: Vec<String>,
    /// The listed checks the head lacks, or can't evaluate.
    absent: Vec<String>,
}

impl Due {
    /// Whether `check` is one the round owes, so it runs in the round
    /// and nothing excuses it.
    pub(super) fn names(&self, check: &str) -> bool {
        self.checks.iter().any(|owed| owed == check)
    }

    /// `tests` with the owed checks the head has, each once.
    pub(super) fn beside(&self, mut tests: Vec<String>) -> Vec<String> {
        for check in &self.checks {
            if !tests.contains(check) {
                tests.push(check.clone());
            }
        }
        tests
    }
}

/// The checks a list names: one a line, a `#` beginning a comment.
fn named(list: &str) -> Vec<String> {
    list.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// What the round comparing `base` with `head` owes the folder's gate:
/// nothing where no merge since a head passed it all moved the folder.
/// A base that holds no list owes nothing, and says so.
pub(super) fn owed(
    world: &dyn World,
    state: &State,
    changed: &Changed,
    (base, head): (&str, &str),
) -> Result<Due, String> {
    let since = match state.gate_owed() {
        Some(since) => since,
        None if world.moved_under(base, head, FOLDER)? => base.to_owned(),
        None => return Ok(Due::default()),
    };
    let Some(list) = world.text_at(&since, LIST)? else {
        state.say(&format!(
            "{FOLDER} moved since {}, which holds no {LIST}, so the net owes its gate nothing \
             at {}",
            short(&since),
            short(head)
        ));
        state.gate_passed()?;
        return Ok(Due::default());
    };
    if state.gate_owed().is_none() {
        state.owe_gate(&since)?;
    }
    let mut owed = Due {
        since: Some(since),
        ..Due::default()
    };
    for check in named(&list) {
        let there = changed.moved.contains(&check)
            || (!changed.broken.contains(&check) && world.has_check(head, &check)?);
        if there {
            owed.checks.push(check);
        } else {
            owed.absent.push(check);
        }
    }
    Ok(owed)
}

/// Whether `check` is owed to the folder's gate now, as the state keeps
/// it: a failed run of such a check is excused by no quarantine entry.
/// A list git fails to read while the gate is owed excuses none.
pub(super) fn owes(world: &dyn World, state: &State, check: &str) -> bool {
    let Some(since) = state.gate_owed() else {
        return false;
    };
    match world.text_at(&since, LIST) {
        Ok(Some(list)) => named(&list).iter().any(|owed| owed == check),
        Ok(None) => false,
        Err(_) => true,
    }
}

/// Settle what the round at `head` owed, by how each test it ran ended:
/// whether the head is refused for a listed check it lacks or that gave
/// no result. Where every owed check passed there, nothing is owed any
/// more; a pass after a failure is a pass, as it is for the round. One
/// that failed fails the round as any test does.
pub(super) fn settle(
    world: &dyn World,
    state: &State,
    owed: &Due,
    head: &str,
    ended: &[(&String, Outcome)],
) -> Result<bool, String> {
    let Some(since) = &owed.since else {
        return Ok(false);
    };
    let ended_as = |check: &String| {
        let ran = ended.iter().find(|(test, _)| *test == check);
        ran.map(|(_, outcome)| *outcome)
    };
    let unrun = owed.checks.iter().filter(|check| ended_as(check).is_none());
    let lacking: Vec<&str> = owed
        .absent
        .iter()
        .chain(unrun)
        .map(String::as_str)
        .collect();
    if lacking.is_empty() {
        let passed =
            |check: &String| matches!(ended_as(check), Some(Outcome::Passed | Outcome::Flaky));
        if owed.checks.iter().all(passed) {
            state.say(&format!(
                "{} passed each of the {} checks {FOLDER}'s gate was owed since {}",
                short(head),
                owed.checks.len(),
                short(since)
            ));
            state.gate_passed()?;
        }
        return Ok(false);
    }
    state.say(&format!(
        "refusing to call {} good: {FOLDER} moved since {}, whose {LIST} names checks {} \
         doesn't have, can't evaluate or gave no result of: {}",
        short(head),
        short(since),
        short(head),
        lacking.join(", ")
    ));
    state.find(&json!({
        "kind": "gate-unpassed",
        "test": lacking.join(" "),
        "commit": head,
        "since": since,
        "owner_pr": pr_of(&world.subject(head)),
        "at": now(),
    }))?;
    Ok(true)
}
