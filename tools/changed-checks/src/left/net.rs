//! The checks left to the net at main, which no run that builds
//! before a merge builds.
//!
//! `tools/merge-net/left-to-the-net.txt` names them, a line each of two
//! names: the check left, and its twin, which a run builds in its
//! place where the change moved it. The first is the launcher's cases
//! on niri over the mycelium a machine takes: on 16 December 2026 that
//! package took 254 to 386 s to build in 30 gates, and the cases began
//! only once it had, the longest chain of a gate that moved the crate.
//! Their twin asks a dev build, which took 138 to 149 s, and running
//! both in one gate would run fourteen parts where it ran seven.
//!
//! The list is read from the change's merge base, as the writers'
//! gate's is (`left.rs`), so a change can't write the line that leaves
//! its own check out. A change that moves the list has each check the
//! list names built here: the line it takes off, or rewrites, may be
//! the one that says which twin stands for a check.
//!
//! A run that only names leaves nothing, so the net, which asks what
//! moved between two mains and builds each check named itself, builds
//! these each round they moved, as it builds any check.
//!
//! What a run left is said on standard output, a line for each check,
//! and so kept with what the run printed where a record of its pass
//! is kept: `merge-net ready` says the same line again from that
//! record and reads no list, so the base's list has this one reader.
//! The line's first word is this program's name, never a kind, so the
//! readers of what moved pass over it.
//!
//! What this gives up: what only the check left shows is seen at main,
//! minutes after the merge, and by no gate.

use std::sync::OnceLock;

use super::{list_at, named};

/// The list of the checks left to the net, as the tree keeps it.
const LIST: &str = "tools/merge-net/left-to-the-net.txt";

/// What opens the line that says a check is left, after this program's
/// name: `merge-net ready` finds the line by it
/// (`tools/merge-net/src/ready/own/left.rs`).
pub(super) const SAID: &str = "left to the net at main: ";

/// A check left to the net, and the twin a run builds in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pair {
    pub(super) left: String,
    pub(super) twin: String,
}

/// The pairs a list of `text` names: a line of two names each. A line
/// of one name, or of more than two, names no pair, so it leaves
/// nothing; main's rule fails a list that holds one.
pub(super) fn pairs(text: &str) -> Vec<Pair> {
    named(text)
        .iter()
        .filter_map(|line| {
            let mut names = line.split_whitespace();
            match (names.next(), names.next(), names.next()) {
                (Some(left), Some(twin), None) => Some(Pair {
                    left: left.to_owned(),
                    twin: twin.to_owned(),
                }),
                _ => None,
            }
        })
        .collect()
}

/// What is said of `pair`, a check left to the net.
fn said_left(pair: &Pair) -> String {
    format!(
        "{SAID}{}; its twin {} is built here, where the change moved it",
        pair.left, pair.twin
    )
}

/// What is said of `name`, a listed check built here all the same.
pub(super) fn said_kept(name: &str, why: &str) -> String {
    format!("{name} is built here, not left to the net at main, since {why}")
}

/// What a run leaves to the net: the pairs its list names at the
/// change's merge base, and whether the change moves the list, asked
/// of git once and only where a listed check moved.
pub struct Net<'a> {
    root: &'a str,
    base: &'a str,
    commit: Option<&'a str>,
    pairs: Vec<Pair>,
    kept: OnceLock<Option<String>>,
}

impl<'a> Net<'a> {
    /// What the list at `base` names, for the change from it to the
    /// tree at `root`, which is `commit` where it is one.
    pub fn read(root: &'a str, base: &'a str, commit: Option<&'a str>) -> Self {
        // A base with no such file names none, and so does one git
        // can't read: every check is built.
        let pairs = list_at(root, base, LIST)
            .map(|text| pairs(&text))
            .unwrap_or_default();
        Self {
            root,
            base,
            commit,
            pairs,
            kept: OnceLock::new(),
        }
    }

    /// A list that names nothing, which asks git nothing.
    #[cfg(test)]
    pub fn none() -> Net<'static> {
        Net {
            root: "/none",
            base: "base",
            commit: None,
            pairs: Vec::new(),
            kept: OnceLock::new(),
        }
    }

    /// Why the listed checks are built here, where they are: the
    /// change moves the list, or git couldn't say whether it does.
    fn kept(&self) -> Option<&str> {
        let kept = self.kept.get_or_init(|| {
            let mut asked = vec!["-C", self.root, "diff", "--no-renames", "--name-only"];
            asked.push(self.base);
            asked.extend(self.commit);
            asked.extend(["--", LIST]);
            match crate::run("git", &asked) {
                Ok(moved) if moved.trim().is_empty() => None,
                Ok(_) => Some(format!("the change moves {LIST}")),
                Err(why) => Some(format!(
                    "git couldn't say whether the change moves {LIST}: {why}"
                )),
            }
        });
        kept.as_deref()
    }

    /// The pairs whose check left is among `names`, in the list's order.
    fn listed(&self, names: &[&str]) -> Vec<&Pair> {
        self.pairs
            .iter()
            .filter(|pair| names.contains(&pair.left.as_str()))
            .collect()
    }

    /// Those of `moved`, checks a comparison names, that are left to
    /// the net; none where the list names none of them, which asks
    /// git nothing.
    pub fn of(&self, moved: &[&str]) -> Vec<String> {
        let listed = self.listed(moved);
        if listed.is_empty() || self.kept().is_some() {
            return Vec::new();
        }
        listed.into_iter().map(|pair| pair.left.clone()).collect()
    }

    /// `targets`, the checks a run is to build, without those left to
    /// the net, saying each that is left, or why a listed one among
    /// them is built here.
    pub fn apart(&self, targets: Vec<String>) -> Vec<String> {
        let names: Vec<&str> = targets.iter().map(String::as_str).collect();
        let listed = self.listed(&names);
        if listed.is_empty() {
            return targets;
        }
        if let Some(why) = self.kept() {
            for pair in listed {
                eprintln!("changed-checks: {}", said_kept(&pair.left, why));
            }
            return targets;
        }
        let left: Vec<String> = listed
            .into_iter()
            .map(|pair| {
                println!("changed-checks: {}", said_left(pair));
                pair.left.clone()
            })
            .collect();
        targets
            .into_iter()
            .filter(|name| !left.contains(name))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Pair, pairs, said_kept, said_left};

    fn pair(left: &str, twin: &str) -> Pair {
        Pair {
            left: left.to_owned(),
            twin: twin.to_owned(),
        }
    }

    #[test]
    fn a_line_of_two_names_is_a_check_left_and_its_twin() {
        assert_eq!(
            pairs("# why\n\n  shipped   in-dev \nother twin\n"),
            [pair("shipped", "in-dev"), pair("other", "twin")]
        );
    }

    #[test]
    fn a_line_of_one_name_or_of_three_leaves_nothing() {
        assert_eq!(pairs("alone\nleft twin more\n"), []);
    }

    #[test]
    fn what_is_said_names_the_check_and_its_twin() {
        assert_eq!(
            said_left(&pair("shipped", "in-dev")),
            "left to the net at main: shipped; its twin in-dev is built here, where the change \
             moved it"
        );
        assert_eq!(
            said_kept("shipped", "the change moves the list"),
            "shipped is built here, not left to the net at main, since the change moves the list"
        );
    }
}
