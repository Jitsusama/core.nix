//! A folder that lands by a gate of its own, and what the net owes it.
//!
//! Mycelium's crate lives under `mycelium/` once it is brought into this
//! repository, and a head that moves it lands by that crate's own gate.
//! The net can't read that gate's pass: it is kept on the room that
//! built it, and nothing on origin says it by commit. So where a merge
//! since the round's base moved a path under the folder, the net calls
//! the new main good only once it holds itself, at that main, a pass of
//! each check the folder's list names (`mycelium-gate.txt`). The list is
//! read at the round's base, the main the round before ended at, so a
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
//! A main refused so is the next round's base all the same, as a main
//! that failed a test is, and hands on what it left unpassed: each
//! name with no pass, with the folder and the base whose list named
//! it (`Left`, kept by `handed.rs`). The next main owes those names
//! whatever its own base's list says, so a list thinned meanwhile
//! lets none of them go; and one that puts the folder back as that
//! base held it owes none of them. Until 18 December the base stayed
//! the last good main instead, and each round after a refusal ran
//! everything main had moved since it: on 17 December the round at
//! 0ba4c52a30ae ran some 470 checks across 104 merges so, for two
//! hours, while sessions merged onto a main no round had reached.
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

/// What a round that ended left unpassed of one folder's gate, which
/// the next round owes at its own head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Left {
    /// The folder's path, as its row of `FOLDERS` has it.
    pub folder: String,
    /// The base whose list named them.
    pub since: String,
    /// The names with no pass, a check the head had or not.
    pub names: Vec<String>,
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
/// folders that moved between them, each by its own list, and of what
/// the round before `handed` it unpassed. A name handed that the
/// folder's list at `base` holds too is owed by that list alone, so
/// it is said and found once.
pub(super) fn owed(
    world: &dyn World,
    state: &State,
    changed: &Changed,
    between: (&str, &str),
    handed: &[Left],
) -> Result<Owed, String> {
    let mut dues = Vec::new();
    for folder in FOLDERS {
        dues.extend(owed_to(*folder, world, state, changed, between)?);
    }
    let mut carried = Vec::new();
    for left in handed {
        let Some(mut due) = still_owed(left, world, changed, between.1)? else {
            continue;
        };
        let folder = due.of.folder;
        let relisted = |name: &String| {
            let holds = |fresh: &Due| fresh.checks.contains(name) || fresh.absent.contains(name);
            dues.iter()
                .any(|fresh| fresh.of.folder == folder && holds(fresh))
        };
        due.checks.retain(|name| !relisted(name));
        due.absent.retain(|name| !relisted(name));
        if !(due.checks.is_empty() && due.absent.is_empty()) {
            carried.push(due);
        }
    }
    dues.extend(carried);
    Ok(Owed(dues))
}

/// What the round at `head` owes of what the round before left
/// unpassed of a folder's gate: each name, a check `head` has or not.
/// Nothing where the folder is no row of the table any longer, or
/// where `head` holds it as the base whose list named them did: a
/// revert of what moved the folder is the way out of a refusal that
/// no fix forward can pass.
fn still_owed(
    left: &Left,
    world: &dyn World,
    changed: &Changed,
    head: &str,
) -> Result<Option<Due>, String> {
    let Some(of) = FOLDERS.iter().find(|row| row.folder == left.folder) else {
        return Ok(None);
    };
    if !world.moved_under(&left.since, head, of.folder)? {
        return Ok(None);
    }
    let (checks, absent) = apart(world, changed, head, left.names.clone())?;
    Ok(Some(Due {
        of: *of,
        since: left.since.clone(),
        checks,
        absent,
    }))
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
    let (checks, absent) = apart(world, changed, head, names)?;
    Ok(Some(Due {
        of,
        since: base.to_owned(),
        checks,
        absent,
    }))
}

/// `names` apart: those `head` has a check of, and the rest. One that
/// moved is there; one that no longer evaluates isn't; the rest are
/// asked of a builder at once, since each ask alone is an evaluation
/// of its own.
fn apart(
    world: &dyn World,
    changed: &Changed,
    head: &str,
    names: Vec<String>,
) -> Result<(Vec<String>, Vec<String>), String> {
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
    Ok(names.into_iter().partition(there))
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
/// how it stands with every folder's gate, and what it leaves unpassed
/// for the next round to owe. Each folder is settled alone and said by
/// its own name.
pub(super) fn settle(
    world: &dyn World,
    state: &State,
    owed: &Owed,
    head: &str,
    ended: (&[String], &[Outcome]),
) -> Result<(Gate, Vec<Left>), String> {
    let (mut gate, mut left) = (Gate::Passed, Vec::new());
    for due in &owed.0 {
        let (one, names) = settle_one(world, state, due, head, ended)?;
        gate = gate.with(one);
        if !names.is_empty() {
            left.push(Left {
                folder: due.of.folder.to_owned(),
                since: due.since.clone(),
                names,
            });
        }
    }
    Ok((gate, left))
}

/// Settle what the round at `head` owed one folder's gate: how it
/// stands with it, and the names with no pass. Each owed check that
/// is no pass is said with its name and why, and is a finding of its
/// own, but one no builder took yet, which the round tries again.
fn settle_one(
    world: &dyn World,
    state: &State,
    owed: &Due,
    head: &str,
    (ran, outcomes): (&[String], &[Outcome]),
) -> Result<(Gate, Vec<String>), String> {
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
        return Ok((Gate::Passed, Vec::new()));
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
    let names = wanting.iter().map(|(check, _, _)| (*check).clone());
    let names: Vec<String> = names.collect();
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
    Ok((gate, names))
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
}
