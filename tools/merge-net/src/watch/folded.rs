//! A folder that lands by a gate of its own, and what the net owes it.
//!
//! Mycelium's crate lives under `mycelium/` once it is brought into this
//! repository, and a head that moves it lands by that crate's own gate.
//! The net can't read that gate's pass: it is kept on the room that
//! built it, and nothing on origin says it by commit. So where a merge
//! since the round's base moved a path under the folder, the net calls
//! the new main good only once it holds itself, at that main, a pass of
//! each check the folder's list names (`mycelium-gate.txt`). The list is
//! read at the round's base, the last main the net called good, so a
//! change can't thin the list that judges it.
//!
//! Each such folder is a row of `FOLDERS`, with a list of its own, and
//! each is judged alone: a round owes a folder's gate only where that
//! folder moved, by that folder's list, and says each by its folder's
//! name. A round that moved two owes both, and is good only past both.
//!
//! A listed check the head doesn't have, or that no longer evaluates
//! there, is a refusal said with its name. None goes on behind the
//! round, and no quarantine entry excuses one, whole or by subtest.
//!
//! A main refused so is not the next round's base, as a main that
//! failed a test is: the base stays the last good main, so the next
//! main is held to the same list, and one that puts the folder back as
//! the base held it owes nothing. Nothing is kept between rounds.
//!
//! The net reads nothing of what else that gate asks before a merge,
//! its red-first cases and its keepers' yeses: those are said by no
//! commit, and stay the gate's.

use serde_json::json;

use super::{Changed, Outcome, World, pr_of};
use crate::state::{State, now, short};

/// A folder that lands by its own gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Its path from the repository's top, ending in a slash.
    pub folder: &'static str,
    /// The list of the checks the net owes its gate, in the repository.
    pub list: &'static str,
}

/// The folders that land by their own gates, a row each.
pub const FOLDERS: &[Folder] = &[
    Folder {
        folder: "mycelium/",
        list: "tools/merge-net/mycelium-gate.txt",
    },
    Folder {
        folder: "harness/",
        list: "tools/merge-net/harness-gate.txt",
    },
];

/// What a round owes one folder's gate.
#[derive(Debug)]
struct Due {
    /// The folder that moved, and its list.
    of: Folder,
    /// The base whose list names it.
    since: String,
    /// The listed checks the head has, which the round runs itself.
    checks: Vec<String>,
    /// The listed names the head has no check of, or can't evaluate.
    absent: Vec<String>,
}

/// What a round owes the gates of the folders that moved, one for each
/// that owes anything.
#[derive(Debug, Default)]
pub(super) struct Owed(Vec<Due>);

impl Owed {
    /// Whether `check` is one the round owes, so it runs in the round
    /// and no quarantine entry excuses it.
    pub(super) fn names(&self, check: &str) -> bool {
        self.checks().any(|owed| owed == check)
    }

    /// `tests` with the owed checks the head has, each once.
    pub(super) fn beside(&self, mut tests: Vec<String>) -> Vec<String> {
        for check in self.checks() {
            if !tests.contains(check) {
                tests.push(check.clone());
            }
        }
        tests
    }

    /// Each check owed to any folder's gate, as often as it is listed.
    fn checks(&self) -> impl Iterator<Item = &String> {
        self.0.iter().flat_map(|due| &due.checks)
    }
}

/// How a round stands with the folder's gate once its tests ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gate {
    /// Nothing was owed, or each owed check passed: the head may be the
    /// next round's base.
    Passed,
    /// An owed check was taken by no builder yet, and none is refused:
    /// the head is no base until that check has run.
    Waiting,
    /// An owed check is no pass, which fails the round and keeps its
    /// base.
    Refused,
}

impl Gate {
    /// The base the next round compares main with, once a round that
    /// compared `base` with `head` failed: the head, as after any test
    /// that failed, but where the gate isn't passed. There the base
    /// stays the last good main, whose list judges the next.
    pub(super) fn base_after<'a>(self, base: &'a str, head: &'a str) -> &'a str {
        if self.keeps_base() { base } else { head }
    }

    /// Whether a round that failed so keeps its base, so the next
    /// compares with that and not with the round's head.
    pub(super) fn keeps_base(self) -> bool {
        self != Self::Passed
    }

    /// How a round stands with two folders' gates, by how it stands
    /// with each: refused where either refuses, and waiting where one
    /// waits and neither refuses.
    fn with(self, other: Self) -> Self {
        match (self, other) {
            (Self::Refused, _) | (_, Self::Refused) => Self::Refused,
            (Self::Waiting, _) | (_, Self::Waiting) => Self::Waiting,
            (Self::Passed, Self::Passed) => Self::Passed,
        }
    }
}

/// The names a list holds: one a line, a `#` beginning a comment.
fn named(list: &str) -> Vec<String> {
    list.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether `name` is spelt as a check's is, so it can be asked of a
/// builder inside a Nix expression and name a log.
fn spelt_as_a_check(name: &str) -> bool {
    let fits = |letter: char| letter.is_ascii_alphanumeric() || "-_.".contains(letter);
    name.chars().all(fits)
}

/// What the round comparing `base` with `head` owes the gates of the
/// folders that moved between them, each by its own list.
pub(super) fn owed(
    world: &dyn World,
    state: &State,
    changed: &Changed,
    between: (&str, &str),
) -> Result<Owed, String> {
    let mut dues = Vec::new();
    for folder in FOLDERS {
        dues.extend(owed_to(*folder, world, state, changed, between)?);
    }
    Ok(Owed(dues))
}

/// What the round comparing `base` with `head` owes one folder's gate:
/// nothing where no file under the folder differs between them. A base
/// that holds no list, or one naming nothing, owes nothing, and says so.
fn owed_to(
    of: Folder,
    world: &dyn World,
    state: &State,
    changed: &Changed,
    (base, head): (&str, &str),
) -> Result<Option<Due>, String> {
    let Folder { folder, list } = of;
    if !world.moved_under(base, head, folder)? {
        return Ok(None);
    }
    let names = world.text_at(base, list)?.map(|list| named(&list));
    let Some(names) = names.filter(|names| !names.is_empty()) else {
        state.say(&format!(
            "{folder} moved since {}, whose {list} is absent or names no check, so the net \
             owes its gate nothing at {}",
            short(base),
            short(head)
        ));
        return Ok(None);
    };
    // One that moved is there; one that no longer evaluates isn't; the
    // rest are asked of a builder at once, since each ask alone is an
    // evaluation of its own.
    let moved = |name: &String| changed.moved.contains(name) && !changed.broken.contains(name);
    let asked: Vec<String> = names
        .iter()
        .filter(|name| spelt_as_a_check(name) && !moved(name) && !changed.broken.contains(name))
        .cloned()
        .collect();
    let lacks = if asked.is_empty() {
        Vec::new()
    } else {
        world.lacking(head, &asked)?
    };
    let there = |name: &String| moved(name) || (asked.contains(name) && !lacks.contains(name));
    let (checks, absent) = names.into_iter().partition(there);
    Ok(Some(Due {
        of,
        since: base.to_owned(),
        checks,
        absent,
    }))
}

/// Why an owed check that ended as `outcome` at `head` is no pass of
/// the folder's gate there, none where it is one. One the builder never
/// took says nothing yet, and is no pass.
fn unpassed(
    state: &State,
    head: &str,
    check: &str,
    outcome: Option<Outcome>,
) -> Option<&'static str> {
    match outcome {
        None => Some("gave no result"),
        Some(Outcome::Unsent) => Some("was taken by no builder yet"),
        Some(Outcome::Failed) => Some("failed"),
        Some(Outcome::Stalled) => Some("stalled"),
        Some(Outcome::Passed | Outcome::Flaky) if !state.excused_logs(head, check).is_empty() => {
            Some("failed in subtests a quarantine entry names, which excuses nothing owed")
        }
        Some(Outcome::Passed | Outcome::Flaky) => None,
    }
}

/// Settle what the round at `head` owed, by how each test it `ran` ended:
/// how it stands with every folder's gate, and so whether the head may
/// be the next round's base. Each folder is settled alone and said by
/// its own name.
pub(super) fn settle(
    world: &dyn World,
    state: &State,
    owed: &Owed,
    head: &str,
    ended: (&[String], &[Outcome]),
) -> Result<Gate, String> {
    let mut gate = Gate::Passed;
    for due in &owed.0 {
        gate = gate.with(settle_one(world, state, due, head, ended)?);
    }
    Ok(gate)
}

/// Settle what the round at `head` owed one folder's gate. Each owed
/// check that is no pass is said with its name and why, and is a
/// finding of its own, but one no builder took yet, which the round
/// tries again.
fn settle_one(
    world: &dyn World,
    state: &State,
    owed: &Due,
    head: &str,
    (ran, outcomes): (&[String], &[Outcome]),
) -> Result<Gate, String> {
    let Due {
        of: Folder { folder, list },
        since,
        ..
    } = owed;
    let ended_as = |check: &String| {
        let at = ran.iter().position(|test| test == check)?;
        outcomes.get(at).copied()
    };
    let absent = owed
        .absent
        .iter()
        .map(|name| (name, "is no check there, or doesn't evaluate", true));
    let ran = owed.checks.iter().filter_map(|check| {
        let outcome = ended_as(check);
        let why = unpassed(state, head, check, outcome)?;
        Some((check, why, outcome != Some(Outcome::Unsent)))
    });
    let wanting: Vec<(&String, &str, bool)> = absent.chain(ran).collect();
    if wanting.is_empty() {
        state.say(&format!(
            "{} passed each of the {} checks {folder}'s gate is owed by {}'s {list}",
            short(head),
            owed.checks.len(),
            short(since)
        ));
        return Ok(Gate::Passed);
    }
    let said: Vec<String> = wanting
        .iter()
        .map(|(check, why, _)| format!("{check} {why}"))
        .collect();
    state.say(&format!(
        "not calling {} good: {folder} moved since {}, whose {list} names checks with no \
         pass there: {}",
        short(head),
        short(since),
        said.join("; ")
    ));
    let owner = pr_of(&world.subject(head));
    let mut gate = Gate::Waiting;
    for (check, why, settled) in wanting {
        if settled {
            gate = Gate::Refused;
            state.find(&json!({
                "kind": "gate-unpassed",
                "test": check,
                "commit": head,
                "since": since,
                "why": why,
                "owner_pr": owner,
                "at": now(),
            }))?;
        }
    }
    Ok(gate)
}

#[cfg(test)]
mod tests {
    use super::Gate::{self, Passed, Refused, Waiting};
    use super::{Due, FOLDERS, Owed};

    /// What a round owes the gate of the folder in row `row`, by a list
    /// naming each of `checks`, all of which the head has.
    fn due(row: usize, checks: &str) -> Due {
        Due {
            of: FOLDERS[row],
            since: "s".to_owned(),
            checks: checks.split(' ').map(str::to_owned).collect(),
            absent: Vec::new(),
        }
    }

    #[test]
    fn a_check_two_lists_name_is_handed_to_the_round_once() {
        // The round gives each name it is handed a place among its
        // attempts, so one handed twice would take two and be met twice
        // as the round settles, for one check that runs once.
        let owed = Owed(vec![due(0, "gate-a gate-b"), due(1, "gate-b gate-c")]);
        assert_eq!(
            owed.beside(vec!["vm-a".to_owned(), "gate-a".to_owned()]),
            ["vm-a", "gate-a", "gate-b", "gate-c"],
            "the round wasn't handed its own tests and then each owed check once"
        );
    }

    #[test]
    fn two_gates_fold_to_the_worse_of_the_two_whichever_comes_first() {
        // Every pair, both ways round: a row that waits never hides one
        // that refuses, and a row that passed never hides either.
        let folds: [(Gate, Gate, Gate); 9] = [
            (Passed, Passed, Passed),
            (Passed, Waiting, Waiting),
            (Passed, Refused, Refused),
            (Waiting, Passed, Waiting),
            (Waiting, Waiting, Waiting),
            (Waiting, Refused, Refused),
            (Refused, Passed, Refused),
            (Refused, Waiting, Refused),
            (Refused, Refused, Refused),
        ];
        for (first, second, both) in folds {
            assert_eq!(
                first.with(second),
                both,
                "{first:?} with {second:?} didn't fold to {both:?}"
            );
        }
    }

    #[test]
    fn only_a_passed_gate_makes_the_head_the_next_base() {
        for (gate, next) in [(Passed, "head"), (Waiting, "base"), (Refused, "base")] {
            assert_eq!(
                gate.base_after("base", "head"),
                next,
                "a round whose gate {gate:?} didn't compare the next main with {next}"
            );
        }
    }
}
